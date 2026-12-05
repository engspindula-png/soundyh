use crate::theme::{with_alpha, ThemePalette};
use crate::widgets::{draw_icon_edit, draw_led_bezel, draw_recessed_well};
use eframe::egui::{self, Color32, CursorIcon, Pos2, Rect, Rounding, Stroke, Vec2};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NeonColor {
    Cyan,
    Green,
    Pink,
    Orange,
    Red,
}

impl NeonColor {
    pub fn glow_color(self) -> Color32 {
        match self {
            NeonColor::Cyan => Color32::from_rgb(6, 182, 212),
            NeonColor::Green => Color32::from_rgb(34, 197, 94),
            NeonColor::Pink => Color32::from_rgb(244, 63, 94),
            NeonColor::Orange => Color32::from_rgb(249, 115, 22),
            NeonColor::Red => Color32::from_rgb(239, 68, 68),
        }
    }

    pub fn core_color(self) -> Color32 {
        match self {
            NeonColor::Cyan => Color32::from_rgb(224, 254, 255),
            NeonColor::Green => Color32::from_rgb(220, 255, 230),
            NeonColor::Pink => Color32::from_rgb(255, 228, 235),
            NeonColor::Orange => Color32::from_rgb(255, 240, 225),
            NeonColor::Red => Color32::from_rgb(254, 226, 226),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NeonMode {
    Marquee,
    StaticCenter,
    BlinkingNoAr,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NeonState {
    pub enabled: bool,
    pub custom_text: String,
    pub mode: NeonMode,
    pub speed: f32,
    pub auto_vignette: bool,
    pub color: NeonColor,
    #[serde(skip)]
    pub scroll_offset: f32,
    #[serde(skip, default = "Instant::now")]
    pub last_frame_time: Instant,
    #[serde(skip)]
    pub show_settings_popup: bool,
}

impl Default for NeonState {
    fn default() -> Self {
        Self {
            enabled: true,
            custom_text: "SOUNDYH  •  AO VIVO  •  NO AR".to_string(),
            mode: NeonMode::Marquee,
            speed: 1.0_f32,
            auto_vignette: true,
            color: NeonColor::Cyan,
            scroll_offset: 360.0_f32, // Starts immediately visible on screen
            last_frame_time: Instant::now(),
            show_settings_popup: false,
        }
    }
}

/// Renders a sleek recessed OLED studio On-Air marquee display with quick edit button.
pub fn render_neon_strip(
    ui: &mut egui::Ui,
    state: &mut NeonState,
    currently_playing_name: Option<&str>,
    palette: &ThemePalette,
) {
    if !state.enabled {
        return;
    }

    let now = Instant::now();
    let dt = now
        .duration_since(state.last_frame_time)
        .as_secs_f32()
        .min(0.1_f32);
    state.last_frame_time = now;

    let avail_w = ui.available_width();
    let strip_height = 40.0_f32;
    let (rect, outer_resp) =
        ui.allocate_exact_size(Vec2::new(avail_w, strip_height), egui::Sense::hover());
    let painter = ui.painter_at(rect);

    let marquee_hit = Rect::from_min_max(rect.min, Pos2::new((rect.max.x - 76.0).max(rect.min.x + 20.0), rect.max.y));
    let response = ui.interact(marquee_hit, outer_resp.id.with("marquee_hit"), egui::Sense::click());
    if response.double_clicked() {
        state.show_settings_popup = !state.show_settings_popup;
    }

    let glow_col = state.color.glow_color();
    let core_col = state.color.core_color();

    // Recessed studio OLED housing
    draw_recessed_well(
        &painter,
        rect,
        6.0,
        palette.lcd_bg,
        with_alpha(glow_col, 95),
        palette,
    );

    // Subtle OLED glass top reflection
    let glass_top = Rect::from_min_max(
        rect.min + Vec2::new(2.0, 2.0),
        Pos2::new(rect.max.x - 2.0, rect.center().y - 1.0),
    );
    painter.rect_filled(
        glass_top,
        Rounding {
            nw: 4.5,
            ne: 4.5,
            sw: 0.0,
            se: 0.0,
        },
        Color32::from_rgba_unmultiplied(255, 255, 255, 7),
    );

    // Subtle horizontal OLED scanlines
    let mut sy = rect.min.y + 4.0;
    while sy < rect.max.y - 2.0 {
        painter.line_segment(
            [Pos2::new(rect.min.x + 2.0, sy), Pos2::new(rect.max.x - 2.0, sy)],
            Stroke::new(0.7_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 38)),
        );
        sy += 4.0;
    }

    // Left "NO AR" studio pill badge
    let badge_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + 8.0, rect.center().y - 11.0),
        Vec2::new(66.0, 22.0),
    );
    painter.rect_filled(
        badge_rect,
        Rounding::same(4.0),
        with_alpha(glow_col, 24),
    );
    painter.rect_stroke(
        badge_rect,
        Rounding::same(4.0),
        Stroke::new(1.0_f32, with_alpha(glow_col, 110)),
    );
    draw_led_bezel(
        &painter,
        Pos2::new(badge_rect.min.x + 11.0, badge_rect.center().y),
        2.8,
        true,
        glow_col,
    );
    painter.text(
        Pos2::new(badge_rect.center().x + 7.0, badge_rect.center().y),
        egui::Align2::CENTER_CENTER,
        "NO AR",
        egui::FontId::monospace(9.5),
        core_col,
    );

    // Marquee content region between left badge and right Edit button
    let content_min_x = badge_rect.max.x + 10.0;
    let content_max_x = (rect.max.x - 78.0).max(content_min_x + 20.0);
    let content_w = (content_max_x - content_min_x).max(1.0);

    // Subtle top & bottom neon tube accents
    painter.line_segment(
        [
            Pos2::new(content_min_x, rect.min.y + 1.5),
            Pos2::new(content_max_x, rect.min.y + 1.5),
        ],
        Stroke::new(1.2_f32, with_alpha(glow_col, 115)),
    );
    painter.line_segment(
        [
            Pos2::new(content_min_x, rect.max.y - 1.5),
            Pos2::new(content_max_x, rect.max.y - 1.5),
        ],
        Stroke::new(1.2_f32, with_alpha(glow_col, 115)),
    );

    let text_to_display = if state.auto_vignette {
        if let Some(v_name) = currently_playing_name {
            format!("NO AR: {}", v_name.to_uppercase())
        } else {
            state.custom_text.clone()
        }
    } else {
        state.custom_text.clone()
    };

    let alpha_multiplier = if state.mode == NeonMode::BlinkingNoAr {
        let t = ui.input(|i| i.time) as f32 * 3.5;
        if t.sin() > 0.0 {
            1.0
        } else {
            0.28
        }
    } else {
        1.0
    };

    let font = egui::FontId::monospace(16.5_f32);
    let galley = painter.layout_no_wrap(text_to_display, font, core_col);
    let text_w = galley.size().x;
    let center_y = rect.center().y;

    let sub_painter = painter.with_clip_rect(Rect::from_min_max(
        Pos2::new(content_min_x, rect.min.y + 2.0),
        Pos2::new(content_max_x, rect.max.y - 2.0),
    ));

    let draw_glowing_text = |pos: Pos2, g: std::sync::Arc<egui::Galley>| {
        let glow_alpha = (90.0 * alpha_multiplier) as u8;
        let core_alpha = (255.0 * alpha_multiplier) as u8;
        sub_painter.galley(
            pos + Vec2::new(-1.5, 0.0),
            g.clone(),
            with_alpha(glow_col, glow_alpha),
        );
        sub_painter.galley(
            pos + Vec2::new(1.5, 0.0),
            g.clone(),
            with_alpha(glow_col, glow_alpha),
        );
        sub_painter.galley(
            pos + Vec2::new(0.0, 1.0),
            g.clone(),
            with_alpha(glow_col, glow_alpha),
        );
        sub_painter.galley(pos, g, with_alpha(core_col, core_alpha));
    };

    match state.mode {
        NeonMode::Marquee => {
            let speed = 72.0_f32 * state.speed;
            state.scroll_offset += speed * dt;
            let cycle = content_w + text_w + 48.0;
            if state.scroll_offset > cycle || state.scroll_offset < 0.0 {
                state.scroll_offset = 0.0;
            }

            let start_x = content_max_x - state.scroll_offset;
            let text_pos = Pos2::new(start_x, center_y - galley.size().y * 0.5);
            draw_glowing_text(text_pos, galley);
        }
        NeonMode::StaticCenter | NeonMode::BlinkingNoAr => {
            let text_pos = Pos2::new(
                content_min_x + (content_w - text_w) * 0.5,
                center_y - galley.size().y * 0.5,
            );
            draw_glowing_text(text_pos, galley);
        }
    }

    // Tactile beveled "Editar" button on the right
    let btn_size = Vec2::new(64.0_f32, 24.0_f32);
    let btn_pos = Pos2::new(rect.max.x - 71.0_f32, rect.center().y - 12.0_f32);
    let btn_rect = Rect::from_min_size(btn_pos, btn_size);
    let btn_resp = ui.allocate_rect(btn_rect, egui::Sense::click());
    if btn_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let pressed = btn_resp.is_pointer_button_down_on();
    let draw_rect = if pressed {
        btn_rect.translate(Vec2::new(0.0, 1.0))
    } else {
        btn_rect
    };
    let btn_painter = ui.painter();
    if !pressed {
        btn_painter.rect_filled(
            draw_rect.translate(Vec2::new(0.0, 1.5)),
            Rounding::same(4.5),
            palette.drop_shadow,
        );
    }
    let btn_bg = if btn_resp.hovered() {
        Color32::from_rgb(38, 46, 56)
    } else {
        Color32::from_rgb(24, 29, 36)
    };
    btn_painter.rect_filled(draw_rect, Rounding::same(4.5), btn_bg);
    btn_painter.line_segment(
        [
            Pos2::new(draw_rect.min.x + 4.0, draw_rect.min.y + 1.0),
            Pos2::new(draw_rect.max.x - 4.0, draw_rect.min.y + 1.0),
        ],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
    );
    btn_painter.rect_stroke(
        draw_rect,
        Rounding::same(4.5),
        Stroke::new(1.0_f32,
            if btn_resp.hovered() {
                glow_col
            } else {
                with_alpha(glow_col, 145)
            },
        ),
    );

    draw_icon_edit(
        btn_painter,
        draw_rect.min + Vec2::new(12.0, 12.0),
        core_col,
    );
    btn_painter.text(
        draw_rect.center() + Vec2::new(7.0, 0.0),
        egui::Align2::CENTER_CENTER,
        "Editar",
        egui::FontId::proportional(10.5),
        palette.text_primary,
    );

    if btn_resp.clicked() {
        state.show_settings_popup = !state.show_settings_popup;
    }

    let mut popup_open = state.show_settings_popup;
    if popup_open {
        neon_popup_window(ui.ctx(), &mut popup_open, state);
    }
    state.show_settings_popup = popup_open;
}

fn neon_popup_window(ctx: &egui::Context, open: &mut bool, state: &mut NeonState) {
    let mut close_clicked = false;
    egui::Window::new("Configuração do Letreiro Neon")
        .open(open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.set_width(320.0_f32);
            ui.heading("Painel Neon / On-Air");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Texto:");
                ui.text_edit_singleline(&mut state.custom_text);
            });

            ui.add_space(4.0_f32);
            ui.horizontal(|ui| {
                ui.label("Modo:");
                ui.selectable_value(&mut state.mode, NeonMode::Marquee, "Rolagem");
                ui.selectable_value(&mut state.mode, NeonMode::StaticCenter, "Estático");
                ui.selectable_value(&mut state.mode, NeonMode::BlinkingNoAr, "Piscando");
            });

            if state.mode == NeonMode::Marquee {
                ui.add(egui::Slider::new(&mut state.speed, 0.5_f32..=3.0_f32).text("Velocidade"));
            }

            ui.checkbox(&mut state.auto_vignette, "Auto: Exibir vinheta tocando");

            ui.add_space(4.0_f32);
            ui.horizontal(|ui| {
                ui.label("Cor:");
                let colors = [
                    NeonColor::Cyan,
                    NeonColor::Green,
                    NeonColor::Pink,
                    NeonColor::Orange,
                    NeonColor::Red,
                ];
                for col in colors {
                    let selected = state.color == col;
                    let (c_rect, c_resp) =
                        ui.allocate_exact_size(Vec2::new(20.0, 20.0), egui::Sense::click());
                    ui.painter()
                        .rect_filled(c_rect, Rounding::same(4.0), col.glow_color());
                    if selected {
                        ui.painter().rect_stroke(
                            c_rect,
                            Rounding::same(4.0),
                            Stroke::new(2.0_f32, Color32::WHITE),
                        );
                    }
                    if c_resp.clicked() {
                        state.color = col;
                    }
                }
            });

            ui.separator();
            if ui.button("Fechar").clicked() {
                close_clicked = true;
            }
        });
    if close_clicked {
        *open = false;
    }
}
