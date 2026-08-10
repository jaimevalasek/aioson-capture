use std::path::PathBuf;

use aioson_capture_lib::clipboard::{quote_absolute_path, quote_absolute_paths};

#[test]
fn quoted_windows_paths_preserve_spaces_unicode_and_terminal_order() {
    let first = PathBuf::from(r"C:\Users\dev\Área de Trabalho\captura $ 01.png");
    let second = PathBuf::from(r"D:\evidências\frame (02) & final.png");
    let batch = quote_absolute_paths(&[first.clone(), second.clone()]).unwrap();
    assert_eq!(
        batch,
        format!(
            "{}, {}",
            quote_absolute_path(&first).unwrap(),
            quote_absolute_path(&second).unwrap()
        )
    );
    assert!(batch.starts_with('"') && batch.ends_with('"'));
    assert!(batch.find("captura").unwrap() < batch.find("frame").unwrap());
}

#[test]
fn bundle_is_nsis_per_user_and_does_not_enable_an_updater() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    assert_eq!(config["bundle"]["targets"][0], "nsis");
    assert_eq!(
        config["bundle"]["windows"]["nsis"]["installMode"],
        "currentUser"
    );
    assert!(
        config
            .get("plugins")
            .and_then(|plugins| plugins.get("updater"))
            .is_none()
    );
}

#[test]
fn windows_binary_never_allocates_a_console_window() {
    let entrypoint = include_str!("../src/main.rs");
    assert!(entrypoint.contains("windows_subsystem = \"windows\""));
}

#[test]
fn play_manifest_stays_an_honest_non_api_preview_contract() {
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../manifest.json")).unwrap();
    assert_eq!(manifest["slug"], "aioson-capture");
    assert_eq!(manifest["runtime"], "node");
    assert_eq!(manifest["has_api"], false);
}
