use crate::audio::SoundBuffer;
use crate::keyboard::KeyConfig;
use crate::theme::{with_alpha, ThemePalette};
use crate::widgets::{draw_recessed_well, pro_button, ButtonVariant, StudioIcon};
use eframe::egui::{self, Color32, CursorIcon, Pos2, Rect, Rounding, Stroke, Vec2};
use std::path::Path;

const START_COLOR: Color32 = Color32::from_rgb(34, 211, 238); // Cyan
const END_COLOR: Color32 = Color32::from_rgb(249, 115, 22); // Orange
const MIN_TRIM_SPAN_SEC: f32 = 0.01;
const HANDLE_GRAB_PX: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Handle {
    Start,
    End,
}

pub fn format_time(sec: f32) -> String {
    let total_ms = (sec.max(0.0) * 1000.0) as u32;
    let ms = total_ms % 1000;
    let total_secs = total_ms / 1000;
    let s = total_secs % 60;
    let m = (total_secs / 60) % 60;
    let h = total_secs / 3600;
    if h > 0 {
        format!("{}:{:02}:{:02}.{:03}", h, m, s, ms)
    } else {
        format!("{}:{:02}.{:03}", m, s, ms)
    }
}

/// Returns the effective `(start, end)` trim range in seconds, clamped to the buffer duration.
pub fn effective_trim(config: &KeyConfig, duration: f32) -> (f32, f32) {
    let start = config.trim_start_sec.clamp(0.0, duration);
    let end = config
        .trim_end_sec
        .unwrap_or(duration)
        .clamp(0.0, duration)
        .max(start);
    (start, end)
}

/// Peak absolute sample value inside the trim range (both channels).
pub fn peak_in_range(buf: &SoundBuffer, start_sec: f32, end_sec: f32) -> f32 {
    let (s, e) = frame_range(buf, start_sec, end_sec);
    if s >= e {
        return 0.0;
    }
    buf.data[s * 2..e * 2]
        .iter()
        .fold(0.0_f32, |acc, v| acc.max(v.abs()))
}

/// Writes the trimmed segment `[start_sec, end_sec]` atomically as a 32-bit float stereo WAV file
/// (writes to a temporary sibling file, finalizes, then atomically replaces the destination path).
pub fn export_trimmed_wav(
    buf: &SoundBuffer,
    start_sec: f32,
    end_sec: f32,
    out_path: &Path,
) -> Result<usize, String> {
    let (s, e) = frame_range(buf, start_sec, end_sec);
    let total = buf.data.len() / 2;
    let s = s.min(total);
    let e = e.min(total).max(s);
    if e <= s {
        return Err("Trim range is empty".to_string());
    }

    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: buf.sample_rate.max(8_000),
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let tmp_name = format!(
        ".{}.soundyh_tmp_{}.wav",
        out_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("export"),
        std::process::id()
    );
    let tmp_path = match out_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(tmp_name),
        _ => std::path::PathBuf::from(tmp_name),
    };

    let write_res: Result<(), String> = (|| {
        let mut writer = hound::WavWriter::create(&tmp_path, spec)
            .map_err(|e| format!("Failed to create temporary WAV file: {}", e))?;
        for &sample in &buf.data[s * 2..e * 2] {
            let safe = if sample.is_finite() { sample } else { 0.0 };
            writer
                .write_sample(safe)
                .map_err(|e| format!("Failed to write WAV sample: {}", e))?;
        }
        writer
            .finalize()
            .map_err(|e| format!("Failed to finalize WAV file: {}", e))?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err);
    }

    if let Err(err) = std::fs::rename(&tmp_path, out_path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(format!("Failed to finalize destination WAV file: {}", err));
    }

    Ok(e - s)
}

/// Converts a seconds range into a clamped `[start_frame, end_frame)` range of the buffer.
pub fn frame_range(buf: &SoundBuffer, start_sec: f32, end_sec: f32) -> (usize, usize) {
    let total = buf.data.len() / 2;
    let sr = buf.sample_rate as f32;
    let s = ((start_sec.max(0.0) * sr) as usize).min(total);
    let e = ((end_sec.max(0.0) * sr) as usize).min(total).max(s);
    (s, e)
}

/// Draws the recessed studio oscilloscope waveform editor with zoom, trim handles, and vector actions.
#[allow(clippy::too_many_arguments)]
pub fn render_waveform_editor(
    ui: &mut egui::Ui,
    buffer: Option<&SoundBuffer>,
    config: Option<&mut KeyConfig>,
    playhead_sec: Option<f32>,
    on_normalize: &mut bool,
    on_export_wav: &mut bool,
    desired_height: f32,
    palette: &ThemePalette,
) {
    let height = desired_height.clamp(82.0, 150.0);
    let size = Vec2::new(ui.available_width(), height);
    let (rect, outer_resp) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter_at(rect);

    let wave_color = palette.secondary_accent;
    let wave_dim = with_alpha(palette.secondary_accent, 75);

    // Recessed oscilloscope glass bezel
    draw_recessed_well(
        &painter,
        rect,
        6.0,
        palette.lcd_bg,
        palette.border_color,
        palette,
    );

    // Subtle studio grid inside oscilloscope
    let grid_col = with_alpha(palette.secondary_accent, 18);
    for i in 1..4 {
        let y = rect.min.y + (rect.height() * i as f32 / 4.0);
        painter.line_segment(
            [Pos2::new(rect.min.x + 2.0, y), Pos2::new(rect.max.x - 2.0, y)],
            Stroke::new(1.0_f32, grid_col),
        );
    }
    for i in 1..8 {
        let x = rect.min.x + (rect.width() * i as f32 / 8.0);
        painter.line_segment(
            [Pos2::new(x, rect.min.y + 2.0), Pos2::new(x, rect.max.y - 2.0)],
            Stroke::new(1.0_f32, grid_col),
        );
    }

    let (buf, cfg) = match (buffer, config) {
        (Some(b), Some(c)) if !b.peaks.is_empty() && b.sample_rate > 0 => (b, c),
        _ => {
            // Subtle center baseline
            let cy = rect.center().y;
            painter.line_segment(
                [Pos2::new(rect.min.x + 12.0, cy), Pos2::new(rect.max.x - 12.0, cy)],
                Stroke::new(1.0_f32, with_alpha(palette.secondary_accent, 38)),
            );
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "— NENHUM SAMPLE DE ÁUDIO ATRIBUÍDO —",
                egui::FontId::monospace(10.5),
                with_alpha(palette.text_muted, 145),
            );
            return;
        }
    };

    let duration = buf.duration_seconds.max(0.001);

    // Zoom and scroll state stored in egui context data
    let zoom_id = outer_resp.id.with("zoom");
    let scroll_id = outer_resp.id.with("scroll");
    let mut zoom: f32 = ui
        .ctx()
        .data_mut(|d| *d.get_persisted_mut_or_default(zoom_id));
    if zoom < 1.0 {
        zoom = 1.0;
    }
    let mut scroll: f32 = ui
        .ctx()
        .data_mut(|d| *d.get_persisted_mut_or_default(scroll_id));
    scroll = scroll.clamp(0.0, 1.0);

    // Mouse wheel zoom
    if outer_resp.hovered() {
        let scroll_delta = ui.input(|i| i.raw_scroll_delta.y);
        if scroll_delta != 0.0 {
            if scroll_delta > 0.0 {
                zoom = (zoom * 1.15).min(32.0);
            } else {
                zoom = (zoom / 1.15).max(1.0);
            }
            ui.ctx().data_mut(|d| d.insert_persisted(zoom_id, zoom));
        }
    }

    let visible_duration = duration / zoom;
    let max_scroll_sec = (duration - visible_duration).max(0.0);
    let start_view_sec = scroll * max_scroll_sec;
    let end_view_sec = (start_view_sec + visible_duration).min(duration);

    let footer_h = if zoom > 1.0 { 38.0 } else { 26.0 };
    let header_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 2.0, rect.min.y + 2.0),
        Pos2::new(rect.max.x - 2.0, rect.min.y + 22.0),
    );
    let wave_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 8.0, rect.min.y + 24.0),
        Pos2::new(rect.max.x - 8.0, (rect.max.y - footer_h - 2.0).max(rect.min.y + 38.0)),
    );
    let footer_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 6.0, rect.max.y - footer_h),
        Pos2::new(rect.max.x - 6.0, rect.max.y - 2.0),
    );

    // Subtle header bar tint
    painter.rect_filled(
        header_rect,
        Rounding {
            nw: 4.5,
            ne: 4.5,
            sw: 0.0,
            se: 0.0,
        },
        Color32::from_rgba_unmultiplied(0, 0, 0, 75),
    );

    let mid_y = wave_rect.center().y;
    painter.line_segment(
        [
            Pos2::new(wave_rect.min.x, mid_y),
            Pos2::new(wave_rect.max.x, mid_y),
        ],
        Stroke::new(1.0_f32, with_alpha(wave_color, 55)),
    );

    let width = wave_rect.width().max(1.0);
    let sec_to_x = |sec: f32| {
        let norm = (sec - start_view_sec) / visible_duration.max(0.001);
        wave_rect.min.x + norm * width
    };
    let x_to_sec = |x: f32| {
        let norm = ((x - wave_rect.min.x) / width).clamp(0.0, 1.0);
        start_view_sec + norm * visible_duration
    };

    // Interactive drag/double-click ONLY on wave_rect (never steals clicks from header/footer buttons!)
    let response = ui.interact(
        wave_rect,
        outer_resp.id.with("wave_interact"),
        egui::Sense::click_and_drag(),
    );

    // --- Handle interaction ---
    let (mut trim_start, mut trim_end) = effective_trim(cfg, duration);
    let drag_id = response.id.with("trim_handle");

    if let Some(pos) = response.hover_pos() {
        if wave_rect.expand(6.0).contains(pos) {
            let near_start = (pos.x - sec_to_x(trim_start)).abs() <= HANDLE_GRAB_PX;
            let near_end = (pos.x - sec_to_x(trim_end)).abs() <= HANDLE_GRAB_PX;
            if near_start || near_end {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
            }
        }
    }

    if response.drag_started() {
        if let Some(pos) = response.interact_pointer_pos() {
            let d_start = (pos.x - sec_to_x(trim_start)).abs();
            let d_end = (pos.x - sec_to_x(trim_end)).abs();
            let handle = if d_start <= d_end {
                Handle::Start
            } else {
                Handle::End
            };
            ui.ctx().data_mut(|d| d.insert_temp(drag_id, handle));
        }
    }

    if response.dragged() {
        let handle = ui.ctx().data(|d| d.get_temp::<Handle>(drag_id));
        if let (Some(handle), Some(pos)) = (handle, response.interact_pointer_pos()) {
            let sec = x_to_sec(pos.x);
            match handle {
                Handle::Start => {
                    trim_start = sec.min(trim_end - MIN_TRIM_SPAN_SEC).max(0.0);
                    cfg.trim_start_sec = trim_start;
                }
                Handle::End => {
                    trim_end = sec.max(trim_start + MIN_TRIM_SPAN_SEC).min(duration);
                    cfg.trim_end_sec = if (duration - trim_end) < 0.001 {
                        None
                    } else {
                        Some(trim_end)
                    };
                }
            }
        }
    }

    if response.double_clicked() {
        cfg.trim_start_sec = 0.0;
        cfg.trim_end_sec = None;
        trim_start = 0.0;
        trim_end = duration;
        zoom = 1.0;
        scroll = 0.0;
        ui.ctx().data_mut(|d| {
            d.insert_persisted(zoom_id, zoom);
            d.insert_persisted(scroll_id, scroll);
        });
    }

    // --- Waveform Rendering from Cached Peaks ---
    let columns = width as usize;
    let half_h = wave_rect.height() * 0.45;
    let peaks = &buf.peaks;
    let peaks_len = peaks.len() as f32;

    for col in 0..columns {
        let x = wave_rect.min.x + col as f32 + 0.5;
        let sec = x_to_sec(x);
        let peak_idx = ((sec / duration) * peaks_len).clamp(0.0, peaks_len - 1.0) as usize;
        let peak = peaks[peak_idx];
        let amp = (peak.min(1.0) * half_h).max(0.5);
        let color = if sec >= trim_start && sec <= trim_end {
            wave_color
        } else {
            wave_dim
        };
        painter.line_segment(
            [Pos2::new(x, mid_y - amp), Pos2::new(x, mid_y + amp)],
            Stroke::new(1.0_f32, color),
        );
    }

    // --- Darken trimmed-out regions ---
    let x_start = sec_to_x(trim_start);
    let x_end = sec_to_x(trim_end);
    let shade = Color32::from_black_alpha(140);
    if x_start > wave_rect.min.x {
        painter.rect_filled(
            Rect::from_min_max(
                wave_rect.min,
                Pos2::new(
                    x_start.clamp(wave_rect.min.x, wave_rect.max.x),
                    wave_rect.max.y,
                ),
            ),
            Rounding::ZERO,
            shade,
        );
    }
    if x_end < wave_rect.max.x {
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(
                    x_end.clamp(wave_rect.min.x, wave_rect.max.x),
                    wave_rect.min.y,
                ),
                wave_rect.max,
            ),
            Rounding::ZERO,
            shade,
        );
    }

    // --- Handles ---
    draw_handle(&painter, wave_rect, x_start, START_COLOR, "S");
    draw_handle(&painter, wave_rect, x_end, END_COLOR, "E");

    // --- Live playhead with subtle glow ---
    if let Some(ph) = playhead_sec {
        if ph >= start_view_sec && ph <= end_view_sec {
            let x = sec_to_x(ph);
            painter.line_segment(
                [Pos2::new(x, wave_rect.min.y), Pos2::new(x, wave_rect.max.y)],
                Stroke::new(4.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 55)),
            );
            painter.line_segment(
                [Pos2::new(x, wave_rect.min.y), Pos2::new(x, wave_rect.max.y)],
                Stroke::new(1.5_f32, Color32::WHITE),
            );
        }
    }

    // --- Top Header (File info & Zoom controls) ---
    ui.allocate_ui_at_rect(header_rect, |ui| {
        ui.horizontal_centered(|ui| {
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(format!(
                    "WAVE: {}  •  {:.2}s  •  {} Hz",
                    buf.name, duration, buf.sample_rate
                ))
                .size(10.0)
                .strong()
                .color(wave_color),
            );

            let right_w = 138.0;
            let spacer = (ui.available_width() - right_w).max(4.0);
            ui.add_space(spacer);

            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(
                egui::RichText::new(format!("{:.1}x", zoom))
                    .size(9.5)
                    .monospace()
                    .color(palette.text_muted),
            );
            if pro_button(ui, 22.0, 17.0, "+", StudioIcon::None, ButtonVariant::Ghost, palette)
                .clicked()
            {
                zoom = (zoom * 1.5).min(32.0);
                ui.ctx().data_mut(|d| d.insert_persisted(zoom_id, zoom));
            }
            if pro_button(ui, 22.0, 17.0, "-", StudioIcon::None, ButtonVariant::Ghost, palette)
                .clicked()
            {
                zoom = (zoom / 1.5).max(1.0);
                ui.ctx().data_mut(|d| d.insert_persisted(zoom_id, zoom));
            }
            if pro_button(ui, 28.0, 17.0, "1:1", StudioIcon::None, ButtonVariant::Ghost, palette)
                .clicked()
            {
                zoom = 1.0;
                scroll = 0.0;
                ui.ctx().data_mut(|d| {
                    d.insert_persisted(zoom_id, zoom);
                    d.insert_persisted(scroll_id, scroll);
                });
            }
        });
    });

    // --- Footer & Crisp Vector Action Buttons (Zero Emojis) ---
    ui.allocate_ui_at_rect(footer_rect, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(
                    egui::RichText::new(format!(
                        "Início: {}   |   Fim: {}   (Dur: {})",
                        format_time(trim_start),
                        format_time(trim_end),
                        format_time(trim_end - trim_start)
                    ))
                    .size(9.5)
                    .monospace()
                    .color(palette.text_muted),
                );

                let actions_w = 246.0;
                let spacer = (ui.available_width() - actions_w).max(4.0);
                ui.add_space(spacer);

                if pro_button(
                    ui,
                    56.0,
                    20.0,
                    "Reset",
                    StudioIcon::Reset,
                    ButtonVariant::Ghost,
                    palette,
                )
                .clicked()
                {
                    cfg.trim_start_sec = 0.0;
                    cfg.trim_end_sec = None;
                    zoom = 1.0;
                    scroll = 0.0;
                    ui.ctx().data_mut(|d| {
                        d.insert_persisted(zoom_id, zoom);
                        d.insert_persisted(scroll_id, scroll);
                    });
                }

                if pro_button(
                    ui,
                    82.0,
                    20.0,
                    "Normalizar",
                    StudioIcon::Bolt,
                    ButtonVariant::Normal,
                    palette,
                )
                .clicked()
                {
                    *on_normalize = true;
                }

                if pro_button(
                    ui,
                    96.0,
                    20.0,
                    "Exportar WAV",
                    StudioIcon::Export,
                    ButtonVariant::Accent,
                    palette,
                )
                .clicked()
                {
                    *on_export_wav = true;
                }
            });

            if zoom > 1.0 {
                ui.add_space(1.0);
                let mut s = scroll;
                if ui
                    .add(egui::Slider::new(&mut s, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    scroll = s;
                    ui.ctx().data_mut(|d| d.insert_persisted(scroll_id, scroll));
                }
            }
        });
    });
}

fn draw_handle(painter: &egui::Painter, inner: Rect, x: f32, color: Color32, label: &str) {
    if x < inner.min.x || x > inner.max.x {
        return;
    }
    painter.line_segment(
        [
            Pos2::new(x, inner.min.y - 2.0),
            Pos2::new(x, inner.max.y + 2.0),
        ],
        Stroke::new(3.5_f32, with_alpha(color, 50)),
    );
    painter.line_segment(
        [
            Pos2::new(x, inner.min.y - 2.0),
            Pos2::new(x, inner.max.y + 2.0),
        ],
        Stroke::new(1.8_f32, color),
    );
    let tab = Rect::from_center_size(Pos2::new(x, inner.min.y - 5.0), Vec2::new(12.0, 10.0));
    painter.rect_filled(tab, Rounding::same(2.0), color);
    painter.text(
        tab.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(8.0),
        Color32::BLACK,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_trimmed_wav_atomic_create_and_overwrite() {
        let buf = SoundBuffer::create_synth_beep(440.0, 0.1, 44100, "beep");
        let out_path = std::env::temp_dir().join(format!(
            "soundyh_atomic_export_{}.wav",
            std::process::id()
        ));

        // 1. Create fresh file atomically
        let frames1 = export_trimmed_wav(&buf, 0.0, 0.05, &out_path).expect("initial wav export");
        assert!(frames1 > 0);
        assert!(out_path.exists());

        // 2. Overwrite existing file atomically
        let frames2 = export_trimmed_wav(&buf, 0.01, 0.08, &out_path).expect("overwrite wav export");
        assert!(frames2 > frames1);

        let reader = hound::WavReader::open(&out_path).expect("valid exported wav");
        assert_eq!(reader.spec().channels, 2);
        assert_eq!(reader.spec().sample_rate, 44100);
        drop(reader);
        let _ = std::fs::remove_file(&out_path);
    }
}
