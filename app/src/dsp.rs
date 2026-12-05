use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FilterMode {
    #[default]
    Eq,
    Lowpass,
    Highpass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ReverbPreset {
    SmallRoom,
    #[default]
    MediumHall,
    LargeArena,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DspParams {
    pub filter_mode: FilterMode,
    pub eq_low: f32,           // -12.0 to +12.0 dB
    pub eq_mid: f32,           // -12.0 to +12.0 dB
    pub eq_high: f32,          // -12.0 to +12.0 dB in Eq mode, or cutoff Hz (40..18000) in LP/HP mode
    pub resonance: f32,        // 0.0 to 1.0 (Q factor in LP/HP)
    pub distortion_wet: f32,   // 0.0 to 1.0
    pub distortion_drive: f32, // 0.0 to 1.0
    pub ring_mod_wet: f32,     // 0.0 to 1.0
    pub ring_mod_freq: f32,    // 20.0 to 2000.0 Hz
    pub reverb_wet: f32,       // 0.0 to 1.0
    pub reverb_preset: ReverbPreset,
}

impl Default for DspParams {
    fn default() -> Self {
        Self {
            filter_mode: FilterMode::Eq,
            eq_low: 0.0,
            eq_mid: 0.0,
            eq_high: 0.0,
            resonance: 0.0,
            distortion_wet: 0.0,
            distortion_drive: 0.5,
            ring_mod_wet: 0.0,
            ring_mod_freq: 220.0,
            reverb_wet: 0.0,
            reverb_preset: ReverbPreset::MediumHall,
        }
    }
}

impl DspParams {
    pub fn sanitize(&mut self) {
        let clamp_finite = |v: f32, lo: f32, hi: f32, def: f32| -> f32 {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                def
            }
        };

        self.eq_low = clamp_finite(self.eq_low, -12.0, 12.0, 0.0);
        self.eq_mid = clamp_finite(self.eq_mid, -12.0, 12.0, 0.0);
        self.eq_high = match self.filter_mode {
            FilterMode::Eq => clamp_finite(self.eq_high, -12.0, 12.0, 0.0),
            FilterMode::Lowpass => clamp_finite(self.eq_high, 40.0, 18000.0, 1200.0),
            FilterMode::Highpass => clamp_finite(self.eq_high, 40.0, 18000.0, 400.0),
        };
        self.resonance = clamp_finite(self.resonance, 0.0, 1.0, 0.0);
        self.distortion_wet = clamp_finite(self.distortion_wet, 0.0, 1.0, 0.0);
        self.distortion_drive = clamp_finite(self.distortion_drive, 0.0, 1.0, 0.5);
        self.ring_mod_wet = clamp_finite(self.ring_mod_wet, 0.0, 1.0, 0.0);
        self.ring_mod_freq = clamp_finite(self.ring_mod_freq, 20.0, 2000.0, 220.0);
        self.reverb_wet = clamp_finite(self.reverb_wet, 0.0, 1.0, 0.0);
    }

    pub fn is_bypass(&self) -> bool {
        self.filter_mode == FilterMode::Eq
            && self.eq_low.abs() < 0.05
            && self.eq_mid.abs() < 0.05
            && self.eq_high.abs() < 0.05
            && self.distortion_wet < 0.005
            && self.ring_mod_wet < 0.005
            && self.reverb_wet < 0.005
    }
}

/// Biquad filter state (Direct Form I) with NaN/denormal protection.
#[derive(Default, Clone, Debug)]
pub struct BiquadState {
    pub x1: f32,
    pub x2: f32,
    pub y1: f32,
    pub y2: f32,
}

#[derive(Clone, Copy, Debug)]
struct BiquadCoeffs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl BiquadCoeffs {
    #[inline]
    fn normalize(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Self {
        let inv = if a0.abs() > 1e-12 { 1.0 / a0 } else { 1.0 };
        Self {
            b0: b0 * inv,
            b1: b1 * inv,
            b2: b2 * inv,
            a1: a1 * inv,
            a2: a2 * inv,
        }
    }

    /// Audio EQ Cookbook: Low Shelf filter.
    #[inline]
    fn low_shelf(freq: f32, sr: f32, gain_db: f32) -> Self {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq.clamp(20.0, sr * 0.45) / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * std::f32::consts::SQRT_2; // S = 1.0 (Butterworth shelf)
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }

    /// Audio EQ Cookbook: Peaking EQ filter.
    #[inline]
    fn peaking(freq: f32, sr: f32, q: f32, gain_db: f32) -> Self {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq.clamp(20.0, sr * 0.45) / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q.max(0.25));

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }

    /// Audio EQ Cookbook: High Shelf filter.
    #[inline]
    fn high_shelf(freq: f32, sr: f32, gain_db: f32) -> Self {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq.clamp(20.0, sr * 0.45) / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * std::f32::consts::SQRT_2;
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }

    /// Audio EQ Cookbook: 2nd-order Lowpass filter.
    #[inline]
    fn lowpass(freq: f32, sr: f32, q: f32) -> Self {
        let w0 = 2.0 * PI * freq.clamp(40.0, sr * 0.44) / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q.clamp(0.5, 6.0));

        let b0 = (1.0 - cos_w0) * 0.5;
        let b1 = 1.0 - cos_w0;
        let b2 = (1.0 - cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }

    /// Audio EQ Cookbook: 2nd-order Highpass filter.
    #[inline]
    fn highpass(freq: f32, sr: f32, q: f32) -> Self {
        let w0 = 2.0 * PI * freq.clamp(40.0, sr * 0.44) / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q.clamp(0.5, 6.0));

        let b0 = (1.0 + cos_w0) * 0.5;
        let b1 = -(1.0 + cos_w0);
        let b2 = (1.0 + cos_w0) * 0.5;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }
}

impl BiquadState {
    #[inline]
    fn process_coeffs(&mut self, x: f32, c: BiquadCoeffs) -> f32 {
        let mut y = c.b0 * x + c.b1 * self.x1 + c.b2 * self.x2 - c.a1 * self.y1 - c.a2 * self.y2;
        if !y.is_finite() {
            self.clear();
            return 0.0;
        }
        // Flush denormals to zero
        if y.abs() < 1e-24 {
            y = 0.0;
        }
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }

    pub fn clear(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
}

/// Lowpass-damped Freeverb comb filter (warm natural decay without metallic ringing).
#[derive(Clone, Debug)]
pub struct CombFilter {
    buffer: Vec<f32>,
    pos: usize,
    filter_store: f32,
}

impl CombFilter {
    pub fn new(size: usize) -> Self {
        Self {
            buffer: vec![0.0; size.max(1)],
            pos: 0,
            filter_store: 0.0,
        }
    }

    #[inline]
    pub fn process(&mut self, input: f32, feedback: f32, damp: f32) -> f32 {
        let idx = self.pos;
        let output = self.buffer[idx];
        self.filter_store = output * (1.0 - damp) + self.filter_store * damp;
        if self.filter_store.abs() < 1e-24 {
            self.filter_store = 0.0;
        }
        self.buffer[idx] = input + self.filter_store * feedback;
        self.pos = (idx + 1) % self.buffer.len();
        output
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0.0);
        self.pos = 0;
        self.filter_store = 0.0;
    }
}

/// Proper Schroeder allpass diffuser (`y = -g*x + d; buf[i] = x + g*d`).
#[derive(Clone, Debug)]
pub struct AllpassFilter {
    buffer: Vec<f32>,
    pos: usize,
}

impl AllpassFilter {
    pub fn new(size: usize) -> Self {
        Self {
            buffer: vec![0.0; size.max(1)],
            pos: 0,
        }
    }

    #[inline]
    pub fn process(&mut self, input: f32, gain: f32) -> f32 {
        let idx = self.pos;
        let buf_out = self.buffer[idx];
        let output = buf_out - input * gain;
        let next = input + buf_out * gain;
        self.buffer[idx] = if next.abs() < 1e-24 { 0.0 } else { next };
        self.pos = (idx + 1) % self.buffer.len();
        output
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0.0);
        self.pos = 0;
    }
}

/// Real-time voice DSP state containing 3-band EQ, LP/HP filter, ring mod oscillator, and stereo reverb.
#[derive(Clone, Debug)]
pub struct VoiceDspState {
    pub eq_low_l: BiquadState,
    pub eq_low_r: BiquadState,
    pub eq_mid_l: BiquadState,
    pub eq_mid_r: BiquadState,
    pub eq_high_l: BiquadState,
    pub eq_high_r: BiquadState,
    pub filter_l: BiquadState,
    pub filter_r: BiquadState,
    pub last_filter_mode: FilterMode,
    pub ring_mod_phase: f32,
    pub comb_l: [CombFilter; 4],
    pub comb_r: [CombFilter; 4],
    pub allpass_l: [AllpassFilter; 2],
    pub allpass_r: [AllpassFilter; 2],
}

impl VoiceDspState {
    pub fn new(sample_rate: u32) -> Self {
        let sr_scale = (sample_rate.max(8000) as f32) / 44100.0;
        // Mutually prime-ish Freeverb comb sizes with stereo spread
        let comb_sizes_l = [
            (1116.0 * sr_scale) as usize,
            (1188.0 * sr_scale) as usize,
            (1277.0 * sr_scale) as usize,
            (1356.0 * sr_scale) as usize,
        ];
        let comb_sizes_r = [
            (1139.0 * sr_scale) as usize,
            (1211.0 * sr_scale) as usize,
            (1301.0 * sr_scale) as usize,
            (1381.0 * sr_scale) as usize,
        ];
        let ap_sizes_l = [(556.0 * sr_scale) as usize, (441.0 * sr_scale) as usize];
        let ap_sizes_r = [(579.0 * sr_scale) as usize, (464.0 * sr_scale) as usize];

        Self {
            eq_low_l: BiquadState::default(),
            eq_low_r: BiquadState::default(),
            eq_mid_l: BiquadState::default(),
            eq_mid_r: BiquadState::default(),
            eq_high_l: BiquadState::default(),
            eq_high_r: BiquadState::default(),
            filter_l: BiquadState::default(),
            filter_r: BiquadState::default(),
            last_filter_mode: FilterMode::Eq,
            ring_mod_phase: 0.0,
            comb_l: [
                CombFilter::new(comb_sizes_l[0]),
                CombFilter::new(comb_sizes_l[1]),
                CombFilter::new(comb_sizes_l[2]),
                CombFilter::new(comb_sizes_l[3]),
            ],
            comb_r: [
                CombFilter::new(comb_sizes_r[0]),
                CombFilter::new(comb_sizes_r[1]),
                CombFilter::new(comb_sizes_r[2]),
                CombFilter::new(comb_sizes_r[3]),
            ],
            allpass_l: [
                AllpassFilter::new(ap_sizes_l[0]),
                AllpassFilter::new(ap_sizes_l[1]),
            ],
            allpass_r: [
                AllpassFilter::new(ap_sizes_r[0]),
                AllpassFilter::new(ap_sizes_r[1]),
            ],
        }
    }

    pub fn clear_filters(&mut self) {
        self.eq_low_l.clear();
        self.eq_low_r.clear();
        self.eq_mid_l.clear();
        self.eq_mid_r.clear();
        self.eq_high_l.clear();
        self.eq_high_r.clear();
        self.filter_l.clear();
        self.filter_r.clear();
    }

    #[allow(dead_code)]
    pub fn clear_all(&mut self) {
        self.clear_filters();
        self.ring_mod_phase = 0.0;
        for c in &mut self.comb_l {
            c.clear();
        }
        for c in &mut self.comb_r {
            c.clear();
        }
        for ap in &mut self.allpass_l {
            ap.clear();
        }
        for ap in &mut self.allpass_r {
            ap.clear();
        }
    }

    #[inline]
    pub fn process_stereo(
        &mut self,
        left: &mut f32,
        right: &mut f32,
        params: &DspParams,
        sample_rate: f32,
    ) {
        if params.is_bypass() {
            return;
        }

        let sr = sample_rate.max(8000.0);
        let mut l = *left;
        let mut r = *right;

        // Clear biquad memory smoothly when switching filter modes
        if params.filter_mode != self.last_filter_mode {
            self.clear_filters();
            self.last_filter_mode = params.filter_mode;
        }

        // 1. REAL 3-Band Biquad EQ or Resonant Lowpass / Highpass Filter
        match params.filter_mode {
            FilterMode::Eq => {
                if params.eq_low.abs() >= 0.05 {
                    let c = BiquadCoeffs::low_shelf(180.0, sr, params.eq_low.clamp(-12.0, 12.0));
                    l = self.eq_low_l.process_coeffs(l, c);
                    r = self.eq_low_r.process_coeffs(r, c);
                }
                if params.eq_mid.abs() >= 0.05 {
                    let mid_q = 1.0 + params.resonance.clamp(0.0, 1.0) * 2.5;
                    let c =
                        BiquadCoeffs::peaking(1000.0, sr, mid_q, params.eq_mid.clamp(-12.0, 12.0));
                    l = self.eq_mid_l.process_coeffs(l, c);
                    r = self.eq_mid_r.process_coeffs(r, c);
                }
                if params.eq_high.abs() >= 0.05 {
                    let c = BiquadCoeffs::high_shelf(4500.0, sr, params.eq_high.clamp(-12.0, 12.0));
                    l = self.eq_high_l.process_coeffs(l, c);
                    r = self.eq_high_r.process_coeffs(r, c);
                }
            }
            FilterMode::Lowpass => {
                // eq_high carries cutoff frequency in Hz when in LP/HP mode
                let cutoff = if params.eq_high >= 25.0 {
                    params.eq_high
                } else {
                    1200.0
                };
                let q = 0.707 + params.resonance.clamp(0.0, 1.0) * 5.0;
                let c = BiquadCoeffs::lowpass(cutoff, sr, q);
                l = self.filter_l.process_coeffs(l, c);
                r = self.filter_r.process_coeffs(r, c);
            }
            FilterMode::Highpass => {
                let cutoff = if params.eq_high >= 25.0 {
                    params.eq_high
                } else {
                    400.0
                };
                let q = 0.707 + params.resonance.clamp(0.0, 1.0) * 5.0;
                let c = BiquadCoeffs::highpass(cutoff, sr, q);
                l = self.filter_l.process_coeffs(l, c);
                r = self.filter_r.process_coeffs(r, c);
            }
        }

        // 2. Warm Overdrive / Soft-Clipping Distortion (Unity-Normalized)
        if params.distortion_wet > 0.005 {
            let wet = params.distortion_wet.clamp(0.0, 1.0);
            let drive = 1.0 + params.distortion_drive.clamp(0.0, 1.0) * 18.0;
            let norm = drive.tanh().max(0.001);
            let dist_l = (l * drive).tanh() / norm;
            let dist_r = (r * drive).tanh() / norm;
            l = l * (1.0 - wet) + dist_l * wet;
            r = r * (1.0 - wet) + dist_r * wet;
        }

        // 3. Ring Modulator (Clean Carrier Sine Sideband Modulation)
        if params.ring_mod_wet > 0.005 {
            let freq = params.ring_mod_freq.clamp(20.0, 2000.0);
            let inc = 2.0 * PI * freq / sr;
            self.ring_mod_phase = (self.ring_mod_phase + inc) % (2.0 * PI);
            let mod_signal = self.ring_mod_phase.sin();
            let wet = params.ring_mod_wet.clamp(0.0, 1.0);
            let rm_l = l * mod_signal;
            let rm_r = r * mod_signal;
            l = l * (1.0 - wet) + rm_l * wet;
            r = r * (1.0 - wet) + rm_r * wet;
        }

        // 4. Stereo Damped Freeverb / Schroeder Reverb
        if params.reverb_wet > 0.005 {
            let (feedback, damp, wet_gain) = match params.reverb_preset {
                ReverbPreset::SmallRoom => (0.68_f32, 0.45_f32, 0.55_f32),
                ReverbPreset::MediumHall => (0.82_f32, 0.30_f32, 0.65_f32),
                ReverbPreset::LargeArena => (0.90_f32, 0.20_f32, 0.72_f32),
            };
            let wet = params.reverb_wet.clamp(0.0, 1.0);

            // Balanced input gain so combs have lush headroom without clipping
            let rev_in_l = (l * 0.7 + r * 0.3) * 0.22;
            let rev_in_r = (r * 0.7 + l * 0.3) * 0.22;

            let mut sum_l = 0.0_f32;
            for c in &mut self.comb_l {
                sum_l += c.process(rev_in_l, feedback, damp);
            }
            let mut sum_r = 0.0_f32;
            for c in &mut self.comb_r {
                sum_r += c.process(rev_in_r, feedback, damp);
            }

            let mut ap_l = sum_l * wet_gain;
            for ap in &mut self.allpass_l {
                ap_l = ap.process(ap_l, 0.5);
            }
            let mut ap_r = sum_r * wet_gain;
            for ap in &mut self.allpass_r {
                ap_r = ap.process(ap_r, 0.5);
            }

            // Equal-power-inspired dry/wet mix (keeps dry punchy while adding rich space)
            let dry_mix = (1.0 - wet * 0.55).clamp(0.0, 1.0);
            l = l * dry_mix + ap_l * wet;
            r = r * dry_mix + ap_r * wet;
        }

        *left = if l.is_finite() { l } else { 0.0 };
        *right = if r.is_finite() { r } else { 0.0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measure_sine_rms(freq: f32, sr: f32, params: &DspParams) -> (f32, f32) {
        let mut dsp = VoiceDspState::new(sr as u32);
        let total_samples = (sr * 0.5) as usize;
        let settle = total_samples / 2;
        let mut sum_sq = 0.0_f64;
        let mut peak = 0.0_f32;

        for n in 0..total_samples {
            let x = 0.5 * (2.0 * PI * freq * n as f32 / sr).sin();
            let mut l = x;
            let mut r = x;
            dsp.process_stereo(&mut l, &mut r, params, sr);
            assert!(l.is_finite() && r.is_finite(), "DSP produced NaN/Inf");
            if n >= settle {
                sum_sq += (l as f64) * (l as f64);
                peak = peak.max(l.abs()).max(r.abs());
            }
        }
        let rms = (sum_sq / (total_samples - settle) as f64).sqrt() as f32;
        (rms, peak)
    }

    #[test]
    fn test_bypass_is_transparent() {
        let params = DspParams::default();
        assert!(params.is_bypass());
        let (rms, _) = measure_sine_rms(1000.0, 48000.0, &params);
        let expected = 0.5 / std::f32::consts::SQRT_2;
        assert!((rms - expected).abs() < 1e-4);
    }

    #[test]
    fn test_eq_low_boost_affects_bass_not_treble() {
        let sr = 48000.0;
        let flat = DspParams::default();
        let low_boost = DspParams {
            eq_low: 12.0,
            ..Default::default()
        };

        let (base_low, _) = measure_sine_rms(80.0, sr, &flat);
        let (boosted_low, _) = measure_sine_rms(80.0, sr, &low_boost);
        let (base_high, _) = measure_sine_rms(8000.0, sr, &flat);
        let (boosted_high, _) = measure_sine_rms(8000.0, sr, &low_boost);

        let low_db = 20.0 * (boosted_low / base_low).log10();
        let high_db = 20.0 * (boosted_high / base_high).log10();

        assert!(low_db > 8.0, "Low shelf should boost 80Hz by >8dB, got {low_db}dB");
        assert!(high_db.abs() < 1.0, "Low shelf must not boost 8kHz, got {high_db}dB");
    }

    #[test]
    fn test_eq_high_cut_affects_treble_not_bass() {
        let sr = 48000.0;
        let flat = DspParams::default();
        let high_cut = DspParams {
            eq_high: -12.0,
            ..Default::default()
        };

        let (base_low, _) = measure_sine_rms(80.0, sr, &flat);
        let (cut_low, _) = measure_sine_rms(80.0, sr, &high_cut);
        let (base_high, _) = measure_sine_rms(10000.0, sr, &flat);
        let (cut_high, _) = measure_sine_rms(10000.0, sr, &high_cut);

        let low_db = 20.0 * (cut_low / base_low).log10();
        let high_db = 20.0 * (cut_high / base_high).log10();

        assert!(high_db < -8.0, "High shelf should cut 10kHz by <-8dB, got {high_db}dB");
        assert!(low_db.abs() < 1.0, "High shelf must not cut 80Hz, got {low_db}dB");
    }

    #[test]
    fn test_lowpass_and_highpass_filters() {
        let sr = 48000.0;
        let flat = DspParams::default();

        let lp = DspParams {
            filter_mode: FilterMode::Lowpass,
            eq_high: 500.0, // 500 Hz cutoff
            ..Default::default()
        };
        assert!(!lp.is_bypass());

        let (base_low, _) = measure_sine_rms(100.0, sr, &flat);
        let (lp_low, _) = measure_sine_rms(100.0, sr, &lp);
        let (base_high, _) = measure_sine_rms(6000.0, sr, &flat);
        let (lp_high, _) = measure_sine_rms(6000.0, sr, &lp);

        let lp_low_db = 20.0 * (lp_low / base_low).log10();
        let lp_high_db = 20.0 * (lp_high / base_high).log10();
        assert!(lp_low_db.abs() < 1.5, "LP 500Hz should pass 100Hz, got {lp_low_db}dB");
        assert!(lp_high_db < -25.0, "LP 500Hz should attenuate 6kHz, got {lp_high_db}dB");

        let hp = DspParams {
            filter_mode: FilterMode::Highpass,
            eq_high: 2000.0,
            ..Default::default()
        };
        let (hp_low, _) = measure_sine_rms(100.0, sr, &hp);
        let (hp_high, _) = measure_sine_rms(6000.0, sr, &hp);
        let hp_low_db = 20.0 * (hp_low / base_low).log10();
        let hp_high_db = 20.0 * (hp_high / base_high).log10();
        assert!(hp_low_db < -25.0, "HP 2kHz should attenuate 100Hz, got {hp_low_db}dB");
        assert!(hp_high_db.abs() < 1.5, "HP 2kHz should pass 6kHz, got {hp_high_db}dB");
    }

    #[test]
    fn test_distortion_stays_bounded_and_adds_saturation() {
        let sr = 48000.0;
        let dist = DspParams {
            distortion_wet: 1.0,
            distortion_drive: 0.8,
            ..Default::default()
        };
        let (rms, peak) = measure_sine_rms(440.0, sr, &dist);
        assert!(peak <= 1.01, "Distortion peak exceeded 1.0: {peak}");
        assert!(rms > 0.45, "Distortion should saturate loudly without collapsing, rms={rms}");
    }

    #[test]
    fn test_ring_mod_creates_modulation_cleanly() {
        let sr = 48000.0;
        let rm = DspParams {
            ring_mod_wet: 1.0,
            ring_mod_freq: 220.0,
            ..Default::default()
        };
        let (rms, peak) = measure_sine_rms(440.0, sr, &rm);
        assert!(peak <= 0.55, "Ring mod peak should not clip: {peak}");
        assert!(rms > 0.15 && rms < 0.35, "Unexpected ring mod RMS: {rms}");
    }

    #[test]
    fn test_reverb_produces_audible_clean_decay_tail() {
        let sr = 48000.0;
        let measure_tail = |preset: ReverbPreset| -> (f32, f32) {
            let mut dsp = VoiceDspState::new(sr as u32);
            let params = DspParams {
                reverb_wet: 0.6,
                reverb_preset: preset,
                ..Default::default()
            };
            let mut tail_energy = 0.0_f64;
            let mut peak = 0.0_f32;
            // Short 20ms burst followed by 0.8s silence
            let burst = (sr * 0.02) as usize;
            let total = (sr * 0.8) as usize;
            for n in 0..total {
                let x = if n < burst {
                    0.6 * (2.0 * PI * 440.0 * n as f32 / sr).sin()
                } else {
                    0.0
                };
                let mut l = x;
                let mut r = x;
                dsp.process_stereo(&mut l, &mut r, &params, sr);
                assert!(l.is_finite() && r.is_finite());
                peak = peak.max(l.abs()).max(r.abs());
                if n >= burst + 2000 {
                    tail_energy += (l as f64).powi(2) + (r as f64).powi(2);
                }
            }
            ((tail_energy / total as f64).sqrt() as f32, peak)
        };

        let (small_rms, small_pk) = measure_tail(ReverbPreset::SmallRoom);
        let (med_rms, med_pk) = measure_tail(ReverbPreset::MediumHall);
        let (arena_rms, arena_pk) = measure_tail(ReverbPreset::LargeArena);

        assert!(small_pk <= 1.2 && med_pk <= 1.2 && arena_pk <= 1.2, "Reverb clipped: {small_pk}, {med_pk}, {arena_pk}");
        assert!(small_rms > 0.01, "SmallRoom reverb tail too quiet: {small_rms}");
        assert!(med_rms > small_rms, "MediumHall ({med_rms}) should decay longer than SmallRoom ({small_rms})");
        assert!(arena_rms > med_rms, "LargeArena ({arena_rms}) should decay longer than MediumHall ({med_rms})");
    }
}
