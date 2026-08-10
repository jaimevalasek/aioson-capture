use std::{ffi::c_void, mem::size_of};

use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleBitmap,
    CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HDC, HGDIOBJ,
    ReleaseDC, SRCCOPY, SelectObject,
};

use crate::{
    AppError, AppResult,
    capture::{
        backend::CaptureBackend,
        geometry::{PhysicalRect, RgbaFrame, bounded_rgba_len, validate_selection},
    },
};

pub struct WindowsGdiBackend;

const MAX_GDI_FRAME_BYTES: usize = 192 * 1024 * 1024;

impl CaptureBackend for WindowsGdiBackend {
    fn capture_region(&self, region: PhysicalRect) -> AppResult<RgbaFrame> {
        validate_selection(region, region)?;
        let width = i32::try_from(region.width)
            .map_err(|_| AppError::capture_unavailable("A largura excede o limite do GDI."))?;
        let height = i32::try_from(region.height)
            .map_err(|_| AppError::capture_unavailable("A altura excede o limite do GDI."))?;
        bounded_rgba_len(region.width, region.height, MAX_GDI_FRAME_BYTES)?;
        unsafe { capture_region_inner(region, width, height) }
    }
}

unsafe fn capture_region_inner(
    region: PhysicalRect,
    width: i32,
    height: i32,
) -> AppResult<RgbaFrame> {
    let screen_dc = unsafe { GetDC(None) };
    if screen_dc.is_invalid() {
        return Err(AppError::capture_unavailable(
            "O Windows não disponibilizou o desktop para captura.",
        ));
    }

    let memory_dc = unsafe { CreateCompatibleDC(Some(screen_dc)) };
    if memory_dc.is_invalid() {
        unsafe { ReleaseDC(None, screen_dc) };
        return Err(AppError::capture_unavailable(
            "O Windows não criou o contexto de captura.",
        ));
    }

    let bitmap = unsafe { CreateCompatibleBitmap(screen_dc, width, height) };
    if bitmap.is_invalid() {
        release_contexts(screen_dc, memory_dc);
        return Err(AppError::capture_unavailable(
            "O Windows não criou o bitmap de captura.",
        ));
    }

    let bitmap_object = HGDIOBJ(bitmap.0);
    let previous_object = unsafe { SelectObject(memory_dc, bitmap_object) };
    if previous_object.is_invalid() {
        let _ = unsafe { DeleteObject(bitmap_object) };
        release_contexts(screen_dc, memory_dc);
        return Err(AppError::capture_unavailable(
            "O bitmap de captura não pôde ser selecionado.",
        ));
    }

    let result =
        unsafe { read_selected_bitmap(screen_dc, memory_dc, bitmap, region, width, height) };
    unsafe { SelectObject(memory_dc, previous_object) };
    let _ = unsafe { DeleteObject(bitmap_object) };
    release_contexts(screen_dc, memory_dc);
    result
}

unsafe fn read_selected_bitmap(
    screen_dc: HDC,
    memory_dc: HDC,
    bitmap: windows::Win32::Graphics::Gdi::HBITMAP,
    region: PhysicalRect,
    width: i32,
    height: i32,
) -> AppResult<RgbaFrame> {
    unsafe {
        BitBlt(
            memory_dc,
            0,
            0,
            width,
            height,
            Some(screen_dc),
            region.x,
            region.y,
            SRCCOPY | CAPTUREBLT,
        )
    }
    .map_err(|_| AppError::capture_unavailable("O Windows não copiou a região selecionada."))?;

    let byte_length = bounded_rgba_len(region.width, region.height, MAX_GDI_FRAME_BYTES)?;
    let mut bgra = vec![0_u8; byte_length];
    let mut bitmap_info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let copied_rows = unsafe {
        GetDIBits(
            memory_dc,
            bitmap,
            0,
            region.height,
            Some(bgra.as_mut_ptr().cast::<c_void>()),
            &mut bitmap_info,
            DIB_RGB_COLORS,
        )
    };
    if copied_rows != height {
        return Err(AppError::capture_unavailable(
            "O Windows retornou um bitmap incompleto.",
        ));
    }

    for pixel in bgra.chunks_exact_mut(4) {
        pixel.swap(0, 2);
        pixel[3] = u8::MAX;
    }
    Ok(RgbaFrame {
        pixels: bgra,
        width: region.width,
        height: region.height,
    })
}

fn release_contexts(screen_dc: HDC, memory_dc: HDC) {
    let _ = unsafe { DeleteDC(memory_dc) };
    unsafe { ReleaseDC(None, screen_dc) };
}
