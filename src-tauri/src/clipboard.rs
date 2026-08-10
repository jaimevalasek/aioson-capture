use std::{
    io::Cursor,
    path::{Path, PathBuf},
};

use image::{ImageFormat, ImageReader, Limits};
use tauri::{AppHandle, Runtime, image::Image};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::{AppError, AppResult, assets};

const MAX_CLIPBOARD_PIXELS: u64 = 40_000_000;
const MAX_CLIPBOARD_DIMENSION: u32 = 32_768;
const MAX_CLIPBOARD_ALLOC_BYTES: u64 = 192 * 1024 * 1024;

pub fn quote_absolute_path(path: &Path) -> AppResult<String> {
    let user_path = assets::user_visible_path(path);
    if !Path::new(&user_path).is_absolute() {
        return Err(AppError::file_unavailable(
            "Somente paths absolutos podem ser copiados.",
        ));
    }
    Ok(format!("\"{user_path}\""))
}

pub fn copy_path<R: Runtime>(app: &AppHandle<R>, path: &Path) -> AppResult<()> {
    let quoted = quote_absolute_path(path)?;
    app.clipboard().write_text(quoted).map_err(|_| {
        AppError::new(
            "clipboard_unavailable",
            "O clipboard não aceitou o path.",
            true,
        )
    })
}

pub fn quote_absolute_paths(paths: &[PathBuf]) -> AppResult<String> {
    if paths.is_empty() || paths.len() > 30 {
        return Err(AppError::new(
            "invalid_path_batch",
            "Selecione entre 1 e 30 paths para copiar.",
            true,
        ));
    }
    paths
        .iter()
        .map(|path| quote_absolute_path(path))
        .collect::<AppResult<Vec<_>>>()
        .map(|quoted| quoted.join(", "))
}

pub fn copy_paths<R: Runtime>(app: &AppHandle<R>, paths: &[PathBuf]) -> AppResult<()> {
    let quoted = quote_absolute_paths(paths)?;
    app.clipboard().write_text(quoted).map_err(|_| {
        AppError::new(
            "clipboard_unavailable",
            "O clipboard não aceitou o lote de paths.",
            true,
        )
    })
}

pub fn copy_png<R: Runtime>(app: &AppHandle<R>, png: &[u8]) -> AppResult<()> {
    let (pixels, width, height) = decode_png_for_clipboard(png)?;
    let image = Image::new_owned(pixels, width, height);
    app.clipboard().write_image(&image).map_err(|_| {
        AppError::new(
            "clipboard_unavailable",
            "O clipboard não aceitou a imagem.",
            true,
        )
    })
}

pub fn decode_png_for_clipboard(png: &[u8]) -> AppResult<(Vec<u8>, u32, u32)> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_CLIPBOARD_DIMENSION);
    limits.max_image_height = Some(MAX_CLIPBOARD_DIMENSION);
    limits.max_alloc = Some(MAX_CLIPBOARD_ALLOC_BYTES);

    let mut reader = ImageReader::with_format(Cursor::new(png), ImageFormat::Png);
    reader.limits(limits);
    let rgba = reader.decode()?.into_rgba8();
    let width = rgba.width();
    let height = rgba.height();
    if u64::from(width).saturating_mul(u64::from(height)) > MAX_CLIPBOARD_PIXELS {
        return Err(AppError::file_unavailable(
            "O PNG excede o limite seguro para o clipboard.",
        ));
    }
    Ok((rgba.into_raw(), width, height))
}
