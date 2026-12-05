use crate::theme::{brighten, mix_color, with_alpha, ThemePalette};
use crate::widgets::{
    draw_icon_folder, draw_icon_search, draw_led_bezel, draw_recessed_well, pro_button,
    ButtonVariant, StudioIcon,
};
use eframe::egui::{self, CursorIcon, Pos2, Rect, Rounding, Stroke, Vec2};
use std::path::PathBuf;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct SidebarState {
    pub folder_path: Option<String>,
    pub search_query: String,
    #[serde(skip)]
    pub cached_files: Vec<AudioFileInfo>,
}

#[derive(Debug, Clone)]
pub struct AudioFileInfo {
    pub name: String,
    pub path: PathBuf,
}

pub const MAX_SIDEBAR_FILES: usize = 2_000;

pub fn scan_audio_folder(path: &std::path::Path) -> Vec<AudioFileInfo> {
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            if files.len() >= MAX_SIDEBAR_FILES {
                break;
            }
            let p = entry.path();
            if p.is_file() {
                if let Some(ext) = p.extension().and_then(|s| s.to_str()) {
                    let ext_lower = ext.to_lowercase();
                    if ["wav", "mp3", "flac", "ogg"].contains(&ext_lower.as_str()) {
                        if let Some(fname) = p.file_stem().and_then(|s| s.to_str()) {
                            files.push(AudioFileInfo {
                                name: fname.to_string(),
                                path: p,
                            });
                        }
                    }
                }
            }
        }
    }
    files.sort_by_key(|a| a.name.to_lowercase());
    files
}

/// Renders the studio folder/library sidebar for audio vignettes.
#[allow(clippy::too_many_arguments)]
pub fn render_sidebar(
    ui: &mut egui::Ui,
    state: &mut SidebarState,
    selected_key_id: Option<&str>,
    profile: &mut crate::keyboard::KeymapProfile,
    _audio: &crate::audio::AudioEngine,
    on_assign_to_selected: &mut Option<(String, PathBuf)>,
    status_msg: &mut Option<String>,
    palette: &ThemePalette,
) {
    if state.cached_files.is_empty() {
        if let Some(ref p_str) = state.folder_path {
            let p = std::path::Path::new(p_str);
            if p.exists() {
                state.cached_files = scan_audio_folder(p);
            }
        }
    }

    egui::Frame::none()
        .inner_margin(egui::Margin::symmetric(8.0, 8.0))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                // Header strip
                ui.horizontal(|ui| {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                    draw_icon_folder(ui.painter(), icon_rect.center(), palette.accent_color);
                    ui.label(
                        egui::RichText::new("VINHETAS / PASTA")
                            .strong()
                            .size(11.5)
                            .color(palette.text_primary),
                    );
                });

                ui.add_space(6.0);

                // Action buttons row
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if pro_button(
                        ui,
                        108.0,
                        25.0,
                        "Abrir Pasta",
                        StudioIcon::Folder,
                        ButtonVariant::Accent,
                        palette,
                    )
                    .clicked()
                    {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            state.folder_path = Some(folder.to_string_lossy().to_string());
                            state.cached_files = scan_audio_folder(&folder);
                            *status_msg = Some(format!(
                                "Pasta carregada: {} arquivos encontrados.",
                                state.cached_files.len()
                            ));
                        }
                    }

                    if state.folder_path.is_some()
                        && pro_button(
                            ui,
                            82.0,
                            25.0,
                            "Atualizar",
                            StudioIcon::Refresh,
                            ButtonVariant::Normal,
                            palette,
                        )
                        .clicked()
                    {
                        if let Some(ref p_str) = state.folder_path {
                            state.cached_files = scan_audio_folder(std::path::Path::new(p_str));
                        }
                    }
                });

                ui.add_space(5.0);

                // Folder status readout
                if let Some(ref p_str) = state.folder_path {
                    let path_obj = std::path::Path::new(p_str);
                    let folder_name = path_obj
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| p_str.clone());
                    ui.label(
                        egui::RichText::new(format!(
                            "{}  ({} itens)",
                            folder_name,
                            state.cached_files.len()
                        ))
                        .size(10.0)
                        .color(palette.secondary_accent),
                    );
                } else {
                    ui.label(
                        egui::RichText::new("Nenhuma pasta aberta")
                            .italics()
                            .size(10.0)
                            .color(palette.text_muted),
                    );
                }

                ui.add_space(6.0);

                // Recessed Search Box with icon
                let search_h = 26.0;
                let avail_w = ui.available_width();
                let (search_rect, _) =
                    ui.allocate_exact_size(Vec2::new(avail_w, search_h), egui::Sense::hover());
                draw_recessed_well(
                    ui.painter(),
                    search_rect,
                    5.0,
                    palette.well_bg,
                    palette.border_color,
                    palette,
                );
                draw_icon_search(
                    ui.painter(),
                    Pos2::new(search_rect.min.x + 12.0, search_rect.center().y),
                    palette.text_muted,
                );

                let edit_rect = Rect::from_min_max(
                    Pos2::new(search_rect.min.x + 22.0, search_rect.min.y + 2.0),
                    Pos2::new(search_rect.max.x - 6.0, search_rect.max.y - 2.0),
                );
                ui.allocate_ui_at_rect(edit_rect, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut state.search_query)
                            .frame(false)
                            .hint_text("Filtrar vinhetas...")
                            .desired_width(edit_rect.width()),
                    );
                });

                ui.add_space(6.0);

                // Subtle divider line
                let div_w = ui.available_width();
                let (div_rect, _) =
                    ui.allocate_exact_size(Vec2::new(div_w, 2.0), egui::Sense::hover());
                ui.painter().line_segment(
                    [div_rect.left_center(), div_rect.right_center()],
                    Stroke::new(1.0_f32, with_alpha(palette.border_color, 130)),
                );
                ui.add_space(4.0);

                let query = state.search_query.to_lowercase();
                let filtered: Vec<&AudioFileInfo> = state
                    .cached_files
                    .iter()
                    .filter(|f| query.is_empty() || f.name.to_lowercase().contains(&query))
                    .collect();

                // Recessed list well
                let list_h = ui.available_height().max(80.0);
                let list_frame = egui::Frame::none()
                    .fill(palette.well_bg)
                    .stroke(Stroke::new(1.0_f32, with_alpha(palette.border_color, 120)))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(egui::Margin::same(5.0));

                list_frame.show(ui, |ui| {
                    ui.set_min_height((list_h - 12.0).max(60.0));
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if filtered.is_empty() {
                                ui.add_space(28.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        egui::RichText::new(if state.folder_path.is_none() {
                                            "Clique em 'Abrir Pasta'\npara carregar áudios."
                                        } else {
                                            "Nenhum arquivo encontrado."
                                        })
                                        .size(11.0)
                                        .color(palette.text_muted),
                                    );
                                    if let Some(kid) = selected_key_id {
                                        ui.add_space(6.0);
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Clique em um áudio para atribuir à tecla [{}]",
                                                kid
                                            ))
                                            .size(9.5)
                                            .color(with_alpha(palette.text_muted, 150)),
                                        );
                                    }
                                });
                            } else {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                for file in filtered {
                                    let is_assigned = profile.keys.values().any(|cfg| {
                                        cfg.sample_path.as_ref().is_some_and(|p| {
                                            p == &file.path.to_string_lossy().to_string()
                                        })
                                    });

                                    let item_w = ui.available_width();
                                    let (rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(item_w, 28.0),
                                        egui::Sense::click_and_drag(),
                                    );
                                    if resp.hovered() {
                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    }

                                    let painter = ui.painter_at(rect);
                                    let pressed = resp.is_pointer_button_down_on();
                                    let draw_rect = if pressed {
                                        rect.translate(Vec2::new(0.0, 1.0))
                                    } else {
                                        rect
                                    };

                                    let base_col = if is_assigned {
                                        mix_color(palette.card_bg, palette.secondary_accent, 0.16)
                                    } else {
                                        palette.card_bg
                                    };
                                    let bg_col = if resp.hovered() {
                                        brighten(base_col, 14)
                                    } else {
                                        base_col
                                    };
                                    let border_col = if is_assigned {
                                        with_alpha(palette.secondary_accent, 175)
                                    } else if resp.hovered() {
                                        palette.accent_color
                                    } else {
                                        with_alpha(palette.border_color, 160)
                                    };

                                    painter.rect_filled(draw_rect, Rounding::same(4.5), bg_col);
                                    painter.line_segment(
                                        [
                                            Pos2::new(draw_rect.min.x + 4.0, draw_rect.min.y + 1.0),
                                            Pos2::new(draw_rect.max.x - 4.0, draw_rect.min.y + 1.0),
                                        ],
                                        Stroke::new(1.0_f32, palette.bevel_highlight),
                                    );
                                    painter.rect_stroke(
                                        draw_rect,
                                        Rounding::same(4.5),
                                        Stroke::new(1.0_f32, border_col),
                                    );

                                    draw_led_bezel(
                                        &painter,
                                        Pos2::new(draw_rect.min.x + 11.0, draw_rect.center().y),
                                        2.5,
                                        is_assigned,
                                        palette.secondary_accent,
                                    );

                                    // Truncate nicely to avoid clipping
                                    let max_chars = ((draw_rect.width() - 28.0) / 6.3).max(8.0) as usize;
                                    let label = if file.name.chars().count() > max_chars {
                                        let mut s: String =
                                            file.name.chars().take(max_chars.saturating_sub(1)).collect();
                                        s.push('…');
                                        s
                                    } else {
                                        file.name.clone()
                                    };

                                    painter.text(
                                        Pos2::new(draw_rect.min.x + 21.0, draw_rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        label,
                                        egui::FontId::proportional(11.0),
                                        palette.text_primary,
                                    );

                                    if resp.clicked() || resp.double_clicked() {
                                        if let Some(kid) = selected_key_id {
                                            *on_assign_to_selected =
                                                Some((kid.to_string(), file.path.clone()));
                                            *status_msg = Some(format!(
                                                "Vinheta '{}' atribuída à Tecla [{}]",
                                                file.name, kid
                                            ));
                                        }
                                    }
                                }
                            }
                        });
                });
            });
        });
}
