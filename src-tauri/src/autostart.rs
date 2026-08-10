use serde::Serialize;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_autostart::ManagerExt;

use crate::settings;

/// Argumento acrescentado ao comando gravado no registro. E o unico sinal que
/// distingue a subida automatica no login de uma abertura manual.
pub const AUTOSTART_ARGUMENT: &str = "--autostart";
/// Nome do valor em `HKCU\...\CurrentVersion\Run`. Fixo de proposito: o hook de
/// desinstalacao do NSIS apaga exatamente este nome.
pub const AUTOSTART_ENTRY_NAME: &str = "Aioson Capture";

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutostartState {
    /// Lido do registro a cada consulta, nunca de uma preferencia paralela.
    pub enabled: bool,
    pub last_error: Option<String>,
}

/// O processo atual foi iniciado pelo registro Run do Windows?
pub fn launched_from_autostart() -> bool {
    contains_autostart_argument(std::env::args().skip(1))
}

pub fn contains_autostart_argument<I: IntoIterator<Item = String>>(arguments: I) -> bool {
    arguments
        .into_iter()
        .any(|argument| argument.trim() == AUTOSTART_ARGUMENT)
}

/// Estado real do registro. Se a leitura falhar, o toggle mostra desligado e o
/// motivo — nunca um "ligado" que o sistema nao confirma (AC-CONTROL-01).
pub fn state<R: Runtime>(app: &AppHandle<R>) -> AutostartState {
    match app.autolaunch().is_enabled() {
        Ok(enabled) => AutostartState {
            enabled,
            last_error: None,
        },
        Err(_) => AutostartState {
            enabled: false,
            last_error: Some(
                "O Windows não informou o estado da inicialização automática.".to_string(),
            ),
        },
    }
}

/// Liga ou desliga e devolve o estado relido do registro. Uma escrita recusada
/// nao deixa o toggle ligado: o retorno carrega o que o sistema realmente tem
/// mais o motivo da recusa (AC-CONTROL-02).
pub fn set_enabled<R: Runtime>(app: &AppHandle<R>, enabled: bool) -> AutostartState {
    let manager = app.autolaunch();
    let attempted = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    if enabled && attempted.is_ok() {
        normalize_run_command(app);
    }

    let mut current = state(app);
    if attempted.is_err() {
        current.last_error = Some(if enabled {
            "O Windows recusou registrar a inicialização automática. Tente de novo ou verifique a política do sistema.".to_string()
        } else {
            "O Windows recusou remover a inicialização automática. Tente de novo ou remova a entrada em Aplicativos de Inicialização.".to_string()
        });
    } else if current.enabled != enabled {
        current.last_error = Some(
            "A escrita foi aceita mas o Windows não a manteve. Verifique Aplicativos de Inicialização."
                .to_string(),
        );
    }
    current
}

/// Na primeira execucao o app se registra para subir no login. O marcador em
/// arquivo garante que uma recusa do sistema nao seja reaplicada a cada abertura
/// e que desligar o toggle nao seja desfeito no proximo lancamento.
///
/// Em build de debug o registro automatico nao acontece: `current_exe()` aponta
/// para `target/debug`, o valor no registro tem o mesmo nome do app instalado e
/// sobrescreveria a entrada real; apagar `target/` depois deixaria exatamente a
/// entrada orfa que AC-BOOT-02 proibe. O mecanismo continua exercitavel pelo
/// toggle das configuracoes, e o registro automatico e verificado no smoke de
/// instalacao, que e o caminho que AC-BOOT-01 descreve.
pub fn ensure_first_run_registration<R: Runtime>(app: &AppHandle<R>) {
    if cfg!(debug_assertions) {
        return;
    }
    let Ok(root) = app.path().app_local_data_dir() else {
        return;
    };
    let base = settings::autostart_marker_base(&root);
    if settings::autostart_first_run_done(&base) {
        return;
    }
    let _ = app.autolaunch().enable();
    normalize_run_command(app);
    let _ = settings::mark_autostart_first_run(&base);
}

/// Comando gravado no registro, com o executavel entre aspas.
///
/// O `auto-launch` grava `caminho argumentos` sem aspas. Com um caminho que
/// contem espaco — o padrao do instalador, `...\Aioson Capture\...` — o Windows
/// tenta cada prefixo separado por espaco antes de acertar o executavel real,
/// e um arquivo plantado num prefixo gravavel subiria no lugar do app.
pub fn quoted_run_command(executable: &str, argument: &str) -> String {
    let trimmed = executable.trim().trim_matches('"');
    if argument.is_empty() {
        format!("\"{trimmed}\"")
    } else {
        format!("\"{trimmed}\" {argument}")
    }
}

#[cfg(target_os = "windows")]
fn normalize_run_command<R: Runtime>(_app: &AppHandle<R>) {
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegOpenKeyExW,
        RegSetValueExW,
    };
    use windows::core::HSTRING;

    let Ok(executable) = std::env::current_exe() else {
        return;
    };
    let command = quoted_run_command(&executable.display().to_string(), AUTOSTART_ARGUMENT);
    let mut data = command.encode_utf16().collect::<Vec<u16>>();
    data.push(0);
    let bytes = unsafe {
        std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), std::mem::size_of_val(&data[..]))
    };

    let subkey = HSTRING::from(RUN_KEY);
    let name = HSTRING::from(AUTOSTART_ENTRY_NAME);
    let mut key = HKEY::default();
    // SAFETY: as HSTRING permanecem vivas durante as chamadas e a chave aberta e
    // fechada em seguida.
    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            &subkey,
            None,
            KEY_SET_VALUE,
            &mut key,
        )
        .is_ok()
        {
            let _ = RegSetValueExW(key, &name, None, REG_SZ, Some(bytes));
            let _ = RegCloseKey(key);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn normalize_run_command<R: Runtime>(_app: &AppHandle<R>) {}

#[cfg(test)]
mod tests {
    use super::*;

    /// AC-SUBSCRIBER-GATE-AUTOSTART-BOOT-01: um caminho com espaço não pode virar
    /// um comando ambíguo no registro.
    #[test]
    fn quotes_the_executable_so_a_path_with_spaces_is_unambiguous() {
        assert_eq!(
            quoted_run_command(
                r"C:\Users\dev\AppData\Local\Aioson Capture\aioson-capture.exe",
                AUTOSTART_ARGUMENT
            ),
            r#""C:\Users\dev\AppData\Local\Aioson Capture\aioson-capture.exe" --autostart"#
        );
    }

    /// AC-SUBSCRIBER-GATE-AUTOSTART-BOOT-04: só a subida automática carrega o
    /// argumento; abrir manualmente não.
    #[test]
    fn recognizes_only_the_autostart_argument() {
        fn args(values: &[&str]) -> Vec<String> {
            values.iter().map(|value| value.to_string()).collect()
        }
        assert!(contains_autostart_argument(args(&["--autostart"])));
        assert!(contains_autostart_argument(args(&["--other", "--autostart"])));
        assert!(!contains_autostart_argument(args(&[])));
        assert!(!contains_autostart_argument(args(&["--autostart-later"])));
        assert!(!contains_autostart_argument(args(&["autostart"])));
    }

    #[test]
    fn never_doubles_quotes_or_leaves_a_trailing_space() {
        assert_eq!(
            quoted_run_command(r#""C:\app\aioson-capture.exe""#, AUTOSTART_ARGUMENT),
            r#""C:\app\aioson-capture.exe" --autostart"#
        );
        assert_eq!(
            quoted_run_command(r"  C:\app\aioson-capture.exe  ", ""),
            r#""C:\app\aioson-capture.exe""#
        );
    }
}
