pub mod atomic_file;
pub mod catalog;
pub mod lifecycle;

use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{AppError, AppResult};

const MAX_PNG_BYTES: u64 = 160 * 1024 * 1024;
const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
/// Sem teto de duração, um vídeo pode ser grande de verdade. O limite existe
/// para recusar um arquivo absurdo, não para limitar a gravação: a 1,3 MB por
/// minuto isto é mais de cem horas.
const MAX_VIDEO_BYTES: u64 = 8 * 1024 * 1024 * 1024;
/// O `ftyp` do MP4 mora depois do tamanho da primeira box, não no byte zero.
const MP4_SIGNATURE_OFFSET: u64 = 4;
const MP4_SIGNATURE: &[u8; 4] = b"ftyp";
const MAX_SETTINGS_BYTES: u64 = 8 * 1024;

/// Tipo de mídia gerenciada. Parametriza só o que de fato difere — extensão,
/// teto de tamanho e assinatura — para que a escada de validação, que hoje é o
/// que decide se um ativo continua no catálogo, não precise de um segundo
/// caminho para vídeo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Png,
    Mp4,
}

impl MediaKind {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Mp4 => "mp4",
        }
    }

    fn max_bytes(self) -> u64 {
        match self {
            Self::Png => MAX_PNG_BYTES,
            Self::Mp4 => MAX_VIDEO_BYTES,
        }
    }

    fn signature(self) -> (u64, &'static [u8]) {
        match self {
            Self::Png => (0, PNG_SIGNATURE.as_slice()),
            Self::Mp4 => (MP4_SIGNATURE_OFFSET, MP4_SIGNATURE.as_slice()),
        }
    }

    fn empty_or_oversized_message(self) -> &'static str {
        match self {
            Self::Png => "O PNG está vazio ou excede o limite seguro.",
            Self::Mp4 => "O vídeo está vazio ou excede o limite seguro.",
        }
    }

    fn corrupt_message(self) -> &'static str {
        match self {
            Self::Png => "O arquivo não contém um PNG válido.",
            Self::Mp4 => "O arquivo não contém um vídeo MP4 válido.",
        }
    }
}

/// Nome visível da ação do atalho `launcher`: o atalho abre a seleção e o modo
/// é escolhido na barra da região marcada (CAP-select-then-choose-hotkeys). A
/// chave persistida continua `launcher`, para o valor salvo continuar valendo.
pub const CHOOSE_FLOW_LABEL: &str = "Selecionar e escolher";

/// Mensagem de atalhos repetidos, a mesma no texto salvo e no acelerador já
/// interpretado (AC-select-then-choose-10).
pub const HOTKEY_CONFLICT_MESSAGE: &str =
    "Selecionar e escolher, screenshot, gravação e vídeo precisam de atalhos diferentes.";

fn default_video_hotkey() -> String {
    "Ctrl+Shift+6".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeySettings {
    pub launcher: String,
    pub screenshot: String,
    pub recording: String,
    /// Quarto acelerador. `serde(default)` porque `load_hotkey_settings`
    /// descarta em silêncio todo snapshot que não desserializa e devolve
    /// `hotkey_settings_corrupt`: sem isto, quem já usava o app perderia os três
    /// atalhos configurados só porque surgiu um quarto campo.
    #[serde(default = "default_video_hotkey")]
    pub video: String,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        Self {
            launcher: "Ctrl+Shift+Space".to_string(),
            screenshot: "Ctrl+Shift+4".to_string(),
            recording: "Ctrl+Shift+5".to_string(),
            video: default_video_hotkey(),
        }
    }
}

impl HotkeySettings {
    /// Os quatro atalhos, na ordem em que o dispatcher os compara.
    pub fn values(&self) -> [&String; 4] {
        [
            &self.launcher,
            &self.screenshot,
            &self.recording,
            &self.video,
        ]
    }

    pub fn validate_text(&self) -> AppResult<()> {
        let values = self.values();
        if values
            .iter()
            .any(|value| value.trim().is_empty() || value.len() > 64)
        {
            return Err(AppError::new(
                "invalid_hotkey",
                "Cada atalho deve ter entre 1 e 64 caracteres.",
                true,
            ));
        }
        // Comparação por pares em vez de um array fixo: o quarto atalho entrou
        // sem que a regra precisasse crescer de novo.
        let normalized = values.map(|value| value.trim().to_ascii_lowercase());
        for (index, current) in normalized.iter().enumerate() {
            if normalized[index + 1..].contains(current) {
                return Err(AppError::new("hotkey_conflict", HOTKEY_CONFLICT_MESSAGE, true));
            }
        }
        Ok(())
    }
}

pub fn hotkey_settings_directory(app_local_data: &Path) -> PathBuf {
    app_local_data.join("settings").join("hotkeys")
}

pub fn load_hotkey_settings(directory: &Path) -> AppResult<HotkeySettings> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(HotkeySettings::default());
        }
        Err(_) => {
            return Err(AppError::new(
                "directory_unavailable",
                "O diretório dos atalhos locais não pode ser lido.",
                true,
            ));
        }
    };
    let mut profiles = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|value| value.to_str())
                .is_some_and(|name| name.starts_with("hotkeys-") && name.ends_with(".json"))
        })
        .collect::<Vec<_>>();
    profiles.sort_by(|left, right| right.file_name().cmp(&left.file_name()));

    if profiles.is_empty() {
        return Ok(HotkeySettings::default());
    }

    for path in profiles.into_iter().take(32) {
        let Ok(metadata) = path.metadata() else {
            continue;
        };
        if metadata.len() == 0 || metadata.len() > MAX_SETTINGS_BYTES {
            continue;
        }
        let Ok(contents) = fs::read(&path) else {
            continue;
        };
        let Ok(settings) = serde_json::from_slice::<HotkeySettings>(&contents) else {
            continue;
        };
        if settings.validate_text().is_ok() {
            return Ok(settings);
        }
    }
    Err(AppError::new(
        "hotkey_settings_corrupt",
        "Os atalhos persistidos estão corrompidos. Os defaults temporários foram ativados; revise e salve novamente.",
        true,
    ))
}

pub fn persist_hotkey_settings(directory: &Path, settings: &HotkeySettings) -> AppResult<()> {
    settings.validate_text()?;
    let contents = serde_json::to_vec_pretty(settings)
        .map_err(|_| AppError::internal("Os atalhos não puderam ser serializados."))?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AppError::internal("O relógio do sistema é inválido."))?
        .as_nanos();
    let filename = format!("hotkeys-{timestamp:039}-{}.json", Uuid::new_v4());
    atomic_file::write_new_file(directory, &filename, &contents)?;
    Ok(())
}

pub fn captures_directory(app_local_data: &Path) -> PathBuf {
    app_local_data.join("captures")
}

pub fn user_visible_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    #[cfg(target_os = "windows")]
    {
        if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{rest}");
        }
        if let Some(rest) = raw.strip_prefix(r"\\?\") {
            return rest.to_string();
        }
    }
    raw.into_owned()
}

pub fn validate_managed_media(
    root: &Path,
    raw_path: &str,
    kind: MediaKind,
) -> AppResult<PathBuf> {
    let canonical_root = root
        .canonicalize()
        .map_err(|_| AppError::file_unavailable("O diretório de capturas não está acessível."))?;
    let candidate = PathBuf::from(raw_path);
    if !candidate.is_absolute() || !candidate.is_file() {
        return Err(AppError::file_unavailable(
            "A captura não existe mais no diretório gerenciado.",
        ));
    }
    let canonical_path = candidate
        .canonicalize()
        .map_err(|_| AppError::file_unavailable("A captura não pode ser localizada."))?;
    if !canonical_path.starts_with(&canonical_root)
        || canonical_path.extension().and_then(|value| value.to_str()) != Some(kind.extension())
    {
        return Err(AppError::file_unavailable(
            "O path não pertence ao diretório gerenciado de capturas.",
        ));
    }
    validate_media_file(canonical_path, kind)
}

pub fn validate_managed_png(root: &Path, raw_path: &str) -> AppResult<PathBuf> {
    validate_managed_media(root, raw_path, MediaKind::Png)
}

pub fn validate_exact_media(
    expected_path: &Path,
    raw_path: &str,
    kind: MediaKind,
) -> AppResult<PathBuf> {
    let candidate = PathBuf::from(raw_path);
    if !candidate.is_absolute() || !candidate.is_file() || !expected_path.is_absolute() {
        return Err(AppError::file_unavailable(
            "A captura não existe mais no local registrado.",
        ));
    }
    let candidate = candidate
        .canonicalize()
        .map_err(|_| AppError::file_unavailable("A captura não pode ser localizada."))?;
    let expected = expected_path
        .canonicalize()
        .map_err(|_| AppError::file_unavailable("A captura registrada não pode ser localizada."))?;
    if candidate != expected
        || candidate.extension().and_then(|value| value.to_str()) != Some(kind.extension())
    {
        return Err(AppError::file_unavailable(
            "O path não corresponde ao ativo registrado.",
        ));
    }
    validate_media_file(candidate, kind)
}

pub fn validate_exact_png(expected_path: &Path, raw_path: &str) -> AppResult<PathBuf> {
    validate_exact_media(expected_path, raw_path, MediaKind::Png)
}

pub fn validate_exact_video(expected_path: &Path, raw_path: &str) -> AppResult<PathBuf> {
    validate_exact_media(expected_path, raw_path, MediaKind::Mp4)
}

/// Escada de validação de um ativo que está no catálogo: o path é exatamente o
/// registrado, o arquivo é do tipo declarado e o nome é de captura gerenciada.
/// É ela que decide, a cada varredura, se um item continua no histórico — por
/// isso precisa conhecer o tipo, e não só o PNG.
pub fn validate_catalogued_capture_media(
    expected_path: &Path,
    raw_path: &str,
    kind: MediaKind,
) -> AppResult<PathBuf> {
    let path = validate_exact_media(expected_path, raw_path, kind)?;
    validate_catalogued_capture_filename(&path)?;
    Ok(path)
}

pub fn validate_catalogued_capture_png(expected_path: &Path, raw_path: &str) -> AppResult<PathBuf> {
    validate_catalogued_capture_media(expected_path, raw_path, MediaKind::Png)
}

pub fn validate_catalogued_capture_location(
    raw_path: &str,
    kind: MediaKind,
) -> AppResult<PathBuf> {
    let path = PathBuf::from(raw_path);
    if !path.is_absolute() || path.extension().and_then(|value| value.to_str()) != Some(kind.extension())
    {
        return Err(AppError::file_unavailable(
            "O path registrado não identifica uma captura local.",
        ));
    }
    validate_catalogued_capture_filename(&path)?;
    let parent = path
        .parent()
        .filter(|parent| parent.is_dir())
        .ok_or_else(|| AppError::file_unavailable("A pasta registrada não existe mais."))?;
    let canonical_parent = parent
        .canonicalize()
        .map_err(|_| AppError::file_unavailable("A pasta registrada não pode ser localizada."))?;
    let filename = path
        .file_name()
        .ok_or_else(|| AppError::file_unavailable("O nome da captura registrada é inválido."))?;
    Ok(canonical_parent.join(filename))
}

fn validate_catalogued_capture_filename(path: &Path) -> AppResult<()> {
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .and_then(|value| value.strip_prefix("capture-"))
        .ok_or_else(|| {
            AppError::file_unavailable("O arquivo não tem um nome de captura gerenciado.")
        })?;
    if stem.len() < 37 {
        return Err(AppError::file_unavailable(
            "O arquivo não tem um identificador de captura válido.",
        ));
    }
    let separator = stem.len() - 37;
    let (timestamp, suffix) = stem.split_at(separator);
    let id = suffix.strip_prefix('-').unwrap_or_default();
    if timestamp.len() != 15
        || timestamp.as_bytes().get(8) != Some(&b'-')
        || !timestamp
            .bytes()
            .enumerate()
            .all(|(index, value)| index == 8 || value.is_ascii_digit())
        || Uuid::parse_str(id).is_err()
    {
        return Err(AppError::file_unavailable(
            "O arquivo não tem um identificador de captura válido.",
        ));
    }
    Ok(())
}

fn validate_media_file(path: PathBuf, kind: MediaKind) -> AppResult<PathBuf> {
    let (offset, expected) = kind.signature();
    let minimum = offset.saturating_add(u64::try_from(expected.len()).unwrap_or(8));
    let metadata = path.metadata()?;
    if metadata.len() < minimum || metadata.len() > kind.max_bytes() {
        return Err(AppError::file_unavailable(
            kind.empty_or_oversized_message(),
        ));
    }
    let mut header = vec![0_u8; usize::try_from(minimum).unwrap_or(8)];
    File::open(&path)?.read_exact(&mut header)?;
    if &header[usize::try_from(offset).unwrap_or(0)..] != expected {
        return Err(AppError::file_unavailable(kind.corrupt_message()));
    }
    Ok(path)
}

pub fn read_exact_png(expected_path: &Path, raw_path: &str) -> AppResult<(PathBuf, Vec<u8>)> {
    let path = validate_exact_png(expected_path, raw_path)?;
    let mut contents = Vec::new();
    File::open(&path)?.read_to_end(&mut contents)?;
    Ok((path, contents))
}

pub fn read_managed_png(root: &Path, raw_path: &str) -> AppResult<(PathBuf, Vec<u8>)> {
    let path = validate_managed_png(root, raw_path)?;
    let mut contents = Vec::new();
    File::open(&path)?.read_to_end(&mut contents)?;
    Ok((path, contents))
}
