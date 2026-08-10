use std::{io::Cursor, path::Path};

use image::{
    ExtendedColorType, ImageEncoder, ImageFormat, ImageReader, Limits, codecs::png::PngEncoder,
};

use crate::{AppError, AppResult, assets::atomic_file, capture::CaptureAsset};

const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
const MAX_EDIT_PNG_BYTES: usize = 160 * 1024 * 1024;
const MAX_EDIT_DIMENSION: u32 = 16_384;
const MAX_EDIT_ALLOC_BYTES: u64 = 192 * 1024 * 1024;

pub fn persist_flattened_png(
    destination: &Path,
    input: &[u8],
    expected_width: u32,
    expected_height: u32,
) -> AppResult<()> {
    let sanitized = sanitize_flattened_png(input, expected_width, expected_height)?;
    atomic_file::replace_png(destination, &sanitized)?;
    Ok(())
}

pub fn sanitize_flattened_png(
    input: &[u8],
    expected_width: u32,
    expected_height: u32,
) -> AppResult<Vec<u8>> {
    if input.len() < PNG_SIGNATURE.len()
        || input.len() > MAX_EDIT_PNG_BYTES
        || &input[..PNG_SIGNATURE.len()] != PNG_SIGNATURE
    {
        return Err(AppError::new(
            "invalid_edit",
            "A revisão enviada pelo editor não é um PNG dentro do limite seguro.",
            true,
        ));
    }
    if expected_width == 0
        || expected_height == 0
        || expected_width > MAX_EDIT_DIMENSION
        || expected_height > MAX_EDIT_DIMENSION
    {
        return Err(AppError::new(
            "invalid_edit",
            "As dimensões da captura não são suportadas pelo editor.",
            true,
        ));
    }

    let mut reader = ImageReader::with_format(Cursor::new(input), ImageFormat::Png);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDIT_DIMENSION);
    limits.max_image_height = Some(MAX_EDIT_DIMENSION);
    limits.max_alloc = Some(MAX_EDIT_ALLOC_BYTES);
    reader.limits(limits);
    let decoded = reader.decode().map_err(|_| {
        AppError::new(
            "invalid_edit",
            "A revisão do editor não pôde ser decodificada com segurança.",
            true,
        )
    })?;
    if decoded.width() != expected_width || decoded.height() != expected_height {
        return Err(AppError::new(
            "invalid_edit",
            "A revisão não corresponde às dimensões da captura atual.",
            true,
        ));
    }

    // Re-encoding only RGBA pixels intentionally strips ancillary PNG chunks,
    // layers and any recoverable pre-redaction representation.
    let pixels = decoded.into_rgba8();
    let mut output = Cursor::new(Vec::new());
    PngEncoder::new(&mut output)
        .write_image(
            pixels.as_raw(),
            expected_width,
            expected_height,
            ExtendedColorType::Rgba8,
        )
        .map_err(|_| AppError::file_unavailable("A revisão não pôde ser reencodada."))?;
    Ok(output.into_inner())
}

pub fn make_preview_png(input: &[u8], max_width: u32, max_height: u32) -> AppResult<Vec<u8>> {
    if max_width == 0 || max_height == 0 || max_width > 2_048 || max_height > 2_048 {
        return Err(AppError::new(
            "invalid_preview",
            "O tamanho solicitado para o preview não é suportado.",
            true,
        ));
    }
    if input.len() < PNG_SIGNATURE.len()
        || input.len() > MAX_EDIT_PNG_BYTES
        || &input[..PNG_SIGNATURE.len()] != PNG_SIGNATURE
    {
        return Err(AppError::file_unavailable(
            "O frame não contém um PNG dentro do limite seguro.",
        ));
    }

    let mut reader = ImageReader::with_format(Cursor::new(input), ImageFormat::Png);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDIT_DIMENSION);
    limits.max_image_height = Some(MAX_EDIT_DIMENSION);
    limits.max_alloc = Some(MAX_EDIT_ALLOC_BYTES);
    reader.limits(limits);
    let thumbnail = reader
        .decode()
        .map_err(|_| AppError::file_unavailable("O frame não pôde ser decodificado."))?
        .thumbnail(max_width, max_height)
        .into_rgba8();
    let mut output = Cursor::new(Vec::new());
    PngEncoder::new(&mut output)
        .write_image(
            thumbnail.as_raw(),
            thumbnail.width(),
            thumbnail.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(|_| AppError::file_unavailable("O thumbnail não pôde ser reencodado."))?;
    Ok(output.into_inner())
}

pub fn require_asset_by_id(
    current: Option<CaptureAsset>,
    asset_id: &str,
) -> AppResult<CaptureAsset> {
    current.filter(|asset| asset.id == asset_id).ok_or_else(|| {
        AppError::file_unavailable("A captura editada não corresponde ao item atualmente aberto.")
    })
}
