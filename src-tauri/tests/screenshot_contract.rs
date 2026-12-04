use std::{fs, sync::Arc};

use aioson_capture_lib::{
    AppResult,
    assets::atomic_file,
    capture::{
        DEFAULT_RETENTION_MS,
        backend::CaptureBackend,
        capture_with_backend,
        geometry::{
            DisplayRotation, PhysicalPoint, PhysicalRect, RgbaFrame, bounded_rgba_len, crop_rgba,
            normalize_drag, rotate_bgra_to_rgba, validate_selection,
        },
        protection::{RECOVERY_TILE, blocked_regions, has_black_pixels, merge_black_pixels},
    },
    clipboard::{
        clipboard_text_utf16, decode_png_for_clipboard, dib_from_rgba, quote_absolute_path,
    },
    shell::{CaptureTarget, SelectionBackdrop},
};
use tempfile::tempdir;

struct SolidBackend;

impl CaptureBackend for SolidBackend {
    fn capture_region(&self, region: PhysicalRect) -> AppResult<RgbaFrame> {
        Ok(RgbaFrame {
            pixels: vec![0x7f; usize::try_from(region.width * region.height * 4).expect("size")],
            width: region.width,
            height: region.height,
        })
    }
}

#[test]
fn rgba_allocation_is_rejected_before_it_can_exhaust_memory() {
    assert_eq!(
        bounded_rgba_len(7_680, 4_320, 192 * 1024 * 1024).unwrap(),
        7_680 * 4_320 * 4
    );
    assert!(bounded_rgba_len(16_384, 16_384, 192 * 1024 * 1024).is_err());
    assert!(bounded_rgba_len(0, 100, 192 * 1024 * 1024).is_err());
}

#[test]
fn drag_is_normalized_in_all_four_directions() {
    // AC-AIOSON-CAPTURE-SCREENSHOT-01 / accepted F6
    let expected = PhysicalRect {
        x: -100,
        y: 20,
        width: 80,
        height: 60,
    };
    for (start, end) in [
        (
            PhysicalPoint { x: -100, y: 20 },
            PhysicalPoint { x: -20, y: 80 },
        ),
        (
            PhysicalPoint { x: -20, y: 20 },
            PhysicalPoint { x: -100, y: 80 },
        ),
        (
            PhysicalPoint { x: -100, y: 80 },
            PhysicalPoint { x: -20, y: 20 },
        ),
        (
            PhysicalPoint { x: -20, y: 80 },
            PhysicalPoint { x: -100, y: 20 },
        ),
    ] {
        assert_eq!(normalize_drag(start, end).expect("normalized"), expected);
    }
}

#[test]
fn selection_accepts_negative_desktop_coordinates_but_not_cross_display_regions() {
    // AC-AIOSON-CAPTURE-SCREENSHOT-01/02
    let display = PhysicalRect {
        x: -2560,
        y: 0,
        width: 2560,
        height: 1440,
    };
    let contained = PhysicalRect {
        x: -2400,
        y: 120,
        width: 800,
        height: 600,
    };
    let crossing = PhysicalRect {
        x: -200,
        y: 120,
        width: 400,
        height: 600,
    };

    assert!(validate_selection(contained, display).is_ok());
    assert!(validate_selection(crossing, display).is_err());
}

#[test]
fn bgra_is_rotated_and_converted_to_rgba() {
    // Two BGRA pixels: red, then green.
    let source = [0, 0, 255, 255, 0, 255, 0, 255];
    let identity =
        rotate_bgra_to_rgba(&source, 2, 1, 8, DisplayRotation::Identity).expect("identity");
    assert_eq!(identity.pixels, [255, 0, 0, 255, 0, 255, 0, 255]);

    let rotated =
        rotate_bgra_to_rgba(&source, 2, 1, 8, DisplayRotation::Rotate90).expect("rotation");
    assert_eq!((rotated.width, rotated.height), (1, 2));
    assert_eq!(rotated.pixels, identity.pixels);
}

#[test]
fn crop_preserves_exact_pixel_order() {
    let frame = RgbaFrame {
        pixels: vec![1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255],
        width: 2,
        height: 2,
    };
    let cropped = crop_rgba(
        &frame,
        PhysicalRect {
            x: 0,
            y: 0,
            width: 2,
            height: 2,
        },
    )
    .expect("crop");
    assert_eq!(cropped.pixels, frame.pixels);
}

#[test]
fn png_becomes_visible_only_after_complete_atomic_write() {
    // AC-AIOSON-CAPTURE-SCREENSHOT-03/05 / accepted F7
    let directory = tempdir().expect("tempdir");
    let region = PhysicalRect {
        x: 0,
        y: 0,
        width: 16,
        height: 16,
    };
    let asset = capture_with_backend(&SolidBackend, directory.path(), region).expect("capture");
    let bytes = fs::read(&asset.path).expect("png");

    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(
        asset.expires_at_ms,
        Some(asset.created_at_ms + DEFAULT_RETENTION_MS)
    );
    assert!(directory.path().read_dir().expect("entries").all(|entry| {
        !entry
            .expect("entry")
            .path()
            .to_string_lossy()
            .ends_with(".tmp")
    }));
}

#[test]
fn keep_marker_is_explicit_and_reversible() {
    let directory = tempdir().expect("tempdir");
    let png = b"\x89PNG\r\n\x1a\nfixture";
    let path = atomic_file::write_new_png(directory.path(), "capture.png", png).expect("write");

    atomic_file::set_marker(&path, "keep", true).expect("keep");
    assert!(atomic_file::marker_exists(&path, "keep"));
    atomic_file::set_marker(&path, "keep", false).expect("unkeep");
    assert!(!atomic_file::marker_exists(&path, "keep"));
}

#[test]
fn retention_is_visible_and_keep_removes_expiration() {
    // AC-AIOSON-CAPTURE-SCREENSHOT-05
    let directory = tempdir().expect("tempdir");
    let region = PhysicalRect {
        x: 0,
        y: 0,
        width: 12,
        height: 12,
    };
    let mut asset = capture_with_backend(&SolidBackend, directory.path(), region).expect("capture");

    assert!(asset.expires_at_ms.is_some());
    asset.set_kept(true).expect("keep retention");
    assert!(asset.kept);
    assert_eq!(asset.expires_at_ms, None);

    asset.renew_retention().expect("renew kept retention");
    assert_eq!(asset.expires_at_ms, None);
    asset.set_kept(false).expect("restore temporary retention");
    assert!(!asset.kept);
    assert!(asset.expires_at_ms.is_some());
}

#[test]
fn terminal_path_is_absolute_and_quoted() {
    // AC-AIOSON-CAPTURE-SCREENSHOT-03
    let directory = tempdir().expect("tempdir");
    let absolute = directory.path().join("capture.png");
    let quoted = quote_absolute_path(&absolute).expect("quoted");

    assert!(quoted.starts_with('"'));
    assert!(quoted.ends_with('"'));
    assert!(quoted.contains("capture.png"));
}

#[cfg(target_os = "windows")]
#[test]
fn terminal_path_never_exposes_the_windows_verbatim_prefix() {
    // AC-AIOSON-CAPTURE-SCREENSHOT-03 / PowerShell, CMD and terminal compatibility
    let verbatim = std::path::Path::new(
        r"\\?\C:\Users\developer\AppData\Local\com.aioson.capture\captures\capture.png",
    );
    let quoted = quote_absolute_path(verbatim).expect("quoted");

    assert_eq!(
        quoted,
        r#""C:\Users\developer\AppData\Local\com.aioson.capture\captures\capture.png""#
    );
}

#[test]
fn clipboard_decoder_accepts_the_bounded_generated_png() {
    // AC-AIOSON-CAPTURE-SCREENSHOT-03 / untrusted local replacement boundary
    let directory = tempdir().expect("tempdir");
    let region = PhysicalRect {
        x: 0,
        y: 0,
        width: 16,
        height: 12,
    };
    let asset = capture_with_backend(&SolidBackend, directory.path(), region).expect("capture");
    let png = fs::read(asset.path).expect("png");
    let (pixels, width, height) = decode_png_for_clipboard(&png).expect("decode");

    assert_eq!((width, height), (16, 12));
    assert_eq!(pixels.len(), 16 * 12 * 4);
}

#[test]
fn copied_png_becomes_a_bottom_up_bgra_dib_for_image_paste() {
    // AC-adjustable-selection-09: Paint cola a imagem a partir do CF_DIB.
    // Pixel (0,0) vermelho e (1,1) azul numa imagem 2 × 2.
    let rgba = [
        255, 0, 0, 255, /**/ 0, 255, 0, 255, //
        0, 0, 0, 255, /**/ 0, 0, 255, 255,
    ];
    let dib = dib_from_rgba(&rgba, 2, 2).expect("dib");

    let le_u32 = |offset: usize| u32::from_le_bytes(dib[offset..offset + 4].try_into().unwrap());
    let le_i32 = |offset: usize| i32::from_le_bytes(dib[offset..offset + 4].try_into().unwrap());
    let le_u16 = |offset: usize| u16::from_le_bytes(dib[offset..offset + 2].try_into().unwrap());
    assert_eq!(le_u32(0), 40, "BITMAPINFOHEADER");
    assert_eq!((le_i32(4), le_i32(8)), (2, 2), "positive height = bottom-up");
    assert_eq!((le_u16(12), le_u16(14)), (1, 32));
    assert_eq!(le_u32(16), 0, "BI_RGB");
    assert_eq!(le_u32(20), 16);
    assert_eq!(dib.len(), 40 + 16);
    // A primeira linha do DIB é a de baixo da imagem: preto, depois azul em BGRA.
    assert_eq!(&dib[40..48], &[0, 0, 0, 255, 255, 0, 0, 255]);
    // A última é a de cima: vermelho, depois verde em BGRA.
    assert_eq!(&dib[48..56], &[0, 0, 255, 255, 0, 255, 0, 255]);
}

#[test]
fn copied_image_must_match_its_declared_size() {
    assert!(dib_from_rgba(&[0; 12], 2, 2).is_err());
    assert!(dib_from_rgba(&[], 0, 0).is_err());
}

#[test]
fn copied_path_text_is_the_quoted_path_terminated_for_the_clipboard() {
    // AC-adjustable-selection-09: o terminal cola o caminho entre aspas.
    let directory = tempdir().expect("tempdir");
    let quoted = quote_absolute_path(&directory.path().join("capture.png")).expect("quoted");
    let text = clipboard_text_utf16(&quoted);

    assert_eq!(text.last(), Some(&0));
    assert_eq!(String::from_utf16(&text[..text.len() - 1]).unwrap(), quoted);
    assert!(quoted.starts_with('"') && quoted.ends_with("capture.png\""));
}

/// Imagem congelada de um display em que cada pixel guarda a própria posição
/// local: R/G = x (baixo/alto), B = y, A = 255.
fn positional_backdrop(width: u32, height: u32) -> RgbaFrame {
    let mut pixels = Vec::with_capacity(usize::try_from(width * height * 4).expect("size"));
    for y in 0..height {
        for x in 0..width {
            pixels.extend_from_slice(&[(x & 0xFF) as u8, (x >> 8) as u8, y as u8, 0xFF]);
        }
    }
    RgbaFrame {
        pixels,
        width,
        height,
    }
}

fn pixel_at(frame: &RgbaFrame, x: u32, y: u32) -> (u32, u32) {
    let offset = usize::try_from((y * frame.width + x) * 4).expect("offset");
    let pixel = &frame.pixels[offset..offset + 4];
    (u32::from(pixel[0]) | (u32::from(pixel[1]) << 8), u32::from(pixel[2]))
}

/// Monitor à esquerda do principal, 125%: origem negativa em pixels físicos.
fn left_display() -> CaptureTarget {
    CaptureTarget {
        id: "display-left".to_string(),
        name: "Display 2".to_string(),
        origin_x: -320,
        origin_y: -40,
        width: 320,
        height: 200,
        scale_factor: 1.25,
    }
}

#[test]
fn the_screenshot_is_cut_from_the_image_the_operator_dragged_over() {
    // AC-video-recording-28 / RULE-video-recording-17: mesma área física, sem
    // deslocamento de origem, num display de origem negativa e escala 1,25.
    let target = left_display();
    let backdrop = SelectionBackdrop {
        id: 9,
        target_id: target.id.clone(),
        frame: Arc::new(positional_backdrop(target.width, target.height)),
    };
    let dragged = PhysicalRect {
        x: -270,
        y: -15,
        width: 101,
        height: 51,
    };

    let local = backdrop.local_region(&target, dragged).expect("same display");
    assert_eq!(
        local,
        PhysicalRect {
            x: 50,
            y: 25,
            width: 101,
            height: 51,
        }
    );

    let png = crop_rgba(&backdrop.frame, local).expect("crop");
    assert_eq!((png.width, png.height), (101, 51));
    assert_eq!(pixel_at(&png, 0, 0), (50, 25));
    assert_eq!(pixel_at(&png, 100, 50), (150, 75));
}

#[test]
fn a_region_touching_the_display_edges_is_cut_whole() {
    // AC-video-recording-28: a borda do display entra inteira, sem faixa perdida.
    let target = left_display();
    let backdrop = SelectionBackdrop {
        id: 1,
        target_id: target.id.clone(),
        frame: Arc::new(positional_backdrop(target.width, target.height)),
    };

    let whole = backdrop.local_region(&target, target.bounds()).expect("whole display");
    let png = crop_rgba(&backdrop.frame, whole).expect("crop");

    assert_eq!((png.width, png.height), (320, 200));
    assert_eq!(pixel_at(&png, 319, 199), (319, 199));
}

#[test]
fn an_image_from_another_display_falls_back_to_the_live_screen() {
    // AC-video-recording-27 / BR-video-recording-22: sem imagem utilizável o
    // screenshot é capturado ao confirmar, nunca recortado de outro monitor.
    let target = left_display();
    let region = PhysicalRect {
        x: -270,
        y: -15,
        width: 100,
        height: 50,
    };
    let other_display = SelectionBackdrop {
        id: 2,
        target_id: "display-primary".to_string(),
        frame: Arc::new(positional_backdrop(target.width, target.height)),
    };
    let stale_resolution = SelectionBackdrop {
        id: 3,
        target_id: target.id.clone(),
        frame: Arc::new(positional_backdrop(target.width / 2, target.height)),
    };

    assert_eq!(other_display.local_region(&target, region), None);
    assert_eq!(stale_resolution.local_region(&target, region), None);
}

// --- Área protegida (CAP-adjustable-selection-protected) -------------------

fn solid_frame(width: u32, height: u32, rgb: [u8; 3]) -> RgbaFrame {
    let pixel = [rgb[0], rgb[1], rgb[2], u8::MAX];
    RgbaFrame {
        pixels: pixel.repeat(usize::try_from(width * height).expect("size")),
        width,
        height,
    }
}

fn paint(frame: &mut RgbaFrame, rect: PhysicalRect, rgb: [u8; 3]) {
    for y in rect.y..rect.y + rect.height as i32 {
        for x in rect.x..rect.x + rect.width as i32 {
            let index = (usize::try_from(y).unwrap() * frame.width as usize
                + usize::try_from(x).unwrap())
                * 4;
            frame.pixels[index..index + 3].copy_from_slice(&rgb);
        }
    }
}

fn rgb_at(frame: &RgbaFrame, x: u32, y: u32) -> [u8; 3] {
    let index = ((y * frame.width + x) * 4) as usize;
    [frame.pixels[index], frame.pixels[index + 1], frame.pixels[index + 2]]
}

fn area_rect(x: i32, y: i32, width: u32, height: u32) -> PhysicalRect {
    PhysicalRect {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn black_area_in_dxgi_takes_the_gdi_pixels_and_is_reported_as_recovered() {
    // AC-adjustable-selection-16: janela preta no primeiro caminho, com pixels no
    // alternativo, sai com os pixels do alternativo.
    let window = area_rect(64, 32, 96, 64);
    let mut dxgi = solid_frame(256, 128, [40, 50, 60]);
    paint(&mut dxgi, window, [0, 0, 0]);
    let mut gdi = solid_frame(256, 128, [40, 50, 60]);
    paint(&mut gdi, window, [200, 10, 90]);

    assert!(has_black_pixels(&dxgi));
    let recovered = merge_black_pixels(&mut dxgi, &gdi);

    assert_eq!(rgb_at(&dxgi, 64, 32), [200, 10, 90]);
    assert_eq!(rgb_at(&dxgi, 159, 95), [200, 10, 90]);
    assert_eq!(rgb_at(&dxgi, 10, 10), [40, 50, 60]);
    assert!(!has_black_pixels(&dxgi));
    // Os blocos de 32 px cobrem exatamente a janela, agrupados num retângulo.
    assert_eq!(RECOVERY_TILE, 32);
    assert_eq!(recovered, vec![window]);
}

#[test]
fn a_valid_recovered_region_crossing_tiles_is_reported() {
    // AC-adjustable-selection-16: the notice follows recovered pixels across
    // tile boundaries, including at the minimum selectable size.
    for (origin, size) in [(20, 24), (26, 12)] {
        let recovered_area = area_rect(origin, origin, size, size);
        let mut dxgi = solid_frame(64, 64, [45, 45, 45]);
        let mut gdi = dxgi.clone();
        paint(&mut dxgi, recovered_area, [0, 0, 0]);
        paint(&mut gdi, recovered_area, [200, 10, 90]);

        let recovered = merge_black_pixels(&mut dxgi, &gdi);

        assert_eq!(dxgi.pixels, gdi.pixels);
        assert_eq!(recovered, vec![recovered_area]);
    }
}

#[test]
fn black_in_both_paths_stays_black_and_reports_nothing() {
    // AC-adjustable-selection-16 / RULE-adjustable-selection-06: preto igual nos
    // dois caminhos (terminal escuro, janela WDA_MONITOR) fica como está.
    let dark = area_rect(0, 0, 128, 64);
    let mut dxgi = solid_frame(256, 64, [90, 90, 90]);
    paint(&mut dxgi, dark, [0, 0, 0]);
    let gdi = dxgi.clone();

    let recovered = merge_black_pixels(&mut dxgi, &gdi);

    assert_eq!(rgb_at(&dxgi, 5, 5), [0, 0, 0]);
    assert_eq!(dxgi.pixels, gdi.pixels);
    assert!(recovered.is_empty());
}

#[test]
fn a_few_differing_pixels_are_merged_but_do_not_count_as_a_recovered_area() {
    // Um cursor piscando entre as duas capturas num terminal escuro não pode
    // virar nota de caminho alternativo.
    let mut dxgi = solid_frame(64, 64, [0, 0, 0]);
    let mut gdi = dxgi.clone();
    let caret = area_rect(10, 10, 2, 16);
    paint(&mut gdi, caret, [230, 230, 230]);

    let recovered = merge_black_pixels(&mut dxgi, &gdi);

    assert_eq!(rgb_at(&dxgi, 10, 10), [230, 230, 230]);
    assert!(recovered.is_empty());
}

#[test]
fn frames_of_different_sizes_are_not_merged() {
    let mut dxgi = solid_frame(32, 32, [0, 0, 0]);
    let gdi = solid_frame(64, 32, [255, 255, 255]);
    assert!(merge_black_pixels(&mut dxgi, &gdi).is_empty());
    assert_eq!(rgb_at(&dxgi, 0, 0), [0, 0, 0]);
}

#[test]
fn recovered_blocks_at_the_frame_edge_are_clipped_to_the_frame() {
    let mut dxgi = solid_frame(70, 40, [0, 0, 0]);
    let gdi = solid_frame(70, 40, [1, 2, 3]);
    let recovered = merge_black_pixels(&mut dxgi, &gdi);
    assert_eq!(recovered, vec![area_rect(0, 0, 70, 40)]);
}

#[test]
fn declared_protected_window_without_pixels_is_blocked_in_display_coordinates() {
    // AC-adjustable-selection-17: a janela declarada que nenhum caminho entregou
    // vira um retângulo bloqueado, local ao display e recortado nele.
    let display = area_rect(1920, 0, 1920, 1080);
    let declared = [area_rect(3700, 100, 400, 300)];
    assert_eq!(
        blocked_regions(&declared, &[], display),
        vec![area_rect(1780, 100, 140, 300)]
    );
}

#[test]
fn declared_window_recovered_by_the_merge_is_not_blocked() {
    let display = area_rect(0, 0, 1920, 1080);
    let declared = [area_rect(100, 100, 320, 160)];
    let recovered = [area_rect(96, 96, 320, 160)];
    assert!(blocked_regions(&declared, &recovered, display).is_empty());
}

#[test]
fn declared_windows_outside_the_display_are_ignored() {
    let display = area_rect(0, 0, 1920, 1080);
    let declared = [area_rect(1920, 0, 800, 600), area_rect(-900, 0, 800, 600)];
    assert!(blocked_regions(&declared, &[], display).is_empty());
}
