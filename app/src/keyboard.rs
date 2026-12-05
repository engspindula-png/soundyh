use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Read;

pub const MAX_PROFILE_JSON_BYTES: u64 = 2 * 1024 * 1024; // 2 MiB hard cap for profile JSON
pub const MAX_PROFILE_KEYS: usize = 256;

/// Returns true if a path targets a Windows UNC network share (`\\server\share`), forward-slash
/// network path (`//server/share`), or Windows device namespace (`\\.\`, `\\?\`).
pub fn is_unc_or_device_path(path: &str) -> bool {
    let trimmed = path.trim();
    trimmed.starts_with(r"\\") || trimmed.starts_with("//")
}

/// Trigger modes for assigned samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TriggerMode {
    #[default]
    #[serde(alias = "Overlap")]
    Sustain,
    #[serde(alias = "Restart")]
    Restart,
    Kill,
    KillHold,
    Fade,
    FadeHold,
    Mute,
    MuteHold,
    Pause,
    PauseHold,
    #[serde(alias = "Loop")]
    Loop,
    #[serde(alias = "ToggleStop")]
    ToggleStop,
}

impl TriggerMode {
    #[allow(dead_code)]
    pub fn label(&self) -> &'static str {
        match self {
            TriggerMode::Sustain => "Sustain",
            TriggerMode::Restart => "Restart",
            TriggerMode::Kill => "Kill",
            TriggerMode::KillHold => "Kill / Hold",
            TriggerMode::Fade => "Fade",
            TriggerMode::FadeHold => "Fade / Hold",
            TriggerMode::Mute => "Mute",
            TriggerMode::MuteHold => "Mute / Hold",
            TriggerMode::Pause => "Pause",
            TriggerMode::PauseHold => "Pause / Hold",
            TriggerMode::Loop => "Loop",
            TriggerMode::ToggleStop => "Toggle / Stop",
        }
    }

    #[allow(dead_code)]
    pub fn description(&self) -> &'static str {
        match self {
            TriggerMode::Sustain => {
                "Pressionar toca; pressionar de novo inicia em novo canal (sobrepõe/polifonia)."
            }
            TriggerMode::Restart => "Pressionar toca; pressionar de novo reinicia no mesmo canal.",
            TriggerMode::Kill => "Pressionar toca; pressionar de novo para imediatamente.",
            TriggerMode::KillHold => {
                "Pressionar e segurar toca; soltar a tecla para imediatamente."
            }
            TriggerMode::Fade => {
                "Pressionar toca com fade-in; pressionar de novo faz fade-out até parar."
            }
            TriggerMode::FadeHold => {
                "Pressionar e segurar toca com fade-in; soltar a tecla faz fade-out."
            }
            TriggerMode::Mute => {
                "Pressionar toca; pressionar de novo alterna mute/desmute sem perder tempo."
            }
            TriggerMode::MuteHold => {
                "Pressionar e segurar toca/desmuta; soltar a tecla muta (áudio continua mudo)."
            }
            TriggerMode::Pause => {
                "Pressionar toca; pressionar de novo pausa/retoma do ponto exato."
            }
            TriggerMode::PauseHold => "Pressionar e segurar toca/retoma; soltar a tecla pausa.",
            TriggerMode::Loop => "Loop contínuo até ser interrompido.",
            TriggerMode::ToggleStop => "Alterna reprodução e parada.",
        }
    }

    #[allow(dead_code)]
    pub fn all() -> &'static [TriggerMode] {
        &[
            TriggerMode::Sustain,
            TriggerMode::Restart,
            TriggerMode::Kill,
            TriggerMode::KillHold,
            TriggerMode::Fade,
            TriggerMode::FadeHold,
            TriggerMode::Mute,
            TriggerMode::MuteHold,
            TriggerMode::Pause,
            TriggerMode::PauseHold,
            TriggerMode::Loop,
        ]
    }
}

/// Color preset for a key on the virtual keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum KeyColor {
    #[default]
    Slate,
    Sky,
    Cyan,
    Emerald,
    Green,
    Gold,
    Orange,
    Rose,
    Violet,
}

impl KeyColor {
    pub fn to_resting_color(self) -> egui::Color32 {
        match self {
            KeyColor::Slate => egui::Color32::from_rgb(74, 74, 74), // #4a4a4a Matte Graphite
            KeyColor::Sky => egui::Color32::from_rgb(14, 165, 233),
            KeyColor::Cyan => egui::Color32::from_rgb(6, 182, 212),
            KeyColor::Emerald => egui::Color32::from_rgb(16, 185, 129),
            KeyColor::Green => egui::Color32::from_rgb(34, 197, 94),
            KeyColor::Gold => egui::Color32::from_rgb(234, 179, 8),
            KeyColor::Orange => egui::Color32::from_rgb(249, 115, 22),
            KeyColor::Rose => egui::Color32::from_rgb(244, 63, 94),
            KeyColor::Violet => egui::Color32::from_rgb(168, 85, 247),
        }
    }

    pub fn to_active_color(self) -> egui::Color32 {
        match self {
            KeyColor::Slate => egui::Color32::from_rgb(110, 110, 110), // #6e6e6e
            KeyColor::Sky => egui::Color32::from_rgb(56, 189, 248),
            KeyColor::Cyan => egui::Color32::from_rgb(34, 211, 238),
            KeyColor::Emerald => egui::Color32::from_rgb(52, 211, 153),
            KeyColor::Green => egui::Color32::from_rgb(74, 222, 128),
            KeyColor::Gold => egui::Color32::from_rgb(250, 204, 21),
            KeyColor::Orange => egui::Color32::from_rgb(251, 146, 60),
            KeyColor::Rose => egui::Color32::from_rgb(251, 113, 133),
            KeyColor::Violet => egui::Color32::from_rgb(192, 132, 252),
        }
    }

    #[allow(dead_code)]
    pub fn to_egui_color(self) -> egui::Color32 {
        self.to_resting_color()
    }

    #[allow(dead_code)]
    pub fn active_color(self) -> egui::Color32 {
        self.to_active_color()
    }

    #[allow(dead_code)]
    pub fn all() -> &'static [KeyColor] {
        &[
            KeyColor::Slate,
            KeyColor::Sky,
            KeyColor::Cyan,
            KeyColor::Emerald,
            KeyColor::Green,
            KeyColor::Gold,
            KeyColor::Orange,
            KeyColor::Rose,
            KeyColor::Violet,
        ]
    }
}

/// Settings and sample binding for an individual key.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyConfig {
    pub key_code: String,
    pub sample_path: Option<String>,
    pub sample_name: Option<String>,
    pub volume: f32,          // 0.0 to 2.0 (default 1.0)
    pub pan: f32,             // -1.0 (Left) to 1.0 (Right), default 0.0
    pub pitch_semitones: f32, // -24.0 to +24.0 semitones, default 0.0
    pub trigger_mode: TriggerMode,
    pub fade_in_ms: f32,  // 0.0 to 5000.0 ms
    pub fade_out_ms: f32, // 0.0 to 5000.0 ms
    pub color: KeyColor,
    #[serde(default)]
    pub trim_start_sec: f32,
    #[serde(default)]
    pub trim_end_sec: Option<f32>,
    #[serde(default)]
    pub dsp: crate::dsp::DspParams,
}

impl Default for KeyConfig {
    fn default() -> Self {
        Self {
            key_code: String::new(),
            sample_path: None,
            sample_name: None,
            volume: 1.0,
            pan: 0.0,
            pitch_semitones: 0.0,
            trigger_mode: TriggerMode::Restart,
            fade_in_ms: 0.0,
            fade_out_ms: 20.0, // Clean 20ms release to avoid clicks
            color: KeyColor::Slate,
            trim_start_sec: 0.0,
            trim_end_sec: None,
            dsp: crate::dsp::DspParams::default(),
        }
    }
}

impl KeyConfig {
    pub fn reset_audio_and_fx(&mut self) {
        self.sample_path = None;
        self.sample_name = None;
        self.volume = 1.0;
        self.pan = 0.0;
        self.pitch_semitones = 0.0;
        self.fade_in_ms = 0.0;
        self.fade_out_ms = 20.0;
        self.trim_start_sec = 0.0;
        self.trim_end_sec = None;
        self.dsp = crate::dsp::DspParams::default();
    }

    pub fn reset_fx_only(&mut self) {
        self.volume = 1.0;
        self.pan = 0.0;
        self.pitch_semitones = 0.0;
        self.trigger_mode = TriggerMode::Restart;
        self.fade_in_ms = 0.0;
        self.fade_out_ms = 20.0;
        self.trim_start_sec = 0.0;
        self.trim_end_sec = None;
        self.dsp = crate::dsp::DspParams::default();
    }

    /// Clamps every numeric parameter to safe finite audio bounds and strips unsafe UNC paths.
    pub fn sanitize(&mut self) {
        let clamp_finite = |v: f32, lo: f32, hi: f32, def: f32| -> f32 {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                def
            }
        };

        self.volume = clamp_finite(self.volume, 0.0, 2.0, 1.0);
        self.pan = clamp_finite(self.pan, -1.0, 1.0, 0.0);
        self.pitch_semitones = clamp_finite(self.pitch_semitones, -24.0, 24.0, 0.0);
        self.fade_in_ms = clamp_finite(self.fade_in_ms, 0.0, 5000.0, 0.0);
        self.fade_out_ms = clamp_finite(self.fade_out_ms, 0.0, 5000.0, 20.0);
        self.trim_start_sec = clamp_finite(self.trim_start_sec, 0.0, 86_400.0, 0.0);
        self.trim_end_sec = self
            .trim_end_sec
            .filter(|&end| end.is_finite() && end > self.trim_start_sec && end <= 86_400.0);
        self.dsp.sanitize();

        if let Some(ref path) = self.sample_path {
            if is_unc_or_device_path(path) {
                self.sample_path = None;
                self.sample_name = None;
            }
        }
    }
}

/// Definition of a single physical/graphical key on the keyboard map.
#[derive(Debug, Clone)]
pub struct KeyDef {
    pub id: String,
    pub display_label: String,
    #[allow(dead_code)]
    pub label: String,
    #[allow(dead_code)]
    pub sublabel: Option<String>,
    pub width_units: f32, // 1.0 is standard square key (e.g. Backspace is 2.0)
    pub egui_key: Option<egui::Key>,
}

impl KeyDef {
    pub fn new(
        id: &str,
        label: &str,
        sublabel: Option<&str>,
        width_units: f32,
        egui_key: Option<egui::Key>,
    ) -> Self {
        Self {
            id: id.to_string(),
            display_label: label.to_string(),
            label: label.to_string(),
            sublabel: sublabel.map(|s| s.to_string()),
            width_units,
            egui_key,
        }
    }
}

/// A single row of keys on the visual keyboard layout.
#[derive(Debug, Clone)]
pub struct KeyboardRow {
    pub keys: Vec<KeyDef>,
}

/// The complete visual keyboard layout consisting of multiple key rows.
#[derive(Debug, Clone)]
pub struct KeyboardLayout {
    pub rows: Vec<KeyboardRow>,
}

impl KeyboardLayout {
    pub fn default_full() -> Self {
        let rows = get_standard_qwerty_rows()
            .into_iter()
            .map(|keys| KeyboardRow { keys })
            .collect();
        Self { rows }
    }
}

/// Profile that saves/loads key mappings to a JSON file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeymapProfile {
    pub name: String,
    pub master_volume: f32,
    pub keys: HashMap<String, KeyConfig>,
    #[serde(default)]
    pub quick_pads: HashMap<String, KeyConfig>,
}

impl Default for KeymapProfile {
    fn default() -> Self {
        Self {
            name: "Default Profile".to_string(),
            master_volume: 1.0,
            keys: HashMap::new(),
            quick_pads: HashMap::new(),
        }
    }
}

impl KeymapProfile {
    pub fn new_default() -> Self {
        Self::default()
    }

    pub fn get_or_create_key(&mut self, key_id: &str) -> &mut KeyConfig {
        self.keys
            .entry(key_id.to_string())
            .or_insert_with(|| KeyConfig {
                key_code: key_id.to_string(),
                ..Default::default()
            })
    }

    #[allow(dead_code)]
    pub fn get_or_create_quick_pad(&mut self, pad_id: &str) -> &mut KeyConfig {
        self.quick_pads
            .entry(pad_id.to_string())
            .or_insert_with(|| KeyConfig {
                key_code: pad_id.to_string(),
                color: KeyColor::Cyan,
                ..Default::default()
            })
    }

    /// Sanitizes all profile values after deserialization to guard against malformed/extreme JSON.
    pub fn sanitize(&mut self) {
        self.master_volume = if self.master_volume.is_finite() {
            self.master_volume.clamp(0.0, 2.0)
        } else {
            1.0
        };

        if self.keys.len() > MAX_PROFILE_KEYS {
            let keep: HashMap<String, KeyConfig> = self
                .keys
                .drain()
                .take(MAX_PROFILE_KEYS)
                .collect();
            self.keys = keep;
        }
        if self.quick_pads.len() > MAX_PROFILE_KEYS {
            let keep: HashMap<String, KeyConfig> = self
                .quick_pads
                .drain()
                .take(MAX_PROFILE_KEYS)
                .collect();
            self.quick_pads = keep;
        }

        for cfg in self.keys.values_mut() {
            cfg.sanitize();
        }
        for cfg in self.quick_pads.values_mut() {
            cfg.sanitize();
        }
    }

    pub fn load_from_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self, String> {
        let path_ref = path.as_ref();
        if let Some(p_str) = path_ref.to_str() {
            if is_unc_or_device_path(p_str) {
                return Err("Caminhos de rede UNC não são permitidos por segurança.".to_string());
            }
        }

        let file = std::fs::File::open(path_ref)
            .map_err(|e| format!("Failed to open file: {}", e))?;
        if let Ok(meta) = file.metadata() {
            if meta.len() > MAX_PROFILE_JSON_BYTES {
                return Err(format!(
                    "Arquivo de perfil excede o limite de {} MiB.",
                    MAX_PROFILE_JSON_BYTES / (1024 * 1024)
                ));
            }
        }

        let mut buf = Vec::new();
        std::io::BufReader::new(file)
            .take(MAX_PROFILE_JSON_BYTES + 1)
            .read_to_end(&mut buf)
            .map_err(|e| format!("Failed to read profile file: {}", e))?;
        if buf.len() as u64 > MAX_PROFILE_JSON_BYTES {
            return Err("Arquivo de perfil excede o limite máximo de 2 MiB.".to_string());
        }

        let mut profile: Self = serde_json::from_slice(&buf)
            .map_err(|e| format!("Failed to parse profile JSON: {}", e))?;
        profile.sanitize();
        Ok(profile)
    }

    pub fn save_to_file<P: AsRef<std::path::Path>>(&self, path: P) -> Result<(), String> {
        let file = std::fs::File::create(path.as_ref())
            .map_err(|e| format!("Failed to create file: {}", e))?;
        let writer = std::io::BufWriter::new(file);
        serde_json::to_writer_pretty(writer, self)
            .map_err(|e| format!("Failed to serialize profile: {}", e))?;
        Ok(())
    }
}

/// Helper returning the complete physical layout of a 70+ key full QWERTY keyboard.
pub fn get_standard_qwerty_rows() -> Vec<Vec<KeyDef>> {
    vec![
        // Row 1: Function keys & Esc
        vec![
            KeyDef::new("Escape", "ESC", Some("Panic"), 1.0, Some(egui::Key::Escape)),
            KeyDef::new("F1", "F1", None, 1.0, Some(egui::Key::F1)),
            KeyDef::new("F2", "F2", None, 1.0, Some(egui::Key::F2)),
            KeyDef::new("F3", "F3", None, 1.0, Some(egui::Key::F3)),
            KeyDef::new("F4", "F4", None, 1.0, Some(egui::Key::F4)),
            KeyDef::new("F5", "F5", None, 1.0, Some(egui::Key::F5)),
            KeyDef::new("F6", "F6", None, 1.0, Some(egui::Key::F6)),
            KeyDef::new("F7", "F7", None, 1.0, Some(egui::Key::F7)),
            KeyDef::new("F8", "F8", None, 1.0, Some(egui::Key::F8)),
            KeyDef::new("F9", "F9", None, 1.0, Some(egui::Key::F9)),
            KeyDef::new("F10", "F10", None, 1.0, Some(egui::Key::F10)),
            KeyDef::new("F11", "F11", None, 1.0, Some(egui::Key::F11)),
            KeyDef::new("F12", "F12", None, 1.0, Some(egui::Key::F12)),
        ],
        // Row 2: Numbers & Symbols
        vec![
            KeyDef::new("Backquote", "`", Some("~"), 1.0, None),
            KeyDef::new("Num1", "1", Some("!"), 1.0, Some(egui::Key::Num1)),
            KeyDef::new("Num2", "2", Some("@"), 1.0, Some(egui::Key::Num2)),
            KeyDef::new("Num3", "3", Some("#"), 1.0, Some(egui::Key::Num3)),
            KeyDef::new("Num4", "4", Some("$"), 1.0, Some(egui::Key::Num4)),
            KeyDef::new("Num5", "5", Some("%"), 1.0, Some(egui::Key::Num5)),
            KeyDef::new("Num6", "6", Some("^"), 1.0, Some(egui::Key::Num6)),
            KeyDef::new("Num7", "7", Some("&"), 1.0, Some(egui::Key::Num7)),
            KeyDef::new("Num8", "8", Some("*"), 1.0, Some(egui::Key::Num8)),
            KeyDef::new("Num9", "9", Some("("), 1.0, Some(egui::Key::Num9)),
            KeyDef::new("Num0", "0", Some(")"), 1.0, Some(egui::Key::Num0)),
            KeyDef::new("Minus", "-", Some("_"), 1.0, None),
            KeyDef::new("Equals", "=", Some("+"), 1.0, None),
            KeyDef::new("Backspace", "Back", None, 2.0, Some(egui::Key::Backspace)),
        ],
        // Row 3: QWERTY Row
        vec![
            KeyDef::new("Tab", "Tab", None, 1.5, Some(egui::Key::Tab)),
            KeyDef::new("Q", "Q", None, 1.0, Some(egui::Key::Q)),
            KeyDef::new("W", "W", None, 1.0, Some(egui::Key::W)),
            KeyDef::new("E", "E", None, 1.0, Some(egui::Key::E)),
            KeyDef::new("R", "R", None, 1.0, Some(egui::Key::R)),
            KeyDef::new("T", "T", None, 1.0, Some(egui::Key::T)),
            KeyDef::new("Y", "Y", None, 1.0, Some(egui::Key::Y)),
            KeyDef::new("U", "U", None, 1.0, Some(egui::Key::U)),
            KeyDef::new("I", "I", None, 1.0, Some(egui::Key::I)),
            KeyDef::new("O", "O", None, 1.0, Some(egui::Key::O)),
            KeyDef::new("P", "P", None, 1.0, Some(egui::Key::P)),
            KeyDef::new("BracketLeft", "[", Some("{"), 1.0, None),
            KeyDef::new("BracketRight", "]", Some("}"), 1.0, None),
            KeyDef::new("Backslash", "\\", Some("|"), 1.5, None),
        ],
        // Row 4: ASDF Row
        vec![
            KeyDef::new("CapsLock", "Caps", None, 1.75, None),
            KeyDef::new("A", "A", None, 1.0, Some(egui::Key::A)),
            KeyDef::new("S", "S", None, 1.0, Some(egui::Key::S)),
            KeyDef::new("D", "D", None, 1.0, Some(egui::Key::D)),
            KeyDef::new("F", "F", None, 1.0, Some(egui::Key::F)),
            KeyDef::new("G", "G", None, 1.0, Some(egui::Key::G)),
            KeyDef::new("H", "H", None, 1.0, Some(egui::Key::H)),
            KeyDef::new("J", "J", None, 1.0, Some(egui::Key::J)),
            KeyDef::new("K", "K", None, 1.0, Some(egui::Key::K)),
            KeyDef::new("L", "L", None, 1.0, Some(egui::Key::L)),
            KeyDef::new("Semicolon", ";", Some(":"), 1.0, None),
            KeyDef::new("Quote", "'", Some("\""), 1.0, None),
            KeyDef::new("Enter", "Enter", None, 2.25, Some(egui::Key::Enter)),
        ],
        // Row 5: ZXCV Row
        vec![
            KeyDef::new("ShiftLeft", "Shift", None, 2.25, None),
            KeyDef::new("Z", "Z", None, 1.0, Some(egui::Key::Z)),
            KeyDef::new("X", "X", None, 1.0, Some(egui::Key::X)),
            KeyDef::new("C", "C", None, 1.0, Some(egui::Key::C)),
            KeyDef::new("V", "V", None, 1.0, Some(egui::Key::V)),
            KeyDef::new("B", "B", None, 1.0, Some(egui::Key::B)),
            KeyDef::new("N", "N", None, 1.0, Some(egui::Key::N)),
            KeyDef::new("M", "M", None, 1.0, Some(egui::Key::M)),
            KeyDef::new("Comma", ",", Some("<"), 1.0, None),
            KeyDef::new("Period", ".", Some(">"), 1.0, None),
            KeyDef::new("Slash", "/", Some("?"), 1.0, None),
            KeyDef::new("ShiftRight", "Shift", None, 2.75, None),
        ],
        // Row 6: Bottom Row (Arrows & Space)
        vec![
            KeyDef::new("Space", "Space", None, 6.0, Some(egui::Key::Space)),
            KeyDef::new(
                "ArrowLeft",
                "◄",
                Some("Left"),
                1.0,
                Some(egui::Key::ArrowLeft),
            ),
            KeyDef::new(
                "ArrowDown",
                "▼",
                Some("Down"),
                1.0,
                Some(egui::Key::ArrowDown),
            ),
            KeyDef::new(
                "ArrowRight",
                "►",
                Some("Right"),
                1.0,
                Some(egui::Key::ArrowRight),
            ),
            KeyDef::new("ArrowUp", "▲", Some("Up"), 1.0, Some(egui::Key::ArrowUp)),
        ],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profile_sanitize_clamps_extreme_values_and_blocks_unc() {
        let mut prof = KeymapProfile {
            master_volume: f32::INFINITY,
            ..Default::default()
        };
        let mut key = KeyConfig {
            volume: 1e38,
            pan: f32::NAN,
            pitch_semitones: 20_000.0,
            fade_in_ms: -500.0,
            fade_out_ms: 999_999.0,
            trim_start_sec: -10.0,
            trim_end_sec: Some(f32::NAN),
            sample_path: Some(r"\\attacker-host\share\leak.wav".to_string()),
            sample_name: Some("leak".to_string()),
            ..Default::default()
        };
        key.dsp.eq_low = 999.0;
        key.dsp.ring_mod_freq = 1e9;
        key.dsp.reverb_wet = f32::NEG_INFINITY;
        prof.keys.insert("Q".to_string(), key);

        let key2 = KeyConfig {
            sample_path: Some("//evil.local/share/clip.mp3".to_string()),
            ..Default::default()
        };
        prof.keys.insert("W".to_string(), key2);

        prof.sanitize();

        assert!((prof.master_volume - 1.0).abs() < 1e-6);
        let q = &prof.keys["Q"];
        assert!((q.volume - 2.0).abs() < 1e-6);
        assert!((q.pan - 0.0).abs() < 1e-6);
        assert!((q.pitch_semitones - 24.0).abs() < 1e-6);
        assert!((q.fade_in_ms - 0.0).abs() < 1e-6);
        assert!((q.fade_out_ms - 5000.0).abs() < 1e-6);
        assert!((q.trim_start_sec - 0.0).abs() < 1e-6);
        assert!(q.trim_end_sec.is_none());
        assert!(q.sample_path.is_none(), "UNC sample_path must be stripped");
        assert!(q.sample_name.is_none());
        assert!((q.dsp.eq_low - 12.0).abs() < 1e-6);
        assert!((q.dsp.ring_mod_freq - 2000.0).abs() < 1e-6);
        assert!((q.dsp.reverb_wet - 0.0).abs() < 1e-6);
        assert!(prof.keys["W"].sample_path.is_none());
    }

    #[test]
    fn test_profile_load_rejects_oversized_and_corrupted_json() {
        let tmp_dir = std::env::temp_dir();
        let big_path = tmp_dir.join(format!("soundyh_oversize_{}.json", std::process::id()));
        let bad_path = tmp_dir.join(format!("soundyh_corrupt_{}.json", std::process::id()));

        // > 2 MiB file
        let big_data = vec![b' '; (MAX_PROFILE_JSON_BYTES as usize) + 64];
        std::fs::write(&big_path, &big_data).expect("write temp big file");
        let res_big = KeymapProfile::load_from_file(&big_path);
        let _ = std::fs::remove_file(&big_path);
        assert!(res_big.is_err(), "Oversized profile JSON must be rejected");

        // Corrupted JSON
        std::fs::write(&bad_path, b"{ not valid json").expect("write temp bad file");
        let res_bad = KeymapProfile::load_from_file(&bad_path);
        let _ = std::fs::remove_file(&bad_path);
        assert!(res_bad.is_err(), "Corrupted JSON must return Err cleanly");
    }
}
