use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use uuid::Uuid;

use crate::{AppError, AppResult};

const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

pub fn write_new_file(directory: &Path, filename: &str, contents: &[u8]) -> AppResult<PathBuf> {
    if filename.contains(['/', '\\']) || filename.is_empty() {
        return Err(AppError::file_unavailable(
            "O nome interno do arquivo é inválido.",
        ));
    }
    fs::create_dir_all(directory)?;

    let destination = directory.join(filename);
    if destination.exists() {
        return Err(AppError::file_unavailable(
            "Já existe uma captura com o mesmo identificador.",
        ));
    }

    let temporary_name = format!(".{filename}.{}.tmp", Uuid::new_v4());
    let temporary_path = directory.join(temporary_name);
    let write_result = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_path)?;
        file.write_all(contents)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary_path, &destination)?;
        Ok(())
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(&temporary_path);
        return Err(AppError::file_unavailable(
            "O PNG não pôde ser gravado; o clipboard foi preservado.",
        ));
    }

    let metadata = File::open(&destination)?.metadata()?;
    if metadata.len() != u64::try_from(contents.len()).unwrap_or(u64::MAX) {
        let _ = fs::remove_file(&destination);
        return Err(AppError::file_unavailable(
            "O arquivo gravado não passou pela verificação de integridade.",
        ));
    }
    Ok(destination.canonicalize()?)
}

/// Publica uma cópia de um arquivo grande sem carregá-lo na memória.
///
/// Mesma disciplina de `write_new_file` — grava num temporário, sincroniza,
/// renomeia e confere o tamanho —, mas em fluxo. Existe porque um vídeo sem teto
/// de duração é o único ativo do app que não cabe num `Vec<u8>` com folga.
pub fn stream_new_file(directory: &Path, filename: &str, source: &Path) -> AppResult<PathBuf> {
    if filename.contains(['/', '\\']) || filename.is_empty() {
        return Err(AppError::file_unavailable(
            "O nome interno do arquivo é inválido.",
        ));
    }
    fs::create_dir_all(directory)?;

    let destination = directory.join(filename);
    if destination.exists() {
        return Err(AppError::file_unavailable(
            "Já existe uma cópia com o mesmo identificador.",
        ));
    }

    let temporary_name = format!(".{filename}.{}.tmp", Uuid::new_v4());
    let temporary_path = directory.join(temporary_name);
    let expected = fs::metadata(source).map(|meta| meta.len()).unwrap_or(0);
    let copy_result = (|| -> std::io::Result<()> {
        let mut input = File::open(source)?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_path)?;
        std::io::copy(&mut input, &mut output)?;
        output.sync_all()?;
        drop(output);
        fs::rename(&temporary_path, &destination)?;
        Ok(())
    })();

    if copy_result.is_err() {
        let _ = fs::remove_file(&temporary_path);
        return Err(AppError::file_unavailable(
            "A cópia permanente não pôde ser gravada; o arquivo original foi preservado.",
        ));
    }

    let metadata = File::open(&destination)?.metadata()?;
    if metadata.len() != expected {
        let _ = fs::remove_file(&destination);
        return Err(AppError::file_unavailable(
            "A cópia gravada não passou pela verificação de integridade.",
        ));
    }
    Ok(destination.canonicalize()?)
}

/// Reserva o nome definitivo de um arquivo que será escrito aos poucos.
///
/// `write_new_file` só publica conteúdo que já está inteiro na memória, o que não
/// serve para o vídeo: ele é escrito ao longo de minutos. E publicar por rename
/// no fim esconderia do histórico exatamente a gravação interrompida, que é o
/// caso que RULE-video-recording-12 manda preservar. No MP4 fragmentado o
/// arquivo parcial **é** o recurso, então o nome final vale desde o primeiro byte.
pub fn reserve_new_path(directory: &Path, filename: &str) -> AppResult<PathBuf> {
    if filename.contains(['/', '\\']) || filename.is_empty() {
        return Err(AppError::file_unavailable(
            "O nome interno do arquivo é inválido.",
        ));
    }
    fs::create_dir_all(directory)?;
    let canonical_directory = directory
        .canonicalize()
        .map_err(|_| AppError::file_unavailable("O diretório de capturas não está acessível."))?;
    let destination = canonical_directory.join(filename);
    if destination.exists() {
        return Err(AppError::file_unavailable(
            "Já existe uma captura com o mesmo identificador.",
        ));
    }
    Ok(destination)
}

pub fn write_new_png(directory: &Path, filename: &str, contents: &[u8]) -> AppResult<PathBuf> {
    if !filename.to_ascii_lowercase().ends_with(".png")
        || contents.len() < PNG_SIGNATURE.len()
        || &contents[..PNG_SIGNATURE.len()] != PNG_SIGNATURE
    {
        return Err(AppError::file_unavailable(
            "A saída não contém um PNG íntegro.",
        ));
    }
    write_new_file(directory, filename, contents)
}

/// Replaces an existing managed file only after the complete replacement has
/// been flushed to the same directory. On Windows this uses `MoveFileExW` so
/// readers see either the previous PNG or the complete replacement, never a
/// partially-written file.
pub fn replace_file(destination: &Path, contents: &[u8]) -> AppResult<PathBuf> {
    if !destination.is_absolute() || !destination.is_file() {
        return Err(AppError::file_unavailable(
            "A captura que seria atualizada não está mais disponível.",
        ));
    }
    let directory = destination
        .parent()
        .ok_or_else(|| AppError::file_unavailable("O path da captura é inválido."))?;
    let filename = destination
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| AppError::file_unavailable("O path da captura é inválido."))?;
    let temporary_path = directory.join(format!(".{filename}.{}.tmp", Uuid::new_v4()));

    let write_result = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_path)?;
        file.write_all(contents)?;
        file.sync_all()?;
        drop(file);
        Ok(())
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&temporary_path);
        return Err(AppError::file_unavailable(
            "A edição não pôde ser gravada; o PNG e o clipboard anteriores foram preservados.",
        ));
    }

    if let Err(error) = replace_path(&temporary_path, destination) {
        let _ = fs::remove_file(&temporary_path);
        return Err(error);
    }

    let metadata = destination.metadata()?;
    if metadata.len() != u64::try_from(contents.len()).unwrap_or(u64::MAX) {
        return Err(AppError::file_unavailable(
            "A edição gravada não passou pela verificação de integridade.",
        ));
    }
    destination
        .canonicalize()
        .map_err(|_| AppError::file_unavailable("A captura atualizada não pôde ser localizada."))
}

pub fn replace_png(destination: &Path, contents: &[u8]) -> AppResult<PathBuf> {
    if destination.extension().and_then(|value| value.to_str()) != Some("png")
        || contents.len() < PNG_SIGNATURE.len()
        || &contents[..PNG_SIGNATURE.len()] != PNG_SIGNATURE
    {
        return Err(AppError::file_unavailable(
            "A edição não contém um PNG íntegro.",
        ));
    }
    replace_file(destination, contents)
}

#[cfg(target_os = "windows")]
fn replace_path(temporary: &Path, destination: &Path) -> AppResult<()> {
    use windows::{
        Win32::Storage::FileSystem::{
            MOVE_FILE_FLAGS, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
        },
        core::HSTRING,
    };

    let flags = MOVE_FILE_FLAGS(MOVEFILE_REPLACE_EXISTING.0 | MOVEFILE_WRITE_THROUGH.0);
    let temporary = HSTRING::from(temporary.as_os_str());
    let destination = HSTRING::from(destination.as_os_str());
    // SAFETY: both HSTRING values remain alive for the duration of the call and
    // refer to concrete paths in the same managed directory.
    unsafe { MoveFileExW(&temporary, &destination, flags) }.map_err(|_| {
        AppError::file_unavailable(
            "O Windows bloqueou o PNG; feche o programa que o está usando e tente novamente.",
        )
    })
}

#[cfg(not(target_os = "windows"))]
fn replace_path(temporary: &Path, destination: &Path) -> AppResult<()> {
    fs::rename(temporary, destination).map_err(|_| {
        AppError::file_unavailable(
            "O PNG não pôde ser substituído; o arquivo anterior foi preservado.",
        )
    })
}

pub fn set_marker(path: &Path, marker_suffix: &str, enabled: bool) -> AppResult<()> {
    let filename = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| AppError::file_unavailable("O path da captura é inválido."))?;
    let marker = path.with_file_name(format!("{filename}.{marker_suffix}"));
    if enabled {
        if !marker.exists() {
            let parent = path
                .parent()
                .ok_or_else(|| AppError::file_unavailable("O path da captura é inválido."))?;
            let marker_name = marker
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| AppError::file_unavailable("O path da captura é inválido."))?;
            write_new_file(parent, marker_name, b"keep-v1\n")?;
        }
    } else if marker.is_file() {
        fs::remove_file(marker)?;
    }
    Ok(())
}

pub fn marker_exists(path: &Path, marker_suffix: &str) -> bool {
    let Some(filename) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    path.with_file_name(format!("{filename}.{marker_suffix}"))
        .is_file()
}
