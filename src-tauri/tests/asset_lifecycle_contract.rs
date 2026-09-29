use std::{fs, io, path::PathBuf};

use aioson_capture_lib::{
    assets::{
        self, atomic_file,
        catalog::{self, Catalog, CatalogItem, CatalogVideoMetadata},
        lifecycle::{
            cleanup_expired, cleanup_expired_with, copy_permanently, purge_trashed,
            purge_trashed_with, set_item_kept,
        },
    },
    capture::{CaptureAsset, geometry::PhysicalRect},
    commands::reconcile_interrupted_videos,
    settings::{self, StorageSettings},
    video::{self, VideoStatus},
};
use tempfile::TempDir;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

fn asset(root: &std::path::Path, id: &str, expires_at_ms: u64) -> CaptureAsset {
    let filename = format!("capture-20260809-120000-{}.png", uuid::Uuid::new_v4());
    let path = atomic_file::write_new_png(root, &filename, PNG).unwrap();
    CaptureAsset {
        id: id.to_string(),
        path: assets::user_visible_path(&path),
        width: 10,
        height: 10,
        kept: false,
        created_at_ms: 1,
        expires_at_ms: Some(expires_at_ms),
    }
}

#[test]
fn catalog_survives_relaunch_and_falls_back_from_a_corrupt_latest_snapshot() {
    let root = TempDir::new().unwrap();
    let catalog_dir = root.path().join("catalog");
    let capture = asset(root.path(), "capture-1", 90_000);
    let mut first = Catalog::default();
    first.upsert(CatalogItem::screenshot(&capture));
    catalog::persist(&catalog_dir, &first).unwrap();
    atomic_file::write_new_file(
        &catalog_dir,
        "catalog-999999999999999999999999999999999999999-bad.json",
        b"{broken",
    )
    .unwrap();

    let relaunched = catalog::load(&catalog_dir).unwrap();
    assert_eq!(relaunched.items.len(), 1);
    assert_eq!(relaunched.items[0].frames[0].asset.path, capture.path);
}

#[test]
fn expired_locked_file_becomes_pending_and_retries_after_relaunch() {
    let root = TempDir::new().unwrap();
    let catalog_dir = root.path().join("catalog");
    let capture = asset(root.path(), "locked", 10);
    let mut current = Catalog::default();
    current.upsert(CatalogItem::screenshot(&capture));

    let first = cleanup_expired_with(&mut current, 11, |_| {
        Err(io::Error::new(io::ErrorKind::PermissionDenied, "locked"))
    });
    assert_eq!(first.pending_files, 1);
    assert!(current.items[0].pending_delete);
    catalog::persist(&catalog_dir, &current).unwrap();

    let mut relaunched = catalog::load(&catalog_dir).unwrap();
    let second = cleanup_expired(&mut relaunched, 11);
    assert_eq!(second.deleted_files, 1);
    assert!(relaunched.items.is_empty());
    assert!(!PathBuf::from(capture.path).exists());
}

#[test]
fn emptying_the_trash_deletes_only_trashed_pngs_including_kept_ones() {
    let root = TempDir::new().unwrap();
    let trashed_capture = asset(root.path(), "trashed", 90_000);
    let kept_capture = asset(root.path(), "kept-in-trash", 90_000);
    let active_capture = asset(root.path(), "active", 90_000);

    let mut trashed = CatalogItem::screenshot(&trashed_capture);
    trashed.trashed_at_ms = Some(50);
    let mut kept = CatalogItem::screenshot(&kept_capture);
    set_item_kept(&mut kept, true, 20).unwrap();
    kept.trashed_at_ms = Some(50);

    // Cópia permanente do item na lixeira: salva fora do diretório temporário,
    // ela não pode ser apagada junto (D1).
    let permanent_dir = TempDir::new().unwrap();
    let permanent = atomic_file::write_new_png(permanent_dir.path(), "guardado.png", PNG).unwrap();
    trashed
        .permanent_paths
        .push(assets::user_visible_path(&permanent));

    let mut current = Catalog::default();
    current.upsert(trashed);
    current.upsert(kept);
    current.upsert(CatalogItem::screenshot(&active_capture));

    let report = purge_trashed(&mut current);

    assert!(permanent.is_file());

    assert_eq!(report.deleted_items, 2);
    assert_eq!(report.deleted_files, 2);
    assert_eq!(report.pending_files, 0);
    assert!(!PathBuf::from(&trashed_capture.path).exists());
    assert!(!PathBuf::from(&kept_capture.path).exists());
    assert!(!atomic_file::marker_exists(
        &PathBuf::from(&kept_capture.path),
        "keep"
    ));
    assert_eq!(current.items.len(), 1);
    assert_eq!(current.items[0].frames[0].asset.id, "active");
    assert!(PathBuf::from(&active_capture.path).is_file());
}

#[test]
fn purging_a_sequence_also_removes_its_now_empty_folder() {
    let root = TempDir::new().unwrap();
    let sequence_dir = root.path().join("sequence-11111111-2222-3333-4444-555555555555");
    fs::create_dir_all(&sequence_dir).unwrap();
    let first = asset(&sequence_dir, "frame-1", 90_000);
    let second = asset(&sequence_dir, "frame-2", 90_000);

    let mut item = CatalogItem::screenshot(&first);
    item.frames.push(CatalogItem::screenshot(&second).frames.remove(0));
    item.trashed_at_ms = Some(50);
    let mut current = Catalog::default();
    current.upsert(item);

    let report = purge_trashed(&mut current);

    assert_eq!(report.deleted_files, 2);
    assert!(current.items.is_empty());
    // A pasta da gravação não pode sobrar vazia depois de esvaziar a lixeira.
    assert!(!sequence_dir.exists());
    // O diretório de capturas em si continua intocado.
    assert!(root.path().is_dir());
}

#[test]
fn a_user_folder_named_like_a_sequence_is_never_removed() {
    let root = TempDir::new().unwrap();
    // Diretório de capturas escolhido pelo usuário, sem o id gerado pelo app.
    let user_dir = root.path().join("sequence-prints");
    fs::create_dir_all(&user_dir).unwrap();
    let capture = asset(&user_dir, "solto", 90_000);
    let mut item = CatalogItem::screenshot(&capture);
    item.trashed_at_ms = Some(50);
    let mut current = Catalog::default();
    current.upsert(item);

    let report = purge_trashed(&mut current);

    assert_eq!(report.deleted_files, 1);
    assert!(!PathBuf::from(&capture.path).exists());
    assert!(user_dir.is_dir());
}

#[test]
fn a_locked_png_stays_in_the_trash_as_pending_instead_of_vanishing() {
    let root = TempDir::new().unwrap();
    let capture = asset(root.path(), "locked", 90_000);
    let mut item = CatalogItem::screenshot(&capture);
    item.trashed_at_ms = Some(50);
    let mut current = Catalog::default();
    current.upsert(item);

    let report = purge_trashed_with(&mut current, |_| {
        Err(io::Error::new(io::ErrorKind::PermissionDenied, "locked"))
    });

    assert_eq!(report.pending_files, 1);
    assert_eq!(report.deleted_items, 0);
    assert_eq!(current.items.len(), 1);
    assert!(current.items[0].pending_delete);
    assert!(PathBuf::from(&capture.path).is_file());
}

#[test]
fn keep_prevents_expiration_and_trash_is_reversible_metadata() {
    let root = TempDir::new().unwrap();
    let capture = asset(root.path(), "kept", 10);
    let mut item = CatalogItem::screenshot(&capture);
    set_item_kept(&mut item, true, 20).unwrap();
    item.trashed_at_ms = Some(25);
    item.trashed_at_ms = None;
    let mut current = Catalog::default();
    current.upsert(item);

    let report = cleanup_expired(&mut current, 1_000_000);
    assert_eq!(report.deleted_files, 0);
    assert!(PathBuf::from(&capture.path).is_file());
    assert!(current.items[0].kept());
    assert!(current.items[0].trashed_at_ms.is_none());
}

#[test]
fn changed_defaults_persist_without_rewriting_existing_asset_ttl_or_path() {
    let root = TempDir::new().unwrap();
    let settings_dir = root.path().join("settings");
    let old_dir = root.path().join("old captures");
    let new_dir = root.path().join("new captures");
    let permanent_dir = root.path().join("permanent");
    std::fs::create_dir_all(&old_dir).unwrap();
    let existing = asset(&old_dir, "existing", 86_400_001);
    let original = existing.clone();
    let changed = StorageSettings {
        version: 1,
        retention_hours: 48,
        capture_directory: new_dir.to_string_lossy().into_owned(),
        permanent_directory: permanent_dir.to_string_lossy().into_owned(),
    };

    settings::persist(&settings_dir, &changed).unwrap();
    let loaded = settings::load(
        &settings_dir,
        StorageSettings::defaults(&old_dir, &permanent_dir),
    )
    .unwrap();

    assert_eq!(loaded, changed);
    assert_eq!(existing.path, original.path);
    assert_eq!(existing.expires_at_ms, original.expires_at_ms);
}

#[test]
fn missing_capture_remains_visible_and_can_be_reconciled_after_restore() {
    let root = TempDir::new().unwrap();
    let capture = asset(root.path(), "missing", 90_000);
    let contents = std::fs::read(&capture.path).unwrap();
    let mut current = Catalog::default();
    current.upsert(CatalogItem::screenshot(&capture));
    std::fs::remove_file(&capture.path).unwrap();

    let missing = cleanup_expired(&mut current, 1_000);
    assert_eq!(missing.missing_files, 1);
    assert_eq!(current.items.len(), 1);
    assert!(current.items[0].frames[0].missing);

    std::fs::write(&capture.path, contents).unwrap();
    let restored = cleanup_expired(&mut current, 1_000);
    assert_eq!(restored.missing_files, 0);
    assert!(!current.items[0].frames[0].missing);
}

#[test]
fn total_snapshot_corruption_is_reported_instead_of_becoming_first_use() {
    let root = TempDir::new().unwrap();
    let catalog_dir = root.path().join("catalog");
    atomic_file::write_new_file(
        &catalog_dir,
        "catalog-999999999999999999999999999999999999999-bad.json",
        b"{broken",
    )
    .unwrap();
    let catalog_error = catalog::load(&catalog_dir).unwrap_err();
    assert_eq!(catalog_error.code, "catalog_corrupt");

    let settings_dir = root.path().join("settings");
    atomic_file::write_new_file(
        &settings_dir,
        "storage-999999999999999999999999999999999999999-bad.json",
        b"{broken",
    )
    .unwrap();
    let defaults = StorageSettings::defaults(root.path(), root.path());
    let settings_error = settings::load(&settings_dir, defaults).unwrap_err();
    assert_eq!(settings_error.code, "settings_corrupt");
}

#[test]
fn external_failure_restores_catalog_snapshot_before_returning() {
    let root = TempDir::new().unwrap();
    let catalog_dir = root.path().join("catalog");
    let capture = asset(root.path(), "transaction", 90_000);
    let mut previous = Catalog::default();
    previous.upsert(CatalogItem::screenshot(&capture));
    catalog::persist(&catalog_dir, &previous).unwrap();

    let mut updated = previous.clone();
    updated.items[0].frames[0].asset.expires_at_ms = Some(999_000);
    let result = catalog::persist_then_external(&catalog_dir, &previous, &updated, || {
        Err::<(), _>(aioson_capture_lib::AppError::new(
            "clipboard_unavailable",
            "clipboard recusou",
            true,
        ))
    });

    assert_eq!(result.unwrap_err().code, "clipboard_unavailable");
    assert_eq!(catalog::load(&catalog_dir).unwrap(), previous);
}

// ---------------------------------------------------------------------------
// AC-video-recording-12 / RULE-video-recording-06 — o vídeo tem o mesmo ciclo
// de vida dos PNGs, sem política própria.
// ---------------------------------------------------------------------------

/// Bytes mínimos que passam pela assinatura de MP4 (`ftyp` no offset 4).
const MP4: &[u8] = b"\x00\x00\x00\x18ftypisom-video-bytes";

fn video_asset(root: &std::path::Path, id: &str, expires_at_ms: u64) -> CaptureAsset {
    let filename = format!("capture-20260902-120000-{}.mp4", uuid::Uuid::new_v4());
    let path = atomic_file::write_new_file(root, &filename, MP4).unwrap();
    CaptureAsset {
        id: id.to_string(),
        path: assets::user_visible_path(&path),
        width: 640,
        height: 360,
        kept: false,
        created_at_ms: 1,
        expires_at_ms: Some(expires_at_ms),
    }
}

fn video_metadata(status: VideoStatus) -> CatalogVideoMetadata {
    CatalogVideoMetadata {
        region: PhysicalRect { x: 0, y: 0, width: 640, height: 360 },
        duration_ms: 12_000,
        size_bytes: MP4.len() as u64,
        status,
        failure: None,
        audio_sources: Vec::new(),
    }
}

fn write_poster(video_path: &str) -> PathBuf {
    let path = PathBuf::from(video_path);
    let poster = video::poster_path(&path).unwrap();
    let parent = poster.parent().unwrap();
    let filename = poster.file_name().unwrap().to_str().unwrap();
    atomic_file::write_new_png(parent, filename, PNG).unwrap()
}

#[test]
fn an_expired_video_is_deleted_by_the_same_sweep_that_deletes_a_png() {
    let root = TempDir::new().unwrap();
    let capture = video_asset(root.path(), "expired-video", 10);
    let poster = write_poster(&capture.path);
    let mut current = Catalog::default();
    current.upsert(CatalogItem::video(&capture, video_metadata(VideoStatus::Ready)));

    let report = cleanup_expired(&mut current, 11);

    assert_eq!(report.deleted_files, 1);
    assert!(current.items.is_empty(), "o item precisa sair do catálogo");
    assert!(!PathBuf::from(&capture.path).exists(), "o .mp4 precisa sair do disco");
    // O pôster é apagado junto: uma miniatura órfã descreve um arquivo que não existe.
    assert!(!poster.exists(), "o pôster precisa sair junto com o vídeo");
}

/// A varredura roda a cada `list_history`. Entre a criação do sink e o primeiro
/// flush o arquivo tem zero byte — validar aí marcaria como ausente exatamente a
/// gravação em curso, e `cleanup_expired` a tiraria do catálogo.
#[test]
fn a_recording_in_progress_is_never_swept_or_marked_missing() {
    let root = TempDir::new().unwrap();
    let mut capture = video_asset(root.path(), "in-progress", 10);
    // Zera o arquivo: é o estado real logo depois de reservar o nome.
    fs::write(&capture.path, b"").unwrap();
    capture.expires_at_ms = Some(10);
    let mut current = Catalog::default();
    current.upsert(CatalogItem::video(&capture, video_metadata(VideoStatus::Recording)));

    let report = cleanup_expired(&mut current, 999_999);

    assert_eq!(report.deleted_files, 0);
    assert_eq!(report.missing_files, 0);
    assert_eq!(current.items.len(), 1);
    assert!(!current.items[0].frames[0].missing);
    assert!(PathBuf::from(&capture.path).exists());
}

#[test]
fn emptying_the_trash_deletes_the_video_and_its_poster() {
    let root = TempDir::new().unwrap();
    let capture = video_asset(root.path(), "trashed-video", 90_000);
    let poster = write_poster(&capture.path);
    let mut current = Catalog::default();
    current.upsert(CatalogItem::video(&capture, video_metadata(VideoStatus::Ready)));
    current.items[0].trashed_at_ms = Some(5);

    let report = purge_trashed(&mut current);

    assert_eq!(report.deleted_files, 1);
    assert!(current.items.is_empty());
    assert!(!PathBuf::from(&capture.path).exists());
    assert!(!poster.exists());
}

#[test]
fn keep_protects_a_video_from_expiring_exactly_like_a_png() {
    let root = TempDir::new().unwrap();
    let capture = video_asset(root.path(), "kept-video", 10);
    let mut current = Catalog::default();
    current.upsert(CatalogItem::video(&capture, video_metadata(VideoStatus::Ready)));

    set_item_kept(&mut current.items[0], true, 1_000).unwrap();
    assert!(current.items[0].kept());
    assert_eq!(current.items[0].expires_at_ms(), None);

    let report = cleanup_expired(&mut current, 999_999);
    assert_eq!(report.deleted_files, 0);
    assert_eq!(current.items.len(), 1);
    assert!(PathBuf::from(&capture.path).exists());
}

#[test]
fn a_video_is_copied_permanently_as_mp4_without_reading_it_into_memory() {
    let root = TempDir::new().unwrap();
    let destination = root.path().join("permanent");
    let capture = video_asset(root.path(), "permanent-video", 90_000);
    let item = CatalogItem::video(&capture, video_metadata(VideoStatus::Ready));

    let created = copy_permanently(&item, &destination).unwrap();

    assert_eq!(created.len(), 1);
    assert_eq!(
        created[0].extension().and_then(|value| value.to_str()),
        Some("mp4"),
        "a cópia permanente de um vídeo não pode virar .png"
    );
    assert_eq!(fs::read(&created[0]).unwrap(), MP4);
    // O original continua no lugar: copiar não é mover.
    assert!(PathBuf::from(&capture.path).exists());
}

/// RULE-video-recording-06: a retenção configurada vale para vídeo igual aos
/// PNGs. Um item de cada tipo, o mesmo relógio, o mesmo resultado.
#[test]
fn the_configured_retention_treats_video_and_png_identically() {
    let root = TempDir::new().unwrap();
    let png = asset(root.path(), "png-item", 500);
    let video = video_asset(root.path(), "video-item", 500);
    let mut current = Catalog::default();
    current.upsert(CatalogItem::screenshot(&png));
    current.upsert(CatalogItem::video(&video, video_metadata(VideoStatus::Ready)));

    let report = cleanup_expired(&mut current, 501);

    assert_eq!(report.deleted_files, 2);
    assert!(current.items.is_empty(), "os dois tipos expiram juntos");
    assert!(!PathBuf::from(&png.path).exists());
    assert!(!PathBuf::from(&video.path).exists());
}

/// AC-video-recording-23 / BR-video-recording-11: o app cai durante a gravação
/// ou pausa. Ao reabrir, o parcial
/// continua no histórico, dizendo o que aconteceu — e uma gravação que não
/// chegou a produzir arquivo simplesmente some.
#[test]
fn reopening_the_app_closes_a_recording_the_previous_process_left_open() {
    let root = TempDir::new().unwrap();
    let survivor = video_asset(root.path(), "survivor", 90_000);
    let vanished = video_asset(root.path(), "vanished", 90_000);
    fs::remove_file(&vanished.path).unwrap();
    let mut current = Catalog::default();
    current.upsert(CatalogItem::video(&survivor, video_metadata(VideoStatus::Recording)));
    current.upsert(CatalogItem::video(&vanished, video_metadata(VideoStatus::Recording)));

    reconcile_interrupted_videos(&mut current);

    assert_eq!(current.items.len(), 1, "a gravação sem arquivo sai do catálogo");
    let item = &current.items[0];
    assert_eq!(item.id, "survivor");
    let metadata = item.video.as_ref().unwrap();
    assert_eq!(metadata.status, VideoStatus::Partial);
    assert_eq!(metadata.failure.as_ref().unwrap().code, "recording_interrupted");
    assert!(!item.is_recording(), "nada pode continuar gravando depois de reabrir");
    assert!(PathBuf::from(&survivor.path).exists());
}
