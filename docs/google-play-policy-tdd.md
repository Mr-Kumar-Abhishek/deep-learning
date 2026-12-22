# Google Play Console Policy TDD Guide

All Play Console & Wellness policy rules (excluding app signing) are enforced as executable TDD tests in [`crates/audio-dsp/tests/play_store_policy_tdd.rs`](../crates/audio-dsp/tests/play_store_policy_tdd.rs).

| Req ID | Policy Area | Test Function |
|---|---|---|
| `REQ-PLAY-01` | API 36 (`compileSdk = 36`, `targetSdk = 36`, `arm64-v8a`) | `req_play_01_target_and_compile_sdk_36_and_64bit_abi` |
| `REQ-PLAY-02` | 16 KB ELF Page Size (`-Wl,-z,max-page-size=16384`, `useLegacyPackaging = false`) | `req_play_02_16kb_page_size_alignment` |
| `REQ-PLAY-03` | `.aab` Bundle (`bundleRelease`), `readelf -lW` & Node 24 CI | `req_play_03_aab_readelf_and_node24_in_ci` |
| `REQ-PLAY-04` | Adaptive Launcher Icon (`@mipmap/ic_launcher`, `@mipmap/ic_launcher_round`) | `req_play_04_adaptive_launcher_icon` |
| `REQ-PLAY-05` | Zero `<uses-permission>` (no network/storage/location/camera/`AD_ID`) | `req_play_05_zero_restricted_or_network_permissions` |
| `REQ-PLAY-06` | `dataExtractionRules` & `fullBackupContent` XMLs | `req_play_06_backup_and_data_extraction_rules` |
| `REQ-PLAY-07` | `resizeableActivity="true"`, `enableOnBackInvokedCallback="true"`, `exported="true"` | `req_play_07_large_screen_resizability_and_predictive_back` |
| `REQ-PLAY-08` | ProGuard JNI keep rules, R8 minification & `SYMBOL_TABLE` | `req_play_08_proguard_jni_and_debug_symbols` |
| `REQ-PLAY-09` | Non-medical wellness disclaimer in `audio-dsp` & `strings.xml` | `req_play_09_wellness_disclaimer` |
| `REQ-PLAY-10` | Privacy Policy, Case File, SDLC, Agile & COCOMO docs | `req_play_10_all_required_docs_present` |
