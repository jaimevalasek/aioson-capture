use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{AppError, AppResult, capture::CaptureAsset};

use super::geometry::PhysicalRect;

pub const SEQUENCE_INTERVAL_MS: u64 = 1_000;
/// Teto de segurança da gravação. Os limites práticos são `MAX_SEQUENCE_FRAMES` e o
/// Parar do usuário: uma tela parada pode ficar sendo monitorada até aqui.
pub const MAX_SEQUENCE_DURATION_MS: u64 = 300_000;
pub const MAX_SEQUENCE_FRAMES: u32 = 30;
/// Quantas vezes a tela é observada. Sondar não grava nada: só compara pixels em memória.
pub const MAX_SEQUENCE_PROBES: u32 = 300;

pub fn scheduled_probe_offset(probe_index: u32) -> Option<u64> {
    (probe_index < MAX_SEQUENCE_PROBES)
        .then(|| u64::from(probe_index).saturating_mul(SEQUENCE_INTERVAL_MS))
}

pub fn finish_reason_for_capture_error(error: &AppError) -> SequenceFinishReason {
    if error.code == "target_lost" {
        SequenceFinishReason::TargetLost(error.message.clone())
    } else {
        SequenceFinishReason::Interrupted(error.message.clone())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceSession {
    pub id: String,
    pub target_id: String,
    pub region: PhysicalRect,
    pub started_at_ms: u64,
    pub duration_limit_ms: u64,
    pub max_frames: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceProgress {
    pub session_id: String,
    pub elapsed_ms: u64,
    pub frame_count: u32,
}

impl SequenceSession {
    pub fn new(target_id: String, region: PhysicalRect, started_at_ms: u64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            target_id,
            region,
            started_at_ms,
            duration_limit_ms: MAX_SEQUENCE_DURATION_MS,
            max_frames: MAX_SEQUENCE_FRAMES,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceFrame {
    pub id: String,
    pub index: u32,
    pub offset_ms: u64,
    pub removed: bool,
    pub edited: bool,
    pub asset: CaptureAsset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SequenceReviewStatus {
    Ready,
    Partial,
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceFailure {
    pub code: String,
    pub message: String,
    pub recoverable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceReview {
    pub session_id: String,
    pub region: PhysicalRect,
    pub duration_ms: u64,
    pub status: SequenceReviewStatus,
    pub failure: Option<SequenceFailure>,
    pub frames: Vec<SequenceFrame>,
}

impl SequenceReview {
    pub fn set_removed(&mut self, frame_id: &str, removed: bool) -> AppResult<()> {
        let frame = self
            .frames
            .iter_mut()
            .find(|frame| frame.id == frame_id)
            .ok_or_else(|| AppError::file_unavailable("O frame não pertence à revisão atual."))?;
        frame.removed = removed;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SequenceFinishReason {
    Stopped,
    LimitReached,
    Cancelled,
    TargetLost(String),
    Interrupted(String),
}

#[derive(Debug, Clone)]
pub enum SequenceOutcome {
    Review(SequenceReview),
    Cancelled(Vec<CaptureAsset>),
}

#[derive(Debug)]
pub struct SequenceAccumulator {
    session: SequenceSession,
    frames: Vec<SequenceFrame>,
}

impl SequenceAccumulator {
    pub fn new(session: SequenceSession) -> Self {
        Self {
            session,
            frames: Vec::new(),
        }
    }

    pub fn frame_count(&self) -> u32 {
        u32::try_from(self.frames.len()).unwrap_or(MAX_SEQUENCE_FRAMES)
    }

    pub fn record(&mut self, asset: CaptureAsset, offset_ms: u64) -> AppResult<()> {
        if self.frames.len() >= usize::try_from(MAX_SEQUENCE_FRAMES).unwrap_or(30) {
            return Err(AppError::new(
                "sequence_limit_reached",
                "A sequência já atingiu o limite de 30 frames.",
                false,
            ));
        }
        if offset_ms >= MAX_SEQUENCE_DURATION_MS {
            return Err(AppError::new(
                "invalid_sequence_time",
                "O timestamp do frame está fora da janela de gravação.",
                true,
            ));
        }
        if self
            .frames
            .last()
            .is_some_and(|frame| frame.offset_ms >= offset_ms)
        {
            return Err(AppError::new(
                "invalid_sequence_order",
                "Os frames precisam permanecer em ordem cronológica.",
                true,
            ));
        }
        if asset.width != self.session.region.width || asset.height != self.session.region.height {
            return Err(AppError::capture_unavailable(
                "O frame não corresponde à região selecionada.",
            ));
        }

        let index = u32::try_from(self.frames.len())
            .unwrap_or(MAX_SEQUENCE_FRAMES)
            .saturating_add(1);
        self.frames.push(SequenceFrame {
            id: asset.id.clone(),
            index,
            offset_ms,
            removed: false,
            edited: false,
            asset,
        });
        Ok(())
    }

    pub fn finish(self, reason: SequenceFinishReason, duration_ms: u64) -> SequenceOutcome {
        if reason == SequenceFinishReason::Cancelled {
            return SequenceOutcome::Cancelled(
                self.frames.into_iter().map(|frame| frame.asset).collect(),
            );
        }

        let (status, failure) = if self.frames.is_empty() {
            let failure = match reason {
                SequenceFinishReason::TargetLost(message) => {
                    sequence_failure("target_lost", message)
                }
                SequenceFinishReason::Interrupted(message) => {
                    sequence_failure("recording_interrupted", message)
                }
                SequenceFinishReason::Stopped | SequenceFinishReason::LimitReached => {
                    sequence_failure(
                        "zero_frames",
                        "A gravação terminou antes de produzir um frame válido.".to_string(),
                    )
                }
                SequenceFinishReason::Cancelled => unreachable!(),
            };
            (SequenceReviewStatus::Empty, Some(failure))
        } else {
            match reason {
                SequenceFinishReason::Stopped | SequenceFinishReason::LimitReached => {
                    (SequenceReviewStatus::Ready, None)
                }
                SequenceFinishReason::TargetLost(message) => (
                    SequenceReviewStatus::Partial,
                    Some(sequence_failure("target_lost", message)),
                ),
                SequenceFinishReason::Interrupted(message) => (
                    SequenceReviewStatus::Partial,
                    Some(sequence_failure("recording_interrupted", message)),
                ),
                SequenceFinishReason::Cancelled => unreachable!(),
            }
        };

        SequenceOutcome::Review(SequenceReview {
            session_id: self.session.id,
            region: self.session.region,
            duration_ms: duration_ms.min(MAX_SEQUENCE_DURATION_MS),
            status,
            failure,
            frames: self.frames,
        })
    }
}

fn sequence_failure(code: &str, message: String) -> SequenceFailure {
    SequenceFailure {
        code: code.to_string(),
        message,
        recoverable: true,
    }
}
