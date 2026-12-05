use crate::theme::{brighten, darken, mix_color, with_alpha, ThemePalette};
use eframe::egui::{self, Color32, CursorIcon, Pos2, Rect, Rounding, Stroke, Vec2};
use std::time::Instant;

// ==========================================
// 1. CRISP VECTOR ICONS (Thin-Stroke Studio Icons)
// ==========================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum StudioIcon {
    None,
    Folder,
    Save,
    Stop,
    Pin(bool),
    Expand(bool),
    Play,
    Clear,
    Edit,
    Refresh,
    Bolt,
    Export,
    Reset,
    Search,
}

pub fn draw_studio_icon(painter: &egui::Painter, icon: StudioIcon, center: Pos2, color: Color32) {
    match icon {
        StudioIcon::None => {}
        StudioIcon::Folder => draw_icon_folder(painter, center, color),
        StudioIcon::Save => draw_icon_save(painter, center, color),
        StudioIcon::Stop => draw_icon_stop(painter, center, 11.0, color),
        StudioIcon::Pin(active) => draw_icon_pin(painter, center, active, color),
        StudioIcon::Expand(compact) => draw_icon_expand(painter, center, compact, color),
        StudioIcon::Play => draw_icon_play(painter, center, color),
        StudioIcon::Clear => draw_icon_clear(painter, center, color),
        StudioIcon::Edit => draw_icon_edit(painter, center, color),
        StudioIcon::Refresh => draw_icon_refresh(painter, center, color),
        StudioIcon::Bolt => draw_icon_bolt(painter, center, color),
        StudioIcon::Export => draw_icon_export(painter, center, color),
        StudioIcon::Reset => draw_icon_reset(painter, center, color),
        StudioIcon::Search => draw_icon_search(painter, center, color),
    }
}

pub fn draw_icon_stop(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.52;
    painter.circle_stroke(center, r, Stroke::new(1.35_f32, with_alpha(color, 210)));
    let sq = Rect::from_center_size(center, Vec2::splat(size * 0.44));
    painter.rect_filled(sq, Rounding::same(1.0), color);
}

pub fn draw_icon_pin(painter: &egui::Painter, center: Pos2, active: bool, color: Color32) {
    let stroke = Stroke::new(1.35_f32, color);
    // Pin head
    let top_y = center.y - 4.5;
    let mid_y = center.y + 0.5;
    let bot_y = center.y + 5.5;
    painter.line_segment(
        [Pos2::new(center.x - 3.5, top_y), Pos2::new(center.x + 3.5, top_y)],
        stroke,
    );
    let body = Rect::from_min_max(
        Pos2::new(center.x - 2.3, top_y),
        Pos2::new(center.x + 2.3, mid_y),
    );
    if active {
        painter.rect_filled(body, Rounding::same(1.0), color);
    } else {
        painter.rect_stroke(body, Rounding::same(1.0), stroke);
    }
    painter.line_segment(
        [Pos2::new(center.x - 4.0, mid_y), Pos2::new(center.x + 4.0, mid_y)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(center.x, mid_y), Pos2::new(center.x, bot_y)],
        stroke,
    );
}

pub fn draw_icon_expand(painter: &egui::Painter, center: Pos2, compact: bool, color: Color32) {
    let s = Stroke::new(1.4_f32, color);
    let r = Rect::from_center_size(center, Vec2::splat(10.0));
    if compact {
        // Outward corners (Expand)
        // Top-left corner
        painter.line_segment([r.min, r.min + Vec2::new(3.8, 0.0)], s);
        painter.line_segment([r.min, r.min + Vec2::new(0.0, 3.8)], s);
        painter.line_segment([r.min, r.min + Vec2::new(3.5, 3.5)], s);
        // Bottom-right corner
        painter.line_segment([r.max, r.max - Vec2::new(3.8, 0.0)], s);
        painter.line_segment([r.max, r.max - Vec2::new(0.0, 3.8)], s);
        painter.line_segment([r.max, r.max - Vec2::new(3.5, 3.5)], s);
    } else {
        // Inward corners (Reduce / Compact)
        let tl_in = center - Vec2::new(1.2, 1.2);
        let br_in = center + Vec2::new(1.2, 1.2);
        painter.line_segment([r.min, tl_in], s);
        painter.line_segment([tl_in, tl_in - Vec2::new(3.2, 0.0)], s);
        painter.line_segment([tl_in, tl_in - Vec2::new(0.0, 3.2)], s);

        painter.line_segment([r.max, br_in], s);
        painter.line_segment([br_in, br_in + Vec2::new(3.2, 0.0)], s);
        painter.line_segment([br_in, br_in + Vec2::new(0.0, 3.2)], s);
    }
}

pub fn draw_icon_folder(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.35_f32, color);
    let x0 = center.x - 5.5;
    let x1 = center.x + 5.5;
    let y0 = center.y - 4.2;
    let y1 = center.y + 4.2;
    let pts = [
        Pos2::new(x0, y1),
        Pos2::new(x0, y0),
        Pos2::new(x0 + 4.2, y0),
        Pos2::new(x0 + 5.5, y0 + 1.8),
        Pos2::new(x1, y0 + 1.8),
        Pos2::new(x1, y1),
        Pos2::new(x0, y1),
    ];
    for w in pts.windows(2) {
        painter.line_segment([w[0], w[1]], s);
    }
    painter.line_segment(
        [Pos2::new(x0 + 1.0, y0 + 3.6), Pos2::new(x1 - 1.0, y0 + 3.6)],
        Stroke::new(1.0_f32, with_alpha(color, 130)),
    );
}

pub fn draw_icon_save(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.35_f32, color);
    let x0 = center.x - 5.0;
    let x1 = center.x + 5.0;
    let y0 = center.y - 5.0;
    let y1 = center.y + 5.0;
    let pts = [
        Pos2::new(x0, y0),
        Pos2::new(x1 - 2.4, y0),
        Pos2::new(x1, y0 + 2.4),
        Pos2::new(x1, y1),
        Pos2::new(x0, y1),
        Pos2::new(x0, y0),
    ];
    for w in pts.windows(2) {
        painter.line_segment([w[0], w[1]], s);
    }
    // Top shutter
    let top_box = Rect::from_min_max(Pos2::new(x0 + 2.2, y0), Pos2::new(x1 - 3.0, y0 + 3.4));
    painter.rect_stroke(top_box, Rounding::ZERO, Stroke::new(1.1_f32, color));
    // Bottom label
    let bot_box = Rect::from_min_max(Pos2::new(x0 + 2.0, y1 - 3.6), Pos2::new(x1 - 2.0, y1));
    painter.rect_stroke(bot_box, Rounding::ZERO, Stroke::new(1.1_f32, color));
}

pub fn draw_icon_play(painter: &egui::Painter, center: Pos2, color: Color32) {
    let pts = vec![
        Pos2::new(center.x - 3.5, center.y - 4.5),
        Pos2::new(center.x + 4.8, center.y),
        Pos2::new(center.x - 3.5, center.y + 4.5),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn draw_icon_clear(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.4_f32, color);
    let d = 3.8;
    painter.line_segment(
        [center + Vec2::new(-d, -d), center + Vec2::new(d, d)],
        s,
    );
    painter.line_segment(
        [center + Vec2::new(d, -d), center + Vec2::new(-d, d)],
        s,
    );
}

pub fn draw_icon_reset(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.3_f32, color);
    draw_arc_segment(
        painter,
        center,
        4.2,
        -std::f32::consts::FRAC_PI_2 + 0.55,
        std::f32::consts::PI * 1.5 - 0.15,
        s,
    );
    let tip = center + Vec2::new(0.2, -4.2);
    painter.line_segment([tip, tip + Vec2::new(-3.0, -1.6)], s);
    painter.line_segment([tip, tip + Vec2::new(-1.8, 2.4)], s);
}

pub fn draw_icon_refresh(painter: &egui::Painter, center: Pos2, color: Color32) {
    draw_icon_reset(painter, center, color);
}

pub fn draw_icon_edit(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.35_f32, color);
    // Crisp angled pencil
    let tip = Pos2::new(center.x - 4.2, center.y + 4.2);
    let top = Pos2::new(center.x + 3.6, center.y - 3.6);
    painter.line_segment(
        [tip + Vec2::new(0.5, -2.5), top + Vec2::new(-2.0, -0.5)],
        s,
    );
    painter.line_segment(
        [tip + Vec2::new(2.5, -0.5), top + Vec2::new(0.5, 2.0)],
        s,
    );
    painter.line_segment(
        [top + Vec2::new(-2.0, -0.5), top + Vec2::new(0.5, 2.0)],
        s,
    );
    painter.line_segment([tip, tip + Vec2::new(0.5, -2.5)], s);
    painter.line_segment([tip, tip + Vec2::new(2.5, -0.5)], s);
}

pub fn draw_icon_bolt(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.4_f32, color);
    let pts = [
        Pos2::new(center.x + 1.0, center.y - 5.0),
        Pos2::new(center.x - 3.0, center.y + 0.5),
        Pos2::new(center.x + 0.5, center.y + 0.5),
        Pos2::new(center.x - 1.2, center.y + 5.0),
        Pos2::new(center.x + 3.2, center.y - 0.8),
        Pos2::new(center.x - 0.4, center.y - 0.8),
    ];
    for w in pts.windows(2) {
        painter.line_segment([w[0], w[1]], s);
    }
}

pub fn draw_icon_export(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.35_f32, color);
    // Tray
    let y_bot = center.y + 4.2;
    painter.line_segment(
        [Pos2::new(center.x - 4.5, y_bot - 2.5), Pos2::new(center.x - 4.5, y_bot)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x - 4.5, y_bot), Pos2::new(center.x + 4.5, y_bot)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x + 4.5, y_bot), Pos2::new(center.x + 4.5, y_bot - 2.5)],
        s,
    );
    // Upward export arrow
    let y_top = center.y - 4.5;
    painter.line_segment(
        [Pos2::new(center.x, y_bot - 2.0), Pos2::new(center.x, y_top)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x, y_top), Pos2::new(center.x - 2.8, y_top + 2.8)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x, y_top), Pos2::new(center.x + 2.8, y_top + 2.8)],
        s,
    );
}

pub fn draw_icon_search(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.35_f32, color);
    let c = center - Vec2::new(1.2, 1.2);
    painter.circle_stroke(c, 3.6, s);
    painter.line_segment(
        [c + Vec2::new(2.6, 2.6), center + Vec2::new(4.5, 4.5)],
        s,
    );
}

pub fn draw_vector_arrow(painter: &egui::Painter, center: Pos2, dir: &str, color: Color32) {
    let s = 6.5_f32;
    let stroke = Stroke::new(1.6_f32, color);
    match dir {
        "left" => {
            let tip = center - Vec2::new(s, 0.0);
            painter.line_segment([center + Vec2::new(s, 0.0), tip], stroke);
            painter.line_segment([tip, tip + Vec2::new(3.8, -3.5)], stroke);
            painter.line_segment([tip, tip + Vec2::new(3.8, 3.5)], stroke);
        }
        "right" => {
            let tip = center + Vec2::new(s, 0.0);
            painter.line_segment([center - Vec2::new(s, 0.0), tip], stroke);
            painter.line_segment([tip, tip + Vec2::new(-3.8, -3.5)], stroke);
            painter.line_segment([tip, tip + Vec2::new(-3.8, 3.5)], stroke);
        }
        "up" => {
            let tip = center - Vec2::new(0.0, s);
            painter.line_segment([center + Vec2::new(0.0, s), tip], stroke);
            painter.line_segment([tip, tip + Vec2::new(-3.5, 3.8)], stroke);
            painter.line_segment([tip, tip + Vec2::new(3.5, 3.8)], stroke);
        }
        "down" => {
            let tip = center + Vec2::new(0.0, s);
            painter.line_segment([center - Vec2::new(0.0, s), tip], stroke);
            painter.line_segment([tip, tip + Vec2::new(-3.5, -3.8)], stroke);
            painter.line_segment([tip, tip + Vec2::new(3.5, -3.8)], stroke);
        }
        _ => {}
    }
}

// ==========================================
// 2. RELIEF, SHADOWS, WELLS & LED PRIMITIVES
// ==========================================

/// Draws a raised beveled surface with soft drop shadow, top specular highlight, and bottom rim.
pub fn draw_beveled_surface(
    painter: &egui::Painter,
    rect: Rect,
    rounding: f32,
    fill: Color32,
    border: Color32,
    palette: &ThemePalette,
) {
    let r = Rounding::same(rounding);
    // Soft outer drop shadow
    let shadow_rect = rect.translate(Vec2::new(0.0, 2.0)).expand2(Vec2::new(0.5, 0.5));
    painter.rect_filled(shadow_rect, Rounding::same(rounding + 1.0), palette.drop_shadow);

    // Main body
    painter.rect_filled(rect, r, fill);

    // Subtle bottom darker bevel strip for physical thickness
    let bot_lip = Rect::from_min_max(
        Pos2::new(rect.min.x + 1.0, (rect.max.y - 2.5).max(rect.min.y)),
        Pos2::new(rect.max.x - 1.0, rect.max.y - 0.5),
    );
    painter.rect_filled(
        bot_lip,
        Rounding {
            nw: 0.0,
            ne: 0.0,
            sw: rounding,
            se: rounding,
        },
        with_alpha(Color32::BLACK, 45),
    );

    // Subtle top specular highlight rim
    if rect.width() > rounding * 2.0 {
        painter.line_segment(
            [
                Pos2::new(rect.min.x + rounding.max(2.0), rect.min.y + 1.0),
                Pos2::new(rect.max.x - rounding.max(2.0), rect.min.y + 1.0),
            ],
            Stroke::new(1.0_f32, palette.bevel_highlight),
        );
    }

    // Crisp outer border
    painter.rect_stroke(rect, r, Stroke::new(1.0_f32, border));
}

/// Draws a recessed hardware cavity / glass display well with inner top shadow and bottom catchlight.
pub fn draw_recessed_well(
    painter: &egui::Painter,
    rect: Rect,
    rounding: f32,
    fill: Color32,
    border: Color32,
    palette: &ThemePalette,
) {
    let r = Rounding::same(rounding);
    painter.rect_filled(rect, r, fill);

    // Inner top shadow
    if rect.width() > rounding * 2.0 {
        painter.line_segment(
            [
                Pos2::new(rect.min.x + rounding.max(2.0), rect.min.y + 1.2),
                Pos2::new(rect.max.x - rounding.max(2.0), rect.min.y + 1.2),
            ],
            Stroke::new(1.5_f32, with_alpha(Color32::BLACK, 130)),
        );
        // Subtle catchlight on bottom edge
        painter.line_segment(
            [
                Pos2::new(rect.min.x + rounding.max(2.0), rect.max.y + 0.5),
                Pos2::new(rect.max.x - rounding.max(2.0), rect.max.y + 0.5),
            ],
            Stroke::new(1.0_f32, with_alpha(palette.bevel_highlight, 18)),
        );
    }

    painter.rect_stroke(rect, r, Stroke::new(1.0_f32, border));
}

/// Draws a realistic hardware LED bezel with outer metallic ring, bloom glow, and glass glint.
pub fn draw_led_bezel(
    painter: &egui::Painter,
    pos: Pos2,
    radius: f32,
    active: bool,
    active_color: Color32,
) {
    // Outer recessed bezel
    painter.circle_filled(pos, radius + 1.4, Color32::from_rgb(12, 14, 18));
    painter.circle_stroke(
        pos,
        radius + 1.4,
        Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 24)),
    );

    if active {
        // Soft radial bloom
        painter.circle_filled(pos, radius + 3.2, with_alpha(active_color, 42));
        painter.circle_filled(pos, radius + 1.6, with_alpha(active_color, 85));
        painter.circle_filled(pos, radius, active_color);
        // Specular glint
        painter.circle_filled(
            pos - Vec2::new(radius * 0.32, radius * 0.32),
            (radius * 0.35).max(0.8),
            Color32::from_rgba_unmultiplied(255, 255, 255, 195),
        );
    } else {
        painter.circle_filled(pos, radius, Color32::from_rgb(38, 42, 50));
        painter.circle_filled(
            pos - Vec2::new(radius * 0.25, radius * 0.25),
            (radius * 0.28).max(0.7),
            Color32::from_rgba_unmultiplied(255, 255, 255, 32),
        );
    }
}

// ==========================================
// 3. TACTILE STUDIO BUTTON (`pro_button`)
// ==========================================

#[derive(Debug, Clone, Copy)]
pub enum ButtonVariant {
    Normal,
    Accent,
    Danger,
    Toggle { active: bool, led_color: Color32 },
    Ghost,
}

#[allow(clippy::too_many_arguments)]
pub fn pro_button(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    label: &str,
    icon: StudioIcon,
    variant: ButtonVariant,
    palette: &ThemePalette,
) -> egui::Response {
    let (alloc_rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let pressed = resp.is_pointer_button_down_on();
    let hovered = resp.hovered();
    let painter = ui.painter();

    let (base_fill, border_col, text_col, icon_col, glow_col) = match variant {
        ButtonVariant::Normal => {
            let fill = if pressed {
                darken(palette.card_bg, 6)
            } else if hovered {
                brighten(palette.card_bg, 12)
            } else {
                palette.card_bg
            };
            let border = if hovered {
                mix_color(palette.border_color, palette.accent_color, 0.55)
            } else {
                palette.border_color
            };
            (fill, border, palette.text_primary, palette.text_primary, None)
        }
        ButtonVariant::Accent => {
            let base = mix_color(palette.card_bg, palette.accent_color, 0.22);
            let fill = if pressed {
                darken(base, 8)
            } else if hovered {
                brighten(base, 14)
            } else {
                base
            };
            let border = if hovered {
                palette.accent_color
            } else {
                with_alpha(palette.accent_color, 175)
            };
            (
                fill,
                border,
                palette.text_primary,
                palette.accent_color,
                Some(with_alpha(palette.accent_color, 28)),
            )
        }
        ButtonVariant::Danger => {
            let base = palette.danger_color;
            let fill = if pressed {
                darken(base, 24)
            } else if hovered {
                brighten(base, 18)
            } else {
                base
            };
            let border = if hovered {
                Color32::from_rgb(255, 140, 150)
            } else {
                Color32::from_rgb(255, 102, 114)
            };
            (
                fill,
                border,
                Color32::WHITE,
                Color32::WHITE,
                Some(with_alpha(base, 55)),
            )
        }
        ButtonVariant::Toggle { active, led_color } => {
            let base = if active {
                mix_color(palette.card_bg, led_color, 0.18)
            } else {
                darken(palette.card_bg, 4)
            };
            let fill = if pressed {
                darken(base, 6)
            } else if hovered {
                brighten(base, 12)
            } else {
                base
            };
            let border = if active {
                mix_color(palette.border_color, led_color, 0.72)
            } else if hovered {
                mix_color(palette.border_color, palette.accent_color, 0.45)
            } else {
                palette.border_color
            };
            let tcol = if active {
                Color32::from_rgb(250, 252, 255)
            } else {
                mix_color(palette.text_primary, palette.text_muted, 0.35)
            };
            let icol = if active {
                led_color
            } else {
                mix_color(palette.text_primary, palette.text_muted, 0.4)
            };
            let glow = if active {
                Some(with_alpha(led_color, 26))
            } else {
                None
            };
            (fill, border, tcol, icol, glow)
        }
        ButtonVariant::Ghost => {
            let fill = if pressed {
                darken(palette.card_header_bg, 4)
            } else if hovered {
                brighten(palette.card_bg, 8)
            } else {
                palette.card_header_bg
            };
            let border = if hovered {
                palette.accent_color
            } else {
                with_alpha(palette.border_color, 160)
            };
            (fill, border, palette.text_primary, palette.accent_color, None)
        }
    };

    let rounding = 5.0_f32;
    let rect = if pressed {
        alloc_rect.translate(Vec2::new(0.0, 1.0))
    } else {
        alloc_rect
    };

    // Subtle ambient glow (for PANIC or active toggles)
    if let Some(g) = glow_col {
        painter.rect_filled(rect.expand(1.5), Rounding::same(rounding + 1.5), g);
    }

    // Physical elevation drop shadow when not pressed
    if !pressed {
        let shadow = rect.translate(Vec2::new(0.0, 1.8));
        painter.rect_filled(shadow, Rounding::same(rounding), palette.drop_shadow);
    }

    // Main raised cap
    painter.rect_filled(rect, Rounding::same(rounding), base_fill);

    // Subtle top sheen gradient band (upper half slightly brighter)
    let top_half = Rect::from_min_max(
        rect.min + Vec2::new(1.0, 1.0),
        Pos2::new(rect.max.x - 1.0, rect.center().y),
    );
    painter.rect_filled(
        top_half,
        Rounding {
            nw: rounding - 1.0,
            ne: rounding - 1.0,
            sw: 0.0,
            se: 0.0,
        },
        Color32::from_rgba_unmultiplied(255, 255, 255, if pressed { 4 } else { 11 }),
    );

    // Bottom tactile bevel edge
    if !pressed {
        painter.line_segment(
            [
                Pos2::new(rect.min.x + 3.0, rect.max.y - 1.2),
                Pos2::new(rect.max.x - 3.0, rect.max.y - 1.2),
            ],
            Stroke::new(1.5_f32, with_alpha(Color32::BLACK, 90)),
        );
    }

    // Top specular rim
    painter.line_segment(
        [
            Pos2::new(rect.min.x + 4.0, rect.min.y + 1.0),
            Pos2::new(rect.max.x - 4.0, rect.min.y + 1.0),
        ],
        Stroke::new(1.0_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, if pressed { 10 } else { 32 }),
        ),
    );

    // Outer crisp stroke
    painter.rect_stroke(rect, Rounding::same(rounding), Stroke::new(1.0_f32, border_col));

    // Draw content (LED or Icon + Label)
    let has_icon = icon != StudioIcon::None;
    let toggle_led = match variant {
        ButtonVariant::Toggle { active, led_color } => Some((active, led_color)),
        _ => None,
    };

    let font_size = if height <= 21.0 { 10.5 } else { 11.5 };
    let font = egui::FontId::proportional(font_size);

    let draw_btn_label = |pos: Pos2| {
        painter.text(
            pos + Vec2::new(0.0, 1.0),
            egui::Align2::CENTER_CENTER,
            label,
            font.clone(),
            Color32::from_rgba_unmultiplied(0, 0, 0, 175),
        );
        painter.text(pos, egui::Align2::CENTER_CENTER, label, font.clone(), text_col);
    };

    if has_icon && !label.is_empty() {
        let icon_x = rect.min.x + 13.0;
        draw_studio_icon(painter, icon, Pos2::new(icon_x, rect.center().y), icon_col);
        if let Some((active, led_col)) = toggle_led {
            draw_led_bezel(
                painter,
                Pos2::new(rect.max.x - 9.0, rect.center().y),
                2.4,
                active,
                led_col,
            );
            draw_btn_label(Pos2::new(rect.center().x + 2.0, rect.center().y));
        } else {
            draw_btn_label(Pos2::new(rect.center().x + 7.5, rect.center().y));
        }
    } else if let Some((active, led_col)) = toggle_led {
        draw_led_bezel(
            painter,
            Pos2::new(rect.min.x + 11.0, rect.center().y),
            2.6,
            active,
            led_col,
        );
        draw_btn_label(Pos2::new(rect.center().x + 6.0, rect.center().y));
    } else if has_icon {
        draw_studio_icon(painter, icon, rect.center(), icon_col);
    } else {
        draw_btn_label(rect.center());
    }

    resp
}

// ==========================================
// 4. 3D TACTILE KEYCAP / SAMPLER PAD
// ==========================================

#[allow(clippy::too_many_arguments)]
pub fn draw_tactile_keycap(
    painter: &egui::Painter,
    rect: Rect,
    key_label: &str,
    sublabel: Option<&str>,
    sample_name: Option<&str>,
    arrow_dir: Option<&str>,
    has_sample: bool,
    pad_color: Color32,
    is_selected: bool,
    is_playing: bool,
    is_hovered: bool,
    is_pressed: bool,
    is_panic_key: bool,
    play_progress: Option<f32>,
    palette: &ThemePalette,
) {
    let rounding = 5.5_f32;
    let depressed = is_pressed || is_playing;
    let skirt_h = if depressed { 1.5_f32 } else { 3.5_f32 };

    // 1. Soft drop shadow beneath keycap
    if !depressed {
        let shadow_rect = rect
            .translate(Vec2::new(0.0, 2.2))
            .shrink2(Vec2::new(0.5, 0.0));
        painter.rect_filled(shadow_rect, Rounding::same(rounding), palette.drop_shadow);
    }

    // 2. Selection outer halo glow
    if is_selected {
        painter.rect_filled(
            rect.expand(2.0),
            Rounding::same(rounding + 2.0),
            with_alpha(palette.accent_color, 55),
        );
    } else if is_playing {
        painter.rect_filled(
            rect.expand(2.0),
            Rounding::same(rounding + 2.0),
            with_alpha(palette.secondary_accent, 75),
        );
    }

    // 3. Keycap colors (3D skirt + sculpted top face)
    let (face_col, skirt_col, border_col) = if is_playing {
        let active = brighten(pad_color, 36);
        (
            mix_color(active, palette.secondary_accent, 0.45),
            darken(pad_color, 30),
            Color32::WHITE,
        )
    } else if has_sample {
        let base = mix_color(palette.key_face, pad_color, 0.42);
        let face = if is_hovered { brighten(base, 14) } else { base };
        let skirt = darken(mix_color(palette.key_skirt, pad_color, 0.35), 14);
        let border = if is_selected {
            palette.accent_color
        } else {
            mix_color(palette.border_color, pad_color, 0.65)
        };
        (face, skirt, border)
    } else if is_panic_key {
        let base = mix_color(palette.key_face, palette.danger_color, 0.18);
        let face = if is_hovered { brighten(base, 12) } else { base };
        let skirt = darken(base, 22);
        let border = if is_selected {
            palette.accent_color
        } else {
            with_alpha(palette.danger_color, 140)
        };
        (face, skirt, border)
    } else {
        let face = if is_hovered {
            brighten(palette.key_face, 12)
        } else {
            palette.key_face
        };
        let border = if is_selected {
            palette.accent_color
        } else if is_hovered {
            mix_color(palette.border_color, palette.accent_color, 0.4)
        } else {
            palette.border_color
        };
        (face, palette.key_skirt, border)
    };

    // 4. Lower 3D skirt body
    painter.rect_filled(rect, Rounding::same(rounding), skirt_col);

    // 5. Raised sculpted face shifted up slightly by skirt height
    let face_rect = Rect::from_min_max(
        Pos2::new(
            rect.min.x + 0.8,
            rect.min.y + if depressed { 1.6_f32 } else { 0.5_f32 },
        ),
        Pos2::new(rect.max.x - 0.8, (rect.max.y - skirt_h).max(rect.min.y + 4.0)),
    );
    painter.rect_filled(face_rect, Rounding::same((rounding - 1.0).max(2.0)), face_col);

    // Subtle sculpted top sheen
    let sheen = Rect::from_min_max(
        face_rect.min + Vec2::new(1.0, 1.0),
        Pos2::new(face_rect.max.x - 1.0, face_rect.min.y + face_rect.height() * 0.42),
    );
    painter.rect_filled(
        sheen,
        Rounding {
            nw: 3.5,
            ne: 3.5,
            sw: 0.0,
            se: 0.0,
        },
        Color32::from_rgba_unmultiplied(255, 255, 255, if depressed { 5 } else { 13 }),
    );

    // Specular highlight along top rim of keycap face
    if face_rect.width() > 10.0 {
        painter.line_segment(
            [
                Pos2::new(face_rect.min.x + 4.0, face_rect.min.y + 0.8),
                Pos2::new(face_rect.max.x - 4.0, face_rect.min.y + 0.8),
            ],
            Stroke::new(1.0_f32,
                Color32::from_rgba_unmultiplied(255, 255, 255, if depressed { 14 } else { 38 }),
            ),
        );
    }

    // 6. Top color-coded LED bar for assigned samples
    if has_sample {
        let bar_w = (face_rect.width() - 12.0).max(8.0);
        let bar_rect = Rect::from_min_size(
            Pos2::new(face_rect.center().x - bar_w * 0.5, face_rect.min.y + 3.0),
            Vec2::new(bar_w, 2.5),
        );
        let led_c = if is_playing { Color32::WHITE } else { pad_color };
        painter.rect_filled(bar_rect, Rounding::same(1.2), led_c);
    }

    // 7. Live playback progress strip along bottom of face when playing
    if let Some(prog) = play_progress {
        let p = prog.clamp(0.0, 1.0);
        let prog_rect = Rect::from_min_max(
            Pos2::new(face_rect.min.x + 3.0, face_rect.max.y - 3.2),
            Pos2::new(
                face_rect.min.x + 3.0 + (face_rect.width() - 6.0) * p,
                face_rect.max.y - 1.2,
            ),
        );
        painter.rect_filled(prog_rect, Rounding::same(1.0), Color32::WHITE);
    }

    // 8. Outer crisp keycap stroke
    let stroke_w = if is_selected { 1.8_f32 } else { 1.0_f32 };
    painter.rect_stroke(rect, Rounding::same(rounding), Stroke::new(stroke_w, border_col));

    // 9. Backlit Illuminated Keycap Legends / Arrows (High-Contrast & Crisp)
    let text_color = if is_playing {
        Color32::from_rgb(10, 14, 18)
    } else if is_panic_key && !has_sample {
        Color32::from_rgb(255, 190, 196)
    } else {
        Color32::from_rgb(252, 254, 255)
    };

    let legend_glow = if is_playing {
        Color32::from_rgba_unmultiplied(255, 255, 255, 95)
    } else if is_selected {
        with_alpha(palette.accent_color, 95)
    } else if has_sample {
        with_alpha(brighten(pad_color, 55), 85)
    } else if is_panic_key {
        with_alpha(palette.danger_color, 105)
    } else {
        with_alpha(palette.accent_color, 46)
    };

    if let Some(dir) = arrow_dir {
        if !is_playing {
            draw_vector_arrow(
                painter,
                face_rect.center() + Vec2::new(0.0, 1.1),
                dir,
                Color32::from_rgba_unmultiplied(0, 0, 0, 195),
            );
        }
        draw_vector_arrow(painter, face_rect.center(), dir, text_color);
    } else if has_sample {
        // Keycap backlit legend cleanly positioned in upper half
        let top_y = face_rect.min.y + face_rect.height() * 0.36;
        let main_font = egui::FontId::proportional(if key_label.len() > 3 { 11.5 } else { 13.5 });
        draw_backlit_text(
            painter,
            Pos2::new(face_rect.center().x, top_y),
            egui::Align2::CENTER_CENTER,
            key_label,
            main_font,
            text_color,
            legend_glow,
            !is_playing,
        );

        // Dark translucent pill scrim behind sample name for 100% legibility on any color
        if let Some(sname) = sample_name {
            let max_chars = ((face_rect.width() / 6.0) as usize).clamp(4, 14);
            let truncated: String = if sname.chars().count() > max_chars {
                let mut s: String = sname.chars().take(max_chars.saturating_sub(1)).collect();
                s.push('…');
                s
            } else {
                sname.to_string()
            };
            let pill_rect = Rect::from_min_max(
                Pos2::new(face_rect.min.x + 2.5, face_rect.max.y - 14.5),
                Pos2::new(face_rect.max.x - 2.5, face_rect.max.y - 2.0),
            );
            painter.rect_filled(
                pill_rect,
                Rounding::same(3.0),
                if is_playing {
                    Color32::from_rgba_unmultiplied(0, 0, 0, 130)
                } else {
                    Color32::from_rgba_unmultiplied(8, 12, 16, 172)
                },
            );
            painter.text(
                pill_rect.center(),
                egui::Align2::CENTER_CENTER,
                truncated,
                egui::FontId::proportional(8.8),
                Color32::from_rgb(248, 251, 255),
            );
        }
    } else {
        let has_sub = sublabel.is_some();
        let main_y = if has_sub {
            face_rect.center().y - 5.0
        } else {
            face_rect.center().y
        };
        let main_font = egui::FontId::proportional(if key_label.len() > 3 { 11.5 } else { 13.5 });
        draw_backlit_text(
            painter,
            Pos2::new(face_rect.center().x, main_y),
            egui::Align2::CENTER_CENTER,
            key_label,
            main_font,
            text_color,
            legend_glow,
            !is_playing,
        );
        if let Some(sub) = sublabel {
            let sub_pos = Pos2::new(face_rect.center().x, face_rect.center().y + 8.0);
            let sub_font = egui::FontId::monospace(9.0);
            painter.text(
                sub_pos + Vec2::new(0.0, 1.0),
                egui::Align2::CENTER_CENTER,
                sub,
                sub_font.clone(),
                Color32::from_rgba_unmultiplied(0, 0, 0, 185),
            );
            painter.text(
                sub_pos,
                egui::Align2::CENTER_CENTER,
                sub,
                sub_font,
                if is_panic_key {
                    Color32::from_rgb(255, 160, 168)
                } else {
                    Color32::from_rgb(206, 215, 228)
                },
            );
        }
    }
}

/// Renders crisp backlit keyboard / hardware lettering with dark contrast shadow + soft luminous halo.
#[allow(clippy::too_many_arguments)]
pub fn draw_backlit_text(
    painter: &egui::Painter,
    pos: Pos2,
    align: egui::Align2,
    text: &str,
    font: egui::FontId,
    core_color: Color32,
    glow_color: Color32,
    draw_shadow: bool,
) {
    if draw_shadow {
        painter.text(
            pos + Vec2::new(0.0, 1.25),
            align,
            text,
            font.clone(),
            Color32::from_rgba_unmultiplied(0, 0, 0, 215),
        );
        painter.text(
            pos + Vec2::new(0.75, 0.75),
            align,
            text,
            font.clone(),
            Color32::from_rgba_unmultiplied(0, 0, 0, 140),
        );
    }
    // Subtle backlit LED illumination halo
    painter.text(
        pos + Vec2::new(-0.9, 0.0),
        align,
        text,
        font.clone(),
        glow_color,
    );
    painter.text(
        pos + Vec2::new(0.9, 0.0),
        align,
        text,
        font.clone(),
        glow_color,
    );
    painter.text(
        pos + Vec2::new(0.0, -0.8),
        align,
        text,
        font.clone(),
        glow_color,
    );
    // Razor-sharp bright foreground glyph
    painter.text(pos, align, text, font, core_color);
}

// ==========================================
// 5. STUDIO ROTARY KNOB (`pro_knob`)
// ==========================================

#[allow(clippy::too_many_arguments)]
pub fn pro_knob(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    speed: f32,
    suffix: &str,
    default_val: f32,
    accent_color: Color32,
    palette: &ThemePalette,
) -> bool {
    let mut changed = false;
    let span = *range.end() - *range.start();
    let clean_label = label.trim_end_matches(':').to_uppercase();

    ui.allocate_ui_with_layout(
        Vec2::new(52.0, 68.0),
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;

            // Micro uppercase label centered above knob (high visibility)
            ui.label(
                egui::RichText::new(clean_label)
                    .size(9.5)
                    .strong()
                    .color(mix_color(palette.text_primary, palette.text_muted, 0.25)),
            );

            // 34x34 3D Rotary Knob
            let size = Vec2::splat(34.0);
            let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
            }

            if resp.dragged() {
                let shift_held = ui.input(|i| i.modifiers.shift);
                let delta_y = -resp.drag_delta().y;
                let mult = if shift_held { 0.0012_f32 } else { 0.005_f32 };
                *value = (*value + delta_y * span * mult).clamp(*range.start(), *range.end());
                changed = true;
            }

            if resp.double_clicked() {
                *value = default_val;
                changed = true;
            }

            let painter = ui.painter();
            let center = rect.center();
            let outer_r = 15.5_f32;
            let cap_r = 10.6_f32;

            let norm = if span > 0.0 {
                ((*value - *range.start()) / span).clamp(0.0, 1.0)
            } else {
                0.0
            };

            let start_angle = std::f32::consts::PI * 0.75;
            let total_angle = std::f32::consts::PI * 1.5;
            let end_angle = start_angle + norm * total_angle;

            // Subtle scale ticks around outer perimeter
            for i in 0..=8 {
                let t = i as f32 / 8.0;
                let a = start_angle + t * total_angle;
                let is_major = i == 0 || i == 4 || i == 8;
                let r1 = outer_r - if is_major { 1.6_f32 } else { 0.8_f32 };
                let r2 = outer_r + 1.0;
                let tick_col = if t <= norm + 0.01 && norm > 0.01 {
                    with_alpha(accent_color, 175)
                } else {
                    with_alpha(palette.text_muted, 95)
                };
                painter.line_segment(
                    [
                        Pos2::new(center.x + a.cos() * r1, center.y + a.sin() * r1),
                        Pos2::new(center.x + a.cos() * r2, center.y + a.sin() * r2),
                    ],
                    Stroke::new(if is_major { 1.2_f32 } else { 0.9_f32 }, tick_col),
                );
            }

            // Recessed circular arc track
            draw_arc_segment(
                painter,
                center,
                outer_r - 2.6,
                start_angle,
                start_angle + total_angle,
                Stroke::new(2.4_f32, palette.well_bg),
            );

            // Luminous active arc + soft outer glow
            if norm > 0.004 {
                let active_col = if resp.hovered() || resp.dragged() {
                    brighten(accent_color, 22)
                } else {
                    accent_color
                };
                draw_arc_segment(
                    painter,
                    center,
                    outer_r - 2.6,
                    start_angle,
                    end_angle,
                    Stroke::new(4.8_f32, with_alpha(active_col, 48)),
                );
                draw_arc_segment(
                    painter,
                    center,
                    outer_r - 2.6,
                    start_angle,
                    end_angle,
                    Stroke::new(2.2_f32, active_col),
                );
            }

            // 3D Knob cap drop shadow
            painter.circle_filled(
                center + Vec2::new(0.0, 2.0),
                cap_r,
                Color32::from_rgba_unmultiplied(0, 0, 0, 145),
            );

            // Knob outer bevel collar
            painter.circle_filled(center, cap_r, darken(palette.card_bg, 16));
            painter.circle_stroke(
                center,
                cap_r,
                Stroke::new(1.0_f32,
                    if resp.hovered() || resp.dragged() {
                        with_alpha(accent_color, 210)
                    } else {
                        brighten(palette.border_color, 18)
                    },
                ),
            );

            // Knob sculpted inner face
            let cap_fill = if resp.hovered() || resp.dragged() {
                brighten(palette.card_bg, 8)
            } else {
                palette.card_bg
            };
            painter.circle_filled(center, cap_r - 1.6, cap_fill);

            // Top specular crescent rim on knob cap
            draw_arc_segment(
                painter,
                center,
                cap_r - 2.2,
                std::f32::consts::PI * 1.15,
                std::f32::consts::PI * 1.85,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 48)),
            );

            // Indicator notch / pointer line
            let ptr_col = if resp.hovered() || resp.dragged() {
                Color32::WHITE
            } else {
                accent_color
            };
            let p_in = center + Vec2::new(end_angle.cos() * 2.5, end_angle.sin() * 2.5);
            let p_out = center
                + Vec2::new(
                    end_angle.cos() * (cap_r - 2.5),
                    end_angle.sin() * (cap_r - 2.5),
                );
            painter.line_segment([p_in, p_out], Stroke::new(2.2_f32, ptr_col));
            painter.circle_filled(center, 2.2, darken(palette.well_bg, 4));

            // Compact centered numeric DragValue below knob
            let shift_held = ui.input(|i| i.modifiers.shift);
            let effective_speed = if shift_held { speed * 0.1 } else { speed };
            ui.scope(|ui| {
                ui.style_mut().override_font_id = Some(egui::FontId::monospace(9.5));
                let drag = egui::DragValue::new(value)
                    .speed(effective_speed)
                    .clamp_range(range.clone())
                    .suffix(suffix);
                if ui.add_sized([48.0, 15.0], drag).changed() {
                    changed = true;
                }
            });
        },
    );

    changed
}

fn draw_arc_segment(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_a: f32,
    end_a: f32,
    stroke: Stroke,
) {
    let steps = 20;
    if start_a >= end_a {
        return;
    }
    let mut prev = Pos2::new(
        center.x + start_a.cos() * radius,
        center.y + start_a.sin() * radius,
    );
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let a = start_a + t * (end_a - start_a);
        let cur = Pos2::new(center.x + a.cos() * radius, center.y + a.sin() * radius);
        painter.line_segment([prev, cur], stroke);
        prev = cur;
    }
}

// ==========================================
// 6. STUDIO MASTER FADER (`pro_fader`)
// ==========================================

pub fn pro_fader(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    default_val: f32,
    accent_color: Color32,
    palette: &ThemePalette,
) -> bool {
    let mut changed = false;
    let span = *range.end() - *range.start();

    // Fixed self-contained horizontal widget (safe in any layout, zero overlap!)
    let total_w = 196.0_f32;
    let height = 26.0_f32;
    let (full_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, height), egui::Sense::hover());

    // Label on the left
    let label_rect = Rect::from_min_max(full_rect.min, Pos2::new(full_rect.min.x + 42.0, full_rect.max.y));
    ui.painter().text(
        label_rect.left_center(),
        egui::Align2::LEFT_CENTER,
        label.to_uppercase(),
        egui::FontId::proportional(9.5),
        palette.text_muted,
    );

    // Interactive fader track area in the middle
    let track_area = Rect::from_min_max(
        Pos2::new(full_rect.min.x + 44.0, full_rect.min.y),
        Pos2::new(full_rect.max.x - 42.0, full_rect.max.y),
    );
    let resp = ui.interact(track_area, ui.id().with(label).with("fader"), egui::Sense::click_and_drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }

    let slot_rect = Rect::from_min_max(
        Pos2::new(track_area.min.x + 7.0, track_area.center().y - 3.0),
        Pos2::new(track_area.max.x - 7.0, track_area.center().y + 3.0),
    );

    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - slot_rect.min.x) / slot_rect.width().max(1.0)).clamp(0.0, 1.0);
            *value = (*range.start() + t * span).clamp(*range.start(), *range.end());
            changed = true;
        }
    }
    if resp.double_clicked() {
        *value = default_val;
        changed = true;
    }

    let painter = ui.painter();

    // Recessed dark slot
    draw_recessed_well(painter, slot_rect, 2.5, palette.well_bg, palette.border_color, palette);

    // Calibrated tick marks above & below slot
    for i in 0..=4 {
        let t = i as f32 / 4.0;
        let tx = slot_rect.min.x + t * slot_rect.width();
        let tick_c = with_alpha(palette.text_muted, if i == 2 { 150 } else { 80 });
        painter.line_segment(
            [Pos2::new(tx, slot_rect.min.y - 3.5), Pos2::new(tx, slot_rect.min.y - 1.5)],
            Stroke::new(1.0_f32, tick_c),
        );
        painter.line_segment(
            [Pos2::new(tx, slot_rect.max.y + 1.5), Pos2::new(tx, slot_rect.max.y + 3.5)],
            Stroke::new(1.0_f32, tick_c),
        );
    }

    let norm = if span > 0.0 {
        ((*value - *range.start()) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_x = slot_rect.min.x + norm * slot_rect.width();

    // Luminous active fill inside slot
    if thumb_x > slot_rect.min.x + 1.0 {
        let fill_rect = Rect::from_min_max(
            slot_rect.min + Vec2::new(1.0, 1.0),
            Pos2::new(thumb_x, slot_rect.max.y - 1.0),
        );
        painter.rect_filled(fill_rect, Rounding::same(2.0), with_alpha(accent_color, 210));
    }

    // 3D Sculpted Brushed-Metal Fader Cap
    let thumb_rect = Rect::from_center_size(Pos2::new(thumb_x, track_area.center().y), Vec2::new(13.0, 20.0));
    painter.rect_filled(
        thumb_rect.translate(Vec2::new(0.0, 1.8)),
        Rounding::same(3.0),
        palette.drop_shadow,
    );
    let cap_col = if resp.hovered() || resp.dragged() {
        Color32::from_rgb(232, 238, 246)
    } else {
        Color32::from_rgb(192, 199, 210)
    };
    painter.rect_filled(thumb_rect, Rounding::same(3.0), cap_col);
    // Top specular highlight
    painter.line_segment(
        [
            Pos2::new(thumb_rect.min.x + 2.0, thumb_rect.min.y + 1.0),
            Pos2::new(thumb_rect.max.x - 2.0, thumb_rect.min.y + 1.0),
        ],
        Stroke::new(1.0_f32, Color32::WHITE),
    );
    // Bottom dark bevel
    painter.line_segment(
        [
            Pos2::new(thumb_rect.min.x + 2.0, thumb_rect.max.y - 1.0),
            Pos2::new(thumb_rect.max.x - 2.0, thumb_rect.max.y - 1.0),
        ],
        Stroke::new(1.5_f32, Color32::from_rgb(95, 102, 114)),
    );
    painter.rect_stroke(
        thumb_rect,
        Rounding::same(3.0),
        Stroke::new(1.0_f32, Color32::from_rgb(56, 62, 72)),
    );
    // Center dark grip groove
    painter.line_segment(
        [
            Pos2::new(thumb_rect.center().x, thumb_rect.min.y + 4.0),
            Pos2::new(thumb_rect.center().x, thumb_rect.max.y - 4.0),
        ],
        Stroke::new(1.6_f32, Color32::from_rgb(30, 34, 42)),
    );

    // Clean LCD readout pill on the right (never overlaps track!)
    let pill_rect = Rect::from_min_max(
        Pos2::new(full_rect.max.x - 38.0, full_rect.center().y - 9.0),
        Pos2::new(full_rect.max.x, full_rect.center().y + 9.0),
    );
    draw_recessed_well(painter, pill_rect, 3.5, palette.well_bg, palette.border_color, palette);
    painter.text(
        pill_rect.center(),
        egui::Align2::CENTER_CENTER,
        format!("{:.2}", *value),
        egui::FontId::monospace(10.0),
        palette.accent_color,
    );

    changed
}

// ==========================================
// 7. STEREO LED VU METER (`pro_vu_stereo`)
// ==========================================

#[allow(clippy::too_many_arguments)]
pub fn pro_vu_stereo(
    ui: &mut egui::Ui,
    peak_l: f32,
    peak_r: f32,
    hold_l: &mut f32,
    hold_r: &mut f32,
    timer_l: &mut Instant,
    timer_r: &mut Instant,
    palette: &ThemePalette,
) {
    let num_segments = 18_usize;
    let seg_w = 3.5_f32;
    let seg_gap = 1.2_f32;
    let bars_w = num_segments as f32 * (seg_w + seg_gap) + 3.0;
    let total_w = 14.0 + bars_w + 6.0;
    let total_h = 26.0_f32;

    let (rect, _) = ui.allocate_exact_size(Vec2::new(total_w, total_h), egui::Sense::hover());
    let painter = ui.painter();

    draw_recessed_well(painter, rect, 4.0, palette.well_bg, palette.border_color, palette);

    let colors = [
        palette.vu_low,
        palette.vu_mid,
        palette.vu_high,
        palette.vu_peak,
    ];

    let rows = [
        ("L", peak_l, hold_l, timer_l, rect.min.y + 4.0),
        ("R", peak_r, hold_r, timer_r, rect.min.y + 14.5),
    ];

    for (tag, peak, peak_hold, hold_timer, y) in rows {
        if peak >= *peak_hold {
            *peak_hold = peak;
            *hold_timer = Instant::now();
        } else if hold_timer.elapsed().as_millis() > 600 {
            *peak_hold = (*peak_hold * 0.85).max(peak);
        }

        painter.text(
            Pos2::new(rect.min.x + 7.5, y + 3.8),
            egui::Align2::CENTER_CENTER,
            tag,
            egui::FontId::monospace(8.5),
            palette.text_muted,
        );

        let active_count = (peak.clamp(0.0, 1.0) * num_segments as f32).round() as usize;
        let hold_index = ((*peak_hold).clamp(0.0, 1.0) * num_segments as f32).round() as usize;

        let x_start = rect.min.x + 15.0;
        let seg_h = 7.5_f32;
        for i in 0..num_segments {
            let x = x_start + i as f32 * (seg_w + seg_gap);
            let seg_rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(seg_w, seg_h));

            let is_lit = i < active_count;
            let is_hold = !is_lit && hold_index > 0 && i == (hold_index - 1).min(num_segments - 1);

            let t = i as f32 / num_segments as f32;
            let lit_col = if t < 0.62 {
                colors[0]
            } else if t < 0.84 {
                colors[1]
            } else if t < 0.94 {
                colors[2]
            } else {
                colors[3]
            };

            if is_lit {
                painter.rect_filled(seg_rect.expand(0.7), Rounding::same(1.5), with_alpha(lit_col, 55));
                painter.rect_filled(seg_rect, Rounding::same(1.0), lit_col);
            } else if is_hold {
                painter.rect_filled(seg_rect, Rounding::same(1.0), colors[3]);
            } else {
                painter.rect_filled(seg_rect, Rounding::same(1.0), Color32::from_rgb(24, 28, 34));
            }
        }
    }
}
