use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    AppError, AppResult,
    capture::{
        CaptureAsset,
        geometry::PhysicalRect,
        sequence::{SequenceFailure, SequenceFrame, SequenceReview, SequenceReviewStatus},
    },
};

use super::atomic_file;

const CATALOG_VERSION: u32 = 1;
const MAX_CATALOG_BYTES: u64 = 8 * 1024 * 1024;
const MAX_CATALOG_ITEMS: usize = 1_000;
const SNAPSHOTS_TO_KEEP: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CatalogKind {
    Screenshot,
    Sequence,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogFrame {
    pub id: String,
    pub index: u32,
    pub offset_ms: u64,
    pub removed: bool,
    pub edited: bool,
    #[serde(default)]
    pub missing: bool,
    pub asset: CaptureAsset,
}

impl From<&SequenceFrame> for CatalogFrame {
    fn from(frame: &SequenceFrame) -> Self {
        Self {
            id: frame.id.clone(),
            index: frame.index,
            offset_ms: frame.offset_ms,
            removed: frame.removed,
            edited: frame.edited,
            missing: false,
            asset: frame.asset.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogSequenceMetadata {
    pub region: PhysicalRect,
    pub duration_ms: u64,
    pub status: SequenceReviewStatus,
    pub failure: Option<SequenceFailure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItem {
    pub id: String,
    pub title: String,
    pub kind: CatalogKind,
    pub created_at_ms: u64,
    pub trashed_at_ms: Option<u64>,
    pub pending_delete: bool,
    pub frames: Vec<CatalogFrame>,
    pub permanent_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<CatalogSequenceMetadata>,
}

impl CatalogItem {
    pub fn screenshot(asset: &CaptureAsset) -> Self {
        Self {
            id: asset.id.clone(),
            title: "Screenshot".to_string(),
            kind: CatalogKind::Screenshot,
            created_at_ms: asset.created_at_ms,
            trashed_at_ms: None,
            pending_delete: false,
            frames: vec![CatalogFrame {
                id: asset.id.clone(),
                index: 1,
                offset_ms: 0,
                removed: false,
                edited: false,
                missing: false,
                asset: asset.clone(),
            }],
            permanent_paths: Vec::new(),
            sequence: None,
        }
    }

    pub fn sequence(review: &SequenceReview) -> Self {
        let created_at_ms = review
            .frames
            .first()
            .map_or(0, |frame| frame.asset.created_at_ms);
        Self {
            id: review.session_id.clone(),
            title: format!("Sequência · {} frames", review.frames.len()),
            kind: CatalogKind::Sequence,
            created_at_ms,
            trashed_at_ms: None,
            pending_delete: false,
            frames: review.frames.iter().map(CatalogFrame::from).collect(),
            permanent_paths: Vec::new(),
            sequence: Some(CatalogSequenceMetadata {
                region: review.region,
                duration_ms: review.duration_ms,
                status: review.status,
                failure: review.failure.clone(),
            }),
        }
    }

    pub fn kept(&self) -> bool {
        !self.frames.is_empty() && self.frames.iter().all(|frame| frame.asset.kept)
    }

    pub fn expires_at_ms(&self) -> Option<u64> {
        if self.kept() {
            None
        } else {
            self.frames
                .iter()
                .filter_map(|frame| frame.asset.expires_at_ms)
                .max()
        }
    }

    pub fn primary_asset(&self) -> Option<&CaptureAsset> {
        self.frames
            .iter()
            .find(|frame| !frame.removed && !frame.missing)
            .or_else(|| self.frames.iter().find(|frame| !frame.missing))
            .map(|frame| &frame.asset)
    }

    pub fn to_sequence_review(&self) -> AppResult<SequenceReview> {
        if self.kind != CatalogKind::Sequence {
            return Err(AppError::file_unavailable(
                "O item do histórico não é uma sequência.",
            ));
        }
        let available = self
            .frames
            .iter()
            .filter(|frame| !frame.missing)
            .map(|frame| SequenceFrame {
                id: frame.id.clone(),
                index: frame.index,
                offset_ms: frame.offset_ms,
                removed: frame.removed,
                edited: frame.edited,
                asset: frame.asset.clone(),
            })
            .collect::<Vec<_>>();
        if available.is_empty() {
            return Err(AppError::file_unavailable(
                "Nenhum frame da sequência está disponível. Verifique os paths no histórico.",
            ));
        }
        let fallback_region = PhysicalRect {
            x: 0,
            y: 0,
            width: available[0].asset.width,
            height: available[0].asset.height,
        };
        let fallback_duration = available
            .iter()
            .map(|frame| frame.offset_ms)
            .max()
            .unwrap_or(0);
        let metadata = self.sequence.clone().unwrap_or(CatalogSequenceMetadata {
            region: fallback_region,
            duration_ms: fallback_duration,
            status: SequenceReviewStatus::Ready,
            failure: None,
        });
        let has_missing_frames = self.frames.iter().any(|frame| frame.missing);
        Ok(SequenceReview {
            session_id: self.id.clone(),
            region: metadata.region,
            duration_ms: metadata.duration_ms,
            status: if has_missing_frames {
                SequenceReviewStatus::Partial
            } else {
                metadata.status
            },
            failure: if has_missing_frames {
                Some(SequenceFailure {
                    code: "missing_frames".to_string(),
                    message: "Alguns frames não existem mais no path registrado; os demais foram preservados.".to_string(),
                    recoverable: true,
                })
            } else {
                metadata.failure
            },
            frames: available,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub version: u32,
    pub items: Vec<CatalogItem>,
}

impl Default for Catalog {
    fn default() -> Self {
        Self {
            version: CATALOG_VERSION,
            items: Vec::new(),
        }
    }
}

impl Catalog {
    pub fn upsert(&mut self, item: CatalogItem) {
        self.items.retain(|existing| existing.id != item.id);
        self.items.push(item);
        self.items
            .sort_by_key(|item| std::cmp::Reverse(item.created_at_ms));
        self.items.truncate(MAX_CATALOG_ITEMS);
    }

    pub fn find(&self, item_id: &str) -> AppResult<&CatalogItem> {
        self.items
            .iter()
            .find(|item| item.id == item_id)
            .ok_or_else(|| AppError::file_unavailable("O item não pertence ao histórico local."))
    }

    pub fn find_mut(&mut self, item_id: &str) -> AppResult<&mut CatalogItem> {
        self.items
            .iter_mut()
            .find(|item| item.id == item_id)
            .ok_or_else(|| AppError::file_unavailable("O item não pertence ao histórico local."))
    }

    pub fn update_asset(&mut self, asset: &CaptureAsset, edited: bool) -> bool {
        for item in &mut self.items {
            if let Some(frame) = item
                .frames
                .iter_mut()
                .find(|frame| frame.asset.id == asset.id)
            {
                frame.asset = asset.clone();
                frame.edited |= edited;
                return true;
            }
        }
        false
    }
}

pub fn catalog_directory(app_local_data: &Path) -> std::path::PathBuf {
    app_local_data.join("catalog")
}

pub fn load(directory: &Path) -> AppResult<Catalog> {
    let snapshots = snapshot_paths(directory)?;
    if snapshots.is_empty() {
        return Ok(Catalog::default());
    }
    for path in snapshots.into_iter().take(32) {
        let Ok(metadata) = path.metadata() else {
            continue;
        };
        if metadata.len() == 0 || metadata.len() > MAX_CATALOG_BYTES {
            continue;
        }
        let Ok(contents) = fs::read(path) else {
            continue;
        };
        let Ok(catalog) = serde_json::from_slice::<Catalog>(&contents) else {
            continue;
        };
        if catalog.version == CATALOG_VERSION && catalog.items.len() <= MAX_CATALOG_ITEMS {
            return Ok(catalog);
        }
    }
    Err(AppError::new(
        "catalog_corrupt",
        "Os snapshots do histórico estão corrompidos. Os arquivos foram preservados; tente novamente ou abra a pasta local.",
        true,
    ))
}

pub fn persist(directory: &Path, catalog: &Catalog) -> AppResult<()> {
    if catalog.version != CATALOG_VERSION || catalog.items.len() > MAX_CATALOG_ITEMS {
        return Err(AppError::internal(
            "O catálogo local excedeu o limite seguro.",
        ));
    }
    let contents = serde_json::to_vec(catalog)
        .map_err(|_| AppError::internal("O catálogo local não pôde ser serializado."))?;
    if u64::try_from(contents.len()).unwrap_or(u64::MAX) > MAX_CATALOG_BYTES {
        return Err(AppError::file_unavailable(
            "O histórico local excedeu o tamanho seguro.",
        ));
    }
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AppError::internal("O relógio do sistema é inválido."))?
        .as_nanos();
    let filename = format!("catalog-{timestamp:039}-{}.json", Uuid::new_v4());
    atomic_file::write_new_file(directory, &filename, &contents)?;
    prune_snapshots(directory);
    Ok(())
}

pub fn persist_then_external<T>(
    directory: &Path,
    previous: &Catalog,
    updated: &Catalog,
    external: impl FnOnce() -> AppResult<T>,
) -> AppResult<T> {
    persist(directory, updated)?;
    match external() {
        Ok(value) => Ok(value),
        Err(external_error) => {
            persist(directory, previous).map_err(|_| {
                AppError::new(
                    "catalog_rollback_failed",
                    format!(
                        "{} O catálogo também não pôde ser restaurado; recarregue o histórico antes de continuar.",
                        external_error.message
                    ),
                    true,
                )
            })?;
            Err(external_error)
        }
    }
}

fn snapshot_paths(directory: &Path) -> AppResult<Vec<std::path::PathBuf>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => {
            return Err(AppError::new(
                "directory_unavailable",
                "O diretório do catálogo local não pode ser lido.",
                true,
            ));
        }
    };
    let mut paths = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|value| value.to_str())
                .is_some_and(|name| name.starts_with("catalog-") && name.ends_with(".json"))
        })
        .collect::<Vec<_>>();
    paths.sort_by(|left, right| right.file_name().cmp(&left.file_name()));
    Ok(paths)
}

fn prune_snapshots(directory: &Path) {
    for path in snapshot_paths(directory)
        .unwrap_or_default()
        .into_iter()
        .skip(SNAPSHOTS_TO_KEEP)
    {
        let _ = fs::remove_file(path);
    }
}
