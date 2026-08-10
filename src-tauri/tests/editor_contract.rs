use std::{io::Cursor, path::Path};

use aioson_capture_lib::{
    assets::atomic_file,
    editor::{make_preview_png, persist_flattened_png, sanitize_flattened_png},
};
use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use tempfile::TempDir;

fn png(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
    let mut output = Cursor::new(Vec::new());
    PngEncoder::new(&mut output)
        .write_image(pixels, width, height, ExtendedColorType::Rgba8)
        .unwrap();
    output.into_inner()
}

fn chunk_names(bytes: &[u8]) -> Vec<[u8; 4]> {
    let mut cursor = 8_usize;
    let mut names = Vec::new();
    while cursor.checked_add(12).is_some_and(|end| end <= bytes.len()) {
        let length = u32::from_be_bytes(bytes[cursor..cursor + 4].try_into().unwrap()) as usize;
        names.push(bytes[cursor + 4..cursor + 8].try_into().unwrap());
        cursor = cursor.saturating_add(12).saturating_add(length);
    }
    names
}

#[test]
fn flattened_edit_is_reencoded_as_pixels_only() {
    let pixels = [
        5, 7, 8, 255, 5, 7, 8, 255, 200, 10, 20, 255, 200, 10, 20, 255,
    ];
    let output = sanitize_flattened_png(&png(2, 2, &pixels), 2, 2).unwrap();
    let decoded = image::load_from_memory(&output).unwrap().into_rgba8();
    assert_eq!(decoded.as_raw(), &pixels);
    assert_eq!(chunk_names(&output), vec![*b"IHDR", *b"IDAT", *b"IEND"]);
}

#[test]
fn edit_rejects_dimension_changes_and_non_png_payloads() {
    let input = png(1, 1, &[0, 0, 0, 255]);
    assert!(sanitize_flattened_png(&input, 2, 1).is_err());
    assert!(sanitize_flattened_png(b"not-png", 1, 1).is_err());
}

#[test]
fn sequence_preview_is_downscaled_before_reaching_the_webview() {
    let pixels = vec![120_u8; 1_200 * 800 * 4];
    let preview = make_preview_png(&png(1_200, 800, &pixels), 480, 320).unwrap();
    let decoded = image::load_from_memory(&preview).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (480, 320));
}

#[test]
fn save_replaces_the_png_without_leaving_a_reversible_backup() {
    let directory = TempDir::new().unwrap();
    let original = png(1, 1, &[210, 12, 30, 255]);
    let redacted = png(1, 1, &[5, 7, 8, 255]);
    let path = atomic_file::write_new_png(directory.path(), "capture.png", &original).unwrap();

    persist_flattened_png(&path, &redacted, 1, 1).unwrap();

    let decoded = image::open(&path).unwrap().into_rgba8();
    assert_eq!(decoded.as_raw(), &[5, 7, 8, 255]);
    let entries = std::fs::read_dir(directory.path())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].file_name(), Path::new(&path).file_name());
}
