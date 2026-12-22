# Architecture Guide

```mermaid
flowchart LR
    UI["MainActivity.kt\n• Carrier, 6 Hz Binaural & Green Noise Sliders\n• Session Timer & AudioTrack Stream"] --> JNI["AudioDspBridge.kt\n(JNI)"]
    JNI --> DSP["crates/audio-dsp (Rust libaudio_dsp.so)\n• L: carrier_hz | R: carrier_hz + 6.0 Hz\n• Stereo Xorshift64 -> 500 Hz Biquad BandPass (Q=0.707)\n• tanh soft-clipper"]
```
