//! Contrato do instalador NSIS com o app (simple plan installer-autostart-option).
//!
//! O instalador grava a mesma entrada de inicializacao automatica que o app grava
//! e o mesmo marcador de primeira execucao que o app confere. Se um dos lados
//! mudar sozinho, o checkbox "Iniciar com o Windows" passa a mentir.

use std::fs;

use aioson_capture_lib::{
    autostart::{AUTOSTART_ARGUMENT, AUTOSTART_ENTRY_NAME, quoted_run_command},
    settings,
};
use tempfile::tempdir;

/// Os arquivos do checkout podem vir com CRLF (autocrlf=true); os testes
/// comparam texto com `\n` (licao do OBS-95039e).
fn source(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn template() -> String {
    source(include_str!("../nsis/installer.nsi"))
}

fn hooks() -> String {
    source(include_str!("../nsis/hooks.nsh"))
}

/// Valor de `!define NAME "value"` no fonte NSIS.
fn nsis_define(source: &str, name: &str) -> String {
    let prefix = format!("!define {name} \"");
    let line = source
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with(&prefix))
        .unwrap_or_else(|| panic!("missing !define {name}"));
    line[prefix.len()..line.len() - 1].to_string()
}

/// Corpo de `Function NAME` ... `FunctionEnd`.
fn nsis_function<'source>(source: &'source str, name: &str) -> &'source str {
    let start = source
        .find(&format!("Function {name}\n"))
        .unwrap_or_else(|| panic!("missing Function {name}"));
    let end = source[start..].find("FunctionEnd").expect("FunctionEnd") + start;
    &source[start..end]
}

#[test]
fn the_installer_uses_the_copied_template_and_the_hooks() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json");
    let nsis = &config["bundle"]["windows"]["nsis"];
    assert_eq!(nsis["template"], "nsis/installer.nsi");
    assert_eq!(nsis["installerHooks"], "nsis/hooks.nsh");
    assert_eq!(nsis["installMode"], "currentUser");
}

/// O template e uma copia do Tauri CLI fixado no package.json. Atualizar o CLI
/// sem recopiar o template deixaria o instalador com o template velho em
/// silencio; este teste falha ate as duas versoes baterem.
#[test]
fn the_copied_template_tracks_the_pinned_tauri_cli() {
    let package: serde_json::Value =
        serde_json::from_str(include_str!("../../package.json")).expect("package.json");
    let pinned = package["devDependencies"]["@tauri-apps/cli"]
        .as_str()
        .expect("@tauri-apps/cli is pinned in devDependencies");
    assert!(
        pinned.chars().all(|c| c.is_ascii_digit() || c == '.'),
        "@tauri-apps/cli must stay pinned to an exact version, got {pinned}"
    );
    assert!(
        template().contains(&format!("template NSIS do Tauri CLI {pinned} ")),
        "src-tauri/nsis/installer.nsi was copied from another Tauri CLI; recopy it from {pinned}"
    );
}

#[test]
fn the_finish_page_offers_start_with_windows() {
    let template = template();
    let marked: Vec<&str> = template
        .lines()
        .filter(|line| line.starts_with("; AIOSON-CAPTURE:"))
        .collect();
    assert_eq!(marked.len(), 2, "only the two marked edits differ from Tauri's template");

    // O SHOW/LEAVE custom vale para a pagina inserida logo depois: a final.
    assert!(template.contains(
        "!define MUI_PAGE_CUSTOMFUNCTION_SHOW AiosonAutostartFinishShow\n\
         !define MUI_PAGE_CUSTOMFUNCTION_LEAVE AiosonAutostartFinishLeave\n\
         !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive\n\
         !insertmacro MUI_PAGE_FINISH\n"
    ));
    // O macro so pode entrar depois dos idiomas (LANG_*) e dos defines do app.
    let hooks_include = template.find("!include \"{{installer_hooks}}\"").expect("hooks include");
    let languages = template.find("!insertmacro MUI_LANGUAGE \"{{this}}\"").expect("languages");
    let option = template.find("!insertmacro AIOSON_AUTOSTART_OPTION").expect("option macro");
    let binary = template.find("!define MAINBINARYNAME").expect("MAINBINARYNAME");
    let bundle = template.find("!define BUNDLEID").expect("BUNDLEID");
    assert!(hooks_include < binary && binary < option && bundle < option && languages < option);

    let hooks = hooks();
    assert!(hooks.contains("!macro AIOSON_AUTOSTART_OPTION"));
    assert!(hooks.contains("LangString aiosonStartWithWindows ${LANG_ENGLISH} \"Start with Windows\""));
    assert!(hooks.contains(
        "LangString aiosonStartWithWindows ${LANG_PORTUGUESEBR} \"Iniciar com o Windows\""
    ));
    let show = nsis_function(&hooks, "AiosonAutostartFinishShow");
    assert!(show.contains("${NSD_CreateCheckbox} 120u 130u 195u 10u \"$(aiosonStartWithWindows)\""));
}

/// Instalacao nova abre marcada; reinstalacao abre com o que o registro tem.
#[test]
fn a_fresh_install_starts_checked_and_a_reinstall_shows_the_current_choice() {
    let hooks = hooks();
    let show = nsis_function(&hooks, "AiosonAutostartFinishShow");
    let (reinstall, fresh) = show
        .split_once("${Else}\n")
        .expect("fresh-install branch");
    let reinstall = &reinstall[reinstall
        .find("${If} ${FileExists} \"${AIOSON_FIRST_RUN_MARKER}\"")
        .expect("marker decides reinstall")..];
    assert!(reinstall.contains("ReadRegStr $0 HKCU \"${AIOSON_RUN_KEY}\" \"${AIOSON_AUTOSTART_ENTRY}\""));
    assert!(reinstall.contains("${NSD_Check} $AiosonAutostartCheckbox"));
    assert!(fresh.trim_start().starts_with("${NSD_Check} $AiosonAutostartCheckbox"));
}

/// Marcado grava exatamente o que o app grava; desmarcado remove o mesmo que a
/// desinstalacao remove.
#[test]
fn the_installer_writes_the_same_run_entry_as_the_app() {
    let hooks = hooks();
    assert_eq!(
        nsis_define(&hooks, "AIOSON_RUN_KEY"),
        r"Software\Microsoft\Windows\CurrentVersion\Run"
    );
    assert_eq!(nsis_define(&hooks, "AIOSON_AUTOSTART_ENTRY"), AUTOSTART_ENTRY_NAME);
    assert_eq!(nsis_define(&hooks, "AIOSON_AUTOSTART_ARGUMENT"), AUTOSTART_ARGUMENT);

    let leave = nsis_function(&hooks, "AiosonAutostartFinishLeave");
    let (checked, unchecked) = leave.split_once("${Else}\n").expect("unchecked branch");
    let written = r#"'"$INSTDIR\${MAINBINARYNAME}.exe" ${AIOSON_AUTOSTART_ARGUMENT}'"#;
    assert!(checked.contains(&format!(
        "WriteRegStr HKCU \"${{AIOSON_RUN_KEY}}\" \"${{AIOSON_AUTOSTART_ENTRY}}\" {written}"
    )));
    let command = written
        .trim_matches('\'')
        .replace("${AIOSON_AUTOSTART_ARGUMENT}", AUTOSTART_ARGUMENT);
    assert_eq!(
        command,
        quoted_run_command(r"$INSTDIR\${MAINBINARYNAME}.exe", AUTOSTART_ARGUMENT)
    );
    // Mesmo "habilitado" que o auto-launch grava no Gerenciador de Tarefas.
    assert!(checked.contains(
        "WriteRegBin HKCU \"${AIOSON_STARTUP_APPROVED_KEY}\" \"${AIOSON_AUTOSTART_ENTRY}\" 020000000000000000000000"
    ));

    let uninstall = &hooks[hooks.find("!macro NSIS_HOOK_PREUNINSTALL").expect("uninstall hook")..];
    let uninstall = &uninstall[..uninstall.find("!macroend").expect("macroend")];
    for removed in [
        "DeleteRegValue HKCU \"${AIOSON_RUN_KEY}\" \"${AIOSON_AUTOSTART_ENTRY}\"",
        "DeleteRegValue HKCU \"${AIOSON_STARTUP_APPROVED_KEY}\" \"${AIOSON_AUTOSTART_ENTRY}\"",
    ] {
        assert!(unchecked.contains(removed), "unchecked must run {removed}");
        assert!(uninstall.contains(removed), "uninstall must run {removed}");
    }
}

/// O instalador grava o marcador que `ensure_first_run_registration` confere,
/// no diretorio de dados do app e com o mesmo conteudo: a primeira execucao nao
/// desfaz um "desmarcado".
#[test]
fn the_installer_marker_is_the_one_the_app_checks() {
    let hooks = hooks();
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json");
    assert_eq!(config["identifier"], "com.aioson.capture");
    // app_local_data_dir = %LOCALAPPDATA%\{identifier}; o template define
    // BUNDLEID a partir do mesmo identifier.
    assert_eq!(
        nsis_define(&hooks, "AIOSON_SETTINGS_DIR"),
        r"$LOCALAPPDATA\${BUNDLEID}\settings"
    );
    let marker = nsis_define(&hooks, "AIOSON_FIRST_RUN_MARKER");
    let file_name = marker
        .strip_prefix(r"${AIOSON_SETTINGS_DIR}\")
        .expect("marker lives in the settings directory");

    let installed = tempdir().expect("tempdir");
    let base = settings::autostart_marker_base(installed.path());
    assert!(!settings::autostart_first_run_done(&base));
    fs::create_dir_all(installed.path().join("settings")).expect("settings dir");
    fs::write(installed.path().join("settings").join(file_name), "keep-v1\n").expect("marker");
    assert!(settings::autostart_first_run_done(&base));

    let by_app = tempdir().expect("tempdir");
    let app_base = settings::autostart_marker_base(by_app.path());
    settings::mark_autostart_first_run(&app_base).expect("app marker");
    let app_content =
        fs::read_to_string(by_app.path().join("settings").join(file_name)).expect("same file name");
    let leave = nsis_function(&hooks, "AiosonAutostartFinishLeave");
    assert_eq!(app_content, "keep-v1\n");
    assert!(leave.contains("FileWrite $0 \"keep-v1$\\n\""));
    assert!(leave.contains("${IfNot} ${FileExists} \"${AIOSON_FIRST_RUN_MARKER}\""));
}
