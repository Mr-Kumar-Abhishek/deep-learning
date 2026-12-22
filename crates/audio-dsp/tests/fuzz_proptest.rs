use audio_dsp::{AudioEngine, AudioParams};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn fuzz_render_f32_arbitrary_params_always_finite_and_bounded(
        sample_rate in any::<f32>(),
        carrier_hz in any::<f32>(),
        beat_hz in any::<f32>(),
        binaural_gain in any::<f32>(),
        green_noise_gain in any::<f32>(),
        master_gain in any::<f32>(),
        frames in 0usize..512,
    ) {
        let mut engine = AudioEngine::new(AudioParams {
            sample_rate,
            carrier_hz,
            beat_hz,
            binaural_gain,
            green_noise_gain,
            master_gain,
        });
        let mut out = vec![0.0f32; frames * 2];
        engine.render_stereo_f32(&mut out);
        for &s in &out {
            prop_assert!(s.is_finite());
            prop_assert!((-1.0..=1.0).contains(&s));
        }
    }

    #[test]
    fn fuzz_render_i16_arbitrary_frames_never_panics(frames in 0usize..1024) {
        let mut engine = AudioEngine::new(AudioParams::default());
        let mut pcm = vec![0i16; frames * 2];
        engine.render_stereo_i16(&mut pcm);
    }
}
