# Software Development Life Cycle (SDLC)

```mermaid
flowchart LR
    P1["1. Stolen Repo Audit\n& Requirements"] --> P2["2. DSP Architecture\n(6 Hz + 500 Hz Biquad)"]
    P2 --> P3["3. Red-Green-Refactor\nTDD"]
    P3 --> P4["4. Fuzz & Mutation\nHardening"]
    P4 --> P5["5. CI Gates\n(API 36, 16KB, .apk & .aab)"]
    P5 --> P6["6. GH Pages & Sprint Retro"]
```

- **Definition of Done**: `cargo test --workspace` passes (`tdd_suite`, `fuzz_proptest`, `mutation_killers`, `play_store_policy_tdd`), `readelf -lW` confirms 16 KB alignment, `.apk` + `.aab` + Pages deploy with zero Node 20 warnings.
