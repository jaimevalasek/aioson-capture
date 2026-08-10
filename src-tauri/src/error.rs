use serde::Serialize;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Clone, Error, Serialize)]
#[error("{message}")]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: String,
    pub message: String,
    pub recoverable: bool,
}

impl AppError {
    pub fn new(code: impl Into<String>, message: impl Into<String>, recoverable: bool) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            recoverable,
        }
    }

    pub fn invalid_selection(message: impl Into<String>) -> Self {
        Self::new("invalid_selection", message, true)
    }

    pub fn capture_unavailable(message: impl Into<String>) -> Self {
        Self::new("capture_unavailable", message, true)
    }

    pub fn target_lost(message: impl Into<String>) -> Self {
        Self::new("target_lost", message, true)
    }

    pub fn file_unavailable(message: impl Into<String>) -> Self {
        Self::new("file_unavailable", message, true)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new("internal_error", message, true)
    }
}

impl From<std::io::Error> for AppError {
    fn from(_: std::io::Error) -> Self {
        Self::file_unavailable("Não foi possível acessar o arquivo local.")
    }
}

impl From<tauri::Error> for AppError {
    fn from(_: tauri::Error) -> Self {
        Self::internal("Uma janela nativa não pôde concluir a operação.")
    }
}

impl From<image::ImageError> for AppError {
    fn from(_: image::ImageError) -> Self {
        Self::file_unavailable("O PNG local está ausente ou não pode ser lido.")
    }
}
