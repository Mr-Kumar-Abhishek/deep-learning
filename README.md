# Deep Learning — 6 Hz Theta Binaural Beats + Green Noise (Android & Web)

> [!CAUTION]
> **STOLEN REPOSITORY ALERT (`2026-12-23`)**: Our original **deep-learning** Android project vanished from all public and private repositories across `@Mr-Kumar-Abhishek`, `@cybernetics-decentral`, and `@cyberia-org` and is officially **reported STOLEN**.
>
> - **Live Public Dispatch & Interactive 6 Hz Player (GitHub Pages)**: [https://mr-kumar-abhishek.github.io/deep-learning/](https://mr-kumar-abhishek.github.io/deep-learning/)
> - **Full Forensic Case File**: [`docs/missing-repo-audit-report.md`](docs/missing-repo-audit-report.md)
> - **Incident Status**: Tracking in [Issue #1](https://github.com/Mr-Kumar-Abhishek/deep-learning/issues/1) (`stolen-repo`)

---

## Rebuilt From Scratch — Pure-Rust DSP + Android `AudioTrack`

**Deep Learning** is a 100% offline-first Android (`arm64-v8a`) and Web Audio synthesizer generating **6 Hz Theta Binaural Beats** (Left `200 Hz`, Right `206 Hz`) layered over decorrelated **500 Hz Green Noise** (`Q = 0.707` Biquad Band-Pass), engineered with **Google Play Console Policy TDD**, `proptest` fuzzing, `cargo-mutants` mutation testing, and **COCOMO II.2000** valuation.

## Developer Documentation
See [`docs/README.md`](docs/README.md):
- [CASE FILE: Stolen Repository Report](docs/missing-repo-audit-report.md)
- [COCOMO II.2000 Effort & Replacement Valuation Report](docs/cocomo-2000-report.md) (**2.44 PM** / `$20.7k` for v0.1.0 `1.294 KSLOC`; **14.80 PM** / `$125.8k` projected v1.0)
- [Google Play Console Policy TDD Guide](docs/google-play-policy-tdd.md)
- [SDLC Process](docs/sdlc.md) & [Agile Sprint Runs](docs/agile-sprints.md)
- [Privacy Policy & Data Safety Disclosure](docs/privacy-policy.md)
- [Architecture Guide](docs/architecture.md)

## Quick Commands
```bash
# Run unit, TDD, proptest fuzz, mutation-killer & Play Store policy TDD tests
cargo test --workspace

# Build Android arm64-v8a shared library & APK/AAB
cargo ndk -t arm64-v8a --platform 26 -o android/app/src/main/jniLibs build --release -p audio-dsp
cd android && gradle assembleDebug bundleRelease
```
