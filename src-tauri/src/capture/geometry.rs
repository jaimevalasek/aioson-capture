use serde::{Deserialize, Serialize};

use crate::{AppError, AppResult};

pub const MIN_SELECTION_EDGE: u32 = 12;
pub const MAX_SELECTION_PIXELS: u64 = 40_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhysicalPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhysicalRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl PhysicalRect {
    pub fn right(self) -> Option<i64> {
        i64::from(self.x).checked_add(i64::from(self.width))
    }

    pub fn bottom(self) -> Option<i64> {
        i64::from(self.y).checked_add(i64::from(self.height))
    }

    pub fn contains(self, other: Self) -> bool {
        let (Some(self_right), Some(self_bottom), Some(other_right), Some(other_bottom)) =
            (self.right(), self.bottom(), other.right(), other.bottom())
        else {
            return false;
        };

        other.x >= self.x
            && other.y >= self.y
            && other_right <= self_right
            && other_bottom <= self_bottom
    }

    pub fn pixels(self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayRotation {
    Identity,
    Rotate90,
    Rotate180,
    Rotate270,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaFrame {
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

pub fn normalize_drag(start: PhysicalPoint, end: PhysicalPoint) -> AppResult<PhysicalRect> {
    let left = start.x.min(end.x);
    let top = start.y.min(end.y);
    let width = i64::from(start.x).abs_diff(i64::from(end.x));
    let height = i64::from(start.y).abs_diff(i64::from(end.y));

    Ok(PhysicalRect {
        x: left,
        y: top,
        width: u32::try_from(width)
            .map_err(|_| AppError::invalid_selection("A largura selecionada é inválida."))?,
        height: u32::try_from(height)
            .map_err(|_| AppError::invalid_selection("A altura selecionada é inválida."))?,
    })
}

pub fn validate_selection(selection: PhysicalRect, display: PhysicalRect) -> AppResult<()> {
    if selection.width < MIN_SELECTION_EDGE || selection.height < MIN_SELECTION_EDGE {
        return Err(AppError::invalid_selection(format!(
            "Selecione pelo menos {MIN_SELECTION_EDGE} × {MIN_SELECTION_EDGE} pixels."
        )));
    }
    if selection.pixels() > MAX_SELECTION_PIXELS {
        return Err(AppError::invalid_selection(
            "A região excede o limite seguro de pixels.",
        ));
    }
    if !display.contains(selection) {
        return Err(AppError::invalid_selection(
            "A região deve permanecer inteiramente no display ativo.",
        ));
    }
    Ok(())
}

pub fn bounded_rgba_len(width: u32, height: u32, max_bytes: usize) -> AppResult<usize> {
    let length = usize::try_from(width)
        .ok()
        .and_then(|value| value.checked_mul(usize::try_from(height).ok()?))
        .and_then(|value| value.checked_mul(4))
        .ok_or_else(|| AppError::capture_unavailable("A região excede o limite de memória."))?;
    if width == 0 || height == 0 || length > max_bytes {
        return Err(AppError::capture_unavailable(
            "A região excede o limite seguro de memória.",
        ));
    }
    Ok(length)
}

pub fn rotate_bgra_to_rgba(
    source: &[u8],
    width: u32,
    height: u32,
    row_pitch: usize,
    rotation: DisplayRotation,
) -> AppResult<RgbaFrame> {
    let source_row_bytes = usize::try_from(width)
        .ok()
        .and_then(|value| value.checked_mul(4))
        .ok_or_else(|| AppError::capture_unavailable("Dimensões de frame inválidas."))?;
    let required = row_pitch
        .checked_mul(usize::try_from(height).unwrap_or(usize::MAX))
        .ok_or_else(|| AppError::capture_unavailable("Buffer de frame inválido."))?;
    if row_pitch < source_row_bytes || source.len() < required {
        return Err(AppError::capture_unavailable(
            "O driver retornou um frame incompleto.",
        ));
    }

    let (output_width, output_height) = match rotation {
        DisplayRotation::Identity | DisplayRotation::Rotate180 => (width, height),
        DisplayRotation::Rotate90 | DisplayRotation::Rotate270 => (height, width),
    };
    let output_len = usize::try_from(output_width)
        .ok()
        .and_then(|value| value.checked_mul(usize::try_from(output_height).ok()?))
        .and_then(|value| value.checked_mul(4))
        .ok_or_else(|| AppError::capture_unavailable("Dimensões de frame inválidas."))?;
    let mut pixels = vec![0_u8; output_len];

    for source_y in 0..height {
        for source_x in 0..width {
            let (destination_x, destination_y) = match rotation {
                DisplayRotation::Identity => (source_x, source_y),
                DisplayRotation::Rotate90 => (height - 1 - source_y, source_x),
                DisplayRotation::Rotate180 => (width - 1 - source_x, height - 1 - source_y),
                DisplayRotation::Rotate270 => (source_y, width - 1 - source_x),
            };
            let source_index = usize::try_from(source_y).unwrap_or(0) * row_pitch
                + usize::try_from(source_x).unwrap_or(0) * 4;
            let destination_index = (usize::try_from(destination_y).unwrap_or(0)
                * usize::try_from(output_width).unwrap_or(0)
                + usize::try_from(destination_x).unwrap_or(0))
                * 4;
            pixels[destination_index] = source[source_index + 2];
            pixels[destination_index + 1] = source[source_index + 1];
            pixels[destination_index + 2] = source[source_index];
            pixels[destination_index + 3] = source[source_index + 3];
        }
    }

    Ok(RgbaFrame {
        pixels,
        width: output_width,
        height: output_height,
    })
}

pub fn crop_rgba(frame: &RgbaFrame, region: PhysicalRect) -> AppResult<RgbaFrame> {
    let frame_bounds = PhysicalRect {
        x: 0,
        y: 0,
        width: frame.width,
        height: frame.height,
    };
    if region.width == 0 || region.height == 0 || !frame_bounds.contains(region) {
        return Err(AppError::capture_unavailable(
            "A região de recorte não está contida no frame.",
        ));
    }
    let expected_frame_len = usize::try_from(frame.width)
        .ok()
        .and_then(|width| width.checked_mul(usize::try_from(frame.height).ok()?))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| AppError::capture_unavailable("O frame excede o limite de memória."))?;
    if frame.pixels.len() != expected_frame_len {
        return Err(AppError::capture_unavailable(
            "O frame não contém todos os pixels esperados.",
        ));
    }

    let row_bytes = usize::try_from(region.width)
        .ok()
        .and_then(|value| value.checked_mul(4))
        .ok_or_else(|| AppError::capture_unavailable("Região inválida para recorte."))?;
    let output_len = row_bytes
        .checked_mul(usize::try_from(region.height).unwrap_or(usize::MAX))
        .ok_or_else(|| AppError::capture_unavailable("Região inválida para recorte."))?;
    let mut pixels = Vec::with_capacity(output_len);
    let frame_row_bytes = usize::try_from(frame.width).unwrap_or(0) * 4;
    let start_x = usize::try_from(region.x).unwrap_or(0) * 4;

    for y in 0..region.height {
        let row = usize::try_from(region.y).unwrap_or(0) + usize::try_from(y).unwrap_or(0);
        let start = row * frame_row_bytes + start_x;
        let end = start + row_bytes;
        pixels.extend_from_slice(&frame.pixels[start..end]);
    }

    Ok(RgbaFrame {
        pixels,
        width: region.width,
        height: region.height,
    })
}
