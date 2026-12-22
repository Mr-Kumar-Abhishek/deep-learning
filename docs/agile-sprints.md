# Agile Product Backlog & Sprint Runs

## Product Backlog

| ID | User Story | Points | Status | Sprint |
|---|---|---|---|---|
| `US-01` | Publish Stolen Repo Case File (`docs/missing-repo-audit-report.md` + Issue `#1`) | 3 | Done | Sprint 1 |
| `US-02` | Build pure-Rust `audio-dsp` (6 Hz Theta Binaural + 500 Hz Green Noise Biquad) | 8 | Done | Sprint 1 |
| `US-03` | Build Kotlin `AudioTrack` Android app + Play Policy TDD (`REQ-PLAY-01`..`10`) | 8 | Done | Sprint 1 |
| `US-04` | Deploy GitHub Pages Stolen Repo Dispatch with live Web Audio 6 Hz + Green Noise player | 5 | Done | Sprint 1 |
| `US-05` | Add `proptest`, `cargo-fuzz`, `cargo-mutants` & COCOMO II.2000 report | 5 | Done | Sprint 1 |
| `US-06` | Add background foreground-service notification & custom frequency presets | 8 | Backlog | Sprint 2 |

## Sprint 1 Run — Stolen Repo Rebuild, 6 Hz DSP, Play TDD & Pages Dispatch
- **Velocity**: **29 / 29 story points (100%)**
- **Outcomes**: Pure-Rust `audio-dsp` verified at exact `6 Hz` stereo beat, `Android CI` (`.apk` + `.aab` + 16 KB `readelf`), `Quality Gates` (`proptest` + `cargo-mutants`), and live GitHub Pages Web Audio player.
