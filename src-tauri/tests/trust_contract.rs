use std::{
    fs,
    path::{Path, PathBuf},
};

use aioson_capture_lib::diagnostics::{DiagnosticEvent, DiagnosticOperation, DiagnosticOutcome};

#[test]
fn diagnostics_have_no_field_for_paths_media_or_clipboard_contents() {
    let payload = serde_json::to_value(DiagnosticEvent {
        operation: DiagnosticOperation::EditSave,
        outcome: DiagnosticOutcome::Failed,
        duration_ms: 42,
    })
    .unwrap();
    let object = payload.as_object().unwrap();
    assert_eq!(object.len(), 3);
    assert!(object.contains_key("operation"));
    assert!(object.contains_key("outcome"));
    assert!(object.contains_key("durationMs"));
    let serialized = payload.to_string().to_ascii_lowercase();
    for forbidden in ["path", "png", "pixel", "clipboard", "media", "token"] {
        assert!(!serialized.contains(forbidden));
    }
}

/// O PRD `subscriber-gate-autostart` emenda o boundary de rede do PRD base em
/// escopo estreito: o direito de iniciar uma captura passa a depender de conta e
/// de verificacao periodica, mas executar a captura continua local. O contrato
/// deixa de ser "nenhum cliente de rede" e passa a ser "um unico cliente, so no
/// modulo de conta, sem telemetria e sem segundo stack".
#[test]
fn the_only_network_client_lives_in_the_account_module_and_carries_no_telemetry() {
    // Só as declarações contam; um comentário que cite um nome proibido não é
    // uma dependência.
    let manifest = include_str!("../Cargo.toml")
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
        .to_ascii_lowercase();
    for forbidden in ["ureq", "hyper =", "sentry", "opentelemetry", "native-tls", "openssl"] {
        assert!(
            !manifest.contains(forbidden),
            "dependência proibida: {forbidden}"
        );
    }
    assert!(manifest.contains("reqwest"));

    let source_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let leaked = rust_sources(&source_root)
        .into_iter()
        .filter(|file| {
            let outside_account = file
                .strip_prefix(&source_root)
                .map(|relative| !relative.starts_with("account"))
                .unwrap_or(true);
            outside_account
                && fs::read_to_string(file).is_ok_and(|source| source.contains("reqwest"))
        })
        .map(|file| file.display().to_string())
        .collect::<Vec<_>>();
    assert!(
        leaked.is_empty(),
        "cliente HTTP fora de src/account: {leaked:?}"
    );
}

/// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-04: todo trafego externo sai do processo
/// nativo. A CSP do webview continua sem host remoto em `connect-src`.
#[test]
fn the_webview_content_policy_still_has_no_remote_host() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let policy = config["app"]["security"]["csp"]
        .as_str()
        .unwrap()
        .to_ascii_lowercase();
    let connect = policy
        .split(';')
        .map(str::trim)
        .find(|directive| directive.starts_with("connect-src"))
        .expect("connect-src declarado");

    // Somente os esquemas locais que o proprio Tauri usa para o IPC.
    let allowed = ["connect-src", "'self'", "ipc:", "http://ipc.localhost"];
    for source in connect.split_whitespace() {
        assert!(
            allowed.contains(&source),
            "origem remota permitida ao webview: {source}"
        );
    }
}

fn rust_sources(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(directory) else {
        return files;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            files.extend(rust_sources(&path));
        } else if path.extension().and_then(|value| value.to_str()) == Some("rs") {
            files.push(path);
        }
    }
    files
}

/// Conteúdo mascarado pelo Windows não aborta mais a captura: os pixels pretos
/// passam pela mescla com o GDI (AC-adjustable-selection-16), e o que continuar
/// sem pixels numa janela declarada protegida gera o aviso da barra
/// (AC-adjustable-selection-17).
#[test]
fn dxgi_masked_protected_content_goes_through_gdi_merge() {
    let source = include_str!("../src/capture/windows_dxgi.rs");
    assert!(source.contains("ProtectedContentMaskedOut"));
    assert!(source.contains("protection::merge_black_pixels"));
    let notes = include_str!("../src/capture/mod.rs");
    assert!(notes.contains("protection::declared_protected_windows"));
    assert!(notes.contains("protection::blocked_regions"));
}
