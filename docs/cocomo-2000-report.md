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

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **1** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/deep-learning`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/deep-learning`](https://github.com/Mr-Kumar-Abhishek/deep-learning) (Public, `27 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **1** |
| **Deduplicated Brain Data** | **0.26 MB** (`270.1 KB`) |
| **Raw Brain On-Disk Footprint** | 0.60 MB (`613.5 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **13,277** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.20 KB/SLOC` (`9.7 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `10.00x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$9,229** (`7,84,451 INR`, `0.82 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.31% share)** | **$1** (`93 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 150.2 KB | 0.15 MB | 55.6% |
| Steps, Tasks & Messages | 116.4 KB | 0.11 MB | 43.1% |
| Scratch Scripts (`scratch/`) | 0.0 KB | 0.00 MB | 0.0% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 3.5 KB | 0.00 MB | 1.3% |

<!-- END_BRAIN_DATA_ADDENDUM -->
