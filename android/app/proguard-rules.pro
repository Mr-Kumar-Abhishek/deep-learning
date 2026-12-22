-keep class com.anon.deeplearning.AudioDspBridge {
    public static native void nativeSetParams(float, float, float, float, float, float);
    public static native short[] nativeRenderPcm16(int);
}

-keepclasseswithmembernames class * {
    native <methods>;
}
