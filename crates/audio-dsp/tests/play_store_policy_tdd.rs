use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("root")
        .to_path_buf()
}

#[test]
fn req_play_01_target_and_compile_sdk_36_and_64bit_abi() {
    let gradle = fs::read_to_string(repo_root().join("android/app/build.gradle.kts"))
        .expect("read app/build.gradle.kts");
    assert!(gradle.contains("compileSdk = 36"));
    assert!(gradle.contains("targetSdk = 36"));
    assert!(gradle.contains("minSdk = 26"));
    assert!(gradle.contains("arm64-v8a"));
}

#[test]
fn req_play_02_16kb_page_size_alignment() {
    let cargo_cfg = fs::read_to_string(repo_root().join(".cargo/config.toml"))
        .expect("read .cargo/config.toml");
    assert!(cargo_cfg.contains("aarch64-linux-android"));
    assert!(cargo_cfg.contains("max-page-size=16384"));

    let gradle = fs::read_to_string(repo_root().join("android/app/build.gradle.kts"))
        .expect("read app/build.gradle.kts");
    assert!(gradle.contains("useLegacyPackaging = false"));
}

#[test]
fn req_play_03_aab_readelf_and_node24_in_ci() {
    let ci = fs::read_to_string(repo_root().join(".github/workflows/android-ci.yml"))
        .expect("read android-ci.yml");
    assert!(ci.contains("bundleRelease"));
    assert!(ci.contains("readelf -lW"));
    assert!(ci.contains(".aab"));
    assert!(ci.contains("actions/checkout@v7"));
    assert!(ci.contains("actions/setup-java@v6"));
    assert!(ci.contains("gradle/actions/setup-gradle@v6"));
    assert!(ci.contains("actions/upload-artifact@v7"));
}

#[test]
fn req_play_04_adaptive_launcher_icon() {
    let root = repo_root();
    let manifest = fs::read_to_string(root.join("android/app/src/main/AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    assert!(manifest.contains(r#"android:icon="@mipmap/ic_launcher""#));
    assert!(manifest.contains(r#"android:roundIcon="@mipmap/ic_launcher_round""#));
    assert!(root
        .join("android/app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml")
        .exists());
    assert!(root
        .join("android/app/src/main/res/mipmap-anydpi-v26/ic_launcher_round.xml")
        .exists());
}

#[test]
fn req_play_05_zero_restricted_or_network_permissions() {
    let manifest = fs::read_to_string(repo_root().join("android/app/src/main/AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    for forbidden in [
        "uses-permission",
        "INTERNET",
        "READ_EXTERNAL_STORAGE",
        "WRITE_EXTERNAL_STORAGE",
        "MANAGE_EXTERNAL_STORAGE",
        "ACCESS_FINE_LOCATION",
        "AD_ID",
        "CAMERA",
    ] {
        assert!(!manifest.contains(forbidden), "forbidden `{forbidden}`");
    }
}

#[test]
fn req_play_06_backup_and_data_extraction_rules() {
    let root = repo_root();
    let manifest = fs::read_to_string(root.join("android/app/src/main/AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    assert!(manifest.contains(r#"android:dataExtractionRules="@xml/data_extraction_rules""#));
    assert!(manifest.contains(r#"android:fullBackupContent="@xml/backup_rules""#));
    assert!(root
        .join("android/app/src/main/res/xml/data_extraction_rules.xml")
        .exists());
    assert!(root
        .join("android/app/src/main/res/xml/backup_rules.xml")
        .exists());
}

#[test]
fn req_play_07_large_screen_resizability_and_predictive_back() {
    let manifest = fs::read_to_string(repo_root().join("android/app/src/main/AndroidManifest.xml"))
        .expect("read AndroidManifest.xml");
    assert!(manifest.contains(r#"android:resizeableActivity="true""#));
    assert!(manifest.contains(r#"android:enableOnBackInvokedCallback="true""#));
    assert!(manifest.contains(r#"android:exported="true""#));
}

#[test]
fn req_play_08_proguard_jni_and_debug_symbols() {
    let root = repo_root();
    let proguard = fs::read_to_string(root.join("android/app/proguard-rules.pro"))
        .expect("read proguard-rules.pro");
    assert!(proguard.contains("com.anon.deeplearning.AudioDspBridge"));
    assert!(proguard.contains("nativeRenderPcm16"));

    let gradle = fs::read_to_string(root.join("android/app/build.gradle.kts"))
        .expect("read app/build.gradle.kts");
    assert!(gradle.contains("isMinifyEnabled = true"));
    assert!(gradle.contains("isShrinkResources = true"));
    assert!(gradle.contains("debugSymbolLevel"));
}

#[test]
fn req_play_09_wellness_disclaimer() {
    assert!(audio_dsp::WELLNESS_DISCLAIMER.contains("Not a medical device"));
    let strings = fs::read_to_string(
        repo_root().join("android/app/src/main/res/values/strings.xml"),
    )
    .expect("read strings.xml");
    assert!(strings.contains("wellness_disclaimer"));
    assert!(strings.contains("Not a medical device"));
}

#[test]
fn req_play_10_all_required_docs_present() {
    let root = repo_root();
    for path in [
        "docs/privacy-policy.md",
        "docs/google-play-policy-tdd.md",
        "docs/missing-repo-audit-report.md",
        "docs/sdlc.md",
        "docs/agile-sprints.md",
        "docs/cocomo-2000-report.md",
    ] {
        assert!(root.join(path).exists(), "missing {path}");
    }
}
