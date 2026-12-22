use audio_dsp::{AudioEngine, AudioParams};

#[test]
fn req_dsp_01_default_params_are_6hz_theta_and_48khz() {
    let p = AudioParams::default();
    assert_eq!(p.sample_rate, 48_000.0);
    assert_eq!(p.carrier_hz, 200.0);
    assert_eq!(p.beat_hz, 6.0);
    assert!(p.binaural_gain > 0.0);
    assert!(p.green_noise_gain > 0.0);
}

#[test]
fn req_dsp_02_binaural_exact_6hz_frequency_difference() {
    let mut engine = AudioEngine::new(AudioParams {
        sample_rate: 48_000.0,
        carrier_hz: 200.0,
        beat_hz: 6.0,
        binaural_gain: 0.8,
        green_noise_gain: 0.0,
        master_gain: 1.0,
    });

    // Render 1.0 second of stereo audio (48,000 frames = 96,000 samples)
    let mut buf = vec![0.0f32; 48_000 * 2];
    engine.render_stereo_f32(&mut buf);

    let mut crossings_l = 0usize;
    let mut crossings_r = 0usize;
    for i in 1..48_000 {
        if buf[(i - 1) * 2] < 0.0 && buf[i * 2] >= 0.0 {
            crossings_l += 1;
        }
        if buf[(i - 1) * 2 + 1] < 0.0 && buf[i * 2 + 1] >= 0.0 {
            crossings_r += 1;
        }
    }

    // Rising zero crossings in 1 second == frequency in Hz
    assert!((crossings_l as isize - 200).abs() <= 1, "left={crossings_l}");
    assert!((crossings_r as isize - 206).abs() <= 1, "right={crossings_r}");
    assert_eq!(crossings_r - crossings_l, 6);
}

#[test]
fn req_dsp_03_green_noise_non_zero_decorrelated_stereo_and_bounded() {
    let mut engine = AudioEngine::new(AudioParams {
        sample_rate: 48_000.0,
        carrier_hz: 200.0,
        beat_hz: 6.0,
        binaural_gain: 0.0,
        green_noise_gain: 0.6,
        master_gain: 1.0,
    });

    let mut buf = vec![0.0f32; 4096 * 2];
    engine.render_stereo_f32(&mut buf);

    let mut rms_l = 0.0f32;
    let mut rms_r = 0.0f32;
    let mut diff_sum = 0.0f32;
    for frame in buf.chunks_exact(2) {
        assert!(frame[0].is_finite() && frame[0].abs() <= 1.0);
        assert!(frame[1].is_finite() && frame[1].abs() <= 1.0);
        rms_l += frame[0] * frame[0];
        rms_r += frame[1] * frame[1];
        diff_sum += (frame[0] - frame[1]).abs();
    }
    assert!(rms_l > 1.0, "left green noise too quiet: {rms_l}");
    assert!(rms_r > 1.0, "right green noise too quiet: {rms_r}");
    assert!(diff_sum > 10.0, "L/R green noise must be decorrelated");
}

#[test]
fn req_dsp_04_phase_continuity_across_buffers() {
    let mut engine = AudioEngine::new(AudioParams {
        binaural_gain: 0.8,
        green_noise_gain: 0.0,
        master_gain: 1.0,
        ..Default::default()
    });
    let mut b1 = vec![0.0f32; 512 * 2];
    let mut b2 = vec![0.0f32; 512 * 2];
    engine.render_stereo_f32(&mut b1);
    engine.render_stereo_f32(&mut b2);

    let delta_l = (b2[0] - b1[b1.len() - 2]).abs();
    let delta_r = (b2[1] - b1[b1.len() - 1]).abs();
    assert!(delta_l < 0.05, "phase discontinuity L: {delta_l}");
    assert!(delta_r < 0.05, "phase discontinuity R: {delta_r}");
}

#[test]
fn req_dsp_05_pcm16_output_length_and_range() {
    let mut engine = AudioEngine::new(AudioParams::default());
    let mut pcm = vec![0i16; 1024 * 2];
    engine.render_stereo_i16(&mut pcm);
    assert!(pcm.iter().any(|&s| s != 0));
}
