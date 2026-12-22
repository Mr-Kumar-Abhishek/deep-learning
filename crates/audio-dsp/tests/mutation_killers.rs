use std::f32::consts::TAU;

use audio_dsp::{AudioEngine, AudioParams, BiquadBandPass};

#[test]
fn kill_biquad_bandpass_selectivity_mutants() {
    let sr = 48_000.0;
    let measure_rms = |freq_hz: f32| -> f32 {
        let mut f = BiquadBandPass::new(sr, 500.0, 0.707);
        let mut sum_sq = 0.0f32;
        let n = 4800;
        for i in 0..n {
            let x = (TAU * freq_hz * (i as f32) / sr).sin();
            let y = f.process(x);
            if i >= 1000 {
                sum_sq += y * y;
            }
        }
        (sum_sq / (n - 1000) as f32).sqrt()
    };

    let rms_500 = measure_rms(500.0);
    let rms_50 = measure_rms(50.0);
    let rms_8000 = measure_rms(8000.0);
    assert!(rms_500 > rms_50 * 3.0, "500={rms_500}, 50={rms_50}");
    assert!(rms_500 > rms_8000 * 3.0, "500={rms_500}, 8000={rms_8000}");

    let mut f = BiquadBandPass::new(sr, 500.0, 0.707);
    let _ = f.process(1.0);
    f.reset();
    assert_eq!(f.process(0.0), 0.0);
}

#[test]
fn kill_params_clamping_and_master_zero_mutants() {
    let p = AudioParams {
        sample_rate: 100.0,
        carrier_hz: 5000.0,
        beat_hz: -10.0,
        binaural_gain: 5.0,
        green_noise_gain: -1.0,
        master_gain: 0.0,
    }
    .sanitized();
    assert_eq!(p.sample_rate, 8_000.0);
    assert_eq!(p.carrier_hz, 1_000.0);
    assert_eq!(p.beat_hz, 0.5);
    assert_eq!(p.binaural_gain, 1.0);
    assert_eq!(p.green_noise_gain, 0.0);
    assert_eq!(p.master_gain, 0.0);

    let mut engine = AudioEngine::new(p);
    let mut buf = vec![1.0f32; 128];
    engine.render_stereo_f32(&mut buf);
    assert!(buf.iter().all(|&s| s == 0.0));
}
