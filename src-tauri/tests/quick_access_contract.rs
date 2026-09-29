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

/// Soltar o mouse num modo com duração arma a gravação; nada grava até o
/// operador iniciar, e um novo atalho de seleção só traz o painel de volta.
#[test]
fn a_recording_region_is_armed_before_it_starts() {
    let coordinator = CaptureCoordinator::default();
    coordinator.request_selection().expect("selection");
    coordinator.arm_recording().expect("armed");

    assert_eq!(coordinator.phase().expect("phase"), CoordinatorPhase::Armed);
    assert_eq!(
        coordinator.request_selection().expect("second trigger"),
        StartDecision::FocusExisting(CoordinatorPhase::Armed)
    );
    assert!(
        coordinator.arm_recording().is_err(),
        "uma região armada não é rearmada por cima"
    );

    coordinator.start_recording().expect("start from armed");
    assert_eq!(coordinator.phase().expect("phase"), CoordinatorPhase::Recording);
}

/// Falha ao iniciar (encoder ausente, por exemplo) devolve a região armada, e
/// Cancelar a partir dela encerra sem passar por gravação.
#[test]
fn a_failed_start_returns_to_the_armed_region_and_cancel_releases_it() {
    let coordinator = CaptureCoordinator::default();
    coordinator.request_selection().expect("selection");
    coordinator.arm_recording().expect("armed");
    coordinator.start_recording().expect("start");

    coordinator.return_to_armed().expect("back to armed");
    assert_eq!(coordinator.phase().expect("phase"), CoordinatorPhase::Armed);

    coordinator.cancel_selection().expect("cancel armed");
    assert_eq!(coordinator.phase().expect("phase"), CoordinatorPhase::Idle);
}

#[test]
fn only_a_live_selection_can_be_armed() {
    let coordinator = CaptureCoordinator::default();
    assert!(coordinator.arm_recording().is_err(), "sem seleção não há o que armar");

    coordinator.request_selection().expect("selection");
    coordinator.complete_review().expect("screenshot review");
    assert!(coordinator.arm_recording().is_err());
}

/// Atalho e botão quase juntos: só o primeiro pedido leva a região armada.
#[test]
fn the_armed_region_is_taken_once() {
    use aioson_capture_lib::{
        capture::geometry::PhysicalRect,
        shell::{ArmedRecording, CaptureMode, CaptureTarget},
    };

    let state = RuntimeState::default();
    let armed = ArmedRecording {
        mode: CaptureMode::Video,
        target: CaptureTarget {
            id: "display".to_string(),
            name: "display".to_string(),
            origin_x: 0,
            origin_y: 0,
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
        },
        region: PhysicalRect {
            x: 10,
            y: 10,
            width: 640,
            height: 360,
        },
    };
    state.set_armed(Some(armed.clone())).expect("arm");

    assert_eq!(state.take_armed().expect("first"), Some(armed));
    assert_eq!(state.take_armed().expect("second"), None);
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

fn armed_video() -> aioson_capture_lib::shell::ArmedRecording {
    use aioson_capture_lib::{
        capture::geometry::PhysicalRect,
        shell::{ArmedRecording, CaptureMode, CaptureTarget},
    };

    ArmedRecording {
        mode: CaptureMode::Video,
        target: CaptureTarget {
            id: "display".to_string(),
            name: "display".to_string(),
            origin_x: 0,
            origin_y: 0,
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
        },
        region: PhysicalRect {
            x: 10,
            y: 10,
            width: 640,
            height: 360,
        },
    }
}

/// AC-video-recording-26 / BR-video-recording-21: com a região armada, o
/// atalho de outro modo, o launcher e a bandeja trazem o painel para a frente.
/// Nenhuma seleção nova abre por cima e a região continua armada.
#[test]
fn another_capture_entry_brings_the_armed_panel_forward_without_disarming() {
    use aioson_capture_lib::shell::active_surface;

    let state = RuntimeState::default();
    state.coordinator.request_selection().expect("selection");
    state.coordinator.arm_recording().expect("armed");
    state.set_armed(Some(armed_video())).expect("region");

    // Atalho de screenshot, de sequência, launcher e menu da bandeja passam
    // por `request_selection` ou pela fase ativa.
    for _ in 0..3 {
        assert_eq!(
            state.coordinator.request_selection().expect("reentry"),
            StartDecision::FocusExisting(CoordinatorPhase::Armed)
        );
    }
    assert_eq!(active_surface(CoordinatorPhase::Armed), "recording");
    assert_eq!(state.coordinator.phase().expect("phase"), CoordinatorPhase::Armed);
    assert_eq!(state.armed().expect("armed"), Some(armed_video()));
}

/// AC-video-recording-25 / BR-video-recording-19: a tecla de cada modo
/// seleciona, inicia a própria região armada e depois para; nunca inicia a
/// região do outro modo.
#[test]
fn each_mode_hotkey_selects_starts_and_stops_only_its_own_recording() {
    use aioson_capture_lib::shell::{CaptureMode, DurationHotkeyAction, duration_hotkey_action};

    let video = CaptureMode::Video;
    let sequence = CaptureMode::Recording;

    assert_eq!(duration_hotkey_action(video, false, None), DurationHotkeyAction::BeginSelection);
    assert_eq!(duration_hotkey_action(video, false, Some(video)), DurationHotkeyAction::StartArmed);
    assert_eq!(duration_hotkey_action(video, true, None), DurationHotkeyAction::Stop);
    assert_eq!(
        duration_hotkey_action(sequence, false, Some(sequence)),
        DurationHotkeyAction::StartArmed
    );
    assert_eq!(duration_hotkey_action(sequence, true, None), DurationHotkeyAction::Stop);

    // Região de vídeo armada + tecla de sequência: só traz o painel à frente
    // (a seleção pedida recebe `FocusExisting(Armed)`).
    assert_eq!(
        duration_hotkey_action(sequence, false, Some(video)),
        DurationHotkeyAction::BeginSelection
    );
    assert_eq!(
        duration_hotkey_action(video, false, Some(sequence)),
        DurationHotkeyAction::BeginSelection
    );
}

/// AC-video-recording-26: Alt+F4 no painel armado desarma como Esc, sem
/// arquivo; durante a gravação o mesmo gesto para e entrega o que foi gravado.
#[test]
fn closing_the_armed_panel_disarms_like_escape() {
    use aioson_capture_lib::shell::{RecordingCloseAction, recording_close_action};

    assert_eq!(recording_close_action(CoordinatorPhase::Armed), RecordingCloseAction::Disarm);
    assert_eq!(recording_close_action(CoordinatorPhase::Recording), RecordingCloseAction::Stop);

    let coordinator = CaptureCoordinator::default();
    coordinator.request_selection().expect("selection");
    coordinator.arm_recording().expect("armed");
    coordinator.cancel_selection().expect("disarm");
    assert_eq!(coordinator.phase().expect("phase"), CoordinatorPhase::Idle);
    assert_eq!(
        coordinator.request_selection().expect("hotkey opens a new selection"),
        StartDecision::Started
    );
}

/// AC-video-recording-25: atalho e Iniciar ao mesmo tempo iniciam uma única
/// gravação — só uma thread leva a região armada.
#[test]
fn simultaneous_start_requests_take_the_armed_region_once() {
    use std::sync::{Arc, Barrier};

    for _ in 0..50 {
        let state = Arc::new(RuntimeState::default());
        state.set_armed(Some(armed_video())).expect("arm");
        let barrier = Arc::new(Barrier::new(2));
        let racers: Vec<_> = (0..2)
            .map(|_| {
                let state = Arc::clone(&state);
                let barrier = Arc::clone(&barrier);
                std::thread::spawn(move || {
                    barrier.wait();
                    state.take_armed().expect("take").is_some()
                })
            })
            .collect();
        let winners = racers
            .into_iter()
            .map(|racer| racer.join().expect("racer"))
            .filter(|won| *won)
            .count();
        assert_eq!(winners, 1);
    }
}

/// Corpo de `fn <name>(` em `source`, até a chave que fecha na coluna zero.
fn function_body<'source>(source: &'source str, name: &str) -> &'source str {
    let start = source
        .find(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("fn {name} not found"));
    let end = source[start..]
        .find("\n}\n")
        .unwrap_or_else(|| panic!("end of fn {name} not found"));
    &source[start..start + end]
}

/// Linhas de código (sem comentários) a partir do primeiro `marker`.
fn code_after<'body>(body: &'body str, marker: &str) -> Vec<&'body str> {
    let from = body
        .find(marker)
        .unwrap_or_else(|| panic!("{marker} not found"));
    body[from..]
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect()
}

/// AC-video-recording-02/24/25 / RULE-video-recording-15: armar não cria sessão
/// nem arquivo; a sessão de sequência nasce no Iniciar, então a janela de 30 s
/// conta a partir dele.
#[test]
fn only_the_start_creates_a_recording_session() {
    let commands = include_str!("../src/commands.rs").replace("\r\n", "\n");
    let shell = include_str!("../src/shell.rs").replace("\r\n", "\n");

    assert_eq!(commands.matches("SequenceSession::new(").count(), 1);
    assert!(function_body(&commands, "start_sequence").contains("SequenceSession::new("));
    assert!(!shell.contains("SequenceSession::new("));

    let arm = function_body(&commands, "arm_recording");
    for forbidden in [
        "SequenceSession::new",
        "VideoSession::new",
        "reserve_video_file",
        "record_video",
    ] {
        assert!(!arm.contains(forbidden), "arm_recording must not call {forbidden}");
    }
}

/// AC-video-recording-25 / BR-video-recording-20: depois de o item entrar no
/// catálogo, toda saída de erro do início passa por `abandon` (região volta a
/// ficar armada) ou `teardown` (worker vivo), e as duas tiram o item e o
/// arquivo. Nenhum `?` escapa sem essa limpeza.
#[test]
fn a_failed_video_start_leaves_no_catalog_item_or_file() {
    let commands = include_str!("../src/commands.rs").replace("\r\n", "\n");
    let start_video = function_body(&commands, "start_video");
    let after_catalog = code_after(start_video, "let _ = record_video(");

    for line in &after_catalog {
        assert!(!line.contains('?'), "error escapes without cleanup: {line}");
        if line.contains("return Err(") {
            assert!(
                line.contains("return Err(abandon(") || line.contains("return Err(teardown("),
                "error exit without cleanup: {line}"
            );
        }
    }
    let cleanup = after_catalog.join("\n");
    assert_eq!(cleanup.matches("forget_video(app, &abandoned_item)").count(), 2);
    assert!(cleanup.contains("let _ = state.coordinator.return_to_armed();"));
    assert!(cleanup.contains("let _ = shell::show_armed_surfaces(app, armed);"));
}

/// BR-video-recording-20: a sequência só passa a existir depois do que pode
/// falhar; depois dela, a única falha devolve a região armada e o painel.
#[test]
fn a_failed_sequence_start_returns_to_the_armed_region() {
    let commands = include_str!("../src/commands.rs").replace("\r\n", "\n");
    let start_sequence = function_body(&commands, "start_sequence");
    let after_session = code_after(start_sequence, "state.begin_sequence(");

    for line in &after_session {
        assert!(!line.contains('?'), "error escapes without rollback: {line}");
    }
    let rollback = after_session.join("\n");
    assert!(rollback.contains("let _ = state.clear_sequence();"));
    assert!(rollback.contains("let _ = state.coordinator.return_to_armed();"));
    assert!(rollback.contains("let _ = shell::show_armed_surfaces(app, armed);"));
}
