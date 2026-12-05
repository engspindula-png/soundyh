use crate::audio::AudioEngine;
use crate::keyboard::{KeyColor, KeyboardLayout, KeymapProfile, TriggerMode};
use crate::neon::{render_neon_strip, NeonState};
use crate::sidebar::{render_sidebar, SidebarState};
use crate::theme::{brighten, with_alpha, AppTheme, ThemePalette};
use crate::updater::{open_url_in_browser, spawn_update_check, UpdateInfo};
use crate::waveform::{export_trimmed_wav, peak_in_range, render_waveform_editor};
use crate::widgets::{
    draw_backlit_text, draw_beveled_surface, draw_led_bezel, draw_recessed_well,
    draw_tactile_keycap, pro_button, pro_fader, pro_knob, pro_vu_stereo, ButtonVariant, StudioIcon,
};
use eframe::egui::{self, Color32, CursorIcon, Pos2, Rect, Rounding, Stroke, Vec2};
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Instant;

pub struct SoundboardApp {
    pub profile: KeymapProfile,
    pub audio: AudioEngine,
    pub selected_key_id: Option<String>,
    pub sidebar_state: SidebarState,
    pub neon_state: NeonState,
    pub show_vinhetas_sidebar: bool,
    pub status_msg: Option<String>,
    pub on_normalize: bool,
    pub on_export_wav: bool,
    pub layout: KeyboardLayout,
    pub compact_mode: bool,
    pub always_on_top: bool,
    pub saved_full_size: Option<egui::Vec2>,
    pub pending_resize_frames: u8,
    pub exclusive_playback: bool,
    pub theme: AppTheme,
    pub vu_peak_l: f32,
    pub vu_peak_r: f32,
    pub vu_hold_timer_l: Instant,
    pub vu_hold_timer_r: Instant,
    pub update_rx: Option<mpsc::Receiver<UpdateInfo>>,
    pub available_update: Option<UpdateInfo>,
}

impl SoundboardApp {
    pub fn new() -> Self {
        Self {
            profile: KeymapProfile::new_default(),
            audio: AudioEngine::new(),
            selected_key_id: Some("Q".to_string()),
            sidebar_state: SidebarState::default(),
            neon_state: NeonState::default(),
            show_vinhetas_sidebar: true,
            status_msg: Some(
                "Soundyh pronto. Pressione as teclas ou clique para tocar.".to_string(),
            ),
            on_normalize: false,
            on_export_wav: false,
            layout: KeyboardLayout::default_full(),
            compact_mode: false,
            always_on_top: false,
            saved_full_size: None,
            pending_resize_frames: 0,
            exclusive_playback: true,
            theme: AppTheme::Classic,
            vu_peak_l: 0.0,
            vu_peak_r: 0.0,
            vu_hold_timer_l: Instant::now(),
            vu_hold_timer_r: Instant::now(),
            update_rx: Some(spawn_update_check()),
            available_update: None,
        }
    }

    pub fn toggle_compact_mode(&mut self, ctx: &egui::Context) {
        self.compact_mode = !self.compact_mode;
        if self.compact_mode {
            self.saved_full_size = Some(ctx.screen_rect().size());
            self.pending_resize_frames = 3;
            ctx.send_viewport_cmd(egui::ViewportCommand::EnableButtons {
                close: true,
                minimized: true,
                maximize: false,
            });
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(
                440.0, 280.0,
            )));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(540.0, 360.0)));
        } else {
            self.pending_resize_frames = 0;
            ctx.send_viewport_cmd(egui::ViewportCommand::EnableButtons {
                close: true,
                minimized: true,
                maximize: true,
            });
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
    }

    fn render_top_left_controls(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: &ThemePalette,
    ) {
        ui.spacing_mut().item_spacing.x = 6.0;

        // Brand Emblem
        let (brand_rect, _) = ui.allocate_exact_size(Vec2::new(86.0, 26.0), egui::Sense::hover());
        let bp = ui.painter();
        bp.rect_filled(
            Rect::from_min_size(brand_rect.min + Vec2::new(0.0, 4.0), Vec2::new(3.0, 18.0)),
            Rounding::same(1.5),
            palette.accent_color,
        );
        bp.text(
            Pos2::new(brand_rect.min.x + 10.0, brand_rect.center().y),
            egui::Align2::LEFT_CENTER,
            "SOUNDYH",
            egui::FontId::proportional(14.5),
            palette.accent_color,
        );

        // Theme Selector Dropdown
        egui::ComboBox::from_id_source("theme_selector")
            .width(76.0)
            .selected_text(palette.name)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.theme, AppTheme::Classic, "Clássico");
                ui.selectable_value(&mut self.theme, AppTheme::RedBlack, "Vermelho");
                ui.selectable_value(&mut self.theme, AppTheme::FireBlack, "Fogo");
            });

        if !self.compact_mode {
            // Load Profile Button
            if pro_button(
                ui,
                62.0,
                26.0,
                "Load",
                StudioIcon::Folder,
                ButtonVariant::Normal,
                palette,
            )
            .on_hover_text("Carregar perfil de teclas (.json)")
            .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Soundyh Profile", &["json"])
                    .pick_file()
                {
                    match KeymapProfile::load_from_file(&path) {
                        Ok(prof) => {
                            self.profile = prof;
                            self.audio.set_master_volume(self.profile.master_volume);
                            self.status_msg = Some(format!(
                                "Perfil carregado de {:?}",
                                path.file_name().unwrap_or_default()
                            ));
                        }
                        Err(e) => {
                            self.status_msg = Some(format!("Erro ao carregar perfil: {}", e));
                        }
                    }
                }
            }

            // Save Profile Button
            if pro_button(
                ui,
                62.0,
                26.0,
                "Save",
                StudioIcon::Save,
                ButtonVariant::Normal,
                palette,
            )
            .on_hover_text("Salvar perfil de teclas (.json)")
            .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Soundyh Profile", &["json"])
                    .save_file()
                {
                    match self.profile.save_to_file(&path) {
                        Ok(_) => {
                            self.status_msg = Some(format!("Perfil salvo em {:?}", path));
                        }
                        Err(e) => {
                            self.status_msg = Some(format!("Erro ao salvar perfil: {}", e));
                        }
                    }
                }
            }
        }

        // Solid Industrial Crimson PANIC Button
        if pro_button(
            ui,
            100.0,
            26.0,
            "PANIC [ESC]",
            StudioIcon::Stop,
            ButtonVariant::Danger,
            palette,
        )
        .on_hover_text("Interrompe todos os áudios imediatamente (ESC)")
        .clicked()
        {
            self.audio.panic_stop();
            self.status_msg = Some("PANIC STOP acionado.".to_string());
        }

        // Topo Toggle Button (with Pin icon + LED)
        if pro_button(
            ui,
            72.0,
            26.0,
            "Topo",
            StudioIcon::Pin(self.always_on_top),
            ButtonVariant::Toggle {
                active: self.always_on_top,
                led_color: palette.secondary_accent,
            },
            palette,
        )
        .on_hover_text("Manter janela sempre acima das outras")
        .clicked()
        {
            self.always_on_top = !self.always_on_top;
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                if self.always_on_top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                },
            ));
        }

        // Reduce / Expand Toggle Button
        if pro_button(
            ui,
            80.0,
            26.0,
            if self.compact_mode {
                "Expandir"
            } else {
                "Reduzir"
            },
            StudioIcon::Expand(self.compact_mode),
            ButtonVariant::Normal,
            palette,
        )
        .on_hover_text("Alternar entre modo completo e modo compacto")
        .clicked()
        {
            self.toggle_compact_mode(ctx);
        }

        // Corte Auto Toggle Button (with LED)
        if pro_button(
            ui,
            92.0,
            26.0,
            "Corte Auto",
            StudioIcon::None,
            ButtonVariant::Toggle {
                active: self.exclusive_playback,
                led_color: palette.accent_color,
            },
            palette,
        )
        .on_hover_text("Corta automaticamente o áudio anterior ao disparar outro")
        .clicked()
        {
            self.exclusive_playback = !self.exclusive_playback;
        }

        // Discreet GitHub Update Notification Button (only shown when newer release exists)
        if !self.compact_mode {
            if let Some(update) = self.available_update.clone() {
                let label = format!("Atualização v{}", update.latest_version);
                if pro_button(
                    ui,
                    124.0,
                    26.0,
                    &label,
                    StudioIcon::None,
                    ButtonVariant::Toggle {
                        active: true,
                        led_color: palette.secondary_accent,
                    },
                    palette,
                )
                .on_hover_text("Nova versão disponível no GitHub! Clique para baixar.")
                .clicked()
                {
                    open_url_in_browser(&update.release_url);
                    self.status_msg = Some(format!(
                        "Abrindo download da versão v{} no navegador...",
                        update.latest_version
                    ));
                }
            }
        }
    }

    fn render_top_right_controls(&mut self, ui: &mut egui::Ui, palette: &ThemePalette) {
        ui.spacing_mut().item_spacing.x = 6.0;

        // Active voices recessed LCD badge
        let active_voices = self.audio.active_voice_count.load(Ordering::Relaxed);
        let (ch_rect, _) = ui.allocate_exact_size(Vec2::new(56.0, 24.0), egui::Sense::hover());
        draw_recessed_well(
            ui.painter(),
            ch_rect,
            4.5,
            palette.well_bg,
            palette.border_color,
            palette,
        );
        ui.painter().text(
            ch_rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("CH: {}", active_voices),
            egui::FontId::monospace(10.0),
            if active_voices > 0 {
                palette.secondary_accent
            } else {
                palette.text_muted
            },
        );

        // Vinhetas sidebar hardware toggle
        if pro_button(
            ui,
            74.0,
            26.0,
            "Vinhetas",
            StudioIcon::None,
            ButtonVariant::Toggle {
                active: self.show_vinhetas_sidebar,
                led_color: palette.secondary_accent,
            },
            palette,
        )
        .on_hover_text("Mostrar/ocultar painel de vinhetas")
        .clicked()
        {
            self.show_vinhetas_sidebar = !self.show_vinhetas_sidebar;
        }

        // NEON marquee hardware toggle
        if pro_button(
            ui,
            62.0,
            26.0,
            "NEON",
            StudioIcon::None,
            ButtonVariant::Toggle {
                active: self.neon_state.enabled,
                led_color: self.neon_state.color.glow_color(),
            },
            palette,
        )
        .on_hover_text("Ativar/desativar letreiro Neon")
        .clicked()
        {
            self.neon_state.enabled = !self.neon_state.enabled;
        }

        // Studio Master Fader
        let mut master_vol = self.profile.master_volume;
        if pro_fader(
            ui,
            "Master",
            &mut master_vol,
            0.0..=2.0,
            1.0,
            palette.accent_color,
            palette,
        ) {
            self.profile.master_volume = master_vol;
            self.audio.set_master_volume(master_vol);
        }

        // Stereo LED VU Meter (fixed width, zero overlap!)
        let peak_l = self.audio.peak_l.get();
        let peak_r = self.audio.peak_r.get();
        pro_vu_stereo(
            ui,
            peak_l,
            peak_r,
            &mut self.vu_peak_l,
            &mut self.vu_peak_r,
            &mut self.vu_hold_timer_l,
            &mut self.vu_hold_timer_r,
            palette,
        );
    }
}

impl eframe::App for SoundboardApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // --- 1. Apply Theme Visuals & Poll Non-Blocking Update Check ---
        self.theme.apply_to_egui(ctx);
        let palette = self.theme.palette();

        if let Some(ref rx) = self.update_rx {
            match rx.try_recv() {
                Ok(info) => {
                    self.available_update = Some(info);
                    self.update_rx = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.update_rx = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        if self.pending_resize_frames > 0 {
            self.pending_resize_frames -= 1;
            if self.compact_mode {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(540.0, 360.0)));
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1280.0, 720.0)));
            }
            ctx.request_repaint();
        }

        // --- 2. Physical & Virtual Keyboard Input Handling ---
        let mut pressed_keys = Vec::new();
        let mut released_keys = Vec::new();
        let mut shift_held = false;
        ctx.input(|i| {
            shift_held = i.modifiers.shift;
            if i.key_pressed(egui::Key::Escape) {
                self.audio.panic_stop();
                self.status_msg = Some("PANIC STOP: Todos os sons interrompidos.".to_string());
            }

            for row in &self.layout.rows {
                for key in &row.keys {
                    if let Some(egui_k) = key.egui_key {
                        if i.key_pressed(egui_k) {
                            pressed_keys.push(key.id.clone());
                        }
                        if i.key_released(egui_k) {
                            released_keys.push(key.id.clone());
                        }
                    }
                }
            }
        });

        for kid in pressed_keys {
            self.selected_key_id = Some(kid.clone());
            if let Some(cfg) = self.profile.keys.get(&kid) {
                if shift_held {
                    self.audio.kill_key(&kid);
                    self.status_msg = Some(format!("KILL (Shift + {}): Tecla interrompida.", kid));
                } else {
                    self.audio.key_down(&kid, cfg, self.exclusive_playback);
                }
            }
        }

        for kid in released_keys {
            self.audio.key_up(&kid);
        }

        // --- 3. Drag & Drop Audio Files ---
        ctx.input(|i| {
            if !i.raw.dropped_files.is_empty() {
                if let Some(file) = i.raw.dropped_files.first() {
                    if let Some(path) = &file.path {
                        if let Some(ref kid) = self.selected_key_id {
                            let name = path
                                .file_stem()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_else(|| "Sample".to_string());
                            let cfg = self.profile.get_or_create_key(kid);
                            cfg.reset_audio_and_fx();
                            cfg.sample_path = Some(path.to_string_lossy().to_string());
                            cfg.sample_name = Some(name);
                            self.status_msg =
                                Some(format!("Áudio arrastado atribuído à Tecla [{}]", kid));
                        }
                    }
                }
            }
        });

        // --- 4. Top Bar (Studio Console Header — Guaranteed Zero Overlap) ---
        let top_bar_frame = egui::Frame::none()
            .fill(palette.panel_bg)
            .inner_margin(egui::Margin::symmetric(10.0, 6.0))
            .stroke(Stroke::new(1.0_f32, with_alpha(palette.border_color, 130)));

        egui::TopBottomPanel::top("top_bar")
            .frame(top_bar_frame)
            .show(ctx, |ui| {
                let avail_w = ui.available_width();
                // Left group ~686px (+132px if update pill shown), Right group ~524px
                let right_group_w = 524.0_f32;
                let update_extra_w = if self.available_update.is_some() {
                    132.0_f32
                } else {
                    0.0_f32
                };
                let single_row_threshold = 1218.0_f32 + update_extra_w;

                if self.compact_mode {
                    ui.horizontal(|ui| {
                        self.render_top_left_controls(ui, ctx, &palette);
                    });
                } else if avail_w >= single_row_threshold {
                    ui.horizontal(|ui| {
                        self.render_top_left_controls(ui, ctx, &palette);

                        let spacer = (ui.available_width() - right_group_w).max(8.0);
                        ui.add_space(spacer);

                        self.render_top_right_controls(ui, &palette);
                    });
                } else {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            self.render_top_left_controls(ui, ctx, &palette);
                        });
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            let spacer = (ui.available_width() - right_group_w).max(0.0);
                            if spacer > 0.0 {
                                ui.add_space(spacer);
                            }
                            self.render_top_right_controls(ui, &palette);
                        });
                    });
                }
            });

        // --- 5. Neon Marquee Strip ---
        if !self.compact_mode && self.neon_state.enabled {
            let neon_frame = egui::Frame::none()
                .fill(palette.chassis_bg)
                .inner_margin(egui::Margin {
                    left: 8.0,
                    right: 8.0,
                    top: 6.0,
                    bottom: 2.0,
                });

            egui::TopBottomPanel::top("neon_panel")
                .frame(neon_frame)
                .show(ctx, |ui| {
                    let playing_name = self.selected_key_id.as_ref().and_then(|kid| {
                        self.profile
                            .keys
                            .get(kid)
                            .and_then(|c| c.sample_name.as_deref())
                    });
                    render_neon_strip(ui, &mut self.neon_state, playing_name, &palette);
                });
        }

        // --- 6. Pinned Bottom Status Bar (Always Visible, Never Clipped!) ---
        let status_frame = egui::Frame::none()
            .fill(palette.panel_bg)
            .inner_margin(egui::Margin::symmetric(10.0, 4.0))
            .stroke(Stroke::new(1.0_f32, with_alpha(palette.border_color, 110)));

        egui::TopBottomPanel::bottom("status_bar")
            .frame(status_frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (led_r, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                    draw_led_bezel(
                        ui.painter(),
                        led_r.center(),
                        2.8,
                        true,
                        palette.secondary_accent,
                    );
                    let last_msg = self.status_msg.as_deref().unwrap_or("Soundyh pronto.");
                    ui.label(
                        egui::RichText::new(last_msg)
                            .size(10.5)
                            .color(palette.text_primary),
                    );

                    let hint = if self.compact_mode {
                        "Teclas físicas ativas"
                    } else {
                        "Duplo-clique na tecla: carregar áudio  •  Shift+Tecla: parar tecla  •  ESC: Panic"
                    };
                    let hint_w = if self.compact_mode { 115.0 } else { 370.0 };
                    let spacer = (ui.available_width() - hint_w).max(6.0);
                    ui.add_space(spacer);
                    ui.label(
                        egui::RichText::new(hint)
                            .size(9.5)
                            .color(palette.text_muted),
                    );
                });
            });

        // --- 7. Right Sidebar for Vignettes ---
        if !self.compact_mode && self.show_vinhetas_sidebar {
            let side_frame = egui::Frame::none()
                .fill(palette.panel_bg)
                .stroke(Stroke::new(1.0_f32, with_alpha(palette.border_color, 120)));

            egui::SidePanel::right("vinhetas_sidebar")
                .frame(side_frame)
                .resizable(true)
                .default_width(250.0)
                .min_width(210.0)
                .max_width(380.0)
                .show(ctx, |ui| {
                    let sel_key = self.selected_key_id.as_deref();
                    let mut assign_target = None;
                    let mut stat_msg = None;
                    render_sidebar(
                        ui,
                        &mut self.sidebar_state,
                        sel_key,
                        &mut self.profile,
                        &self.audio,
                        &mut assign_target,
                        &mut stat_msg,
                        &palette,
                    );
                    if let Some(msg) = stat_msg {
                        self.status_msg = Some(msg);
                    }
                    if let Some((kid, p)) = assign_target {
                        let name = p
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| "Sample".to_string());
                        let cfg = self.profile.get_or_create_key(&kid);
                        cfg.reset_audio_and_fx();
                        cfg.sample_path = Some(p.to_string_lossy().to_string());
                        cfg.sample_name = Some(name);
                    }
                });
        }

        // --- 8. Central Panel: Compact Mode vs Full Studio Mode ---
        let central_frame = egui::Frame::none()
            .fill(palette.chassis_bg)
            .inner_margin(egui::Margin::symmetric(8.0, 6.0));

        if self.compact_mode {
            egui::CentralPanel::default()
                .frame(central_frame)
                .show(ctx, |ui| {
                    let mut assigned_keys: Vec<String> = self
                        .profile
                        .keys
                        .iter()
                        .filter(|(_, cfg)| cfg.sample_path.is_some())
                        .map(|(k, _)| k.clone())
                        .collect();
                    assigned_keys.sort();

                    let mut display_keys = assigned_keys.clone();
                    let default_examples = ["F1", "F2", "F3", "F4", "Q", "W", "E", "R"];
                    for ex in default_examples {
                        if display_keys.len() < 8 && !display_keys.iter().any(|k| k == ex) {
                            display_keys.push(ex.to_string());
                        }
                    }

                    let well_frame = egui::Frame::none()
                        .fill(palette.well_bg)
                        .stroke(Stroke::new(1.0_f32, palette.border_color))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(8.0));

                    well_frame.show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let num_cols = 4;
                                let gap = 8.0;
                                let pad_w = ((ui.available_width() - gap * (num_cols as f32 - 1.0))
                                    / num_cols as f32)
                                    .max(80.0);

                                for chunk in display_keys.chunks(num_cols) {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = gap;
                                        for kid in chunk {
                                            let config = self.profile.keys.get(kid);
                                            let has_sample =
                                                config.is_some_and(|c| c.sample_path.is_some());
                                            let playhead = self.audio.get_playhead_seconds(kid);
                                            let is_playing = playhead.is_some();
                                            let is_selected =
                                                self.selected_key_id.as_deref() == Some(kid);

                                            let sample_name = config
                                                .and_then(|c| c.sample_name.as_deref())
                                                .or(if has_sample { Some("Sample") } else { None });
                                            let pad_col = config
                                                .map(|c| c.color.to_resting_color())
                                                .unwrap_or(palette.card_bg);

                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(pad_w, 56.0),
                                                egui::Sense::click(),
                                            );
                                            if resp.hovered() {
                                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                            }

                                            draw_tactile_keycap(
                                                ui.painter(),
                                                rect,
                                                &format!("[{}]", kid),
                                                if has_sample { None } else { Some("Vazio") },
                                                sample_name,
                                                None,
                                                has_sample,
                                                pad_col,
                                                is_selected,
                                                is_playing,
                                                resp.hovered(),
                                                resp.is_pointer_button_down_on(),
                                                kid == "Escape",
                                                None,
                                                &palette,
                                            );

                                            if resp.clicked() {
                                                self.selected_key_id = Some(kid.clone());
                                                if has_sample {
                                                    if let Some(cfg) = self.profile.keys.get(kid) {
                                                        self.audio.trigger_key(
                                                            kid,
                                                            cfg,
                                                            self.exclusive_playback,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    });
                                    ui.add_space(8.0);
                                }
                            });
                    });
                });
        } else {
            // --- FULL STUDIO MODE RENDER ---
            egui::CentralPanel::default()
                .frame(central_frame)
                .show(ctx, |ui| {
                    let total_avail_h = ui.available_height();
                    let total_avail_w = ui.available_width();

                    // Responsive vertical budget so everything fits cleanly from 720p up to 4K
                    let inspector_bar_h = 30.0_f32;
                    let rack_h = 124.0_f32;
                    let fade_bar_h = 30.0_f32;
                    let spacing_overhead = 24.0_f32;
                    let min_wave_h = 84.0_f32;
                    let reserved_below_kbd =
                        inspector_bar_h + rack_h + fade_bar_h + min_wave_h + spacing_overhead;

                    let max_kbd_deck_h = (total_avail_h - reserved_below_kbd).max(206.0);
                    let max_row_h = ((max_kbd_deck_h - 18.0) / 6.0 - 3.0).clamp(30.0, 56.0);

                    let unit_w = ((total_avail_w - 28.0) / 15.0).clamp(34.0, 68.0);
                    let unit_h = (unit_w * 0.78).min(max_row_h).clamp(30.0, 54.0);
                    let key_gap = 3.0_f32;
                    let kbd_inner_w = 15.0 * unit_w;

                    ui.vertical(|ui| {
                        // --- A. 3D Tactile Virtual Keyboard Deck ---
                        let deck_h = 6.0 * (unit_h + key_gap) - key_gap + 16.0;
                        let (deck_rect, _) = ui.allocate_exact_size(
                            Vec2::new(total_avail_w, deck_h),
                            egui::Sense::hover(),
                        );
                        draw_recessed_well(
                            ui.painter(),
                            deck_rect,
                            8.0,
                            palette.well_bg,
                            palette.border_color,
                            &palette,
                        );

                        // Center keyboard matrix cleanly inside full-width studio chassis
                        let kbd_origin_x =
                            deck_rect.min.x + ((deck_rect.width() - kbd_inner_w) * 0.5).max(8.0);
                        let kbd_origin_y = deck_rect.min.y + 8.0;

                        let kbd_content_rect = Rect::from_min_size(
                            Pos2::new(kbd_origin_x, kbd_origin_y),
                            Vec2::new(kbd_inner_w.min(deck_rect.width() - 16.0), deck_h - 16.0),
                        );

                        // Snapshot durations for active playheads once
                        let loaded_map = self.audio.loaded_samples.read();

                        ui.allocate_ui_at_rect(kbd_content_rect, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(key_gap, key_gap);

                            for row in &self.layout.rows {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = key_gap;
                                    for key in &row.keys {
                                        let kw = (key.width_units * unit_w - key_gap).max(20.0);
                                        let kh = unit_h;

                                        let config = self.profile.keys.get(&key.id);
                                        let has_sample =
                                            config.is_some_and(|c| c.sample_path.is_some());
                                        let is_selected =
                                            self.selected_key_id.as_deref() == Some(&key.id);
                                        let playhead = self.audio.get_playhead_seconds(&key.id);
                                        let is_playing = playhead.is_some();

                                        let play_progress = playhead.and_then(|ph| {
                                            let c = config?;
                                            let p = c.sample_path.as_ref()?;
                                            let buf = loaded_map.get(p)?;
                                            let dur = buf.duration_seconds.max(0.001);
                                            Some((ph / dur).clamp(0.0, 1.0))
                                        });

                                        let pad_color = config
                                            .map(|c| c.color.to_resting_color())
                                            .unwrap_or(palette.key_face);
                                        let sample_name =
                                            config.and_then(|c| c.sample_name.as_deref());

                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::new(kw, kh),
                                            egui::Sense::click_and_drag(),
                                        );
                                        if resp.hovered() {
                                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                        }

                                        let arrow_dir = match key.id.as_str() {
                                            "ArrowLeft" => Some("left"),
                                            "ArrowRight" => Some("right"),
                                            "ArrowUp" => Some("up"),
                                            "ArrowDown" => Some("down"),
                                            _ => None,
                                        };

                                        draw_tactile_keycap(
                                            ui.painter(),
                                            rect,
                                            &key.display_label,
                                            key.sublabel.as_deref(),
                                            sample_name,
                                            arrow_dir,
                                            has_sample,
                                            pad_color,
                                            is_selected,
                                            is_playing,
                                            resp.hovered(),
                                            resp.is_pointer_button_down_on(),
                                            key.id == "Escape",
                                            play_progress,
                                            &palette,
                                        );

                                        if resp.clicked() || resp.double_clicked() {
                                            self.selected_key_id = Some(key.id.clone());
                                            if resp.double_clicked() {
                                                if let Some(path) = rfd::FileDialog::new()
                                                    .add_filter(
                                                        "Audio",
                                                        &["wav", "mp3", "flac", "ogg"],
                                                    )
                                                    .pick_file()
                                                {
                                                    let name = path
                                                        .file_stem()
                                                        .map(|s| s.to_string_lossy().to_string())
                                                        .unwrap_or_else(|| "Sample".to_string());
                                                    let c = self.profile.get_or_create_key(&key.id);
                                                    c.reset_audio_and_fx();
                                                    c.sample_path =
                                                        Some(path.to_string_lossy().to_string());
                                                    c.sample_name = Some(name);
                                                    self.status_msg = Some(format!(
                                                        "Sample atribuído via duplo-clique à Tecla [{}]",
                                                        key.id
                                                    ));
                                                }
                                            } else if has_sample {
                                                if let Some(cfg) = self.profile.keys.get(&key.id) {
                                                    self.audio.trigger_key(
                                                        &key.id,
                                                        cfg,
                                                        self.exclusive_playback,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                });
                            }
                        });
                        drop(loaded_map);

                        ui.add_space(6.0);

                        // --- B. Sleek Unified Inspector Header & Color Swatches Bar ---
                        let sel_key = self
                            .selected_key_id
                            .clone()
                            .unwrap_or_else(|| "Q".to_string());

                        let (insp_bar_rect, _) = ui.allocate_exact_size(
                            Vec2::new(total_avail_w, inspector_bar_h),
                            egui::Sense::hover(),
                        );
                        draw_beveled_surface(
                            ui.painter(),
                            insp_bar_rect,
                            6.0,
                            palette.panel_bg,
                            palette.border_color,
                            &palette,
                        );

                        let insp_inner = insp_bar_rect.shrink2(Vec2::new(8.0, 2.0));
                        ui.allocate_ui_at_rect(insp_inner, |ui| {
                            ui.horizontal_centered(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;

                                // Selected Key Badge
                                let (badge_r, _) = ui.allocate_exact_size(
                                    Vec2::new(118.0, 20.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    badge_r,
                                    Rounding::same(4.0),
                                    with_alpha(palette.accent_color, 26),
                                );
                                ui.painter().rect_stroke(
                                    badge_r,
                                    Rounding::same(4.0),
                                    Stroke::new(1.0_f32, with_alpha(palette.accent_color, 130)),
                                );
                                ui.painter().text(
                                    badge_r.center(),
                                    egui::Align2::CENTER_CENTER,
                                    format!("TECLA [{}]", sel_key),
                                    egui::FontId::proportional(10.5),
                                    palette.accent_color,
                                );

                                let sample_display = {
                                    let cfg = self.profile.get_or_create_key(&sel_key);
                                    cfg.sample_name
                                        .as_deref()
                                        .unwrap_or("Nenhum sample atribuído")
                                        .to_string()
                                };
                                let trunc_sample = if sample_display.chars().count() > 28 {
                                    let mut s: String =
                                        sample_display.chars().take(27).collect();
                                    s.push('…');
                                    s
                                } else {
                                    sample_display
                                };
                                ui.label(
                                    egui::RichText::new(trunc_sample)
                                        .size(11.0)
                                        .italics()
                                        .color(palette.text_muted),
                                );

                                // Push Color Swatches + Reset FX + Unassign + Browse cleanly to the right
                                let right_part_w = 456.0_f32;
                                let spacer = (ui.available_width() - right_part_w).max(6.0);
                                ui.add_space(spacer);

                                ui.label(
                                    egui::RichText::new("Cor:")
                                        .size(10.0)
                                        .color(palette.text_muted),
                                );

                                let colors = [
                                    KeyColor::Slate,
                                    KeyColor::Sky,
                                    KeyColor::Cyan,
                                    KeyColor::Emerald,
                                    KeyColor::Green,
                                    KeyColor::Gold,
                                    KeyColor::Orange,
                                    KeyColor::Rose,
                                    KeyColor::Violet,
                                ];
                                let current_color = self
                                    .profile
                                    .keys
                                    .get(&sel_key)
                                    .map(|c| c.color)
                                    .unwrap_or_default();

                                ui.spacing_mut().item_spacing.x = 3.5;
                                for col in colors {
                                    let selected = current_color == col;
                                    let resting = col.to_resting_color();
                                    let (c_rect, c_resp) = ui.allocate_exact_size(
                                        Vec2::new(16.0, 16.0),
                                        egui::Sense::click(),
                                    );
                                    if c_resp.hovered() {
                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    }
                                    let sw_p = ui.painter();
                                    if selected {
                                        sw_p.rect_filled(
                                            c_rect.expand(1.5),
                                            Rounding::same(4.5),
                                            with_alpha(resting, 80),
                                        );
                                    }
                                    sw_p.rect_filled(
                                        c_rect,
                                        Rounding::same(3.5),
                                        if c_resp.hovered() {
                                            brighten(resting, 18)
                                        } else {
                                            resting
                                        },
                                    );
                                    sw_p.line_segment(
                                        [
                                            Pos2::new(c_rect.min.x + 2.5, c_rect.min.y + 1.0),
                                            Pos2::new(c_rect.max.x - 2.5, c_rect.min.y + 1.0),
                                        ],
                                        Stroke::new(1.0_f32,
                                            Color32::from_rgba_unmultiplied(255, 255, 255, 55),
                                        ),
                                    );
                                    sw_p.rect_stroke(
                                        c_rect,
                                        Rounding::same(3.5),
                                        Stroke::new(
                                            if selected { 1.8_f32 } else { 0.8_f32 },
                                            if selected {
                                                Color32::WHITE
                                            } else {
                                                Color32::from_rgba_unmultiplied(0, 0, 0, 110)
                                            },
                                        ),
                                    );
                                    if c_resp.clicked() {
                                        let c = self.profile.get_or_create_key(&sel_key);
                                        c.color = col;
                                    }
                                }

                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.add_space(4.0);

                                if pro_button(
                                    ui,
                                    78.0,
                                    22.0,
                                    "Reset FX",
                                    StudioIcon::Reset,
                                    ButtonVariant::Normal,
                                    &palette,
                                )
                                .on_hover_text(
                                    "Restaurar volume, pan, pitch, EQ, efeitos, fades e corte para o padrão",
                                )
                                .clicked()
                                {
                                    let c = self.profile.get_or_create_key(&sel_key);
                                    c.reset_fx_only();
                                    self.audio.update_key_live(&sel_key, c);
                                    self.status_msg = Some(format!(
                                        "Configurações da Tecla [{}] restauradas para o padrão.",
                                        sel_key
                                    ));
                                }

                                if pro_button(
                                    ui,
                                    78.0,
                                    22.0,
                                    "Unassign",
                                    StudioIcon::Clear,
                                    ButtonVariant::Normal,
                                    &palette,
                                )
                                .on_hover_text("Remover áudio e resetar efeitos desta tecla")
                                .clicked()
                                {
                                    let c = self.profile.get_or_create_key(&sel_key);
                                    c.reset_audio_and_fx();
                                    self.audio.update_key_live(&sel_key, c);
                                }

                                if pro_button(
                                    ui,
                                    74.0,
                                    22.0,
                                    "Browse",
                                    StudioIcon::Folder,
                                    ButtonVariant::Accent,
                                    &palette,
                                )
                                .on_hover_text("Selecionar arquivo de áudio para esta tecla")
                                .clicked()
                                {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("Audio", &["wav", "mp3", "flac", "ogg"])
                                        .pick_file()
                                    {
                                        let name = path
                                            .file_stem()
                                            .map(|s| s.to_string_lossy().to_string())
                                            .unwrap_or_else(|| "Sample".to_string());
                                        let c = self.profile.get_or_create_key(&sel_key);
                                        c.reset_audio_and_fx();
                                        c.sample_path = Some(path.to_string_lossy().to_string());
                                        c.sample_name = Some(name);
                                        self.status_msg =
                                            Some(format!("Sample carregado para [{}]", sel_key));
                                    }
                                }
                            });
                        });

                        ui.add_space(6.0);

                        // --- C. Studio DSP Rack (5 Uniform Beveled Hardware Modules) ---
                        let cfg = self.profile.get_or_create_key(&sel_key);
                        let mut dsp_changed = false;
                        let mut eq_reset_msg = false;

                        let gap = 7.0_f32;
                        let usable_w = (total_avail_w - gap * 4.0).max(760.0);
                        let weights = [1.06_f32, 1.42_f32, 0.78_f32, 0.78_f32, 0.96_f32];
                        let weight_sum: f32 = weights.iter().sum();
                        let card_widths = [
                            (usable_w * weights[0] / weight_sum).max(168.0),
                            (usable_w * weights[1] / weight_sum).max(222.0),
                            (usable_w * weights[2] / weight_sum).max(118.0),
                            (usable_w * weights[3] / weight_sum).max(118.0),
                            (usable_w * weights[4] / weight_sum).max(150.0),
                        ];

                        let mut render_rack_row = |ui: &mut egui::Ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;

                                // 1. OUTPUT / TUNING
                                render_rack_module(
                                    ui,
                                    card_widths[0],
                                    rack_h,
                                    "OUTPUT / TUNING",
                                    true,
                                    palette.secondary_accent,
                                    &palette,
                                    |ui| {
                                        ui.horizontal(|ui| {
                                            let mode_str = match cfg.trigger_mode {
                                                TriggerMode::Restart => "Restart",
                                                TriggerMode::Sustain => "Sustain",
                                                TriggerMode::Kill => "Kill",
                                                TriggerMode::KillHold => "Kill/Hold",
                                                TriggerMode::Fade => "Fade",
                                                TriggerMode::FadeHold => "Fade/Hold",
                                                TriggerMode::Mute => "Mute",
                                                TriggerMode::MuteHold => "Mute/Hold",
                                                TriggerMode::Pause => "Pause",
                                                TriggerMode::PauseHold => "Pause/Hold",
                                                TriggerMode::Loop => "Loop",
                                                TriggerMode::ToggleStop => "Toggle / Stop",
                                            };
                                            egui::ComboBox::from_id_source("trigger_mode_combo")
                                                .width((ui.available_width() - 4.0).clamp(90.0, 155.0))
                                                .selected_text(mode_str)
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::Restart, "Restart");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::Sustain, "Sustain");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::Kill, "Kill");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::KillHold, "Kill/Hold");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::Fade, "Fade");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::FadeHold, "Fade/Hold");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::Mute, "Mute");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::MuteHold, "Mute/Hold");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::Pause, "Pause");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::PauseHold, "Pause/Hold");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::Loop, "Loop Contínuo");
                                                    ui.selectable_value(&mut cfg.trigger_mode, TriggerMode::ToggleStop, "Toggle / Stop");
                                                });
                                        });
                                        ui.add_space(2.0);
                                        ui.horizontal(|ui| {
                                            let extra = ((ui.available_width() - 156.0) / 4.0).max(2.0);
                                            ui.spacing_mut().item_spacing.x = extra;
                                            ui.add_space(extra * 0.5);
                                            if pro_knob(ui, "Vol:", &mut cfg.volume, 0.0..=2.0, 0.01, "x", 1.0, palette.secondary_accent, &palette) {
                                                dsp_changed = true;
                                            }
                                            if pro_knob(ui, "Pan:", &mut cfg.pan, -1.0..=1.0, 0.01, "", 0.0, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                            if pro_knob(ui, "Pitch:", &mut cfg.pitch_semitones, -24.0..=24.0, 0.1, " st", 0.0, Color32::from_rgb(168, 85, 247), &palette) {
                                                dsp_changed = true;
                                            }
                                        });
                                    },
                                );

                                // 2. FILTER / EQ
                                let eq_active = cfg.dsp.eq_low.abs() > 0.05
                                    || cfg.dsp.eq_mid.abs() > 0.05
                                    || cfg.dsp.eq_high.abs() > 0.05
                                    || cfg.dsp.filter_mode != crate::dsp::FilterMode::Eq;
                                render_rack_module(
                                    ui,
                                    card_widths[1],
                                    rack_h,
                                    "FILTER / EQ",
                                    eq_active,
                                    palette.secondary_accent,
                                    &palette,
                                    |ui| {
                                        ui.horizontal(|ui| {
                                            let prev_mode = cfg.dsp.filter_mode;
                                            egui::ComboBox::from_id_source("filter_mode_combo")
                                                .width(102.0)
                                                .selected_text(match cfg.dsp.filter_mode {
                                                    crate::dsp::FilterMode::Eq => "EQ (3-Band)",
                                                    crate::dsp::FilterMode::Lowpass => "Lowpass (LP)",
                                                    crate::dsp::FilterMode::Highpass => "Highpass (HP)",
                                                })
                                                .show_ui(ui, |ui| {
                                                    if ui.selectable_value(&mut cfg.dsp.filter_mode, crate::dsp::FilterMode::Eq, "EQ (3-Band)").clicked() {
                                                        dsp_changed = true;
                                                    }
                                                    if ui.selectable_value(&mut cfg.dsp.filter_mode, crate::dsp::FilterMode::Lowpass, "Lowpass (LP)").clicked() {
                                                        dsp_changed = true;
                                                    }
                                                    if ui.selectable_value(&mut cfg.dsp.filter_mode, crate::dsp::FilterMode::Highpass, "Highpass (HP)").clicked() {
                                                        dsp_changed = true;
                                                    }
                                                });

                                            // Automatically set musical default cutoff/gain when switching filter mode
                                            if cfg.dsp.filter_mode != prev_mode {
                                                match cfg.dsp.filter_mode {
                                                    crate::dsp::FilterMode::Eq => {
                                                        cfg.dsp.eq_high = 0.0;
                                                        cfg.dsp.resonance = 0.0;
                                                    }
                                                    crate::dsp::FilterMode::Lowpass => {
                                                        if cfg.dsp.eq_high < 40.0 {
                                                            cfg.dsp.eq_high = 1200.0;
                                                        }
                                                    }
                                                    crate::dsp::FilterMode::Highpass => {
                                                        if cfg.dsp.eq_high < 40.0 {
                                                            cfg.dsp.eq_high = 400.0;
                                                        }
                                                    }
                                                }
                                                dsp_changed = true;
                                            }

                                            let sp = (ui.available_width() - 56.0).max(4.0);
                                            ui.add_space(sp);
                                            if pro_button(ui, 54.0, 19.0, "Reset", StudioIcon::Reset, ButtonVariant::Ghost, &palette)
                                                .on_hover_text("Resetar EQ e Filtro para o padrão (0 dB)")
                                                .clicked()
                                            {
                                                cfg.dsp.filter_mode = crate::dsp::FilterMode::Eq;
                                                cfg.dsp.eq_low = 0.0;
                                                cfg.dsp.eq_mid = 0.0;
                                                cfg.dsp.eq_high = 0.0;
                                                cfg.dsp.resonance = 0.0;
                                                dsp_changed = true;
                                                eq_reset_msg = true;
                                            }
                                        });
                                        ui.add_space(2.0);
                                        ui.horizontal(|ui| {
                                            let extra = ((ui.available_width() - 208.0) / 5.0).max(2.0);
                                            ui.spacing_mut().item_spacing.x = extra;
                                            ui.add_space(extra * 0.5);
                                            let is_eq = cfg.dsp.filter_mode == crate::dsp::FilterMode::Eq;
                                            let high_label = if is_eq { "High:" } else { "Cutoff:" };
                                            let high_suffix = if is_eq { " dB" } else { " Hz" };
                                            let high_range = if is_eq { -12.0..=12.0 } else { 40.0..=18000.0 };
                                            let high_speed = if is_eq { 0.1 } else { 25.0 };
                                            let high_default = match cfg.dsp.filter_mode {
                                                crate::dsp::FilterMode::Eq => 0.0,
                                                crate::dsp::FilterMode::Lowpass => 1200.0,
                                                crate::dsp::FilterMode::Highpass => 400.0,
                                            };
                                            if pro_knob(ui, "Low:", &mut cfg.dsp.eq_low, -12.0..=12.0, 0.1, " dB", 0.0, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                            if pro_knob(ui, "Mid:", &mut cfg.dsp.eq_mid, -12.0..=12.0, 0.1, " dB", 0.0, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                            if pro_knob(ui, high_label, &mut cfg.dsp.eq_high, high_range, high_speed, high_suffix, high_default, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                            if pro_knob(ui, "Res:", &mut cfg.dsp.resonance, 0.0..=1.0, 0.01, "", 0.0, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                        });
                                    },
                                );

                                // 3. DISTORTION
                                let dist_active = cfg.dsp.distortion_wet > 0.01;
                                render_rack_module(
                                    ui,
                                    card_widths[2],
                                    rack_h,
                                    "DISTORTION",
                                    dist_active,
                                    palette.secondary_accent,
                                    &palette,
                                    |ui| {
                                        ui.add_space(22.0);
                                        ui.horizontal(|ui| {
                                            let extra = ((ui.available_width() - 104.0) / 3.0).max(2.0);
                                            ui.spacing_mut().item_spacing.x = extra;
                                            ui.add_space(extra * 0.5);
                                            if pro_knob(ui, "Wet:", &mut cfg.dsp.distortion_wet, 0.0..=1.0, 0.01, "", 0.0, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                            if pro_knob(ui, "Drive:", &mut cfg.dsp.distortion_drive, 0.0..=1.0, 0.01, "", 0.5, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                        });
                                    },
                                );

                                // 4. RING MOD
                                let rm_active = cfg.dsp.ring_mod_wet > 0.01;
                                render_rack_module(
                                    ui,
                                    card_widths[3],
                                    rack_h,
                                    "RING MOD",
                                    rm_active,
                                    palette.secondary_accent,
                                    &palette,
                                    |ui| {
                                        ui.add_space(22.0);
                                        ui.horizontal(|ui| {
                                            let extra = ((ui.available_width() - 104.0) / 3.0).max(2.0);
                                            ui.spacing_mut().item_spacing.x = extra;
                                            ui.add_space(extra * 0.5);
                                            if pro_knob(ui, "Wet:", &mut cfg.dsp.ring_mod_wet, 0.0..=1.0, 0.01, "", 0.0, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                            if pro_knob(ui, "Freq:", &mut cfg.dsp.ring_mod_freq, 20.0..=2000.0, 2.0, " Hz", 220.0, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                        });
                                    },
                                );

                                // 5. REVERB
                                let rev_active = cfg.dsp.reverb_wet > 0.01;
                                render_rack_module(
                                    ui,
                                    card_widths[4],
                                    rack_h,
                                    "REVERB",
                                    rev_active,
                                    palette.secondary_accent,
                                    &palette,
                                    |ui| {
                                        ui.horizontal(|ui| {
                                            egui::ComboBox::from_id_source("reverb_preset_combo")
                                                .width((ui.available_width() - 4.0).clamp(96.0, 155.0))
                                                .selected_text(match cfg.dsp.reverb_preset {
                                                    crate::dsp::ReverbPreset::SmallRoom => "Small Room",
                                                    crate::dsp::ReverbPreset::MediumHall => "Medium Hall",
                                                    crate::dsp::ReverbPreset::LargeArena => "Large Arena",
                                                })
                                                .show_ui(ui, |ui| {
                                                    if ui.selectable_value(&mut cfg.dsp.reverb_preset, crate::dsp::ReverbPreset::SmallRoom, "Small Room").clicked() {
                                                        dsp_changed = true;
                                                    }
                                                    if ui.selectable_value(&mut cfg.dsp.reverb_preset, crate::dsp::ReverbPreset::MediumHall, "Medium Hall").clicked() {
                                                        dsp_changed = true;
                                                    }
                                                    if ui.selectable_value(&mut cfg.dsp.reverb_preset, crate::dsp::ReverbPreset::LargeArena, "Large Arena").clicked() {
                                                        dsp_changed = true;
                                                    }
                                                });
                                        });
                                        ui.add_space(2.0);
                                        ui.horizontal(|ui| {
                                            let pad = ((ui.available_width() - 52.0) * 0.5).max(2.0);
                                            ui.add_space(pad);
                                            if pro_knob(ui, "Wet:", &mut cfg.dsp.reverb_wet, 0.0..=1.0, 0.01, "", 0.0, palette.accent_color, &palette) {
                                                dsp_changed = true;
                                            }
                                        });
                                    },
                                );
                            });
                        };

                        if total_avail_w >= 800.0 {
                            render_rack_row(ui);
                        } else {
                            egui::ScrollArea::horizontal()
                                .id_source("rack_scroll")
                                .auto_shrink([false, true])
                                .show(ui, render_rack_row);
                        }

                        if dsp_changed {
                            self.audio.update_key_live(&sel_key, cfg);
                        }
                        if eq_reset_msg {
                            self.status_msg =
                                Some(format!("EQ / Filtro da Tecla [{}] restaurado.", sel_key));
                        }

                        ui.add_space(6.0);

                        // --- D. Envelope / Fade & Transport Test Bar ---
                        let (fade_rect, _) = ui.allocate_exact_size(
                            Vec2::new(total_avail_w, fade_bar_h),
                            egui::Sense::hover(),
                        );
                        draw_beveled_surface(
                            ui.painter(),
                            fade_rect,
                            6.0,
                            palette.panel_bg,
                            palette.border_color,
                            &palette,
                        );

                        ui.allocate_ui_at_rect(fade_rect.shrink2(Vec2::new(10.0, 2.0)), |ui| {
                            ui.horizontal_centered(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let cfg = self.profile.get_or_create_key(&sel_key);

                                ui.label(
                                    egui::RichText::new("ENVELOPE")
                                        .size(9.5)
                                        .strong()
                                        .color(palette.accent_color),
                                );

                                ui.label(
                                    egui::RichText::new("Fade In:")
                                        .size(10.5)
                                        .color(palette.text_muted),
                                );
                                ui.add(
                                    egui::DragValue::new(&mut cfg.fade_in_ms)
                                        .speed(10.0)
                                        .clamp_range(0.0..=5000.0)
                                        .suffix(" ms"),
                                );

                                ui.add_space(6.0);
                                ui.label(
                                    egui::RichText::new("Fade Out:")
                                        .size(10.5)
                                        .color(palette.text_muted),
                                );
                                ui.add(
                                    egui::DragValue::new(&mut cfg.fade_out_ms)
                                        .speed(10.0)
                                        .clamp_range(0.0..=5000.0)
                                        .suffix(" ms"),
                                );

                                let btn_w = 112.0;
                                let spacer = (ui.available_width() - btn_w).max(8.0);
                                ui.add_space(spacer);

                                if pro_button(
                                    ui,
                                    btn_w,
                                    22.0,
                                    "Testar Tocar",
                                    StudioIcon::Play,
                                    ButtonVariant::Accent,
                                    &palette,
                                )
                                .on_hover_text("Disparar o sample atribuído à tecla selecionada")
                                .clicked()
                                {
                                    let c = self.profile.get_or_create_key(&sel_key).clone();
                                    if c.sample_path.is_some() {
                                        self.audio.trigger_key(
                                            &sel_key,
                                            &c,
                                            self.exclusive_playback,
                                        );
                                    }
                                }
                            });
                        });

                        ui.add_space(6.0);

                        // --- E. Studio Oscilloscope Waveform Display (Dynamic Height, Never Clipped) ---
                        let wave_h = ui.available_height().clamp(84.0, 148.0);

                        let (sample_buf, playhead_sec) = {
                            let cfg = self.profile.get_or_create_key(&sel_key);
                            let buf = cfg.sample_path.as_ref().and_then(|p| {
                                let map = self.audio.loaded_samples.read();
                                map.get(p).cloned()
                            });
                            let ph = self.audio.get_playhead_seconds(&sel_key);
                            (buf, ph)
                        };

                        let cfg_mut = self.profile.get_or_create_key(&sel_key);
                        render_waveform_editor(
                            ui,
                            sample_buf.as_ref(),
                            Some(cfg_mut),
                            playhead_sec,
                            &mut self.on_normalize,
                            &mut self.on_export_wav,
                            wave_h,
                            &palette,
                        );

                        // Handle Normalize action (unchanged audio logic)
                        if self.on_normalize {
                            self.on_normalize = false;
                            let cfg = self.profile.get_or_create_key(&sel_key);
                            if let Some(ref p) = cfg.sample_path {
                                let peak = {
                                    let map = self.audio.loaded_samples.read();
                                    map.get(p).map(|b| {
                                        peak_in_range(
                                            b,
                                            cfg.trim_start_sec,
                                            cfg.trim_end_sec.unwrap_or(b.duration_seconds),
                                        )
                                    })
                                };
                                if let Some(pk) = peak {
                                    if pk > 0.0001 {
                                        let scale = 1.0 / pk;
                                        let mut map = self.audio.loaded_samples.write();
                                        if let Some(b) = map.get_mut(p) {
                                            let mut data_vec = (*b.data).clone();
                                            for sample in &mut data_vec {
                                                *sample *= scale;
                                            }
                                            let peaks = crate::audio::compute_peaks(&data_vec, 800);
                                            b.data = std::sync::Arc::new(data_vec);
                                            b.peaks = std::sync::Arc::new(peaks);
                                        }
                                        self.status_msg = Some(format!(
                                            "Sample normalizado (fator {:.2}x)",
                                            scale
                                        ));
                                    }
                                }
                            }
                        }

                        // Handle Export Cut (.wav) action (unchanged audio logic)
                        if self.on_export_wav {
                            self.on_export_wav = false;
                            let cfg = self.profile.get_or_create_key(&sel_key);
                            if let Some(ref p) = cfg.sample_path {
                                let buffer_opt = {
                                    let map = self.audio.loaded_samples.read();
                                    map.get(p).cloned()
                                };
                                if let Some(b) = buffer_opt {
                                    if let Some(out_path) = rfd::FileDialog::new()
                                        .add_filter("Wave Audio", &["wav"])
                                        .save_file()
                                    {
                                        match export_trimmed_wav(
                                            &b,
                                            cfg.trim_start_sec,
                                            cfg.trim_end_sec.unwrap_or(b.duration_seconds),
                                            &out_path,
                                        ) {
                                            Ok(frames) => {
                                                self.status_msg = Some(format!(
                                                    "Corte exportado com sucesso! ({} quadros) para {:?}",
                                                    frames, out_path
                                                ));
                                            }
                                            Err(e) => {
                                                self.status_msg = Some(format!(
                                                    "Erro ao exportar corte WAV: {}",
                                                    e
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    });
                });
        }

        // --- 9. Repaint control ---
        let active_voices = self.audio.active_voice_count.load(Ordering::Relaxed);
        if active_voices > 0 || self.neon_state.enabled {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }
}

/// Renders a uniform beveled hardware rack module with recessed header strip & status LED.
#[allow(clippy::too_many_arguments)]
fn render_rack_module(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    title: &str,
    led_active: bool,
    led_color: Color32,
    palette: &ThemePalette,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let painter = ui.painter();

    draw_beveled_surface(
        painter,
        rect,
        6.5,
        palette.card_bg,
        palette.border_color,
        palette,
    );

    // Recessed darker module header strip
    let header_h = 20.0_f32;
    let header_rect = Rect::from_min_max(
        rect.min + Vec2::new(1.0, 1.0),
        Pos2::new(rect.max.x - 1.0, rect.min.y + header_h),
    );
    painter.rect_filled(
        header_rect,
        Rounding {
            nw: 5.5,
            ne: 5.5,
            sw: 0.0,
            se: 0.0,
        },
        palette.card_header_bg,
    );
    painter.line_segment(
        [
            Pos2::new(header_rect.min.x, header_rect.max.y),
            Pos2::new(header_rect.max.x, header_rect.max.y),
        ],
        Stroke::new(1.0_f32, with_alpha(palette.border_color, 130)),
    );

    // Status LED + crisp uppercase title
    draw_led_bezel(
        painter,
        Pos2::new(header_rect.min.x + 10.0, header_rect.center().y),
        2.6,
        led_active,
        led_color,
    );
    draw_backlit_text(
        painter,
        Pos2::new(header_rect.min.x + 19.0, header_rect.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(10.5),
        palette.accent_color,
        with_alpha(palette.accent_color, 55),
        true,
    );

    // Subtle mounting screw accents in top-right corner
    let screw_pos = Pos2::new(header_rect.max.x - 8.5, header_rect.center().y);
    painter.circle_filled(screw_pos, 2.2, palette.well_bg);
    painter.circle_stroke(
        screw_pos,
        2.2,
        Stroke::new(0.7_f32, with_alpha(palette.border_color, 160)),
    );

    // Body content region
    let body_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 6.0, header_rect.max.y + 4.0),
        Pos2::new(rect.max.x - 6.0, rect.max.y - 5.0),
    );
    ui.allocate_ui_at_rect(body_rect, |ui| {
        ui.vertical(|ui| {
            add_contents(ui);
        });
    });
}
