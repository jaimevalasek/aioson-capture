use std::{
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{AppError, AppResult, assets::atomic_file};

const SETTINGS_VERSION: u32 = 1;
const MAX_SETTINGS_BYTES: u64 = 32 * 1024;
const SNAPSHOTS_TO_KEEP: usize = 5;
pub const MIN_RETENTION_HOURS: u32 = 1;
pub const MAX_RETENTION_HOURS: u32 = 24 * 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageSettings {
    pub version: u32,
    pub retention_hours: u32,
    pub capture_directory: String,
    pub permanent_directory: String,
}

impl StorageSettings {
    pub fn defaults(capture_directory: &Path, permanent_directory: &Path) -> Self {
        Self {
            version: SETTINGS_VERSION,
            retention_hours: 24,
            capture_directory: capture_directory.to_string_lossy().into_owned(),
            permanent_directory: permanent_directory.to_string_lossy().into_owned(),
        }
    }

    pub fn validate_text(&self) -> AppResult<()> {
        if self.version != SETTINGS_VERSION
            || !(MIN_RETENTION_HOURS..=MAX_RETENTION_HOURS).contains(&self.retention_hours)
        {
            return Err(AppError::new(
                "invalid_settings",
                "A retenção deve ficar entre 1 hora e 30 dias.",
                true,
            ));
        }
        for path in [&self.capture_directory, &self.permanent_directory] {
            if path.trim().is_empty() || path.len() > 32_000 || !Path::new(path).is_absolute() {
                return Err(AppError::new(
                    "invalid_settings",
                    "Os diretórios de armazenamento precisam ser paths absolutos.",
                    true,
                ));
            }
        }
        Ok(())
    }

    pub fn retention_ms(&self) -> u64 {
        u64::from(self.retention_hours)
            .saturating_mul(60)
            .saturating_mul(60)
            .saturating_mul(1_000)
    }
}

pub fn settings_directory(app_local_data: &Path) -> PathBuf {
    app_local_data.join("settings").join("storage")
}

pub fn load(directory: &Path, defaults: StorageSettings) -> AppResult<StorageSettings> {
    let snapshots = snapshot_paths(directory)?;
    if snapshots.is_empty() {
        return Ok(defaults);
    }
    for path in snapshots.into_iter().take(32) {
        let Ok(metadata) = path.metadata() else {
            continue;
        };
        if metadata.len() == 0 || metadata.len() > MAX_SETTINGS_BYTES {
            continue;
        }
        let Ok(contents) = fs::read(path) else {
            continue;
        };
        let Ok(settings) = serde_json::from_slice::<StorageSettings>(&contents) else {
            continue;
        };
        if settings.validate_text().is_ok() {
            return Ok(settings);
        }
    }
    Err(AppError::new(
        "settings_corrupt",
        "As configurações locais estão corrompidas. A configuração anterior não foi substituída; tente novamente.",
        true,
    ))
}

pub fn persist(directory: &Path, settings: &StorageSettings) -> AppResult<()> {
    settings.validate_text()?;
    ensure_directory_writable(Path::new(&settings.capture_directory))?;
    ensure_directory_writable(Path::new(&settings.permanent_directory))?;
    let contents = serde_json::to_vec_pretty(settings)
        .map_err(|_| AppError::internal("As configurações não puderam ser serializadas."))?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AppError::internal("O relógio do sistema é inválido."))?
        .as_nanos();
    let filename = format!("storage-{timestamp:039}-{}.json", Uuid::new_v4());
    atomic_file::write_new_file(directory, &filename, &contents)?;
    prune_snapshots(directory);
    Ok(())
}

pub fn ensure_directory_writable(directory: &Path) -> AppResult<()> {
    fs::create_dir_all(directory).map_err(|_| {
        AppError::new(
            "directory_unavailable",
            "O diretório não pôde ser criado ou acessado.",
            true,
        )
    })?;
    let probe = directory.join(format!(".aioson-write-test-{}.tmp", Uuid::new_v4()));
    let result = OpenOptions::new().write(true).create_new(true).open(&probe);
    match result {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&probe);
            Ok(())
        }
        Err(_) => Err(AppError::new(
            "directory_unavailable",
            "O diretório não permite gravar novos arquivos.",
            true,
        )),
    }
}

fn snapshot_paths(directory: &Path) -> AppResult<Vec<PathBuf>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => {
            return Err(AppError::new(
                "directory_unavailable",
                "O diretório das configurações locais não pode ser lido.",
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
                .is_some_and(|name| name.starts_with("storage-") && name.ends_with(".json"))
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
