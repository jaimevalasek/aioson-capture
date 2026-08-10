use std::{
    fs,
    path::{Path, PathBuf},
};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};

use crate::{AppError, AppResult, assets::atomic_file};

/// Versao do envelope gravado no perfil. E independente de `SETTINGS_VERSION`:
/// a credencial tem ciclo de vida proprio e nunca invalida as configuracoes de
/// armazenamento ja persistidas.
const CREDENTIAL_VERSION: u32 = 1;
const CREDENTIAL_FILE: &str = "session.json";
const MAX_CREDENTIAL_BYTES: u64 = 16 * 1024;

/// Conteudo protegido por DPAPI. Nunca e serializado em claro no disco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredCredential {
    pub token: String,
    pub user_id: String,
    pub email: String,
    pub plan: String,
}

/// Envelope legivel do arquivo: so a versao e o blob protegido em base64.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CredentialEnvelope {
    version: u32,
    protected: String,
}

pub fn account_directory(app_local_data: &Path) -> PathBuf {
    app_local_data.join("account")
}

pub fn credential_path(directory: &Path) -> PathBuf {
    directory.join(CREDENTIAL_FILE)
}

pub fn save(directory: &Path, credential: &StoredCredential) -> AppResult<()> {
    let plaintext = serde_json::to_vec(credential)
        .map_err(|_| AppError::internal("A credencial não pôde ser serializada."))?;
    let protected = protect(&plaintext)?;
    let envelope = CredentialEnvelope {
        version: CREDENTIAL_VERSION,
        protected: STANDARD.encode(protected),
    };
    let contents = serde_json::to_vec_pretty(&envelope)
        .map_err(|_| AppError::internal("A credencial não pôde ser serializada."))?;

    let destination = credential_path(directory);
    if destination.is_file() {
        atomic_file::replace_file(&destination, &contents)?;
    } else {
        atomic_file::write_new_file(directory, CREDENTIAL_FILE, &contents)?;
    }
    Ok(())
}

/// Leitura tolerante, no mesmo espirito de `settings::load`: arquivo ausente,
/// truncado, com versao desconhecida ou protegido por outro usuario do Windows
/// devolve "sem sessao" em vez de impedir o app de subir.
pub fn load(directory: &Path) -> Option<StoredCredential> {
    let path = credential_path(directory);
    let metadata = path.metadata().ok()?;
    if metadata.len() == 0 || metadata.len() > MAX_CREDENTIAL_BYTES {
        return None;
    }
    let contents = fs::read(&path).ok()?;
    let envelope = serde_json::from_slice::<CredentialEnvelope>(&contents).ok()?;
    if envelope.version != CREDENTIAL_VERSION {
        return None;
    }
    let protected = STANDARD.decode(envelope.protected).ok()?;
    let plaintext = unprotect(&protected).ok()?;
    let credential = serde_json::from_slice::<StoredCredential>(&plaintext).ok()?;
    if credential.token.trim().is_empty() || credential.user_id.trim().is_empty() {
        return None;
    }
    Some(credential)
}

pub fn clear(directory: &Path) -> AppResult<()> {
    match fs::remove_file(credential_path(directory)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(AppError::file_unavailable(
            "A credencial local não pôde ser removida.",
        )),
    }
}

#[cfg(target_os = "windows")]
#[derive(Debug, Clone, Copy)]
enum DpapiDirection {
    Protect,
    Unprotect,
}

#[cfg(target_os = "windows")]
fn protect(plaintext: &[u8]) -> AppResult<Vec<u8>> {
    dpapi(plaintext, DpapiDirection::Protect)
}

#[cfg(target_os = "windows")]
fn unprotect(protected: &[u8]) -> AppResult<Vec<u8>> {
    dpapi(protected, DpapiDirection::Unprotect)
}

/// Protege e desprotege pelo DPAPI do usuario atual. O escopo padrao amarra o
/// blob ao perfil do Windows: copiar o arquivo para outra maquina ou outro
/// usuario nao devolve o token.
#[cfg(target_os = "windows")]
fn dpapi(input: &[u8], direction: DpapiDirection) -> AppResult<Vec<u8>> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    use windows::core::PCWSTR;

    let mut source = input.to_vec();
    let input_blob = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(source.len())
            .map_err(|_| AppError::internal("A credencial excede o limite do DPAPI."))?,
        pbData: source.as_mut_ptr(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();

    // SAFETY: `source` permanece vivo durante toda a chamada e `output` recebe um
    // buffer alocado pelo CryptoAPI, liberado logo depois de ser copiado.
    let called = unsafe {
        match direction {
            DpapiDirection::Protect => CryptProtectData(
                &input_blob,
                PCWSTR::null(),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            ),
            DpapiDirection::Unprotect => CryptUnprotectData(
                &input_blob,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            ),
        }
    };
    source.fill(0);

    called.map_err(|_| dpapi_error(direction))?;
    if output.pbData.is_null() {
        return Err(dpapi_error(direction));
    }

    // SAFETY: o Windows devolveu `cbData` bytes validos em `pbData`.
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    // SAFETY: o buffer veio de LocalAlloc dentro do CryptoAPI e nao e mais usado.
    unsafe { LocalFree(Some(HLOCAL(output.pbData.cast()))) };
    Ok(bytes)
}

#[cfg(target_os = "windows")]
fn dpapi_error(direction: DpapiDirection) -> AppError {
    match direction {
        DpapiDirection::Protect => AppError::new(
            "credential_storage_unavailable",
            "O Windows não protegeu a credencial; a sessão não foi gravada.",
            true,
        ),
        DpapiDirection::Unprotect => AppError::new(
            "credential_unreadable",
            "A credencial local não pertence a este usuário do Windows.",
            true,
        ),
    }
}

#[cfg(not(target_os = "windows"))]
fn protect(_plaintext: &[u8]) -> AppResult<Vec<u8>> {
    Err(unsupported_platform())
}

#[cfg(not(target_os = "windows"))]
fn unprotect(_protected: &[u8]) -> AppResult<Vec<u8>> {
    Err(unsupported_platform())
}

#[cfg(not(target_os = "windows"))]
fn unsupported_platform() -> AppError {
    AppError::new(
        "credential_storage_unavailable",
        "A credencial só pode ser protegida no Windows.",
        false,
    )
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    fn credential() -> StoredCredential {
        StoredCredential {
            token: "aioson_live_5f0c9b1d2e3a4b5c6d7e8f90".to_string(),
            user_id: "clx0a1b2c3d4e5f6g7h8".to_string(),
            email: "dev@exemplo.com".to_string(),
            plan: "dev".to_string(),
        }
    }

    /// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-01: a sessao sobrevive a reabrir o app.
    #[test]
    fn round_trips_the_credential_through_the_profile() {
        let directory = tempfile::tempdir().expect("tempdir");
        let original = credential();
        save(directory.path(), &original).expect("save");
        assert_eq!(load(directory.path()), Some(original));
    }

    /// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-03: nada legivel em texto puro.
    #[test]
    fn never_writes_the_token_in_the_clear() {
        let directory = tempfile::tempdir().expect("tempdir");
        let original = credential();
        save(directory.path(), &original).expect("save");

        let bytes = fs::read(credential_path(directory.path())).expect("read");
        let raw = String::from_utf8_lossy(&bytes);
        assert!(!raw.contains(&original.token));
        assert!(!raw.contains(&original.email));
        assert!(!raw.contains(&original.user_id));
        assert!(raw.contains("\"protected\""));
    }

    /// AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-03: sair remove a credencial.
    #[test]
    fn clearing_removes_the_credential_and_is_idempotent() {
        let directory = tempfile::tempdir().expect("tempdir");
        save(directory.path(), &credential()).expect("save");
        clear(directory.path()).expect("clear");
        assert_eq!(load(directory.path()), None);
        clear(directory.path()).expect("second clear");
    }

    #[test]
    fn overwrites_a_previous_credential_in_place() {
        let directory = tempfile::tempdir().expect("tempdir");
        save(directory.path(), &credential()).expect("first save");
        let replacement = StoredCredential {
            token: "aioson_live_outro_token".to_string(),
            ..credential()
        };
        save(directory.path(), &replacement).expect("second save");
        assert_eq!(load(directory.path()), Some(replacement));
    }

    #[test]
    fn treats_damaged_files_as_no_session_instead_of_failing() {
        let directory = tempfile::tempdir().expect("tempdir");
        let path = credential_path(directory.path());
        fs::create_dir_all(directory.path()).expect("directory");

        fs::write(&path, b"").expect("empty");
        assert_eq!(load(directory.path()), None);

        fs::write(&path, b"{ nao e json").expect("invalid json");
        assert_eq!(load(directory.path()), None);

        fs::write(&path, br#"{"version":99,"protected":"AAAA"}"#).expect("future version");
        assert_eq!(load(directory.path()), None);

        fs::write(&path, br#"{"version":1,"protected":"nao-e-base64!!"}"#).expect("bad base64");
        assert_eq!(load(directory.path()), None);

        fs::write(&path, br#"{"version":1,"protected":"AAAAAAAA"}"#).expect("bad blob");
        assert_eq!(load(directory.path()), None);
    }

    #[test]
    fn ignores_a_credential_without_token_or_identity() {
        let directory = tempfile::tempdir().expect("tempdir");
        save(
            directory.path(),
            &StoredCredential {
                token: "   ".to_string(),
                ..credential()
            },
        )
        .expect("save");
        assert_eq!(load(directory.path()), None);
    }
}
