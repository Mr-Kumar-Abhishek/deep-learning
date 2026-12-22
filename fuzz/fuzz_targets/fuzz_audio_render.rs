#![no_main]

use audio_dsp::{AudioEngine, AudioParams};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 24 {
        return;
    }
    let f = |i: usize| f32::from_le_bytes(data[i..i + 4].try_into().unwrap());
    let mut engine = AudioEngine::new(AudioParams {
        sample_rate: f(0),
        carrier_hz: f(4),
        beat_hz: f(8),
        binaural_gain: f(12),
        green_noise_gain: f(16),
        master_gain: f(20),
    });
    let mut out = [0.0f32; 256];
    engine.render_stereo_f32(&mut out);
    for &s in &out {
        assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
    }
});
