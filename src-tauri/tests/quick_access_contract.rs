use aioson_capture_lib::{
    assets::{HotkeySettings, load_hotkey_settings, persist_hotkey_settings},
    shell::{CaptureCoordinator, CoordinatorPhase, RuntimeState, StartDecision},
};
use tauri_plugin_global_shortcut::Shortcut;
use tempfile::tempdir;

#[test]
fn only_one_selection_can_be_active() {
    // AC-AIOSON-CAPTURE-QUICK-05
    let coordinator = CaptureCoordinator::default();

    assert_eq!(
        coordinator.request_selection().expect("first selection"),
        StartDecision::Started
    );
    assert_eq!(
        coordinator.phase().expect("phase"),
        CoordinatorPhase::Selecting
    );
    assert_eq!(
        coordinator.request_selection().expect("second trigger"),
        StartDecision::FocusExisting(CoordinatorPhase::Selecting)
    );
}

#[test]
fn cancel_returns_to_idle_without_materializing_work() {
    // AC-AIOSON-CAPTURE-QUICK-04 / AC-AIOSON-CAPTURE-SCREENSHOT-04
    let coordinator = CaptureCoordinator::default();
    coordinator.request_selection().expect("start");
    coordinator.cancel_selection().expect("cancel");

    assert_eq!(coordinator.phase().expect("phase"), CoordinatorPhase::Idle);
}

#[test]
fn review_can_start_a_fresh_selection() {
    let coordinator = CaptureCoordinator::default();
    coordinator.request_selection().expect("start");
    coordinator.complete_review().expect("review");

    assert_eq!(
        coordinator.request_selection().expect("new selection"),
        StartDecision::Started
    );
}

#[test]
fn recording_has_explicit_start_finish_and_cancel_transitions() {
    let coordinator = CaptureCoordinator::default();
    coordinator.request_selection().expect("selection");
    coordinator.start_recording().expect("recording");
    assert_eq!(
        coordinator.phase().expect("recording phase"),
        CoordinatorPhase::Recording
    );
    coordinator.finish_recording().expect("review");
    assert_eq!(
        coordinator.phase().expect("review phase"),
        CoordinatorPhase::Review
    );

    coordinator.request_selection().expect("next selection");
    coordinator.start_recording().expect("next recording");
    coordinator.cancel_recording().expect("cancel recording");
    assert_eq!(
        coordinator.phase().expect("idle phase"),
        CoordinatorPhase::Idle
    );
}

#[test]
fn default_hotkeys_are_distinct() {
    // AC-AIOSON-CAPTURE-QUICK-01/02
    let settings = HotkeySettings::default();
    settings.validate_text().expect("valid defaults");
    let launcher = settings.launcher.parse::<Shortcut>().expect("launcher");
    let screenshot = settings.screenshot.parse::<Shortcut>().expect("screenshot");
    let recording = settings.recording.parse::<Shortcut>().expect("recording");

    assert_ne!(launcher, screenshot);
    assert_ne!(launcher, recording);
    assert_ne!(screenshot, recording);
}

#[test]
fn png_commit_lock_rejects_a_second_materialization() {
    // AC-AIOSON-CAPTURE-QUICK-05 / accepted F7
    let state = RuntimeState::default();

    state.begin_capture_commit().expect("first commit");
    assert!(state.begin_capture_commit().is_err());
    state.finish_capture_commit().expect("release");
    state.begin_capture_commit().expect("next commit");
}

#[test]
fn hotkey_profiles_persist_and_keep_the_last_complete_configuration() {
    // AC-AIOSON-CAPTURE-QUICK-02
    let directory = tempdir().expect("settings dir");
    let first = HotkeySettings::default();
    let second = HotkeySettings {
        launcher: "Ctrl+Alt+Space".to_string(),
        screenshot: "Ctrl+Alt+4".to_string(),
        recording: "Ctrl+Alt+5".to_string(),
        video: "Ctrl+Alt+6".to_string(),
    };

    persist_hotkey_settings(directory.path(), &first).expect("first profile");
    persist_hotkey_settings(directory.path(), &second).expect("second profile");

    assert_eq!(load_hotkey_settings(directory.path()).unwrap(), second);
}

#[test]
fn duplicate_hotkeys_are_rejected_before_persistence() {
    // AC-AIOSON-CAPTURE-QUICK-02
    let invalid = HotkeySettings {
        launcher: "Ctrl+Shift+4".to_string(),
        screenshot: "ctrl+shift+4".to_string(),
        recording: "Ctrl+Shift+5".to_string(),
        video: "Ctrl+Shift+6".to_string(),
    };

    assert!(invalid.validate_text().is_err());
}

#[test]
fn corrupt_hotkey_profiles_are_reported_instead_of_silently_replaced() {
    let directory = tempdir().expect("settings dir");
    std::fs::write(directory.path().join("hotkeys-999999.json"), b"{broken")
        .expect("corrupt profile");

    let error = load_hotkey_settings(directory.path()).expect_err("corruption must be visible");
    assert_eq!(error.code, "hotkey_settings_corrupt");
}
