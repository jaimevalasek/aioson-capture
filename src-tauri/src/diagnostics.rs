use serde::Serialize;

/// Deliberately path-free diagnostic payload. The V1 does not transmit it;
/// keeping the shape explicit prevents future logs from accepting media,
/// clipboard contents or absolute filesystem paths by accident.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticEvent {
    pub operation: DiagnosticOperation,
    pub outcome: DiagnosticOutcome,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticOperation {
    Capture,
    Sequence,
    EditSave,
    Clipboard,
    Cleanup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticOutcome {
    Succeeded,
    Cancelled,
    Failed,
}
