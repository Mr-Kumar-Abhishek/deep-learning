# COCOMO II.2000 Software Cost, Effort & Replacement Valuation Report

- **Project**: Deep Learning — 6 Hz Theta Binaural Beats + Green Noise (`Mr-Kumar-Abhishek/deep-learning`)
- **Model**: **COCOMO II.2000** (Post-Architecture, $A=2.94, B=0.91, C=3.67, D=0.28$)
- **Measured Size**: **1,294 SLOC (`1.294 KSLOC`)** across 1,493 raw lines

| Language / Artifact | Raw Lines | Logical SLOC |
|---|---:|---:|
| Rust (`crates/audio-dsp` + TDD, fuzz, mutation & Play policy tests) | 644 | 535 |
| Kotlin (`MainActivity.kt`, `AudioDspBridge.kt`) | 249 | 223 |
| HTML & CSS (GitHub Pages Dispatch + Live Web Audio 6 Hz Player) | 277 | 258 |
| GitHub Actions YAML & ProGuard | 177 | 142 |
| Android XML & Gradle Kotlin DSL | 146 | 136 |
| **Total (v0.1.0)** | **1,493** | **1,294 (`1.294 KSLOC`)** |

## Effort, Schedule & Replacement Value ($E = 1.0256$, $F = 0.3031$, $EAF = 0.6373$)

| Scope | Size (KSLOC) | Effort ($PM$) | Schedule ($TDEV$) | Avg Staffing | Value @ `$5k/PM` | Value @ `$8.5k/PM` | Value @ `$12k/PM` |
|---|---:|---:|---:|---:|---:|---:|---:|
| **Current v0.1.0 Rebuild** | `1.294` | **2.44 PM** | **4.81 mo** | **0.51 FTE** | `$12,203` | `$20,745` | `$29,287` |
| **Projected Full v1.0** | `7.500` | **14.80 PM** | **8.31 mo** | **1.78 FTE** | `$73,982` | `$125,769` | `$177,556` |
