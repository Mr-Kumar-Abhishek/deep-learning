use std::f32::consts::TAU;

use crate::biquad::BiquadBandPass;

/// Non-medical wellness disclaimer required by Google Play Health/Wellness guidelines.
pub const WELLNESS_DISCLAIMER: &str =
    "For relaxation, focus, and deep learning study sessions only. Not a medical device or clinical therapy. Use stereo headphones at a comfortable volume.";

pub const GREEN_NOISE_CENTER_HZ: f32 = 500.0;
pub const GREEN_NOISE_Q: f32 = 0.707;

#[derive(Debug, Clone, PartialEq)]
pub struct AudioParams {
    pub sample_rate: f32,
    pub carrier_hz: f32,
    pub beat_hz: f32,
    pub binaural_gain: f32,
    pub green_noise_gain: f32,
    pub master_gain: f32,
}

impl Default for AudioParams {
    fn default() -> Self {
        Self {
            sample_rate: 48_000.0,
            carrier_hz: 200.0,
            beat_hz: 6.0, // 6 Hz Theta binaural beat
            binaural_gain: 0.35,
            green_noise_gain: 0.45,
            master_gain: 0.85,
        }
    }
}

impl AudioParams {
    pub fn sanitized(&self) -> Self {
        let sample_rate = if self.sample_rate.is_finite() {
            self.sample_rate.clamp(8_000.0, 192_000.0)
        } else {
            48_000.0
        };
        let carrier_hz = if self.carrier_hz.is_finite() {
            self.carrier_hz.clamp(60.0, 1_000.0)
        } else {
            200.0
        };
        let beat_hz = if self.beat_hz.is_finite() {
            self.beat_hz.clamp(0.5, 40.0)
        } else {
            6.0
        };
        let clamp_gain = |g: f32, def: f32| {
            if g.is_finite() {
                g.clamp(0.0, 1.0)
            } else {
                def
            }
        };
        Self {
            sample_rate,
            carrier_hz,
            beat_hz,
            binaural_gain: clamp_gain(self.binaural_gain, 0.35),
            green_noise_gain: clamp_gain(self.green_noise_gain, 0.45),
            master_gain: clamp_gain(self.master_gain, 0.85),
        }
    }
}

#[derive(Debug, Clone)]
struct Xorshift64(u64);

impl Xorshift64 {
    fn next_f32_bipolar(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        // Map upper 24 bits to [-1.0, 1.0]
        let unit = ((x >> 40) as f32) / ((1u32 << 24) as f32);
        unit * 2.0 - 1.0
    }
}

/// Real-time stereo synthesizer generating a 6 Hz binaural beat over decorrelated 500 Hz green noise.
#[derive(Debug, Clone)]
pub struct AudioEngine {
    params: AudioParams,
    phase_l: f32,
    phase_r: f32,
    rng_l: Xorshift64,
    rng_r: Xorshift64,
    filter_l: BiquadBandPass,
    filter_r: BiquadBandPass,
}

impl AudioEngine {
    pub fn new(params: AudioParams) -> Self {
        let params = params.sanitized();
        let filter_l = BiquadBandPass::new(params.sample_rate, GREEN_NOISE_CENTER_HZ, GREEN_NOISE_Q);
        let filter_r = BiquadBandPass::new(params.sample_rate, GREEN_NOISE_CENTER_HZ, GREEN_NOISE_Q);
        Self {
            params,
            phase_l: 0.0,
            phase_r: 0.0,
            rng_l: Xorshift64(0x9E37_79B9_7F4A_7C15),
            rng_r: Xorshift64(0xD1B5_4A32_D192_ED03),
            filter_l,
            filter_r,
        }
    }

    pub fn params(&self) -> &AudioParams {
        &self.params
    }

    pub fn set_params(&mut self, params: AudioParams) {
        let clean = params.sanitized();
        if (clean.sample_rate - self.params.sample_rate).abs() > 1.0 {
            self.filter_l =
                BiquadBandPass::new(clean.sample_rate, GREEN_NOISE_CENTER_HZ, GREEN_NOISE_Q);
            self.filter_r =
                BiquadBandPass::new(clean.sample_rate, GREEN_NOISE_CENTER_HZ, GREEN_NOISE_Q);
        }
        self.params = clean;
    }

    /// Renders interleaved stereo `f32` samples (`[L0, R0, L1, R1, ...]`) in `[-1.0, 1.0]`.
    pub fn render_stereo_f32(&mut self, out: &mut [f32]) {
        let sr = self.params.sample_rate;
        let inc_l = TAU * self.params.carrier_hz / sr;
        let inc_r = TAU * (self.params.carrier_hz + self.params.beat_hz) / sr;
        let b_gain = self.params.binaural_gain;
        let n_gain = self.params.green_noise_gain * 2.2; // compensate bandpass attenuation
        let m_gain = self.params.master_gain;

        for frame in out.chunks_exact_mut(2) {
            let tone_l = self.phase_l.sin() * b_gain;
            let tone_r = self.phase_r.sin() * b_gain;

            self.phase_l = (self.phase_l + inc_l) % TAU;
            self.phase_r = (self.phase_r + inc_r) % TAU;

            let noise_l = self.filter_l.process(self.rng_l.next_f32_bipolar()) * n_gain;
            let noise_r = self.filter_r.process(self.rng_r.next_f32_bipolar()) * n_gain;

            frame[0] = ((tone_l + noise_l) * m_gain).tanh();
            frame[1] = ((tone_r + noise_r) * m_gain).tanh();
        }
    }

    /// Renders interleaved stereo 16-bit PCM samples for Android `AudioTrack`.
    pub fn render_stereo_i16(&mut self, out: &mut [i16]) {
        let mut fbuf = vec![0.0f32; out.len()];
        self.render_stereo_f32(&mut fbuf);
        for (dst, &src) in out.iter_mut().zip(fbuf.iter()) {
            *dst = (src.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
        }
    }
}
