//! Gravação de vídeo da região selecionada.
//!
//! O terceiro modo de captura. Difere dos dois anteriores em uma coisa que
//! contamina todo o resto: aqui existe tempo. O screenshot é um instante e a
//! sequência é uma lista de instantes; o vídeo é uma linha do tempo que precisa
//! bater com o relógio de parede do início ao fim (RULE-video-recording-10).

pub mod audio;
pub mod cursor;
pub mod encoder;
pub mod frame;

#[cfg(target_os = "windows")]
pub mod session;

use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde::{Deserialize, Serialize};
use time::{OffsetDateTime, macros::format_description};
use uuid::Uuid;

use crate::{
    AppError, AppResult, assets::atomic_file, capture::geometry::PhysicalRect,
};

/// Espaço livre em que a gravação encerra sozinha, preservando o arquivo, em vez
/// de escrever até o disco encher e corromper o fragmento em andamento
/// (BR-video-recording-05).
pub const VIDEO_DISK_FLOOR_BYTES: u64 = 300 * 1024 * 1024;
/// Faixa em que o HUD avisa antes de o disco acabar.
pub const VIDEO_DISK_WARNING_BYTES: u64 = 800 * 1024 * 1024;

/// Sessão de gravação em curso. O `path` já é o nome definitivo: no MP4
/// fragmentado o arquivo parcial é o recurso, então não existe nome temporário
/// a publicar no fim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSession {
    pub id: String,
    pub target_id: String,
    pub region: PhysicalRect,
    pub started_at_ms: u64,
    pub path: String,
    pub phase: VideoPhase,
}

impl VideoSession {
    pub fn new(
        target_id: String,
        region: PhysicalRect,
        started_at_ms: u64,
        path: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            target_id,
            region,
            started_at_ms,
            path,
            phase: VideoPhase::Recording,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VideoPhase {
    Recording,
    Pausing,
    Paused,
    Resuming,
    Closing,
}

impl VideoPhase {
    pub fn from_control(signal: u8) -> Self {
        match signal {
            crate::shell::VIDEO_PAUSE_REQUESTED => Self::Pausing,
            crate::shell::VIDEO_PAUSED => Self::Paused,
            crate::shell::VIDEO_RESUME_REQUESTED => Self::Resuming,
            crate::shell::RECORDING_STOP | crate::shell::RECORDING_CANCEL => Self::Closing,
            _ => Self::Recording,
        }
    }
}

/// As duas fontes de áudio da gravação (D2). O MVP usa o dispositivo padrão de
/// cada uma; escolher device está fora de escopo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AudioSource {
    System,
    Microphone,
}

impl AudioSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Sistema",
            Self::Microphone => "Microfone",
        }
    }
}

/// Estado de uma fonte, como o HUD o mostra. `available: false` nunca impede a
/// gravação (RULE-video-recording-03): a fonte aparece indisponível e o vídeo
/// sai com o que existia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSourceState {
    pub source: AudioSource,
    pub available: bool,
    pub muted: bool,
    /// Por que a fonte não está disponível. `None` quando ela está.
    pub detail: Option<String>,
}

/// Ponte entre o HUD, que mnuda o mudo, e a thread do encoder, que é dona das
/// fontes. Um `Mutex` de quatro campos consultado a cada 250 ms não disputa
/// nada, e evita espalhar átomos por duas threads para o mesmo dado.
#[derive(Debug)]
pub struct AudioControl {
    states: Mutex<Vec<AudioSourceState>>,
}

impl Default for AudioControl {
    fn default() -> Self {
        Self {
            states: Mutex::new(
                [AudioSource::System, AudioSource::Microphone]
                    .into_iter()
                    .map(|source| AudioSourceState {
                        source,
                        available: false,
                        muted: false,
                        detail: None,
                    })
                    .collect(),
            ),
        }
    }
}

impl AudioControl {
    pub fn snapshot(&self) -> Vec<AudioSourceState> {
        self.states
            .lock()
            .map(|states| states.clone())
            .unwrap_or_default()
    }

    /// O HUD silencia uma fonte. A gravação não é interrompida
    /// (BR-video-recording-04): a partir daqui aquela fonte entra como silêncio.
    pub fn set_muted(&self, source: AudioSource, muted: bool) {
        if let Ok(mut states) = self.states.lock()
            && let Some(state) = states.iter_mut().find(|state| state.source == source)
        {
            state.muted = muted;
        }
    }

    pub fn is_muted(&self, source: AudioSource) -> bool {
        self.snapshot()
            .iter()
            .find(|state| state.source == source)
            .is_some_and(|state| state.muted)
    }

    /// A thread do encoder publica o que conseguiu abrir. Preserva o mudo que o
    /// operador já tenha escolhido: disponibilidade e mudo são decisões de donos
    /// diferentes.
    pub fn publish_availability(&self, source: AudioSource, available: bool, detail: Option<String>) {
        if let Ok(mut states) = self.states.lock()
            && let Some(state) = states.iter_mut().find(|state| state.source == source)
        {
            state.available = available;
            state.detail = detail;
        }
    }

    /// Rótulos das fontes que de fato entraram no arquivo, para o catálogo.
    pub fn recorded_labels(&self) -> Vec<String> {
        self.snapshot()
            .iter()
            .filter(|state| state.available && !state.muted)
            .map(|state| state.source.label().to_string())
            .collect()
    }
}

/// Custo da gravação num instante, como o worker o mede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoTick {
    pub elapsed_ms: u64,
    pub bytes_written: u64,
    pub disk_warning: bool,
    pub phase: VideoPhase,
}

/// Custo da gravação ao vivo. Sem teto de duração, é este o feedback que
/// substitui a barra de progresso que não pode existir (RULE-video-recording-08):
/// só grandezas que crescem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoProgress {
    pub session_id: String,
    pub elapsed_ms: u64,
    pub bytes_written: u64,
    /// Disco entrando na faixa de risco; a gravação continua até o piso.
    pub disk_warning: bool,
    pub phase: VideoPhase,
    /// Fontes de áudio ativas, indisponíveis ou silenciadas
    /// (AC-video-recording-05 e AC-video-recording-09).
    pub audio_sources: Vec<AudioSourceState>,
}

/// Por que a gravação terminou. Só `Cancelled` descarta o arquivo
/// (RULE-video-recording-04 e RULE-video-recording-05).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoFinishReason {
    Stopped,
    Cancelled,
    TargetLost(String),
    DiskExhausted(String),
    Interrupted(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VideoStatus {
    /// O worker ainda está escrevendo neste arquivo. Só o catálogo usa este
    /// estado; `classify_finish` nunca o devolve.
    Recording,
    Ready,
    Partial,
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoFailure {
    pub code: String,
    pub message: String,
    pub recoverable: bool,
}

/// Ativo de vídeo pronto. Espelha `CaptureAsset` no que o ciclo de vida usa —
/// path absoluto, retenção, `kept` — e acrescenta o que só um arquivo com tempo
/// tem: duração e tamanho.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoAsset {
    pub id: String,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub duration_ms: u64,
    pub size_bytes: u64,
    pub kept: bool,
    pub created_at_ms: u64,
    pub expires_at_ms: Option<u64>,
}

/// O que a janela principal recebe ao fim da gravação. O vídeo não passa pela
/// revisão de frames: ela existe para escolher PNGs e não tem o que decidir aqui.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoResult {
    pub session_id: String,
    pub asset: VideoAsset,
    pub status: VideoStatus,
    pub failure: Option<VideoFailure>,
}

/// Último quadro composto da gravação, em BGRA. Vira o pôster do item de
/// histórico: um vídeo sem miniatura deixaria a prévia da biblioteca vazia, e
/// o primeiro frame de uma tela ainda em transição diz menos que o último.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosterFrame {
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Sufixo do pôster ao lado do vídeo. Segue a forma `{arquivo}.{sufixo}` que
/// `atomic_file::set_marker` já usa para o marcador `keep`.
pub const POSTER_SUFFIX: &str = "poster.png";

/// Caminho do pôster de um vídeo. `None` quando o path não tem nome de arquivo.
pub fn poster_path(video_path: &Path) -> Option<PathBuf> {
    let filename = video_path.file_name().and_then(|value| value.to_str())?;
    Some(video_path.with_file_name(format!("{filename}.{POSTER_SUFFIX}")))
}

/// Relatório do worker: o que ele conseguiu gravar e por que parou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoRunReport {
    pub duration_ms: u64,
    pub frame_count: u64,
    pub reason: VideoFinishReason,
    pub poster: Option<PosterFrame>,
}

impl VideoRunReport {
    pub fn interrupted(message: impl Into<String>) -> Self {
        Self {
            duration_ms: 0,
            frame_count: 0,
            reason: VideoFinishReason::Interrupted(message.into()),
            poster: None,
        }
    }
}

fn failure(code: &str, message: String) -> VideoFailure {
    VideoFailure {
        code: code.to_string(),
        message,
        recoverable: true,
    }
}

/// Traduz o fim da gravação no que a tela mostra.
///
/// A regra que importa: parar por perda de região, por disco ou por
/// interrupção continua entregando o vídeo gravado até ali. Só uma gravação sem
/// nenhum frame vira `Empty`.
pub fn classify_finish(reason: &VideoFinishReason, frame_count: u64) -> (VideoStatus, Option<VideoFailure>) {
    if frame_count == 0 {
        let detail = match reason {
            VideoFinishReason::TargetLost(message) => failure("target_lost", message.clone()),
            VideoFinishReason::DiskExhausted(message) => failure("disk_exhausted", message.clone()),
            VideoFinishReason::Interrupted(message) => {
                failure("recording_interrupted", message.clone())
            }
            VideoFinishReason::Stopped => failure(
                "zero_frames",
                "A gravação terminou antes de registrar qualquer imagem.".to_string(),
            ),
            VideoFinishReason::Cancelled => failure(
                "cancelled",
                "A gravação foi cancelada.".to_string(),
            ),
        };
        return (VideoStatus::Empty, Some(detail));
    }
    match reason {
        VideoFinishReason::Stopped => (VideoStatus::Ready, None),
        VideoFinishReason::Cancelled => (
            VideoStatus::Empty,
            Some(failure("cancelled", "A gravação foi cancelada.".to_string())),
        ),
        VideoFinishReason::TargetLost(message) => (
            VideoStatus::Partial,
            Some(failure("target_lost", message.clone())),
        ),
        VideoFinishReason::DiskExhausted(message) => (
            VideoStatus::Partial,
            Some(failure("disk_exhausted", message.clone())),
        ),
        VideoFinishReason::Interrupted(message) => (
            VideoStatus::Partial,
            Some(failure("recording_interrupted", message.clone())),
        ),
    }
}

/// Nome do arquivo de vídeo.
///
/// Mantém o prefixo `capture-` e o par timestamp + UUID que
/// `assets::validate_catalogued_capture_filename` já exige, porque aquela
/// validação é agnóstica de extensão: o vídeo entra no mesmo diretório
/// gerenciado e passa pela mesma checagem de nome que os PNGs.
pub fn video_filename(timestamp: &str, id: &Uuid) -> String {
    format!("capture-{timestamp}-{id}.mp4")
}

/// Reserva o arquivo da gravação e devolve identificador, caminho definitivo e o
/// instante de criação. O encoder escreve neste nome desde o primeiro byte.
pub fn reserve_video_file(directory: &Path) -> AppResult<(String, PathBuf, u64)> {
    let id = Uuid::new_v4();
    let now = OffsetDateTime::now_utc();
    let timestamp = now
        .format(&format_description!(
            "[year][month][day]-[hour][minute][second]"
        ))
        .map_err(|_| AppError::internal("A data da gravação não pôde ser formatada."))?;
    let path = atomic_file::reserve_new_path(directory, &video_filename(&timestamp, &id))?;
    let created_at_ms = u64::try_from(now.unix_timestamp_nanos() / 1_000_000)
        .map_err(|_| AppError::internal("O relógio do sistema retornou uma data inválida."))?;
    Ok((id.to_string(), path, created_at_ms))
}

/// Fora do Windows a gravação de vídeo não existe: o app é instalável apenas
/// nele. O módulo existe para que `commands.rs` continue compilando em outros
/// alvos sem espalhar `cfg` pelo caminho de produção.
#[cfg(not(target_os = "windows"))]
pub mod session {
    use std::sync::{Arc, atomic::AtomicU8, mpsc::SyncSender};

    use super::{AppResult, AudioControl, Path, PhysicalRect, VideoRunReport, VideoTick};
    use crate::AppError;

    pub fn run(
        _region: PhysicalRect,
        _path: &Path,
        _control: &AtomicU8,
        _audio_control: &Arc<AudioControl>,
        ready: &SyncSender<AppResult<()>>,
        _on_tick: &dyn Fn(VideoTick),
    ) -> Option<VideoRunReport> {
        let _ = ready.send(Err(AppError::capture_unavailable(
            "A gravação de vídeo existe apenas no aplicativo Windows.",
        )));
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stopped_recording_with_frames_is_simply_ready() {
        let (status, failure) = classify_finish(&VideoFinishReason::Stopped, 120);
        assert_eq!(status, VideoStatus::Ready);
        assert!(failure.is_none());
    }

    /// RULE-video-recording-04: qualquer fim que não seja Cancelar preserva o
    /// gravado. O usuário fica com o vídeo e com o motivo, não com um dos dois.
    #[test]
    fn losing_the_display_or_the_disk_still_hands_over_the_recorded_video() {
        for reason in [
            VideoFinishReason::TargetLost("O monitor foi desconectado.".to_string()),
            VideoFinishReason::DiskExhausted("O disco está acabando.".to_string()),
            VideoFinishReason::Interrupted("O worker caiu.".to_string()),
        ] {
            let (status, failure) = classify_finish(&reason, 90);
            assert_eq!(status, VideoStatus::Partial);
            assert!(failure.is_some(), "o motivo precisa chegar à tela");
        }
    }

    #[test]
    fn a_recording_without_a_single_frame_is_empty_and_says_why() {
        let (status, failure) = classify_finish(&VideoFinishReason::Stopped, 0);
        assert_eq!(status, VideoStatus::Empty);
        assert_eq!(failure.unwrap().code, "zero_frames");

        let (status, failure) = classify_finish(
            &VideoFinishReason::TargetLost("Monitor removido.".to_string()),
            0,
        );
        assert_eq!(status, VideoStatus::Empty);
        assert_eq!(failure.unwrap().code, "target_lost");
    }

    /// O nome precisa passar pela validação de captura gerenciada que já existe:
    /// prefixo, timestamp de 15 caracteres e UUID.
    #[test]
    fn the_video_filename_keeps_the_managed_capture_shape() {
        let id = Uuid::nil();
        let name = video_filename("20260902-143001", &id);
        assert_eq!(
            name,
            "capture-20260902-143001-00000000-0000-0000-0000-000000000000.mp4"
        );
        assert!(name.starts_with("capture-"));
        assert!(name.ends_with(".mp4"));
    }

    #[test]
    fn the_disk_warning_band_sits_above_the_floor_that_stops_the_recording() {
        assert!(VIDEO_DISK_WARNING_BYTES > VIDEO_DISK_FLOOR_BYTES);
    }
}
