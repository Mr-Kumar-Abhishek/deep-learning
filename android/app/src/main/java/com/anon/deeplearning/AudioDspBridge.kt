package com.anon.deeplearning

object AudioDspBridge {
    init {
        System.loadLibrary("audio_dsp")
    }

    @JvmStatic
    external fun nativeSetParams(
        sampleRate: Float,
        carrierHz: Float,
        beatHz: Float,
        binauralGain: Float,
        greenNoiseGain: Float,
        masterGain: Float,
    )

    @JvmStatic
    external fun nativeRenderPcm16(frames: Int): ShortArray?
}
