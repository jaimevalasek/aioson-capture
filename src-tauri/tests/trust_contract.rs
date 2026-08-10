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

#[test]
fn direct_dependencies_do_not_include_a_network_or_telemetry_client() {
    let manifest = include_str!("../Cargo.toml").to_ascii_lowercase();
    for forbidden in ["reqwest", "ureq", "hyper =", "sentry", "opentelemetry"] {
        assert!(!manifest.contains(forbidden));
    }
}

#[test]
fn dxgi_rejects_masked_protected_content_explicitly() {
    let source = include_str!("../src/capture/windows_dxgi.rs");
    assert!(source.contains("ProtectedContentMaskedOut"));
    assert!(source.contains("protected_content"));
}
