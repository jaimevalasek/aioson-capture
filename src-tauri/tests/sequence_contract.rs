use aioson_capture_lib::{
    assets::catalog::CatalogItem,
    capture::{
        CaptureAsset,
        geometry::PhysicalRect,
        sequence::{
            MAX_SEQUENCE_DURATION_MS, MAX_SEQUENCE_FRAMES, MAX_SEQUENCE_PROBES,
            SEQUENCE_INTERVAL_MS, SequenceAccumulator, SequenceFinishReason, SequenceOutcome,
            SequenceReviewStatus, SequenceSession, finish_reason_for_capture_error,
            scheduled_probe_offset,
        },
    },
    error::{AppError, AppResult},
};

fn region() -> PhysicalRect {
    PhysicalRect {
        x: 120,
        y: 80,
        width: 640,
        height: 360,
    }
}

fn asset(index: u32) -> CaptureAsset {
    CaptureAsset {
        id: format!("asset-{index:02}"),
        path: format!(r"C:\captures\frame-{index:03}.png"),
        width: 640,
        height: 360,
        kept: false,
        created_at_ms: u64::from(index) * 1_000,
        expires_at_ms: Some(86_400_000 + u64::from(index) * 1_000),
    }
}

fn session() -> SequenceSession {
    SequenceSession::new("display-1".to_string(), region(), 10_000)
}

#[test]
fn the_screen_is_probed_every_second_inside_a_five_minute_ceiling() {
    assert_eq!(SEQUENCE_INTERVAL_MS, 1_000);
    assert_eq!(MAX_SEQUENCE_DURATION_MS, 300_000);
    assert_eq!(MAX_SEQUENCE_FRAMES, 30);
    // Sondar não grava: são 300 observações possíveis para no máximo 30 PNGs.
    assert_eq!(MAX_SEQUENCE_PROBES, 300);

    assert_eq!(scheduled_probe_offset(0), Some(0));
    assert_eq!(scheduled_probe_offset(29), Some(29_000));
    assert_eq!(scheduled_probe_offset(299), Some(299_000));
    assert_eq!(scheduled_probe_offset(300), None);
}

#[test]
fn thirty_frames_fit_a_fast_screen_and_a_slow_one_alike() {
    // Tela agitada: uma mudança por segundo enche o limite em ~30 s, como antes.
    let mut fast = SequenceAccumulator::new(session());
    for index in 0..MAX_SEQUENCE_FRAMES {
        fast.record(asset(index + 1), u64::from(index) * 1_000)
            .expect("a fast screen should fill the thirty frame budget");
    }
    assert_eq!(fast.frame_count(), MAX_SEQUENCE_FRAMES);
    assert!(fast.record(asset(31), 31_000).is_err());

    // Tela parada: as mesmas 30 vagas cobrem cinco minutos de monitoramento.
    let mut slow = SequenceAccumulator::new(session());
    for index in 0..MAX_SEQUENCE_FRAMES {
        slow.record(asset(index + 1), u64::from(index) * 9_500)
            .expect("a slow screen should keep recording changes across the window");
    }
    assert_eq!(slow.frame_count(), MAX_SEQUENCE_FRAMES);
    // Fora do teto de cinco minutos nada mais entra.
    let mut overflow = SequenceAccumulator::new(session());
    assert!(overflow.record(asset(1), MAX_SEQUENCE_DURATION_MS).is_err());
}

#[test]
fn stop_and_limit_produce_a_chronological_review() -> AppResult<()> {
    let mut accumulator = SequenceAccumulator::new(session());
    accumulator.record(asset(1), 1_000)?;
    accumulator.record(asset(2), 2_000)?;
    accumulator.record(asset(3), 3_000)?;

    let SequenceOutcome::Review(review) = accumulator.finish(SequenceFinishReason::Stopped, 3_250)
    else {
        panic!("Stop should keep complete frames for review");
    };
    assert_eq!(review.status, SequenceReviewStatus::Ready);
    assert_eq!(review.duration_ms, 3_250);
    assert_eq!(
        review
            .frames
            .iter()
            .map(|frame| (frame.index, frame.offset_ms))
            .collect::<Vec<_>>(),
        vec![(1, 1_000), (2, 2_000), (3, 3_000)]
    );
    Ok(())
}

#[test]
fn target_loss_preserves_only_complete_frames_as_partial() -> AppResult<()> {
    let mut accumulator = SequenceAccumulator::new(session());
    accumulator.record(asset(1), 1_000)?;
    accumulator.record(asset(2), 2_000)?;

    let SequenceOutcome::Review(review) = accumulator.finish(
        SequenceFinishReason::TargetLost("O display foi desconectado.".to_string()),
        2_400,
    ) else {
        panic!("A target loss with frames should open a partial review");
    };
    assert_eq!(review.status, SequenceReviewStatus::Partial);
    assert_eq!(review.frames.len(), 2);
    assert_eq!(
        review.failure.as_ref().map(|failure| failure.code.as_str()),
        Some("target_lost")
    );
    Ok(())
}

#[test]
fn zero_frames_is_visible_and_retryable() {
    let outcome = SequenceAccumulator::new(session()).finish(
        SequenceFinishReason::TargetLost("Nenhum frame disponível.".to_string()),
        800,
    );
    let SequenceOutcome::Review(review) = outcome else {
        panic!("Zero frames should still produce an explicit review state");
    };
    assert_eq!(review.status, SequenceReviewStatus::Empty);
    assert!(review.frames.is_empty());
    assert!(review.failure.is_some());
}

#[test]
fn cancel_discards_the_attempt_instead_of_creating_review_history() -> AppResult<()> {
    let mut accumulator = SequenceAccumulator::new(session());
    accumulator.record(asset(1), 1_000)?;
    accumulator.record(asset(2), 2_000)?;

    let SequenceOutcome::Cancelled(assets) =
        accumulator.finish(SequenceFinishReason::Cancelled, 2_100)
    else {
        panic!("Cancel must not create a review");
    };
    assert_eq!(assets.len(), 2);
    Ok(())
}

#[test]
fn remove_and_undo_keep_frame_order_stable() -> AppResult<()> {
    let mut accumulator = SequenceAccumulator::new(session());
    accumulator.record(asset(1), 1_000)?;
    accumulator.record(asset(2), 2_000)?;
    let SequenceOutcome::Review(mut review) =
        accumulator.finish(SequenceFinishReason::Stopped, 2_100)
    else {
        unreachable!();
    };

    review.set_removed("asset-01", true)?;
    assert!(review.frames[0].removed);
    review.set_removed("asset-01", false)?;
    assert!(!review.frames[0].removed);
    assert_eq!(review.frames[0].index, 1);
    assert_eq!(review.frames[1].index, 2);
    Ok(())
}

#[test]
fn production_error_mapping_reaches_target_lost() {
    let target_lost =
        finish_reason_for_capture_error(&AppError::target_lost("O display foi desconectado."));
    assert!(matches!(target_lost, SequenceFinishReason::TargetLost(_)));

    let interrupted = finish_reason_for_capture_error(&AppError::capture_unavailable(
        "O driver recusou a captura.",
    ));
    assert!(matches!(interrupted, SequenceFinishReason::Interrupted(_)));
}

#[test]
fn history_sequence_reconstructs_the_complete_contact_sheet() -> AppResult<()> {
    let mut accumulator = SequenceAccumulator::new(session());
    accumulator.record(asset(1), 0)?;
    accumulator.record(asset(2), 1_000)?;
    accumulator.record(asset(3), 2_000)?;
    let SequenceOutcome::Review(review) = accumulator.finish(SequenceFinishReason::Stopped, 2_100)
    else {
        unreachable!();
    };

    let restored = CatalogItem::sequence(&review).to_sequence_review()?;
    assert_eq!(restored.session_id, review.session_id);
    assert_eq!(restored.region, review.region);
    assert_eq!(restored.frames.len(), 3);
    assert_eq!(
        restored
            .frames
            .iter()
            .map(|frame| frame.index)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    Ok(())
}
