use eframe::egui::{self, Color32, Rounding, Stroke};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppTheme {
    #[default]
    Classic,
    RedBlack,
    FireBlack,
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub name: &'static str,
    pub chassis_bg: Color32,
    pub panel_bg: Color32,
    pub card_bg: Color32,
    pub card_header_bg: Color32,
    pub well_bg: Color32,
    pub key_face: Color32,
    pub key_skirt: Color32,
    pub lcd_bg: Color32,
    pub border_color: Color32,
    pub bevel_highlight: Color32,
    #[allow(dead_code)]
    pub bevel_shadow: Color32,
    pub drop_shadow: Color32,
    pub accent_color: Color32,
    pub secondary_accent: Color32,
    pub danger_color: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub vu_low: Color32,
    pub vu_mid: Color32,
    pub vu_high: Color32,
    pub vu_peak: Color32,
}

impl AppTheme {
    pub fn palette(self) -> ThemePalette {
        match self {
            AppTheme::Classic => ThemePalette {
                name: "Clássico",
                chassis_bg: Color32::from_rgb(24, 26, 31),
                panel_bg: Color32::from_rgb(31, 34, 41),
                card_bg: Color32::from_rgb(38, 42, 50),
                card_header_bg: Color32::from_rgb(29, 32, 39),
                well_bg: Color32::from_rgb(17, 19, 23),
                key_face: Color32::from_rgb(47, 52, 62),
                key_skirt: Color32::from_rgb(25, 28, 34),
                lcd_bg: Color32::from_rgb(13, 18, 20),
                border_color: Color32::from_rgb(64, 70, 82),
                bevel_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                bevel_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 120),
                drop_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 115),
                accent_color: Color32::from_rgb(245, 184, 46), // Warm Studio Amber
                secondary_accent: Color32::from_rgb(46, 213, 131), // Studio Emerald
                danger_color: Color32::from_rgb(225, 38, 56),
                text_primary: Color32::from_rgb(238, 241, 247),
                text_muted: Color32::from_rgb(148, 157, 173),
                vu_low: Color32::from_rgb(46, 213, 131),
                vu_mid: Color32::from_rgb(245, 184, 46),
                vu_high: Color32::from_rgb(235, 77, 65),
                vu_peak: Color32::from_rgb(255, 255, 255),
            },
            AppTheme::RedBlack => ThemePalette {
                name: "Vermelho",
                chassis_bg: Color32::from_rgb(13, 12, 16),
                panel_bg: Color32::from_rgb(20, 18, 24),
                card_bg: Color32::from_rgb(28, 24, 32),
                card_header_bg: Color32::from_rgb(19, 15, 21),
                well_bg: Color32::from_rgb(9, 8, 11),
                key_face: Color32::from_rgb(38, 31, 41),
                key_skirt: Color32::from_rgb(17, 13, 19),
                lcd_bg: Color32::from_rgb(10, 8, 11),
                border_color: Color32::from_rgb(76, 33, 43),
                bevel_highlight: Color32::from_rgba_unmultiplied(255, 215, 222, 24),
                bevel_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 145),
                drop_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 140),
                accent_color: Color32::from_rgb(255, 48, 72), // Vivid Crimson
                secondary_accent: Color32::from_rgb(255, 120, 138),
                danger_color: Color32::from_rgb(230, 26, 48),
                text_primary: Color32::from_rgb(248, 241, 243),
                text_muted: Color32::from_rgb(168, 144, 152),
                vu_low: Color32::from_rgb(185, 28, 52),
                vu_mid: Color32::from_rgb(255, 48, 72),
                vu_high: Color32::from_rgb(255, 118, 136),
                vu_peak: Color32::from_rgb(255, 255, 255),
            },
            AppTheme::FireBlack => ThemePalette {
                name: "Fogo",
                chassis_bg: Color32::from_rgb(14, 11, 10),
                panel_bg: Color32::from_rgb(22, 17, 15),
                card_bg: Color32::from_rgb(31, 24, 21),
                card_header_bg: Color32::from_rgb(21, 16, 14),
                well_bg: Color32::from_rgb(10, 7, 6),
                key_face: Color32::from_rgb(42, 33, 28),
                key_skirt: Color32::from_rgb(18, 13, 11),
                lcd_bg: Color32::from_rgb(12, 9, 8),
                border_color: Color32::from_rgb(86, 44, 24),
                bevel_highlight: Color32::from_rgba_unmultiplied(255, 232, 205, 24),
                bevel_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 145),
                drop_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 140),
                accent_color: Color32::from_rgb(255, 104, 32), // Ember Orange
                secondary_accent: Color32::from_rgb(255, 184, 20), // Flame Gold
                danger_color: Color32::from_rgb(225, 42, 34),
                text_primary: Color32::from_rgb(255, 246, 238),
                text_muted: Color32::from_rgb(186, 156, 138),
                vu_low: Color32::from_rgb(180, 32, 14),
                vu_mid: Color32::from_rgb(255, 86, 20),
                vu_high: Color32::from_rgb(255, 184, 20),
                vu_peak: Color32::from_rgb(255, 244, 128),
            },
        }
    }

    pub fn apply_to_egui(self, ctx: &egui::Context) {
        let p = self.palette();
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = p.panel_bg;
        visuals.panel_fill = p.chassis_bg;
        visuals.extreme_bg_color = p.well_bg;
        visuals.faint_bg_color = p.card_header_bg;
        visuals.override_text_color = Some(p.text_primary);
        visuals.window_rounding = Rounding::same(8.0);
        visuals.window_stroke = Stroke::new(1.0_f32, p.border_color);
        visuals.window_shadow.color = Color32::from_rgba_unmultiplied(0, 0, 0, 145);
        visuals.popup_shadow.color = Color32::from_rgba_unmultiplied(0, 0, 0, 155);

        visuals.widgets.noninteractive.bg_fill = p.card_bg;
        visuals.widgets.noninteractive.weak_bg_fill = p.card_header_bg;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_color);
        visuals.widgets.noninteractive.rounding = Rounding::same(5.0_f32);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);

        visuals.widgets.inactive.bg_fill = p.well_bg;
        visuals.widgets.inactive.weak_bg_fill = p.card_bg;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_color);
        visuals.widgets.inactive.rounding = Rounding::same(5.0_f32);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);

        visuals.widgets.hovered.bg_fill = brighten(p.card_bg, 14);
        visuals.widgets.hovered.weak_bg_fill = brighten(p.card_bg, 14);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_color);
        visuals.widgets.hovered.rounding = Rounding::same(5.0_f32);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);

        visuals.widgets.active.bg_fill = mix_color(p.card_bg, p.accent_color, 0.25);
        visuals.widgets.active.weak_bg_fill = mix_color(p.card_bg, p.accent_color, 0.25);
        visuals.widgets.active.bg_stroke = Stroke::new(1.25_f32, p.accent_color);
        visuals.widgets.active.rounding = Rounding::same(5.0_f32);
        visuals.widgets.active.fg_stroke = Stroke::new(1.2_f32, Color32::WHITE);

        visuals.widgets.open.bg_fill = brighten(p.card_bg, 10);
        visuals.widgets.open.weak_bg_fill = brighten(p.card_bg, 10);
        visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent_color);
        visuals.widgets.open.rounding = Rounding::same(5.0_f32);

        visuals.selection.bg_fill = mix_color(p.card_bg, p.accent_color, 0.35);
        visuals.selection.stroke = Stroke::new(1.0_f32, p.accent_color);

        ctx.set_visuals(visuals);
    }
}

pub fn brighten(c: Color32, delta: i16) -> Color32 {
    let add = |v: u8| -> u8 { (v as i16 + delta).clamp(0, 255) as u8 };
    Color32::from_rgba_unmultiplied(add(c.r()), add(c.g()), add(c.b()), c.a())
}

pub fn darken(c: Color32, delta: i16) -> Color32 {
    brighten(c, -delta)
}

pub fn mix_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}
