pub mod backend;
pub mod geometry;
pub mod motion;
pub mod protection;
pub mod sequence;
#[cfg(target_os = "windows")]
pub mod windows_dxgi;
#[cfg(target_os = "windows")]
pub mod windows_gdi;

use std::{io::Cursor, path::Path};

use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use serde::{Deserialize, Serialize};
use time::{OffsetDateTime, macros::format_description};
use uuid::Uuid;

use crate::{
    AppError, AppResult,
    assets::{self, atomic_file},
};
use backend::CaptureBackend;
use geometry::{PhysicalRect, RgbaFrame};
use protection::CaptureNotes;

pub const DEFAULT_RETENTION_MS: u64 = 24 * 60 * 60 * 1_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureAsset {
    pub id: String,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub kept: bool,
    pub created_at_ms: u64,
    pub expires_at_ms: Option<u64>,
}

impl CaptureAsset {
    pub fn renew_retention(&mut self) -> AppResult<()> {
        self.renew_retention_at(now_ms()?)
    }

    pub fn renew_retention_at(&mut self, now_ms: u64) -> AppResult<()> {
        if !self.kept {
            self.expires_at_ms = Some(now_ms.saturating_add(DEFAULT_RETENTION_MS));
        }
        Ok(())
    }

    pub fn set_kept(&mut self, kept: bool) -> AppResult<()> {
        let expires_at_ms = if kept {
            None
        } else {
            Some(now_ms()?.saturating_add(DEFAULT_RETENTION_MS))
        };
        self.kept = kept;
        self.expires_at_ms = expires_at_ms;
        Ok(())
    }
}

pub fn capture_and_store(captures_dir: &Path, region: PhysicalRect) -> AppResult<CaptureAsset> {
    let backend = backend::platform_backend();
    capture_with_backend(backend.as_ref(), captures_dir, region)
}

/// Captura os pixels sem tocar o disco. A gravação por mudança sonda a tela com isto:
/// só vira PNG quando a comparação decide que a tela mudou.
pub fn capture_frame(region: PhysicalRect) -> AppResult<RgbaFrame> {
    let backend = backend::platform_backend();
    capture_frame_with_backend(backend.as_ref(), region)
}

/// Captura da imagem congelada: os pixels e as notas de área protegida que o
/// overlay mostra na barra (AC-adjustable-selection-16/17). Os retângulos das
/// notas são relativos à origem de `region`.
pub fn capture_frame_with_notes(region: PhysicalRect) -> AppResult<(RgbaFrame, CaptureNotes)> {
    #[cfg(target_os = "windows")]
    {
        let (frame, recovered) =
            windows_dxgi::WindowsDxgiBackend.capture_region_with_recovery(region)?;
        validate_rgba_frame(&frame)?;
        let declared = protection::declared_protected_windows(region);
        let blocked = protection::blocked_regions(&declared, &recovered, region);
        Ok((frame, CaptureNotes { recovered, blocked }))
    }
    #[cfg(not(target_os = "windows"))]
    {
        capture_frame(region).map(|frame| (frame, CaptureNotes::default()))
    }
}

pub fn capture_frame_with_backend(
    backend: &dyn CaptureBackend,
    region: PhysicalRect,
) -> AppResult<RgbaFrame> {
    let frame = backend.capture_region(region)?;
    validate_rgba_frame(&frame)?;
    Ok(frame)
}

pub fn capture_with_backend(
    backend: &dyn CaptureBackend,
    captures_dir: &Path,
    region: PhysicalRect,
) -> AppResult<CaptureAsset> {
    let frame = capture_frame_with_backend(backend, region)?;
    store_frame(captures_dir, &frame)
}

pub fn store_frame(captures_dir: &Path, frame: &RgbaFrame) -> AppResult<CaptureAsset> {
    let png = encode_png(frame)?;
    let id = Uuid::new_v4();
    let now = OffsetDateTime::now_utc();
    let timestamp = now
        .format(&format_description!(
            "[year][month][day]-[hour][minute][second]"
        ))
        .map_err(|_| AppError::internal("A data da captura não pôde ser formatada."))?;
    let filename = format!("capture-{timestamp}-{id}.png");
    let path = atomic_file::write_new_png(captures_dir, &filename, &png)?;
    let created_at_ms = timestamp_ms(now)?;

    Ok(CaptureAsset {
        id: id.to_string(),
        path: assets::user_visible_path(&path),
        width: frame.width,
        height: frame.height,
        kept: false,
        created_at_ms,
        expires_at_ms: Some(created_at_ms.saturating_add(DEFAULT_RETENTION_MS)),
    })
}

fn now_ms() -> AppResult<u64> {
    timestamp_ms(OffsetDateTime::now_utc())
}

fn timestamp_ms(value: OffsetDateTime) -> AppResult<u64> {
    u64::try_from(value.unix_timestamp_nanos() / 1_000_000)
        .map_err(|_| AppError::internal("O relógio do sistema retornou uma data inválida."))
}

fn validate_rgba_frame(frame: &RgbaFrame) -> AppResult<()> {
    let expected = usize::try_from(frame.width)
        .ok()
        .and_then(|width| width.checked_mul(usize::try_from(frame.height).ok()?))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| AppError::capture_unavailable("O frame excede o limite de memória."))?;
    if frame.width == 0 || frame.height == 0 || frame.pixels.len() != expected {
        return Err(AppError::capture_unavailable(
            "O driver retornou um frame incompleto.",
        ));
    }
    Ok(())
}

pub fn encode_png(frame: &RgbaFrame) -> AppResult<Vec<u8>> {
    let mut cursor = Cursor::new(Vec::new());
    PngEncoder::new(&mut cursor).write_image(
        &frame.pixels,
        frame.width,
        frame.height,
        ExtendedColorType::Rgba8,
    )?;
    Ok(cursor.into_inner())
}
