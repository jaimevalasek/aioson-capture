//! Escolha do modo sobre a região marcada pelo atalho "Selecionar e escolher"
//! (CAP-select-then-choose-start).

use crate::{AppError, AppResult, shell::CaptureMode};

/// Modo com que a região é armada. É a única autoridade sobre o modo pedido
/// pelo overlay (RULE-select-then-choose-04):
///
/// - a seleção aberta pelo fluxo de escolha (`Screenshot` com `choose_mode`)
///   arma só 30 s (`Recording`) ou Vídeo;
/// - a seleção do print sem o fluxo continua sem armado;
/// - a seleção de 30 s ou de Vídeo arma no próprio modo, com ou sem pedido.
pub fn resolve_arm_mode(
    context_mode: CaptureMode,
    choose_mode: bool,
    requested: Option<CaptureMode>,
) -> AppResult<CaptureMode> {
    match (context_mode, requested) {
        (CaptureMode::Screenshot, Some(mode @ (CaptureMode::Recording | CaptureMode::Video)))
            if choose_mode =>
        {
            Ok(mode)
        }
        (CaptureMode::Screenshot, _) if choose_mode => Err(AppError::new(
            "invalid_mode",
            "Escolha 30 s ou Vídeo para preparar a gravação.",
            true,
        )),
        (CaptureMode::Screenshot, _) => Err(AppError::new(
            "invalid_mode",
            "A seleção atual foi iniciada para um screenshot.",
            true,
        )),
        (mode, None) => Ok(mode),
        (mode, Some(requested)) if requested == mode => Ok(mode),
        (_, Some(_)) => Err(AppError::new(
            "invalid_mode",
            "A seleção atual foi iniciada para outro modo.",
            true,
        )),
    }
}
