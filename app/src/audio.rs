use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use crossbeam_channel::{Receiver, Sender};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use symphonia::core::audio::{AudioBufferRef, Signal};
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::dsp::VoiceDspState;
use crate::keyboard::{is_unc_or_device_path, TriggerMode};

/// Hard cap on decoded frames per sample (~10 min stereo @ 48 kHz ≈ 220 MiB) to prevent OOM DoS.
const MAX_DECODED_FRAMES: usize = 48_000 * 60 * 10;
const MAX_CONSECUTIVE_RESETS: usize = 16;

#[inline]
fn sanitize_audio_sample(s: f32) -> f32 {
    if s.is_finite() {
        s.clamp(-4.0, 4.0)
    } else {
        0.0
    }
}

/// Pre-decoded stereo audio buffer cached in RAM (interleaved L, R, L, R...).
#[derive(Clone)]
pub struct SoundBuffer {
    pub name: String,
    pub path: String,
    pub sample_rate: u32,
    pub channels: u16,
    /// Interleaved 32-bit floating point audio data.
    pub data: Arc<Vec<f32>>,
    pub duration_seconds: f32,
    /// Precalculated waveform peaks for fast rendering without raw buffer iteration.
    pub peaks: Arc<Vec<f32>>,
}

impl std::fmt::Debug for SoundBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SoundBuffer")
            .field("name", &self.name)
            .field("path", &self.path)
            .field("sample_rate", &self.sample_rate)
            .field("channels", &self.channels)
            .field("duration_seconds", &self.duration_seconds)
            .field("frames", &(self.data.len() / self.channels.max(1) as usize))
            .finish()
    }
}

pub fn compute_peaks(data: &[f32], num_points: usize) -> Vec<f32> {
    let mut peaks = Vec::with_capacity(num_points);
    let total_frames = data.len() / 2;
    for i in 0..num_points {
        let f0 = i * total_frames / num_points;
        let f1 = ((i + 1) * total_frames / num_points)
            .max(f0 + 1)
            .min(total_frames);
        let mut peak = 0.0_f32;
        for f in f0..f1 {
            let l = data[f * 2].abs();
            let r = data[f * 2 + 1].abs();
            peak = peak.max(l).max(r);
        }
        peaks.push(peak);
    }
    peaks
}

impl SoundBuffer {
    /// Decode any supported audio file (WAV, MP3, FLAC, OGG) directly into interleaved 32-bit float stereo.
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let path_ref = path.as_ref();
        if let Some(p_str) = path_ref.to_str() {
            if is_unc_or_device_path(p_str) {
                return Err("Caminhos de rede UNC não são permitidos por segurança.".to_string());
            }
        }
        let file = File::open(path_ref).map_err(|e| format!("Failed to open file: {}", e))?;
        let file_name = path_ref
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Unknown".to_string());

        let mss = MediaSourceStream::new(Box::new(file), Default::default());
        let mut hint = Hint::new();
        if let Some(ext) = path_ref.extension().and_then(|s| s.to_str()) {
            hint.with_extension(ext);
        }

        let format_opts = FormatOptions::default();
        let metadata_opts = MetadataOptions::default();
        let probed = symphonia::default::get_probe()
            .format(&hint, mss, &format_opts, &metadata_opts)
            .map_err(|e| format!("Unsupported audio format: {}", e))?;

        let mut format = probed.format;
        let track = format
            .default_track()
            .ok_or_else(|| "No default audio track found in media container".to_string())?;

        let track_id = track.id;
        let sample_rate = track
            .codec_params
            .sample_rate
            .ok_or_else(|| "Missing sample rate in audio stream".to_string())?;
        if !(8_000..=384_000).contains(&sample_rate) {
            return Err(format!("Unsupported sample rate: {} Hz", sample_rate));
        }

        let decoder_opts = DecoderOptions::default();
        let mut decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &decoder_opts)
            .map_err(|e| format!("Failed to initialize audio decoder: {}", e))?;

        let mut interleaved_stereo: Vec<f32> = Vec::new();
        let mut consecutive_resets: usize = 0;

        loop {
            let packet = match format.next_packet() {
                Ok(packet) => {
                    consecutive_resets = 0;
                    packet
                }
                Err(SymphoniaError::IoError(ref err))
                    if err.kind() == std::io::ErrorKind::UnexpectedEof =>
                {
                    break;
                }
                Err(SymphoniaError::ResetRequired) => {
                    consecutive_resets += 1;
                    if consecutive_resets > MAX_CONSECUTIVE_RESETS {
                        break;
                    }
                    decoder.reset();
                    continue;
                }
                Err(_) => {
                    break;
                }
            };

            if packet.track_id() != track_id {
                continue;
            }

            match decoder.decode(&packet) {
                Ok(decoded) => {
                    let remaining_frames =
                        MAX_DECODED_FRAMES.saturating_sub(interleaved_stereo.len() / 2);
                    if remaining_frames == 0 {
                        break;
                    }
                    convert_to_stereo_f32(&decoded, &mut interleaved_stereo, remaining_frames);
                }
                Err(SymphoniaError::DecodeError(_)) => {
                    continue;
                }
                Err(_) => break,
            }
        }

        let total_frames = (interleaved_stereo.len() / 2) as f32;
        let duration_seconds = if sample_rate > 0 {
            total_frames / (sample_rate as f32)
        } else {
            0.0
        };

        let peaks = compute_peaks(&interleaved_stereo, 800);

        Ok(Self {
            name: file_name,
            path: path_ref.to_string_lossy().to_string(),
            sample_rate,
            channels: 2,
            data: Arc::new(interleaved_stereo),
            duration_seconds,
            peaks: Arc::new(peaks),
        })
    }

    /// Generates a clean synthetic demo sample (sine/triangle beep) for testing and out-of-the-box demoing.
    pub fn create_synth_beep(freq: f32, duration_sec: f32, sample_rate: u32, name: &str) -> Self {
        let total_frames = (sample_rate as f32 * duration_sec) as usize;
        let mut data = Vec::with_capacity(total_frames * 2);

        for i in 0..total_frames {
            let t = i as f32 / sample_rate as f32;
            let env = if t < 0.01 {
                t / 0.01
            } else {
                ((1.0 - (t - 0.01) / (duration_sec - 0.01)).max(0.0)).powf(2.0)
            };
            let sample = (2.0 * std::f32::consts::PI * freq * t).sin() * 0.5 * env;
            data.push(sample);
            data.push(sample);
        }

        let peaks = compute_peaks(&data, 800);

        Self {
            name: name.to_string(),
            path: format!("builtin://{}", name),
            sample_rate,
            channels: 2,
            data: Arc::new(data),
            duration_seconds: duration_sec,
            peaks: Arc::new(peaks),
        }
    }
}

/// Helper converting arbitrary decoded symphonia buffers into standard interleaved f32 stereo.
/// Guards against 0-channel frames, truncated slices, NaN/Inf samples, and runaway memory usage.
fn convert_to_stereo_f32(decoded: &AudioBufferRef, output: &mut Vec<f32>, max_frames: usize) {
    if max_frames == 0 {
        return;
    }
    macro_rules! push_stereo {
        ($buf:expr, $conv:expr) => {{
            let num_channels = $buf.spec().channels.count();
            if num_channels == 0 {
                return;
            }
            let num_frames = $buf.frames().min(max_frames);
            if num_frames == 0 {
                return;
            }
            let chan0 = $buf.chan(0);
            if num_channels == 1 {
                let n = num_frames.min(chan0.len());
                for &raw in &chan0[..n] {
                    let s = sanitize_audio_sample($conv(raw));
                    output.push(s);
                    output.push(s);
                }
            } else {
                let chan1 = $buf.chan(1);
                let n = num_frames.min(chan0.len()).min(chan1.len());
                for i in 0..n {
                    output.push(sanitize_audio_sample($conv(chan0[i])));
                    output.push(sanitize_audio_sample($conv(chan1[i])));
                }
            }
        }};
    }

    match decoded {
        AudioBufferRef::F32(buf) => push_stereo!(buf, |v: f32| v),
        AudioBufferRef::U8(buf) => push_stereo!(buf, |v: u8| (v as f32 - 128.0) / 128.0),
        AudioBufferRef::U16(buf) => push_stereo!(buf, |v: u16| (v as f32 - 32768.0) / 32768.0),
        AudioBufferRef::S16(buf) => push_stereo!(buf, |v: i16| v as f32 / 32768.0),
        AudioBufferRef::S24(buf) => push_stereo!(buf, |v: symphonia::core::sample::i24| {
            v.0 as f32 / 8_388_608.0
        }),
        AudioBufferRef::S32(buf) => push_stereo!(buf, |v: i32| v as f32 / 2_147_483_648.0),
        AudioBufferRef::F64(buf) => push_stereo!(buf, |v: f64| v as f32),
        AudioBufferRef::U24(buf) => push_stereo!(buf, |v: symphonia::core::sample::u24| {
            (v.0 as f32 - 8_388_608.0) / 8_388_608.0
        }),
        AudioBufferRef::U32(buf) => push_stereo!(buf, |v: u32| {
            (v as f32 - 2_147_483_648.0) / 2_147_483_648.0
        }),
        AudioBufferRef::S8(buf) => push_stereo!(buf, |v: i8| v as f32 / 128.0),
    }
}

/// Commands passed lock-free from the UI thread to the high-priority audio callback.
#[derive(Debug)]
pub enum AudioCommand {
    /// Play a sound buffer on a given key with specific soundboard parameters (KeyDown).
    KeyDown {
        key_id: String,
        buffer: SoundBuffer,
        volume: f32,
        pan: f32,
        pitch_semitones: f32,
        trigger_mode: TriggerMode,
        fade_in_frames: usize,
        fade_out_frames: usize,
        trim_start_sec: f32,
        trim_end_sec: Option<f32>,
        dsp_params: crate::dsp::DspParams,
    },
    /// Update DSP parameters for active voices on a key in real time.
    #[allow(dead_code)]
    UpdateKeyDsp {
        key_id: String,
        dsp: crate::dsp::DspParams,
    },
    /// Update tuning + DSP parameters for active voices on a key in real time.
    UpdateKeyLive {
        key_id: String,
        volume: f32,
        pan: f32,
        pitch_semitones: f32,
        dsp: crate::dsp::DspParams,
    },
    /// KeyUp event for releasing hold modes.
    KeyUp { key_id: String },
    /// Immediate kill for a specific key (e.g. Shift + Key).
    KillKey { key_id: String },
    /// Stop all voices for a specific key.
    #[allow(dead_code)]
    StopKey { key_id: String },
    /// Panic stop: cuts all currently playing voices instantly.
    PanicStop,
    /// Stop other voices except the given key.
    StopOthers { except_key_id: String },
    /// Update master bus volume.
    SetMasterVolume(f32),
}

/// An active playback instance of a sound buffer.
pub struct Voice {
    pub key_id: String,
    pub buffer: SoundBuffer,
    /// Fractional playback frame position (for arbitrary sample rate and pitch conversion).
    pub frame_pos: f64,
    /// Step per output frame = (source_sample_rate / output_sample_rate) * 2^(semitones / 12).
    pub pitch_ratio: f64,
    pub volume: f32,
    pub pan_l: f32,
    pub pan_r: f32,
    pub trigger_mode: TriggerMode,
    pub fade_in_frames: usize,
    pub fade_out_frames: usize,
    pub current_frame: usize,
    /// Flag indicating voice is gracefully fading out.
    pub is_releasing: bool,
    pub release_frame: usize,
    /// Non-destructive trimming start and end frame limits.
    pub start_frame: f64,
    pub end_frame: f64,
    pub is_muted: bool,
    pub is_paused: bool,
    pub mute_fade: f32,
    pub pause_fade: f32,
    pub fade_step: f32,
    pub dsp_state: crate::dsp::VoiceDspState,
    pub dsp_params: crate::dsp::DspParams,
    pub output_sample_rate: u32,
    pub in_reverb_tail: bool,
    pub tail_frames: usize,
    pub silent_tail_frames: usize,
}

impl Voice {
    /// Calculates constant-power pan coefficients.
    pub fn calc_pan(pan: f32) -> (f32, f32) {
        let safe_pan = if pan.is_finite() {
            pan.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let norm_pan = (safe_pan + 1.0) * 0.5; // [0.0, 1.0]
        let theta = norm_pan * std::f32::consts::FRAC_PI_2;
        (theta.cos(), theta.sin())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        key_id: String,
        buffer: SoundBuffer,
        volume: f32,
        pan: f32,
        pitch_semitones: f32,
        trigger_mode: TriggerMode,
        fade_in_frames: usize,
        fade_out_frames: usize,
        trim_start_sec: f32,
        trim_end_sec: Option<f32>,
        mut dsp_params: crate::dsp::DspParams,
        output_sample_rate: u32,
    ) -> Self {
        dsp_params.sanitize();
        let safe_volume = if volume.is_finite() {
            volume.clamp(0.0, 2.0)
        } else {
            1.0
        };
        let safe_pitch = if pitch_semitones.is_finite() {
            pitch_semitones.clamp(-24.0, 24.0)
        } else {
            0.0
        };
        let safe_out_sr = output_sample_rate.max(8_000);
        let safe_src_sr = buffer.sample_rate.max(8_000);

        let (pan_l, pan_r) = Self::calc_pan(pan);
        let semitone_factor = 2.0_f64.powf(safe_pitch as f64 / 12.0);
        let pitch_ratio = ((safe_src_sr as f64 / safe_out_sr as f64) * semitone_factor)
            .clamp(0.01, 16.0);

        let total_buffer_frames = (buffer.data.len() / 2) as f64;
        let safe_trim_start = if trim_start_sec.is_finite() {
            trim_start_sec.max(0.0)
        } else {
            0.0
        };
        let start_frame = ((safe_trim_start as f64) * safe_src_sr as f64)
            .clamp(0.0, (total_buffer_frames - 1.0).max(0.0));
        let end_frame = trim_end_sec
            .filter(|s| s.is_finite())
            .map(|s| {
                (s.max(0.0) as f64 * safe_src_sr as f64)
                    .clamp(start_frame + 1.0, total_buffer_frames)
            })
            .unwrap_or(total_buffer_frames);

        let fade_samples = (safe_out_sr as f32 * 0.003).max(1.0);
        let fade_step = 1.0 / fade_samples;

        Self {
            key_id,
            buffer,
            frame_pos: start_frame,
            pitch_ratio,
            volume: safe_volume,
            pan_l,
            pan_r,
            trigger_mode,
            fade_in_frames,
            fade_out_frames,
            current_frame: 0,
            is_releasing: false,
            release_frame: 0,
            start_frame,
            end_frame,
            is_muted: false,
            is_paused: false,
            mute_fade: 1.0,
            pause_fade: 1.0,
            fade_step,
            dsp_state: VoiceDspState::new(safe_out_sr),
            dsp_params,
            output_sample_rate: safe_out_sr,
            in_reverb_tail: false,
            tail_frames: 0,
            silent_tail_frames: 0,
        }
    }

    /// Renders the next stereo frame using linear interpolation. Returns None when voice finishes.
    #[inline]
    pub fn next_frame(&mut self) -> Option<(f32, f32)> {
        let data = &self.buffer.data;
        let total_frames = data.len() / 2;

        if total_frames == 0 || !self.frame_pos.is_finite() || self.frame_pos < 0.0 {
            return None;
        }

        // Micro-fade for mute
        let target_mute = if self.is_muted { 0.0 } else { 1.0 };
        if self.mute_fade < target_mute {
            self.mute_fade = (self.mute_fade + self.fade_step).min(target_mute);
        } else if self.mute_fade > target_mute {
            self.mute_fade = (self.mute_fade - self.fade_step).max(target_mute);
        }

        // Micro-fade for pause
        let target_pause = if self.is_paused { 0.0 } else { 1.0 };
        if self.pause_fade < target_pause {
            self.pause_fade = (self.pause_fade + self.fade_step).min(target_pause);
        } else if self.pause_fade > target_pause {
            self.pause_fade = (self.pause_fade - self.fade_step).max(target_pause);
        }

        let (mut l, mut r) = if self.in_reverb_tail {
            (0.0_f32, 0.0_f32)
        } else if self.frame_pos >= (self.end_frame - 1.0) {
            if self.trigger_mode == TriggerMode::Loop && !self.is_releasing {
                let loop_span = (self.end_frame - self.start_frame).max(1.0);
                let offset = (self.frame_pos - self.start_frame) % loop_span;
                self.frame_pos = self.start_frame + offset;

                let idx0 = (self.frame_pos.floor() as usize).min(total_frames - 1);
                let idx1 = (idx0 + 1).min(total_frames - 1);
                let frac = (self.frame_pos - idx0 as f64).clamp(0.0, 1.0) as f32;
                let l0 = data[idx0 * 2];
                let r0 = data[idx0 * 2 + 1];
                let l1 = data[idx1 * 2];
                let r1 = data[idx1 * 2 + 1];
                (l0 + frac * (l1 - l0), r0 + frac * (r1 - r0))
            } else if self.dsp_params.reverb_wet > 0.005 && !self.is_releasing {
                self.in_reverb_tail = true;
                (0.0_f32, 0.0_f32)
            } else {
                return None;
            }
        } else {
            let idx0 = (self.frame_pos.floor() as usize).min(total_frames - 1);
            let idx1 = (idx0 + 1).min(total_frames - 1);
            let frac = (self.frame_pos - idx0 as f64).clamp(0.0, 1.0) as f32;

            let l0 = data[idx0 * 2];
            let r0 = data[idx0 * 2 + 1];
            let l1 = data[idx1 * 2];
            let r1 = data[idx1 * 2 + 1];
            (l0 + frac * (l1 - l0), r0 + frac * (r1 - r0))
        };

        self.dsp_state.process_stereo(
            &mut l,
            &mut r,
            &self.dsp_params,
            self.output_sample_rate as f32,
        );

        if self.in_reverb_tail {
            self.tail_frames += 1;
            let max_tail_secs = match self.dsp_params.reverb_preset {
                crate::dsp::ReverbPreset::SmallRoom => 1.0_f32,
                crate::dsp::ReverbPreset::MediumHall => 1.8_f32,
                crate::dsp::ReverbPreset::LargeArena => 2.8_f32,
            };
            let max_tail_frames = (self.output_sample_rate as f32 * max_tail_secs) as usize;
            if l.abs().max(r.abs()) < 1e-4 {
                self.silent_tail_frames += 1;
            } else {
                self.silent_tail_frames = 0;
            }
            if self.tail_frames >= max_tail_frames || self.silent_tail_frames > 2048 {
                return None;
            }
        }

        let mut gain = self.volume;

        if self.fade_in_frames > 0 && self.current_frame < self.fade_in_frames {
            gain *= self.current_frame as f32 / self.fade_in_frames as f32;
        }

        if self.is_releasing {
            let effective_fade = if self.fade_out_frames > 0 {
                self.fade_out_frames
            } else {
                ((self.output_sample_rate as f32) * 0.003).max(1.0) as usize
            };
            let release_progress = self.release_frame as f32 / effective_fade as f32;
            if release_progress >= 1.0 {
                return None;
            }
            gain *= 1.0 - release_progress;
            self.release_frame += 1;
        }

        let final_gain = gain * self.mute_fade * self.pause_fade;

        if !self.in_reverb_tail && !(self.is_paused && self.pause_fade <= 0.0001) {
            self.current_frame += 1;
            self.frame_pos += self.pitch_ratio;
        }

        Some((l * final_gain * self.pan_l, r * final_gain * self.pan_r))
    }

    pub fn start_release(&mut self) {
        self.is_releasing = true;
    }
}

/// Real-time multi-voice mixer and soft-knee saturation bus.
pub struct Mixer {
    pub voices: Vec<Voice>,
    pub master_volume: f32,
    pub command_rx: Receiver<AudioCommand>,
    pub output_sample_rate: u32,
    pub playheads: Arc<RwLock<HashMap<String, f32>>>,
}

impl Mixer {
    pub fn new(
        command_rx: Receiver<AudioCommand>,
        output_sample_rate: u32,
        playheads: Arc<RwLock<HashMap<String, f32>>>,
    ) -> Self {
        Self {
            voices: Vec::with_capacity(128),
            master_volume: 1.0,
            command_rx,
            output_sample_rate,
            playheads,
        }
    }

    pub fn process_commands(&mut self) {
        while let Ok(cmd) = self.command_rx.try_recv() {
            match cmd {
                AudioCommand::KeyDown {
                    key_id,
                    buffer,
                    volume,
                    pan,
                    pitch_semitones,
                    trigger_mode,
                    fade_in_frames,
                    fade_out_frames,
                    trim_start_sec,
                    trim_end_sec,
                    dsp_params,
                } => {
                    match trigger_mode {
                        TriggerMode::Restart => {
                            for v in self.voices.iter_mut() {
                                if v.key_id == key_id && !v.is_releasing {
                                    v.start_release();
                                }
                            }
                        }
                        TriggerMode::Kill | TriggerMode::ToggleStop => {
                            let mut has_active = false;
                            for v in self.voices.iter_mut() {
                                if v.key_id == key_id && !v.is_releasing {
                                    v.start_release();
                                    has_active = true;
                                }
                            }
                            if has_active {
                                continue;
                            }
                        }
                        TriggerMode::Fade => {
                            let mut has_active = false;
                            for v in self.voices.iter_mut() {
                                if v.key_id == key_id && !v.is_releasing {
                                    v.start_release();
                                    has_active = true;
                                }
                            }
                            if has_active {
                                continue;
                            }
                        }
                        TriggerMode::Mute => {
                            let mut toggled = false;
                            for v in self.voices.iter_mut() {
                                if v.key_id == key_id && !v.is_releasing {
                                    v.is_muted = !v.is_muted;
                                    toggled = true;
                                }
                            }
                            if toggled {
                                continue;
                            }
                        }
                        TriggerMode::Pause => {
                            let mut toggled = false;
                            for v in self.voices.iter_mut() {
                                if v.key_id == key_id && !v.is_releasing {
                                    v.is_paused = !v.is_paused;
                                    toggled = true;
                                }
                            }
                            if toggled {
                                continue;
                            }
                        }
                        TriggerMode::MuteHold => {
                            let mut unmuted_existing = false;
                            for v in self.voices.iter_mut() {
                                if v.key_id == key_id && !v.is_releasing && v.is_muted {
                                    v.is_muted = false;
                                    unmuted_existing = true;
                                }
                            }
                            if unmuted_existing {
                                continue;
                            }
                        }
                        TriggerMode::PauseHold => {
                            let mut resumed_existing = false;
                            for v in self.voices.iter_mut() {
                                if v.key_id == key_id && !v.is_releasing && v.is_paused {
                                    v.is_paused = false;
                                    resumed_existing = true;
                                }
                            }
                            if resumed_existing {
                                continue;
                            }
                        }
                        _ => {}
                    }

                    let voice = Voice::new(
                        key_id,
                        buffer,
                        volume,
                        pan,
                        pitch_semitones,
                        trigger_mode,
                        fade_in_frames,
                        fade_out_frames,
                        trim_start_sec,
                        trim_end_sec,
                        dsp_params,
                        self.output_sample_rate,
                    );
                    self.voices.push(voice);
                }
                AudioCommand::UpdateKeyDsp { key_id, dsp } => {
                    for v in self.voices.iter_mut() {
                        if v.key_id == key_id {
                            v.dsp_params = dsp;
                        }
                    }
                }
                AudioCommand::UpdateKeyLive {
                    key_id,
                    volume,
                    pan,
                    pitch_semitones,
                    mut dsp,
                } => {
                    dsp.sanitize();
                    let safe_vol = if volume.is_finite() {
                        volume.clamp(0.0, 2.0)
                    } else {
                        1.0
                    };
                    let safe_pitch = if pitch_semitones.is_finite() {
                        pitch_semitones.clamp(-24.0, 24.0)
                    } else {
                        0.0
                    };
                    let (pan_l, pan_r) = Voice::calc_pan(pan);
                    let semitone_factor = 2.0_f64.powf(safe_pitch as f64 / 12.0);
                    for v in self.voices.iter_mut() {
                        if v.key_id == key_id {
                            v.volume = safe_vol;
                            v.pan_l = pan_l;
                            v.pan_r = pan_r;
                            v.pitch_ratio = ((v.buffer.sample_rate.max(8_000) as f64
                                / v.output_sample_rate.max(8_000) as f64)
                                * semitone_factor)
                                .clamp(0.01, 16.0);
                            v.dsp_params = dsp;
                        }
                    }
                }
                AudioCommand::KeyUp { key_id } => {
                    for v in self.voices.iter_mut() {
                        if v.key_id == key_id && !v.is_releasing {
                            match v.trigger_mode {
                                TriggerMode::KillHold | TriggerMode::FadeHold => {
                                    v.start_release();
                                }
                                TriggerMode::MuteHold => {
                                    v.is_muted = true;
                                }
                                TriggerMode::PauseHold => {
                                    v.is_paused = true;
                                }
                                _ => {}
                            }
                        }
                    }
                }
                AudioCommand::KillKey { key_id } => {
                    for v in self.voices.iter_mut() {
                        if v.key_id == key_id {
                            v.start_release();
                        }
                    }
                }
                AudioCommand::StopKey { key_id } => {
                    for v in self.voices.iter_mut() {
                        if v.key_id == key_id {
                            v.start_release();
                        }
                    }
                }
                AudioCommand::PanicStop => {
                    self.voices.clear();
                }
                AudioCommand::StopOthers { except_key_id } => {
                    for v in self.voices.iter_mut() {
                        if v.key_id != except_key_id && !v.is_releasing {
                            v.start_release();
                        }
                    }
                }
                AudioCommand::SetMasterVolume(vol) => {
                    self.master_volume = vol.max(0.0);
                }
            }
        }
    }

    pub fn render_block(&mut self, output: &mut [f32]) -> (f32, f32) {
        self.process_commands();

        let num_frames = output.len() / 2;
        let mut peak_l = 0.0_f32;
        let mut peak_r = 0.0_f32;

        for frame_idx in 0..num_frames {
            let mut sum_l = 0.0_f32;
            let mut sum_r = 0.0_f32;

            let mut i = 0;
            while i < self.voices.len() {
                if let Some((l, r)) = self.voices[i].next_frame() {
                    sum_l += l;
                    sum_r += r;
                    i += 1;
                } else {
                    self.voices.swap_remove(i);
                }
            }

            let mut out_l = sum_l * self.master_volume;
            let mut out_r = sum_r * self.master_volume;

            out_l = soft_saturate(out_l);
            out_r = soft_saturate(out_r);

            output[frame_idx * 2] = out_l;
            output[frame_idx * 2 + 1] = out_r;

            peak_l = peak_l.max(out_l.abs());
            peak_r = peak_r.max(out_r.abs());
        }

        if let Some(mut ph) = self.playheads.try_write() {
            ph.clear();
            for v in &self.voices {
                if v.buffer.sample_rate > 0 {
                    let sec = (v.frame_pos / v.buffer.sample_rate as f64) as f32;
                    ph.insert(v.key_id.clone(), sec);
                }
            }
        }

        (peak_l, peak_r)
    }
}

#[inline]
pub fn soft_saturate(x: f32) -> f32 {
    if x <= -3.0 {
        -1.0
    } else if x >= 3.0 {
        1.0
    } else {
        x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
    }
}

pub struct AtomicF32 {
    storage: AtomicU32,
}

impl AtomicF32 {
    pub fn new(val: f32) -> Self {
        Self {
            storage: AtomicU32::new(val.to_bits()),
        }
    }

    pub fn set(&self, val: f32) {
        self.storage.store(val.to_bits(), Ordering::Relaxed);
    }

    pub fn get(&self) -> f32 {
        f32::from_bits(self.storage.load(Ordering::Relaxed))
    }
}

pub struct AudioEngine {
    pub command_tx: Sender<AudioCommand>,
    pub sample_rate: u32,
    pub peak_l: Arc<AtomicF32>,
    pub peak_r: Arc<AtomicF32>,
    pub active_voice_count: Arc<AtomicU32>,
    pub _stream: Option<Stream>,
    #[allow(dead_code)]
    pub is_available: bool,
    pub loaded_samples: Arc<RwLock<HashMap<String, SoundBuffer>>>,
    pub playheads: Arc<RwLock<HashMap<String, f32>>>,
}

impl AudioEngine {
    pub fn new() -> Self {
        let (command_tx, command_rx) = crossbeam_channel::unbounded::<AudioCommand>();
        let peak_l = Arc::new(AtomicF32::new(0.0));
        let peak_r = Arc::new(AtomicF32::new(0.0));
        let active_voice_count = Arc::new(AtomicU32::new(0));
        let loaded_samples = Arc::new(RwLock::new(HashMap::new()));
        let playheads = Arc::new(RwLock::new(HashMap::new()));

        {
            let mut map = loaded_samples.write();
            let notes = [
                ("C4", 261.63),
                ("D4", 293.66),
                ("E4", 329.63),
                ("F4", 349.23),
                ("G4", 392.00),
                ("A4", 440.00),
                ("B4", 493.88),
                ("C5", 523.25),
            ];
            for (name, freq) in notes {
                let buf = SoundBuffer::create_synth_beep(freq, 0.45, 44100, name);
                map.insert(format!("builtin://{}", name), buf);
            }
        }

        let host = cpal::default_host();
        let device = host.default_output_device();

        let mut stream = None;
        let mut sample_rate = 44100;
        let mut is_available = false;

        if let Some(dev) = device {
            if let Ok(default_config) = dev.default_output_config() {
                sample_rate = default_config.sample_rate().0;
                let config = StreamConfig {
                    channels: 2,
                    sample_rate: cpal::SampleRate(sample_rate),
                    buffer_size: cpal::BufferSize::Default,
                };

                let mut mixer = Mixer::new(command_rx, sample_rate, Arc::clone(&playheads));
                let p_l = Arc::clone(&peak_l);
                let p_r = Arc::clone(&peak_r);
                let v_cnt = Arc::clone(&active_voice_count);

                let err_fn = |err| eprintln!("Audio stream error: {}", err);

                let res = match default_config.sample_format() {
                    SampleFormat::F32 => dev.build_output_stream(
                        &config,
                        move |data: &mut [f32], _| {
                            let (pl, pr) = mixer.render_block(data);
                            p_l.set(pl);
                            p_r.set(pr);
                            v_cnt.store(mixer.voices.len() as u32, Ordering::Relaxed);
                        },
                        err_fn,
                        None,
                    ),
                    _ => dev.build_output_stream(
                        &config,
                        move |data: &mut [f32], _| {
                            let (pl, pr) = mixer.render_block(data);
                            p_l.set(pl);
                            p_r.set(pr);
                            v_cnt.store(mixer.voices.len() as u32, Ordering::Relaxed);
                        },
                        err_fn,
                        None,
                    ),
                };

                if let Ok(s) = res {
                    if s.play().is_ok() {
                        stream = Some(s);
                        is_available = true;
                    }
                }
            }
        }

        Self {
            command_tx,
            sample_rate,
            peak_l,
            peak_r,
            active_voice_count,
            _stream: stream,
            is_available,
            loaded_samples,
            playheads,
        }
    }

    pub fn get_playhead_seconds(&self, key_id: &str) -> Option<f32> {
        self.playheads.read().get(key_id).copied()
    }

    pub fn stop_others(&self, except_key_id: &str) {
        let _ = self.command_tx.send(AudioCommand::StopOthers {
            except_key_id: except_key_id.to_string(),
        });
    }

    pub fn key_down(&self, key_id: &str, config: &crate::keyboard::KeyConfig, exclusive: bool) {
        if exclusive && config.trigger_mode != TriggerMode::Sustain {
            self.stop_others(key_id);
        }

        if let Some(ref path) = config.sample_path {
            let buffer_opt = {
                let map = self.loaded_samples.read();
                map.get(path).cloned()
            };

            let buffer = match buffer_opt {
                Some(b) => b,
                None => {
                    if let Ok(b) = SoundBuffer::load_from_file(path) {
                        let mut map = self.loaded_samples.write();
                        map.insert(path.clone(), b.clone());
                        b
                    } else {
                        return;
                    }
                }
            };

            let safe_fade_in_ms = if config.fade_in_ms.is_finite() {
                config.fade_in_ms.clamp(0.0, 5000.0)
            } else {
                0.0
            };
            let safe_fade_out_ms = if config.fade_out_ms.is_finite() {
                config.fade_out_ms.clamp(0.0, 5000.0)
            } else {
                20.0
            };
            let fade_in_frames =
                ((safe_fade_in_ms / 1000.0) * self.sample_rate as f32) as usize;
            let fade_out_frames =
                ((safe_fade_out_ms / 1000.0) * self.sample_rate as f32) as usize;

            let _ = self.command_tx.send(AudioCommand::KeyDown {
                key_id: key_id.to_string(),
                buffer,
                volume: config.volume,
                pan: config.pan,
                pitch_semitones: config.pitch_semitones,
                trigger_mode: config.trigger_mode,
                fade_in_frames,
                fade_out_frames,
                trim_start_sec: config.trim_start_sec,
                trim_end_sec: config.trim_end_sec,
                dsp_params: config.dsp,
            });
        }
    }

    #[allow(dead_code)]
    pub fn update_key_dsp(&self, key_id: &str, dsp: &crate::dsp::DspParams) {
        let _ = self.command_tx.send(AudioCommand::UpdateKeyDsp {
            key_id: key_id.to_string(),
            dsp: *dsp,
        });
    }

    pub fn update_key_live(&self, key_id: &str, cfg: &crate::keyboard::KeyConfig) {
        let _ = self.command_tx.send(AudioCommand::UpdateKeyLive {
            key_id: key_id.to_string(),
            volume: cfg.volume,
            pan: cfg.pan,
            pitch_semitones: cfg.pitch_semitones,
            dsp: cfg.dsp,
        });
    }

    pub fn key_up(&self, key_id: &str) {
        let _ = self.command_tx.send(AudioCommand::KeyUp {
            key_id: key_id.to_string(),
        });
    }

    pub fn kill_key(&self, key_id: &str) {
        let _ = self.command_tx.send(AudioCommand::KillKey {
            key_id: key_id.to_string(),
        });
    }

    pub fn trigger_key(&self, key_id: &str, config: &crate::keyboard::KeyConfig, exclusive: bool) {
        self.key_down(key_id, config, exclusive);
    }

    pub fn panic_stop(&self) {
        let _ = self.command_tx.send(AudioCommand::PanicStop);
    }

    pub fn set_master_volume(&self, vol: f32) {
        let safe_vol = if vol.is_finite() {
            vol.clamp(0.0, 2.0)
        } else {
            1.0
        };
        let _ = self.command_tx.send(AudioCommand::SetMasterVolume(safe_vol));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use symphonia::core::audio::{AudioBuffer, Channels, SignalSpec};

    #[test]
    fn test_convert_to_stereo_handles_zero_channels_and_nan() {
        // Unused / 0-channel buffer must not panic
        let empty_buf = AudioBuffer::<f32>::unused();
        let mut out = Vec::new();
        convert_to_stereo_f32(&AudioBufferRef::F32(std::borrow::Cow::Owned(empty_buf)), &mut out, 64);
        assert!(out.is_empty());

        // Mono buffer containing NaN and Infinity must be sanitized to finite samples
        let mono_spec = SignalSpec::new(44100, Channels::FRONT_LEFT);
        let mut mono_buf = AudioBuffer::<f32>::new(4, mono_spec);
        mono_buf.render_reserved(Some(4));
        let ch = mono_buf.chan_mut(0);
        ch[0] = 0.5;
        ch[1] = f32::NAN;
        ch[2] = f32::INFINITY;
        ch[3] = f32::NEG_INFINITY;

        convert_to_stereo_f32(&AudioBufferRef::F32(std::borrow::Cow::Owned(mono_buf)), &mut out, 2);
        assert_eq!(out.len(), 4, "max_frames cap must stop at 2 stereo frames (4 samples)");
        assert!(out.iter().all(|s| s.is_finite()));
        assert!((out[0] - 0.5).abs() < 1e-6);
        assert_eq!(out[2], 0.0, "NaN sample must be sanitized to 0.0");
    }

    #[test]
    fn test_voice_extreme_params_never_panic_or_produce_nan() {
        let buf = SoundBuffer::create_synth_beep(440.0, 0.05, 44100, "test");
        let mut voice = Voice::new(
            "Q".to_string(),
            buf,
            f32::NAN,
            f32::INFINITY,
            20_000.0, // Previously produced f64::INFINITY pitch_ratio -> OOB panic
            TriggerMode::Restart,
            0,
            0,
            -99.0,
            Some(f32::NAN),
            crate::dsp::DspParams::default(),
            48000,
        );
        let mut rendered = 0usize;
        while let Some((l, r)) = voice.next_frame() {
            assert!(l.is_finite() && r.is_finite());
            rendered += 1;
            if rendered > 50_000 {
                panic!("Voice failed to terminate cleanly");
            }
        }
        assert!(rendered > 0);
    }

    #[test]
    fn test_soundbuffer_rejects_unc_path() {
        let res = SoundBuffer::load_from_file(r"\\attacker-host\share\audio.wav");
        assert!(res.is_err());
    }
}
