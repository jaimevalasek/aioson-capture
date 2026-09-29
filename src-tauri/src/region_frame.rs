//! Moldura da região enquanto a gravação está armada e em curso.
//!
//! Antes, a moldura era o próprio overlay de seleção: uma janela webview
//! transparente do tamanho do monitor, alternada para "ignorar o mouse" com
//! `WS_EX_LAYERED | WS_EX_TRANSPARENT`. Essa transparência depende do WebView2 e
//! do compositor e, em algumas combinações de monitor e driver, vira uma tela
//! inteira preta — exatamente por cima do que o operador queria gravar.
//!
//! Aqui são quatro faixas Win32 opacas e finas em volta da região. Não há pixel
//! transparente para o compositor errar: fora das faixas a tela é a tela. As
//! faixas deixam o clique passar e ficam fora da captura (`WDA_EXCLUDEFROMCAPTURE`),
//! então nem quando encostam na borda do monitor e invadem a região elas entram
//! no vídeo ou nos PNGs.

use tauri::{AppHandle, Runtime};

use crate::capture::geometry::PhysicalRect;

/// Cor da moldura. Armada é a região escolhida esperando o início; gravando é o
/// mesmo vermelho do ponto do HUD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameTone {
    Armed,
    Recording,
}

impl FrameTone {
    /// `0x00BBGGRR`, o formato do `COLORREF`.
    pub fn colorref(self) -> u32 {
        match self {
            // Verde de acento da identidade (#A6EF70).
            Self::Armed => 0x0070_EFA6,
            // Vermelho de gravação (#ED6A5A).
            Self::Recording => 0x005A_6AED,
        }
    }
}

/// Espessura em pixels físicos: fina no monitor comum, ainda visível em 4K.
pub fn frame_thickness(scale_factor: f64) -> u32 {
    let scaled = (2.0 * scale_factor).round();
    if scaled.is_finite() && scaled >= 2.0 {
        (scaled as u32).min(6)
    } else {
        2
    }
}

/// As quatro faixas (topo, base, esquerda, direita) em coordenadas físicas.
///
/// A moldura fica do lado de fora da região. Onde a região encosta na borda do
/// monitor, a moldura é contida no monitor e a faixa passa a cobrir a borda da
/// própria região — nunca vaza para o monitor vizinho. Faixas vazias saem com
/// largura ou altura zero e não são exibidas.
pub fn frame_bars(region: PhysicalRect, bounds: PhysicalRect, thickness: u32) -> [PhysicalRect; 4] {
    let t = i64::from(thickness.max(1));
    let clamp = |value: i64, low: i64, high: i64| value.max(low).min(high.max(low));

    let bounds_left = i64::from(bounds.x);
    let bounds_top = i64::from(bounds.y);
    let bounds_right = bounds.right().unwrap_or(bounds_left);
    let bounds_bottom = bounds.bottom().unwrap_or(bounds_top);

    let left = clamp(i64::from(region.x) - t, bounds_left, bounds_right);
    let top = clamp(i64::from(region.y) - t, bounds_top, bounds_bottom);
    let right = clamp(
        region.right().unwrap_or(i64::from(region.x)) + t,
        bounds_left,
        bounds_right,
    );
    let bottom = clamp(
        region.bottom().unwrap_or(i64::from(region.y)) + t,
        bounds_top,
        bounds_bottom,
    );

    let width = (right - left).max(0);
    let height = (bottom - top).max(0);
    let bar_t = t.min(height / 2).max(0);
    let side_t = t.min(width / 2).max(0);
    let side_height = (height - 2 * bar_t).max(0);

    let rect = |x: i64, y: i64, w: i64, h: i64| PhysicalRect {
        x: i32::try_from(x).unwrap_or(0),
        y: i32::try_from(y).unwrap_or(0),
        width: u32::try_from(w.max(0)).unwrap_or(0),
        height: u32::try_from(h.max(0)).unwrap_or(0),
    };

    [
        rect(left, top, width, bar_t),
        rect(left, bottom - bar_t, width, bar_t),
        rect(left, top + bar_t, side_t, side_height),
        rect(right - side_t, top + bar_t, side_t, side_height),
    ]
}

/// Mostra (ou move) a moldura em volta da região.
pub fn show<R: Runtime>(
    app: &AppHandle<R>,
    region: PhysicalRect,
    bounds: PhysicalRect,
    scale_factor: f64,
    tone: FrameTone,
) {
    let bars = frame_bars(region, bounds, frame_thickness(scale_factor));
    let instance = native::app_instance(app);
    // As janelas vivem na thread do loop de eventos do Tauri, que é quem bombeia
    // as mensagens delas.
    let _ = app.run_on_main_thread(move || native::show(instance, bars, tone));
}

/// Troca a cor sem mover a moldura: armada → gravando.
pub fn set_tone<R: Runtime>(app: &AppHandle<R>, tone: FrameTone) {
    let _ = app.run_on_main_thread(move || native::set_tone(tone));
}

pub fn hide<R: Runtime>(app: &AppHandle<R>) {
    let _ = app.run_on_main_thread(native::hide);
}

/// Esconde e reexibe a última moldura sem esquecê-la. Serve à sondagem da
/// sequência no Windows que não aceita excluir janelas da captura.
pub fn set_visible<R: Runtime>(app: &AppHandle<R>, visible: bool) {
    let _ = app.run_on_main_thread(move || {
        if visible {
            native::restore();
        } else {
            native::hide();
        }
    });
}

#[cfg(target_os = "windows")]
mod native {
    use std::cell::{Cell, RefCell};

    use tauri::{AppHandle, Manager, Runtime};
    use windows::{
        Win32::{
            Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
            Graphics::Gdi::{
                BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, InvalidateRect,
                PAINTSTRUCT,
            },
            UI::WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, GWLP_HINSTANCE, GetWindowLongPtrW, HTTRANSPARENT,
                HWND_TOPMOST, LWA_ALPHA, RegisterClassExW, SW_HIDE, SW_SHOWNOACTIVATE,
                SWP_NOACTIVATE, SWP_SHOWWINDOW, SetLayeredWindowAttributes, SetWindowDisplayAffinity,
                SetWindowPos, ShowWindow, WDA_EXCLUDEFROMCAPTURE, WM_ERASEBKGND, WM_NCHITTEST,
                WM_PAINT, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
                WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
            },
        },
        core::w,
    };

    use super::FrameTone;
    use crate::capture::geometry::PhysicalRect;

    thread_local! {
        static BARS: RefCell<Option<[HWND; 4]>> = const { RefCell::new(None) };
        static COLOR: Cell<u32> = const { Cell::new(0) };
        /// Última moldura exibida; `None` depois de `hide` definitivo.
        static LAST: Cell<Option<[PhysicalRect; 4]>> = const { Cell::new(None) };
    }

    /// O `HINSTANCE` do executável, lido de uma janela que o Tauri já criou com
    /// ele — evita puxar outro módulo do crate `windows` só para isso.
    pub fn app_instance<R: Runtime>(app: &AppHandle<R>) -> isize {
        app.get_webview_window("recording")
            .and_then(|window| window.hwnd().ok())
            .map(|hwnd| unsafe { GetWindowLongPtrW(HWND(hwnd.0 as _), GWLP_HINSTANCE) })
            .unwrap_or(0)
    }

    unsafe extern "system" fn frame_proc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            // O clique atravessa a faixa: a moldura não pode roubar o gesto de
            // quem está preparando a tela.
            WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                // SAFETY: par BeginPaint/EndPaint no WM_PAINT da própria janela.
                unsafe {
                    let hdc = BeginPaint(hwnd, &mut paint);
                    let brush = CreateSolidBrush(COLORREF(COLOR.with(Cell::get)));
                    FillRect(hdc, &paint.rcPaint, brush);
                    let _ = DeleteObject(brush.into());
                    let _ = EndPaint(hwnd, &paint);
                }
                LRESULT(0)
            }
            // SAFETY: repasse padrão das demais mensagens.
            _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
        }
    }

    fn create_bars(instance: isize) -> Option<[HWND; 4]> {
        let instance = HINSTANCE(instance as _);
        let class_name = w!("AiosonCaptureRegionFrame");
        let class = WNDCLASSEXW {
            cbSize: u32::try_from(std::mem::size_of::<WNDCLASSEXW>()).unwrap_or_default(),
            lpfnWndProc: Some(frame_proc),
            hInstance: instance,
            lpszClassName: class_name,
            ..Default::default()
        };
        // SAFETY: estrutura completa e procedimento com a assinatura exigida. Um
        // segundo registro falha com "classe já existe", o que não impede criar.
        unsafe { RegisterClassExW(&class) };

        let mut bars = [HWND::default(); 4];
        for bar in &mut bars {
            // SAFETY: classe registrada acima; janelas sem pai nem menu.
            let created = unsafe {
                CreateWindowExW(
                    WS_EX_TOOLWINDOW
                        | WS_EX_TOPMOST
                        | WS_EX_NOACTIVATE
                        | WS_EX_LAYERED
                        | WS_EX_TRANSPARENT,
                    class_name,
                    w!(""),
                    WS_POPUP,
                    0,
                    0,
                    1,
                    1,
                    None,
                    None,
                    Some(instance),
                    None,
                )
            };
            let Ok(hwnd) = created else {
                return None;
            };
            // SAFETY: janela viva recém-criada. Camada com alfa 255 é opaca; ela
            // existe só para que `WS_EX_TRANSPARENT` deixe o clique passar.
            unsafe {
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
                let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
            }
            *bar = hwnd;
        }
        Some(bars)
    }

    pub fn show(instance: isize, rects: [PhysicalRect; 4], tone: FrameTone) {
        COLOR.with(|color| color.set(tone.colorref()));
        LAST.with(|last| last.set(Some(rects)));
        BARS.with(|slot| {
            let mut slot = slot.borrow_mut();
            if slot.is_none() {
                *slot = create_bars(instance);
            }
            let Some(bars) = slot.as_ref() else {
                return;
            };
            for (hwnd, rect) in bars.iter().zip(rects) {
                // SAFETY: janelas criadas nesta thread e ainda vivas.
                unsafe {
                    if rect.width == 0 || rect.height == 0 {
                        let _ = ShowWindow(*hwnd, SW_HIDE);
                        continue;
                    }
                    let _ = SetWindowPos(
                        *hwnd,
                        Some(HWND_TOPMOST),
                        rect.x,
                        rect.y,
                        i32::try_from(rect.width).unwrap_or(i32::MAX),
                        i32::try_from(rect.height).unwrap_or(i32::MAX),
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                    let _ = InvalidateRect(Some(*hwnd), None, true);
                }
            }
        });
    }

    pub fn set_tone(tone: FrameTone) {
        COLOR.with(|color| color.set(tone.colorref()));
        BARS.with(|slot| {
            if let Some(bars) = slot.borrow().as_ref() {
                for hwnd in bars {
                    // SAFETY: janelas criadas nesta thread e ainda vivas.
                    let _ = unsafe { InvalidateRect(Some(*hwnd), None, true) };
                }
            }
        });
    }

    pub fn hide() {
        BARS.with(|slot| {
            if let Some(bars) = slot.borrow().as_ref() {
                for hwnd in bars {
                    // SAFETY: janelas criadas nesta thread e ainda vivas.
                    let _ = unsafe { ShowWindow(*hwnd, SW_HIDE) };
                }
            }
        });
    }

    pub fn restore() {
        let Some(rects) = LAST.with(Cell::get) else {
            return;
        };
        BARS.with(|slot| {
            if let Some(bars) = slot.borrow().as_ref() {
                for (hwnd, rect) in bars.iter().zip(rects) {
                    if rect.width == 0 || rect.height == 0 {
                        continue;
                    }
                    // SAFETY: janelas criadas nesta thread e ainda vivas.
                    let _ = unsafe { ShowWindow(*hwnd, SW_SHOWNOACTIVATE) };
                }
            }
        });
    }
}

#[cfg(not(target_os = "windows"))]
mod native {
    use tauri::{AppHandle, Runtime};

    use super::FrameTone;
    use crate::capture::geometry::PhysicalRect;

    pub fn app_instance<R: Runtime>(_app: &AppHandle<R>) -> isize {
        0
    }

    pub fn show(_instance: isize, _rects: [PhysicalRect; 4], _tone: FrameTone) {}

    pub fn set_tone(_tone: FrameTone) {}

    pub fn hide() {}

    pub fn restore() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONITOR: PhysicalRect = PhysicalRect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };

    #[test]
    fn the_frame_surrounds_the_region_from_outside() {
        let region = PhysicalRect { x: 100, y: 200, width: 300, height: 150 };
        let [top, bottom, left, right] = frame_bars(region, MONITOR, 3);

        assert_eq!(top, PhysicalRect { x: 97, y: 197, width: 306, height: 3 });
        assert_eq!(bottom, PhysicalRect { x: 97, y: 350, width: 306, height: 3 });
        assert_eq!(left, PhysicalRect { x: 97, y: 200, width: 3, height: 150 });
        assert_eq!(right, PhysicalRect { x: 400, y: 200, width: 3, height: 150 });
    }

    /// Região colada no canto do monitor: a moldura não vaza para o monitor
    /// vizinho, cobre a borda da própria região (que está fora da captura).
    #[test]
    fn the_frame_stays_inside_the_monitor_at_its_edges() {
        let region = PhysicalRect { x: 0, y: 0, width: 1920, height: 1080 };
        let bars = frame_bars(region, MONITOR, 3);

        for bar in bars {
            assert!(MONITOR.contains(bar), "{bar:?} saiu do monitor");
            assert!(bar.width > 0 && bar.height > 0);
        }
        assert_eq!(bars[0], PhysicalRect { x: 0, y: 0, width: 1920, height: 3 });
        assert_eq!(bars[3], PhysicalRect { x: 1917, y: 3, width: 3, height: 1074 });
    }

    #[test]
    fn a_monitor_left_of_the_primary_keeps_negative_coordinates() {
        let left_monitor = PhysicalRect { x: -2560, y: 0, width: 2560, height: 1440 };
        let region = PhysicalRect { x: -2000, y: 100, width: 400, height: 300 };
        let [top, ..] = frame_bars(region, left_monitor, 4);

        assert_eq!(top, PhysicalRect { x: -2004, y: 96, width: 408, height: 4 });
    }

    #[test]
    fn thickness_follows_the_display_scale_within_limits() {
        assert_eq!(frame_thickness(1.0), 2);
        assert_eq!(frame_thickness(1.5), 3);
        assert_eq!(frame_thickness(2.0), 4);
        assert_eq!(frame_thickness(10.0), 6);
        assert_eq!(frame_thickness(f64::NAN), 2);
    }

    #[test]
    fn tones_are_distinct_colorrefs() {
        assert_ne!(FrameTone::Armed.colorref(), FrameTone::Recording.colorref());
        assert_eq!(FrameTone::Recording.colorref() & 0xFF, 0xED);
    }
}
