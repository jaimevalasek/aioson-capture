use std::{collections::HashSet, path::Path, path::PathBuf};

use crate::{
    AppError, AppResult, assets,
    capture::sequence::{MAX_SEQUENCE_FRAMES, SequenceReview},
};

#[derive(Debug)]
pub struct PreparedPathBatch {
    pub paths: Vec<PathBuf>,
    pub updated_review: SequenceReview,
}

pub fn prepare_selected_paths(
    review: &SequenceReview,
    frame_ids: &[String],
    _captures_root: &Path,
    renewed_at_ms: u64,
) -> AppResult<PreparedPathBatch> {
    if frame_ids.is_empty() || frame_ids.len() > usize::try_from(MAX_SEQUENCE_FRAMES).unwrap_or(30)
    {
        return Err(AppError::new(
            "invalid_frame_selection",
            "Selecione entre 1 e 30 frames disponíveis.",
            true,
        ));
    }
    let selected = frame_ids.iter().collect::<HashSet<_>>();
    if selected.len() != frame_ids.len() {
        return Err(AppError::new(
            "invalid_frame_selection",
            "A seleção contém frames duplicados.",
            true,
        ));
    }

    let mut ordered_frames = review
        .frames
        .iter()
        .filter(|frame| selected.contains(&frame.id))
        .collect::<Vec<_>>();
    if ordered_frames.len() != frame_ids.len() {
        return Err(AppError::file_unavailable(
            "Um ou mais frames não pertencem à revisão atual.",
        ));
    }
    if ordered_frames.iter().any(|frame| frame.removed) {
        return Err(AppError::file_unavailable(
            "Um frame removido não pode ser copiado.",
        ));
    }
    ordered_frames.sort_by_key(|frame| frame.index);

    let paths = ordered_frames
        .iter()
        .map(|frame| {
            let expected = PathBuf::from(&frame.asset.path);
            assets::validate_exact_png(&expected, &frame.asset.path)
        })
        .collect::<AppResult<Vec<_>>>()?;
    let mut updated_review = review.clone();
    for frame in &mut updated_review.frames {
        if selected.contains(&frame.id) {
            frame.asset.renew_retention_at(renewed_at_ms)?;
        }
    }

    Ok(PreparedPathBatch {
        paths,
        updated_review,
    })
}
