use std::{
    fs,
    path::{Path, PathBuf},
};

use uuid::Uuid;

use crate::{AppError, AppResult, assets, capture::CaptureAsset, video};

use super::{
    MediaKind, atomic_file,
    catalog::{Catalog, CatalogItem, CatalogKind},
};

/// Apaga o pôster que acompanha um vídeo. É chamado dos mesmos dois caminhos que
/// apagam o `.mp4` — expiração e lixeira — para que a miniatura não sobreviva ao
/// arquivo que ela representa.
fn remove_poster(kind: CatalogKind, path: &Path) {
    if kind != CatalogKind::Video {
        return;
    }
    if let Some(poster) = video::poster_path(path) {
        let _ = fs::remove_file(poster);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CleanupReport {
    pub deleted_files: usize,
    pub missing_files: usize,
    pub pending_files: usize,
}

pub fn cleanup_expired(catalog: &mut Catalog, now_ms: u64) -> CleanupReport {
    cleanup_expired_with(catalog, now_ms, |path| fs::remove_file(path))
}

/// Remove a pasta da sequência quando o último PNG dela sai. `remove_dir` só apaga
/// diretório vazio, e o nome precisa ser exatamente `sequence-{uuid}` como o app gera em
/// `spawn_sequence_worker` — assim o diretório de capturas escolhido pelo usuário fica
/// fora de alcance mesmo que ele o chame de "sequence-algo".
fn remove_empty_sequence_dir(file: &Path) {
    let Some(parent) = file.parent() else {
        return;
    };
    let is_generated_sequence_dir = parent
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("sequence-"))
        .is_some_and(|session_id| session_id.len() >= 36);
    if is_generated_sequence_dir {
        let _ = fs::remove_dir(parent);
    }
}

pub fn cleanup_expired_with(
    catalog: &mut Catalog,
    now_ms: u64,
    mut remove_file: impl FnMut(&Path) -> std::io::Result<()>,
) -> CleanupReport {
    let mut report = CleanupReport::default();
    for item in &mut catalog.items {
        // Gravação em curso: entre a criação do sink e o primeiro flush o `.mp4`
        // tem zero byte, e `list_history` roda esta varredura a cada chamada.
        // Validar agora marcaria como ausente exatamente o arquivo que está
        // sendo escrito.
        if item.is_recording() {
            continue;
        }
        let catalog_kind = item.kind;
        let kind = item.media_kind();
        let mut pending_delete = false;
        item.frames.retain_mut(|frame| {
            let path = PathBuf::from(&frame.asset.path);
            if !path.is_file() {
                report.missing_files += 1;
                frame.missing = true;
                return true;
            }
            if assets::validate_catalogued_capture_media(&path, &frame.asset.path, kind).is_err() {
                report.missing_files += 1;
                frame.missing = true;
                return true;
            }
            frame.missing = false;
            let expired = !frame.asset.kept
                && frame
                    .asset
                    .expires_at_ms
                    .is_some_and(|expires| expires <= now_ms);
            if !expired {
                return true;
            }
            match remove_file(&path) {
                Ok(()) => {
                    let _ = atomic_file::set_marker(&path, "keep", false);
                    remove_poster(catalog_kind, &path);
                    remove_empty_sequence_dir(&path);
                    report.deleted_files += 1;
                    false
                }
                Err(_) => {
                    pending_delete = true;
                    report.pending_files += 1;
                    true
                }
            }
        });
        item.pending_delete = pending_delete;
    }
    catalog.items.retain(|item| !item.frames.is_empty());
    report
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PurgeReport {
    pub deleted_items: usize,
    pub deleted_files: usize,
    pub missing_files: usize,
    pub pending_files: usize,
}

pub fn purge_trashed(catalog: &mut Catalog) -> PurgeReport {
    purge_trashed_with(catalog, |path| fs::remove_file(path))
}

/// Apaga definitivamente os PNGs temporários dos itens na lixeira. `Keep` protege
/// contra a expiração automática, não contra esta exclusão explícita. Cópias
/// permanentes vivem fora de `frames` e por isso não são tocadas.
pub fn purge_trashed_with(
    catalog: &mut Catalog,
    mut remove_file: impl FnMut(&Path) -> std::io::Result<()>,
) -> PurgeReport {
    let mut report = PurgeReport::default();
    let before = catalog.items.len();
    for item in &mut catalog.items {
        if item.trashed_at_ms.is_none() {
            continue;
        }
        let catalog_kind = item.kind;
        let kind = item.media_kind();
        let mut pending_delete = false;
        item.frames.retain_mut(|frame| {
            let path = PathBuf::from(&frame.asset.path);
            // Só um arquivo gerenciado pode ser removido: catálogo corrompido
            // nunca vira exclusão de um path arbitrário.
            let Ok(managed) =
                assets::validate_catalogued_capture_media(&path, &frame.asset.path, kind)
            else {
                let _ = atomic_file::set_marker(&path, "keep", false);
                remove_poster(catalog_kind, &path);
                report.missing_files += 1;
                return false;
            };
            match remove_file(&managed) {
                Ok(()) => {
                    let _ = atomic_file::set_marker(&managed, "keep", false);
                    remove_poster(catalog_kind, &managed);
                    remove_empty_sequence_dir(&managed);
                    report.deleted_files += 1;
                    false
                }
                Err(_) => {
                    pending_delete = true;
                    report.pending_files += 1;
                    true
                }
            }
        });
        item.pending_delete = pending_delete;
    }
    catalog.items.retain(|item| !item.frames.is_empty());
    report.deleted_items = before.saturating_sub(catalog.items.len());
    report
}

pub fn set_item_kept(item: &mut CatalogItem, kept: bool, now_ms: u64) -> AppResult<()> {
    let kind = item.media_kind();
    let mut validated = Vec::with_capacity(item.frames.len());
    for frame in &item.frames {
        let path = PathBuf::from(&frame.asset.path);
        assets::validate_catalogued_capture_media(&path, &frame.asset.path, kind)?;
        validated.push((path, frame.asset.kept));
    }

    let mut changed: Vec<(PathBuf, bool)> = Vec::with_capacity(validated.len());
    for (path, previous) in &validated {
        if let Err(error) = atomic_file::set_marker(path, "keep", kept) {
            for (changed_path, changed_previous) in changed.iter().rev() {
                let _ = atomic_file::set_marker(changed_path, "keep", *changed_previous);
            }
            return Err(error);
        }
        changed.push((path.clone(), *previous));
    }

    let mut updated = Vec::with_capacity(item.frames.len());
    for frame in &item.frames {
        let mut asset = frame.asset.clone();
        asset.kept = kept;
        asset.expires_at_ms = if kept {
            None
        } else {
            Some(now_ms.saturating_add(crate::capture::DEFAULT_RETENTION_MS))
        };
        updated.push(asset);
    }
    for (frame, asset) in item.frames.iter_mut().zip(updated) {
        frame.asset = asset;
    }
    Ok(())
}

pub fn renew_assets(assets: &mut [&mut CaptureAsset], now_ms: u64) {
    for asset in assets {
        if !asset.kept {
            asset.expires_at_ms = Some(now_ms.saturating_add(crate::capture::DEFAULT_RETENTION_MS));
        }
    }
}

pub fn copy_permanently(item: &CatalogItem, destination: &Path) -> AppResult<Vec<PathBuf>> {
    if !destination.is_absolute() {
        return Err(AppError::file_unavailable(
            "Escolha um diretório absoluto para a cópia permanente.",
        ));
    }
    fs::create_dir_all(destination).map_err(|_| {
        AppError::file_unavailable("O diretório da cópia permanente não pôde ser criado.")
    })?;

    let kind = item.media_kind();
    let mut created = Vec::new();
    for frame in &item.frames {
        let source = PathBuf::from(&frame.asset.path);
        let managed = assets::validate_catalogued_capture_media(&source, &frame.asset.path, kind)?;
        let suffix = if item.frames.len() == 1 {
            String::new()
        } else {
            format!("-{:02}", frame.index)
        };
        let filename = format!(
            "Aioson-Capture-{}{}-{}.{}",
            item.id,
            suffix,
            Uuid::new_v4(),
            kind.extension()
        );
        // O PNG continua sendo publicado a partir da memória, como sempre foi.
        // Um vídeo de dez minutos não cabe nesse molde: ele é copiado em fluxo,
        // porque ler o arquivo inteiro para a RAM antes de escrever seria o
        // único ponto do app capaz de estourar a memória por tamanho de ativo.
        let outcome = match kind {
            MediaKind::Png => {
                let (_, contents) = assets::read_exact_png(&managed, &frame.asset.path)?;
                atomic_file::write_new_png(destination, &filename, &contents)
            }
            MediaKind::Mp4 => atomic_file::stream_new_file(destination, &filename, &managed),
        };
        match outcome {
            Ok(path) => created.push(path),
            Err(error) => {
                for path in &created {
                    let _ = fs::remove_file(path);
                }
                return Err(error);
            }
        }
    }
    Ok(created)
}
