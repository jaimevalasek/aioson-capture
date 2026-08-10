use std::path::Path;

use aioson_capture_lib::{
    assets::{self, atomic_file},
    capture::{
        CaptureAsset,
        geometry::PhysicalRect,
        sequence::{
            SequenceAccumulator, SequenceFinishReason, SequenceOutcome, SequenceReview,
            SequenceSession,
        },
    },
    clipboard,
    review::prepare_selected_paths,
};
use tempfile::TempDir;

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

fn review_fixture(root: &Path) -> SequenceReview {
    let region = PhysicalRect {
        x: 0,
        y: 0,
        width: 640,
        height: 360,
    };
    let mut accumulator =
        SequenceAccumulator::new(SequenceSession::new("display-1".to_string(), region, 1_000));
    for index in 1_u32..=3 {
        let filename = format!("frame-{index:03}.png");
        let path = atomic_file::write_new_png(root, &filename, PNG_SIGNATURE).unwrap();
        accumulator
            .record(
                CaptureAsset {
                    id: format!("asset-{index}"),
                    path: assets::user_visible_path(&path),
                    width: region.width,
                    height: region.height,
                    kept: false,
                    created_at_ms: u64::from(index) * 1_000,
                    expires_at_ms: Some(90_000),
                },
                u64::from(index) * 1_000,
            )
            .unwrap();
    }
    let SequenceOutcome::Review(review) = accumulator.finish(SequenceFinishReason::Stopped, 3_100)
    else {
        unreachable!();
    };
    review
}

#[test]
fn selected_paths_are_validated_then_sorted_and_quoted_once() {
    let directory = TempDir::new().unwrap();
    let review = review_fixture(directory.path());
    let selected = vec!["asset-3".to_string(), "asset-1".to_string()];
    let prepared = prepare_selected_paths(&review, &selected, directory.path(), 50_000).unwrap();

    assert_eq!(
        prepared
            .updated_review
            .frames
            .iter()
            .filter(|frame| selected.contains(&frame.id))
            .map(|frame| frame.asset.expires_at_ms)
            .collect::<Vec<_>>(),
        vec![Some(86_450_000), Some(86_450_000)]
    );
    assert!(prepared.paths[0].ends_with("frame-001.png"));
    assert!(prepared.paths[1].ends_with("frame-003.png"));
    let clipboard = clipboard::quote_absolute_paths(&prepared.paths).unwrap();
    assert!(clipboard.contains("frame-001.png\""));
    assert!(clipboard.contains("frame-003.png\""));
    assert!(clipboard.find("frame-001").unwrap() < clipboard.find("frame-003").unwrap());
    assert_eq!(clipboard.matches("\", \"").count(), 1);
}

#[test]
fn empty_duplicate_removed_or_missing_selection_fails_before_review_changes() {
    let directory = TempDir::new().unwrap();
    let mut review = review_fixture(directory.path());
    let original_expiration = review.frames[0].asset.expires_at_ms;

    assert!(prepare_selected_paths(&review, &[], directory.path(), 50_000).is_err());
    assert!(
        prepare_selected_paths(
            &review,
            &["asset-1".to_string(), "asset-1".to_string()],
            directory.path(),
            50_000,
        )
        .is_err()
    );
    review.set_removed("asset-2", true).unwrap();
    assert!(
        prepare_selected_paths(&review, &["asset-2".to_string()], directory.path(), 50_000,)
            .is_err()
    );
    std::fs::remove_file(&review.frames[2].asset.path).unwrap();
    assert!(
        prepare_selected_paths(&review, &["asset-3".to_string()], directory.path(), 50_000,)
            .is_err()
    );
    assert_eq!(review.frames[0].asset.expires_at_ms, original_expiration);
}
