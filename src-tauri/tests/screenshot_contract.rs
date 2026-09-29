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
    },
    clipboard::{decode_png_for_clipboard, quote_absolute_path},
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
