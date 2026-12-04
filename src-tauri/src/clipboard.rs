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

/// Motivo mostrado na barra da região quando a cópia combinada falha
/// (AC-adjustable-selection-14): nada foi gravado e a região continua marcada.
pub const COPY_REFUSED_MESSAGE: &str = "O clipboard não aceitou a cópia. Nada foi gravado; a região continua marcada. Tente Copiar de novo ou use Salvar.";

const BITMAP_INFO_HEADER_LEN: usize = 40;

fn copy_refused() -> AppError {
    AppError::new("clipboard_unavailable", COPY_REFUSED_MESSAGE, true)
}

/// `CF_DIB` de 32 bits (BITMAPINFOHEADER + linhas de baixo para cima em BGRA).
/// É o formato que Paint, Word e os chats leem quando o PNG registrado não serve.
pub fn dib_from_rgba(pixels: &[u8], width: u32, height: u32) -> AppResult<Vec<u8>> {
    let row_len = usize::try_from(width)
        .ok()
        .and_then(|width| width.checked_mul(4))
        .ok_or_else(copy_refused)?;
    let rows = usize::try_from(height).map_err(|_| copy_refused())?;
    let image_len = row_len.checked_mul(rows).ok_or_else(copy_refused)?;
    if width == 0 || height == 0 || pixels.len() != image_len {
        return Err(copy_refused());
    }
    let signed_width = i32::try_from(width).map_err(|_| copy_refused())?;
    let signed_height = i32::try_from(height).map_err(|_| copy_refused())?;
    let image_size = u32::try_from(image_len).map_err(|_| copy_refused())?;

    let mut dib = Vec::with_capacity(BITMAP_INFO_HEADER_LEN + image_len);
    dib.extend_from_slice(&(BITMAP_INFO_HEADER_LEN as u32).to_le_bytes());
    dib.extend_from_slice(&signed_width.to_le_bytes());
    // Altura positiva: as linhas vão de baixo para cima.
    dib.extend_from_slice(&signed_height.to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes()); // planes
    dib.extend_from_slice(&32u16.to_le_bytes()); // bit count
    dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    dib.extend_from_slice(&image_size.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes()); // x pixels per meter
    dib.extend_from_slice(&0i32.to_le_bytes()); // y pixels per meter
    dib.extend_from_slice(&0u32.to_le_bytes()); // colors used
    dib.extend_from_slice(&0u32.to_le_bytes()); // colors important
    for row in pixels.chunks_exact(row_len).rev() {
        for pixel in row.chunks_exact(4) {
            dib.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    Ok(dib)
}

/// `CF_UNICODETEXT`: UTF-16 terminado em NUL.
pub fn clipboard_text_utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Imagem e caminho numa única sessão do clipboard (RULE-adjustable-selection-05).
///
/// O terminal lê `CF_UNICODETEXT` e cola o caminho entre aspas; Paint e os chats
/// leem `CF_DIB` ou o PNG registrado e colam a imagem. Escrever os três depois de
/// um só `EmptyClipboard` evita que uma cópia apague a outra.
pub fn copy_png_and_path<R: Runtime>(app: &AppHandle<R>, png: &[u8], path: &Path) -> AppResult<()> {
    let quoted = quote_absolute_path(path)?;
    let (pixels, width, height) = decode_png_for_clipboard(png)?;
    let dib = dib_from_rgba(&pixels, width, height)?;
    drop(pixels);
    let text = clipboard_text_utf16(&quoted);
    write_clipboard_formats(app, &dib, png, &text)
}

#[cfg(target_os = "windows")]
fn write_clipboard_formats<R: Runtime>(
    app: &AppHandle<R>,
    dib: &[u8],
    png: &[u8],
    text: &[u16],
) -> AppResult<()> {
    use tauri::Manager;
    use windows::{
        Win32::{
            Foundation::HWND,
            System::{
                DataExchange::{
                    CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW,
                },
                Ole::{CF_DIB, CF_UNICODETEXT},
            },
        },
        core::w,
    };

    /// Fecha o clipboard em qualquer saída, inclusive no meio da escrita.
    struct OpenSession;
    impl Drop for OpenSession {
        fn drop(&mut self) {
            let _ = unsafe { CloseClipboard() };
        }
    }

    let owner: Option<HWND> = app
        .get_webview_window("capture")
        .and_then(|window| window.hwnd().ok())
        .map(|hwnd| HWND(hwnd.0 as _));
    // Outro processo pode estar com o clipboard aberto por alguns milissegundos.
    let mut opened = false;
    for attempt in 0..10 {
        if unsafe { OpenClipboard(owner) }.is_ok() {
            opened = true;
            break;
        }
        if attempt < 9 {
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
    }
    if !opened {
        return Err(copy_refused());
    }
    let _session = OpenSession;
    unsafe { EmptyClipboard() }.map_err(|_| copy_refused())?;

    let png_format = unsafe { RegisterClipboardFormatW(w!("PNG")) };
    if png_format == 0 {
        return Err(copy_refused());
    }
    set_clipboard_bytes(u32::from(CF_DIB.0), dib)?;
    set_clipboard_bytes(png_format, png)?;
    let text_bytes: Vec<u8> = text.iter().flat_map(|unit| unit.to_le_bytes()).collect();
    set_clipboard_bytes(u32::from(CF_UNICODETEXT.0), &text_bytes)
}

#[cfg(target_os = "windows")]
fn set_clipboard_bytes(format: u32, bytes: &[u8]) -> AppResult<()> {
    use windows::Win32::{
        Foundation::{GlobalFree, HANDLE},
        System::{
            DataExchange::SetClipboardData,
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
        },
    };

    let memory = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len()) }.map_err(|_| copy_refused())?;
    let target = unsafe { GlobalLock(memory) };
    if target.is_null() {
        let _ = unsafe { GlobalFree(Some(memory)) };
        return Err(copy_refused());
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), target.cast::<u8>(), bytes.len());
        // Devolve "erro" quando o contador de travas chega a zero: é o esperado.
        let _ = GlobalUnlock(memory);
    }
    if unsafe { SetClipboardData(format, Some(HANDLE(memory.0))) }.is_err() {
        // Sem sucesso a memória continua nossa.
        let _ = unsafe { GlobalFree(Some(memory)) };
        return Err(copy_refused());
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn write_clipboard_formats<R: Runtime>(
    _app: &AppHandle<R>,
    _dib: &[u8],
    _png: &[u8],
    _text: &[u16],
) -> AppResult<()> {
    Err(AppError::new(
        "clipboard_unavailable",
        "O clipboard não aceitou a imagem.",
        true,
    ))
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
