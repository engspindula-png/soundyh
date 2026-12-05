mod audio;
mod dsp;
mod keyboard;
mod neon;
mod sidebar;
mod theme;
mod ui;
mod updater;
mod waveform;
mod widgets;

use std::env;
use std::path::PathBuf;
use ui::SoundboardApp;

fn main() -> Result<(), eframe::Error> {
    let args: Vec<String> = env::args().collect();

    // Check for headless screenshot generation flag
    let mut screenshot_target: Option<PathBuf> = None;
    let mut profile_target: Option<PathBuf> = None;

    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            screenshot_target = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--profile" && i + 1 < args.len() {
            profile_target = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else {
            i += 1;
        }
    }

    let mut app = SoundboardApp::new();

    if let Some(prof_path) = profile_target {
        if let Ok(loaded) = keyboard::KeymapProfile::load_from_file(&prof_path) {
            app.profile = loaded;
            println!("Loaded keymap profile from {:?}", prof_path);
        }
    }

    // If headless screenshot is requested, generate an image representing the app state and exit
    if let Some(ss_path) = screenshot_target {
        println!("Generating headless UI snapshot to {:?}", ss_path);
        generate_headless_snapshot(&app, &ss_path);
        println!("Screenshot successfully saved to {:?}.", ss_path);
        return Ok(());
    }

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_maximized(true)
        .with_inner_size([1280.0, 720.0])
        .with_min_inner_size([440.0, 280.0])
        .with_title("Soundyh - Zero-Latency Live Keyboard Sampler");

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native("Soundyh", native_options, Box::new(|_cc| Box::new(app)))
}

fn load_window_icon() -> Option<eframe::egui::IconData> {
    const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(ICON_PNG).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(eframe::egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

/// Renders a clean 2D representation of the application state into a PNG file
/// without needing an active display server or X11/Wayland context.
fn generate_headless_snapshot(app: &SoundboardApp, path: &PathBuf) {
    let width = 1120;
    let height = 780;
    let mut img = image::RgbImage::new(width, height);

    // Fill background with Industrial Matte Gray (#505050)
    for pixel in img.pixels_mut() {
        *pixel = image::Rgb([80, 80, 80]);
    }

    // Draw header bar area (#3a3a3a)
    for y in 0..50 {
        for x in 0..width {
            img.put_pixel(x, y, image::Rgb([58, 58, 58]));
        }
    }

    // Draw VU Meter area
    let vu_y = 28;
    let vu_w = 80;
    let vu_h = 7;
    let l_fill = 50; // Simulated demo level
    let r_fill = 44;

    // Left channel VU
    for x in 0..vu_w {
        for dy in 0..vu_h {
            let px = width - 180 + x;
            let py = vu_y + dy;
            if x < l_fill {
                img.put_pixel(px, py, image::Rgb([34, 197, 94]));
            } else {
                img.put_pixel(px, py, image::Rgb([30, 30, 30]));
            }
        }
    }

    // Right channel VU
    for x in 0..vu_w {
        for dy in 0..vu_h {
            let px = width - 90 + x;
            let py = vu_y + dy;
            if x < r_fill {
                img.put_pixel(px, py, image::Rgb([34, 197, 94]));
            } else {
                img.put_pixel(px, py, image::Rgb([30, 30, 30]));
            }
        }
    }

    // Keyboard chassis (#3e3e3e)
    let unit_size = 66;
    let key_margin = 2;
    let kbd_total_width = (15.4 * unit_size as f32) as u32;
    let kbd_x_start = if width > kbd_total_width {
        (width - kbd_total_width) / 2
    } else {
        30
    };
    let kbd_y_start = 65;

    let mut cur_y = kbd_y_start;
    for row in &app.layout.rows {
        let mut cur_x = kbd_x_start;
        for key in &row.keys {
            let kw = (key.width_units * unit_size as f32) as u32 - (key_margin * 2);
            let kh = unit_size - (key_margin * 2);

            let config = app.profile.keys.get(&key.id);
            let has_sample = config.is_some_and(|c| c.sample_path.is_some());
            let is_selected = app.selected_key_id.as_deref() == Some(&key.id);

            let color = if has_sample {
                if let Some(cfg) = config {
                    match cfg.color {
                        keyboard::KeyColor::Sky => image::Rgb([14, 165, 233]),
                        keyboard::KeyColor::Cyan => image::Rgb([6, 182, 212]),
                        keyboard::KeyColor::Emerald => image::Rgb([16, 185, 129]),
                        keyboard::KeyColor::Green => image::Rgb([34, 197, 94]),
                        keyboard::KeyColor::Gold => image::Rgb([234, 179, 8]),
                        keyboard::KeyColor::Orange => image::Rgb([249, 115, 22]),
                        keyboard::KeyColor::Rose => image::Rgb([244, 63, 94]),
                        keyboard::KeyColor::Violet => image::Rgb([168, 85, 247]),
                        keyboard::KeyColor::Slate => image::Rgb([74, 74, 74]),
                    }
                } else {
                    image::Rgb([74, 74, 74])
                }
            } else {
                image::Rgb([74, 74, 74]) // Inactive #4a4a4a
            };

            for dy in 0..kh {
                for dx in 0..kw {
                    let px = (cur_x + key_margin) + dx;
                    let py = (cur_y + key_margin) + dy;
                    if px < width && py < height {
                        // Key border outline (White if selected, #666666 otherwise)
                        let is_border = dx == 0 || dx == kw - 1 || dy == 0 || dy == kh - 1;
                        if is_border {
                            if is_selected {
                                img.put_pixel(px, py, image::Rgb([255, 255, 255]));
                            } else {
                                img.put_pixel(px, py, image::Rgb([102, 102, 102]));
                            }
                        } else {
                            img.put_pixel(px, py, color);
                        }
                    }
                }
            }

            cur_x += (key.width_units * unit_size as f32) as u32;
        }
        cur_y += unit_size;
    }

    // Selected key strip (#383838)
    let strip_y = cur_y + 12;
    for y in strip_y..(strip_y + 36) {
        for x in 20..(width - 20) {
            img.put_pixel(x, y, image::Rgb([56, 56, 56]));
        }
    }

    // Rack Inspector panel area (#585858)
    let insp_y = strip_y + 42;
    for y in insp_y..(insp_y + 100) {
        for x in 20..(width - 20) {
            img.put_pixel(x, y, image::Rgb([88, 88, 88]));
        }
    }

    // Bottom Waveform display (#18221e)
    let wave_y = insp_y + 106;
    for y in wave_y..(height - 14) {
        for x in 20..(width - 20) {
            let center_w_y = wave_y + 38;
            if y == center_w_y {
                img.put_pixel(x, y, image::Rgb([42, 62, 54])); // Center line
            } else {
                img.put_pixel(x, y, image::Rgb([24, 34, 30]));
            }
        }
    }

    // Save image to disk
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = img.save(path);
}
