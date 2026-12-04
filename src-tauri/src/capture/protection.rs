//! Área protegida (CAP-adjustable-selection-protected).
//!
//! O Desktop Duplication entrega preto onde uma janela está protegida, onde o
//! compositor usa um plano que ele não enxerga, ou onde o conteúdo é DRM. O GDI
//! (`BitBlt` + `CAPTUREBLT`) às vezes entrega esses pixels. A mescla troca cada
//! pixel preto do primeiro caminho pelo pixel do alternativo quando este não é
//! preto — preto nos dois caminhos fica preto, então conteúdo naturalmente escuro
//! não muda (RULE-adjustable-selection-06).
//!
//! As funções puras ficam fora do `cfg` para os testes de contrato rodarem com
//! quadros sintéticos; só a enumeração de janelas é do Windows.

use serde::{Deserialize, Serialize};

use super::geometry::{MIN_SELECTION_EDGE, PhysicalRect, RgbaFrame};

/// Lado do bloco em que a mescla agrupa os pixels recuperados.
pub const RECOVERY_TILE: u32 = 32;

/// Fraction of a tile that qualifies for the recovery notice.
const RECOVERED_SHARE_DENOMINATOR: u64 = 4;

// A minimum-size selection can straddle two tile boundaries. At least one
// tile then contains half of the selection in each dimension.
const RECOVERED_PATCH_EDGE: u32 = MIN_SELECTION_EDGE.div_ceil(2);

#[derive(Clone, Default)]
struct RecoveredTile {
    count: u64,
    bounds: Option<PhysicalRect>,
}

impl RecoveredTile {
    fn include(&mut self, x: i32, y: i32) {
        self.count += 1;
        let bounds = self.bounds.get_or_insert(PhysicalRect {
            x,
            y,
            width: 1,
            height: 1,
        });
        let right = (bounds.x + bounds.width as i32).max(x + 1);
        let bottom = (bounds.y + bounds.height as i32).max(y + 1);
        bounds.x = bounds.x.min(x);
        bounds.y = bounds.y.min(y);
        bounds.width = (right - bounds.x) as u32;
        bounds.height = (bottom - bounds.y) as u32;
    }

    fn qualifying_bounds(&self, tile: PhysicalRect) -> Option<PhysicalRect> {
        let bounds = self.bounds?;
        let dense_tile = self.count * RECOVERED_SHARE_DENOMINATOR >= area(tile);
        // Preserve a recovered patch even when its tile is mostly unchanged.
        // Requiring extent on both axes filters narrow changes like a caret.
        let substantial_patch = bounds.width >= RECOVERED_PATCH_EDGE
            && bounds.height >= RECOVERED_PATCH_EDGE
            && self.count >= u64::from(RECOVERED_PATCH_EDGE).pow(2);
        (dense_tile || substantial_patch).then_some(bounds)
    }
}

/// O que a captura encontrou além dos pixels, em pixels físicos relativos à
/// origem da região capturada (para a imagem congelada, a origem do display).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureNotes {
    /// Áreas que saíram pretas no primeiro caminho e vieram do alternativo.
    pub recovered: Vec<PhysicalRect>,
    /// Janelas que o Windows declara protegidas e que nenhum caminho entregou:
    /// saem pretas (`WDA_MONITOR`) ou mostram o que está atrás
    /// (`WDA_EXCLUDEFROMCAPTURE`).
    pub blocked: Vec<PhysicalRect>,
}

fn is_black(pixel: &[u8]) -> bool {
    pixel[0] == 0 && pixel[1] == 0 && pixel[2] == 0
}

/// Algum pixel preto: só então vale pagar a captura pelo caminho alternativo.
pub fn has_black_pixels(frame: &RgbaFrame) -> bool {
    frame.pixels.chunks_exact(4).any(is_black)
}

/// Nenhum pixel com conteúdo: o primeiro caminho não entregou o desktop.
pub fn is_fully_black(frame: &RgbaFrame) -> bool {
    frame.pixels.chunks_exact(4).all(is_black)
}

/// Troca os pixels pretos de `primary` pelos de `fallback` que não são pretos e
/// devolve os blocos recuperados, já agrupados em retângulos.
///
/// Quadros de tamanhos diferentes não são mesclados: o alternativo pode ter
/// sido capturado de outro display ou de uma região já inválida.
pub fn merge_black_pixels(primary: &mut RgbaFrame, fallback: &RgbaFrame) -> Vec<PhysicalRect> {
    if primary.width != fallback.width
        || primary.height != fallback.height
        || primary.pixels.len() != fallback.pixels.len()
    {
        return Vec::new();
    }
    let width = primary.width as usize;
    let tiles_x = primary.width.div_ceil(RECOVERY_TILE) as usize;
    let tiles_y = primary.height.div_ceil(RECOVERY_TILE) as usize;
    let mut tiles = vec![RecoveredTile::default(); tiles_x * tiles_y];
    let tile = RECOVERY_TILE as usize;

    for (index, (target, source)) in primary
        .pixels
        .chunks_exact_mut(4)
        .zip(fallback.pixels.chunks_exact(4))
        .enumerate()
    {
        if !is_black(target) || is_black(source) {
            continue;
        }
        target[..3].copy_from_slice(&source[..3]);
        target[3] = u8::MAX;
        let (x, y) = (index % width, index / width);
        tiles[(y / tile) * tiles_x + x / tile].include(x as i32, y as i32);
    }

    recovered_rects(&tiles, tiles_x, tiles_y, primary.width, primary.height)
}

fn tile_rect(tx: usize, ty: usize, frame_width: u32, frame_height: u32) -> PhysicalRect {
    let x = tx as u32 * RECOVERY_TILE;
    let y = ty as u32 * RECOVERY_TILE;
    PhysicalRect {
        x: x as i32,
        y: y as i32,
        width: RECOVERY_TILE.min(frame_width - x),
        height: RECOVERY_TILE.min(frame_height - y),
    }
}

/// Merge adjacent recovery bounds without marking the rest of their tiles.
fn recovered_rects(
    tiles: &[RecoveredTile],
    tiles_x: usize,
    tiles_y: usize,
    frame_width: u32,
    frame_height: u32,
) -> Vec<PhysicalRect> {
    let mut rects: Vec<PhysicalRect> = Vec::new();
    for ty in 0..tiles_y {
        let bounds_at = |tx: usize| {
            let tile = tile_rect(tx, ty, frame_width, frame_height);
            tiles[ty * tiles_x + tx].qualifying_bounds(tile)
        };
        let mut tx = 0;
        while tx < tiles_x {
            let bounds = bounds_at(tx);
            tx += 1;
            let Some(mut run) = bounds else {
                continue;
            };
            while tx < tiles_x {
                let Some(next) = bounds_at(tx) else {
                    break;
                };
                if run.right() != Some(i64::from(next.x))
                    || run.y != next.y
                    || run.height != next.height
                {
                    break;
                }
                run.width += next.width;
                tx += 1;
            }

            match rects.iter_mut().find(|rect| {
                rect.x == run.x
                    && rect.width == run.width
                    && rect.bottom() == Some(i64::from(run.y))
            }) {
                Some(above) => above.height += run.height,
                None => rects.push(run),
            }
        }
    }
    rects
}

fn intersection(a: PhysicalRect, b: PhysicalRect) -> Option<PhysicalRect> {
    let left = i64::from(a.x).max(i64::from(b.x));
    let top = i64::from(a.y).max(i64::from(b.y));
    let right = a.right()?.min(b.right()?);
    let bottom = a.bottom()?.min(b.bottom()?);
    (right > left && bottom > top).then(|| PhysicalRect {
        x: left as i32,
        y: top as i32,
        width: (right - left) as u32,
        height: (bottom - top) as u32,
    })
}

fn area(rect: PhysicalRect) -> u64 {
    u64::from(rect.width) * u64::from(rect.height)
}

/// Janelas declaradas protegidas que a mescla não recuperou.
///
/// `declared` e `bounds` estão em coordenadas de desktop; `recovered` e o
/// resultado, relativos à origem de `bounds`. Uma janela conta como recuperada
/// quando os blocos recuperados cobrem pelo menos metade da parte dela que está
/// dentro de `bounds`.
pub fn blocked_regions(
    declared: &[PhysicalRect],
    recovered: &[PhysicalRect],
    bounds: PhysicalRect,
) -> Vec<PhysicalRect> {
    declared
        .iter()
        .filter_map(|window| intersection(*window, bounds))
        .map(|visible| PhysicalRect {
            x: visible.x - bounds.x,
            y: visible.y - bounds.y,
            ..visible
        })
        .filter(|local| {
            let covered: u64 = recovered
                .iter()
                .filter_map(|rect| intersection(*rect, *local))
                .map(area)
                .sum();
            covered * 2 < area(*local)
        })
        .collect()
}

/// Janelas visíveis de outros processos que o Windows declara protegidas
/// (`GetWindowDisplayAffinity != WDA_NONE`) e que tocam `bounds`.
///
/// Janelas deste processo ficam de fora: o overlay e o painel de gravação são
/// protegidos de propósito. Uma janela protegida inteiramente coberta por uma
/// janela opaca acima dela na ordem Z também fica de fora: ela não aparece na
/// tela, então não há o que avisar.
#[cfg(target_os = "windows")]
pub fn declared_protected_windows(bounds: PhysicalRect) -> Vec<PhysicalRect> {
    windows_impl::declared_protected_windows(bounds)
}

#[cfg(not(target_os = "windows"))]
pub fn declared_protected_windows(_bounds: PhysicalRect) -> Vec<PhysicalRect> {
    Vec::new()
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use std::{ffi::c_void, mem::size_of};

    use windows::{
        Win32::{
            Foundation::{HWND, LPARAM, RECT},
            Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
            UI::WindowsAndMessaging::{
                EnumWindows, GWL_EXSTYLE, GetWindowDisplayAffinity, GetWindowLongW,
                GetWindowThreadProcessId, IsIconic, IsWindowVisible, WDA_NONE, WS_EX_LAYERED,
                WS_EX_TRANSPARENT,
            },
        },
        core::BOOL,
    };

    use super::{PhysicalRect, intersection};

    struct Scan {
        own_process: u32,
        bounds: PhysicalRect,
        opaque_above: Vec<PhysicalRect>,
        protected: Vec<PhysicalRect>,
    }

    pub fn declared_protected_windows(bounds: PhysicalRect) -> Vec<PhysicalRect> {
        let mut scan = Scan {
            own_process: std::process::id(),
            bounds,
            opaque_above: Vec::new(),
            protected: Vec::new(),
        };
        // EnumWindows percorre as janelas de topo da frente para trás.
        let _ = unsafe {
            EnumWindows(
                Some(visit_window),
                LPARAM(&mut scan as *mut Scan as isize),
            )
        };
        scan.protected
    }

    unsafe extern "system" fn visit_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let scan = unsafe { &mut *(lparam.0 as *mut Scan) };
        unsafe { inspect_window(hwnd, scan) };
        BOOL(1)
    }

    unsafe fn inspect_window(hwnd: HWND, scan: &mut Scan) {
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() || unsafe { IsIconic(hwnd) }.as_bool() {
            return;
        }
        // Visível para o Windows, mas fora da tela: outra área de trabalho
        // virtual ou um app suspenso.
        let mut cloaked = 0_u32;
        let cloaked_read = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                (&mut cloaked as *mut u32).cast::<c_void>(),
                size_of::<u32>() as u32,
            )
        };
        if cloaked_read.is_ok() && cloaked != 0 {
            return;
        }
        let mut process = 0_u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut process)) };
        if process == scan.own_process {
            return;
        }
        let Some(rect) = (unsafe { window_bounds(hwnd) }) else {
            return;
        };
        let Some(visible) = intersection(rect, scan.bounds) else {
            return;
        };

        let mut affinity = 0_u32;
        let declared = unsafe { GetWindowDisplayAffinity(hwnd, &mut affinity) }.is_ok()
            && affinity != WDA_NONE.0;
        if declared {
            let hidden = scan
                .opaque_above
                .iter()
                .any(|above| above.contains(visible));
            if !hidden {
                scan.protected.push(rect);
            }
            return;
        }
        let ex_style = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32;
        if ex_style & (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) == 0 {
            scan.opaque_above.push(visible);
        }
    }

    /// Retângulo visível da janela, sem as bordas invisíveis de redimensionar.
    unsafe fn window_bounds(hwnd: HWND) -> Option<PhysicalRect> {
        let mut rect = RECT::default();
        unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                (&mut rect as *mut RECT).cast::<c_void>(),
                size_of::<RECT>() as u32,
            )
        }
        .ok()?;
        Some(PhysicalRect {
            x: rect.left,
            y: rect.top,
            width: u32::try_from(rect.right.checked_sub(rect.left)?).ok()?,
            height: u32::try_from(rect.bottom.checked_sub(rect.top)?).ok()?,
        })
        .filter(|rect| rect.width > 0 && rect.height > 0)
    }
}
