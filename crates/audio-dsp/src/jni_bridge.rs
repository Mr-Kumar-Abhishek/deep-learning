#[cfg(target_os = "android")]
mod android {
    use std::sync::{Mutex, OnceLock};

    use jni::objects::JClass;
    use jni::sys::{jfloat, jint, jshortArray};
    use jni::JNIEnv;

    use crate::engine::{AudioEngine, AudioParams};

    static ENGINE: OnceLock<Mutex<AudioEngine>> = OnceLock::new();

    fn engine() -> &'static Mutex<AudioEngine> {
        ENGINE.get_or_init(|| Mutex::new(AudioEngine::new(AudioParams::default())))
    }

    #[no_mangle]
    pub extern "system" fn Java_com_anon_deeplearning_AudioDspBridge_nativeSetParams(
        _env: JNIEnv,
        _cls: JClass,
        sample_rate: jfloat,
        carrier_hz: jfloat,
        beat_hz: jfloat,
        binaural_gain: jfloat,
        green_noise_gain: jfloat,
        master_gain: jfloat,
    ) {
        if let Ok(mut guard) = engine().lock() {
            guard.set_params(AudioParams {
                sample_rate,
                carrier_hz,
                beat_hz,
                binaural_gain,
                green_noise_gain,
                master_gain,
            });
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_anon_deeplearning_AudioDspBridge_nativeRenderPcm16(
        env: JNIEnv,
        _cls: JClass,
        frames: jint,
    ) -> jshortArray {
        let frames = frames.clamp(1, 16_384) as usize;
        let mut pcm = vec![0i16; frames * 2];
        if let Ok(mut guard) = engine().lock() {
            guard.render_stereo_i16(&mut pcm);
        }
        match env.new_short_array(pcm.len() as i32) {
            Ok(arr) => {
                let _ = env.set_short_array_region(&arr, 0, &pcm);
                arr.into_raw()
            }
            Err(_) => std::ptr::null_mut(),
        }
    }
}
