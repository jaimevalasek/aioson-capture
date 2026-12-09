; Hooks do instalador NSIS do Aioson Capture.
;
; O app registra a inicializacao automatica em
; HKCU\Software\Microsoft\Windows\CurrentVersion\Run com o valor "Aioson Capture"
; (ver src-tauri/src/autostart.rs, AUTOSTART_ENTRY_NAME). O desinstalador gerado
; pelo Tauri nao conhece esse valor: sem este hook, desinstalar deixaria uma
; entrada orfa apontando para um executavel que nao existe mais, e o Windows
; tentaria inicia-la a cada login (AC-SUBSCRIBER-GATE-AUTOSTART-BOOT-02).

!define AIOSON_RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
; O Gerenciador de Tarefas guarda o estado de habilitado em uma chave paralela;
; o `auto-launch` escreve nela ao ligar.
!define AIOSON_STARTUP_APPROVED_KEY "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
!define AIOSON_AUTOSTART_ENTRY "Aioson Capture"
!define AIOSON_AUTOSTART_ARGUMENT "--autostart"

!macro NSIS_HOOK_PREUNINSTALL
  DeleteRegValue HKCU "${AIOSON_RUN_KEY}" "${AIOSON_AUTOSTART_ENTRY}"
  DeleteRegValue HKCU "${AIOSON_STARTUP_APPROVED_KEY}" "${AIOSON_AUTOSTART_ENTRY}"
!macroend

; Checkbox "Iniciar com o Windows" na tela final do instalador
; (simple plan installer-autostart-option). installer.nsi insere este macro
; depois dos idiomas e liga as duas funcoes a pagina final; aqui ainda nao
; existem MAINBINARYNAME, BUNDLEID nem LANG_*, por isso tudo fica num macro.
;
; - Instalacao nova: marcado. Reinstalacao (o app ja rodou): o estado atual do
;   registro.
; - Concluir grava ou remove a mesma entrada que o app grava (comando com o exe
;   entre aspas e --autostart, como quoted_run_command) e o marcador de
;   primeira execucao. Com ele, ensure_first_run_registration nao desfaz um
;   "desmarcado".
; - Silencioso, passivo e atualizacao nao mostram a pagina final: nada muda, e
;   a primeira execucao do app segue registrando como antes.
!macro AIOSON_AUTOSTART_OPTION
  !define AIOSON_SETTINGS_DIR "$LOCALAPPDATA\${BUNDLEID}\settings"
  ; Mesmo arquivo de settings::autostart_marker_base + AUTOSTART_MARKER.
  !define AIOSON_FIRST_RUN_MARKER "${AIOSON_SETTINGS_DIR}\autostart.first-run"

  LangString aiosonStartWithWindows ${LANG_ENGLISH} "Start with Windows"
  !ifdef LANG_PORTUGUESEBR
    LangString aiosonStartWithWindows ${LANG_PORTUGUESEBR} "Iniciar com o Windows"
  !endif

  Var AiosonAutostartCheckbox
  Var AiosonAutostartState

  Function AiosonAutostartFinishShow
    Push $0
    ; 130u: logo abaixo de "Criar atalho" (110u), no mesmo passo de 20u que o
    ; MUI2 usa entre os checkboxes da pagina final.
    ${NSD_CreateCheckbox} 120u 130u 195u 10u "$(aiosonStartWithWindows)"
    Pop $AiosonAutostartCheckbox
    SetCtlColors $AiosonAutostartCheckbox "${MUI_TEXTCOLOR}" "${MUI_BGCOLOR}"
    ; SetCtlColors nao muda a cor do texto do checkbox em alto contraste; o MUI2
    ; contorna assim nos dele.
    ${If} ${IsHighContrastModeActive}
      System::Call 'UXTHEME::SetWindowTheme(p$AiosonAutostartCheckbox,w" ",w" ")'
    ${EndIf}
    ${If} ${FileExists} "${AIOSON_FIRST_RUN_MARKER}"
      ReadRegStr $0 HKCU "${AIOSON_RUN_KEY}" "${AIOSON_AUTOSTART_ENTRY}"
      ${If} $0 != ""
        ${NSD_Check} $AiosonAutostartCheckbox
      ${EndIf}
    ${Else}
      ${NSD_Check} $AiosonAutostartCheckbox
    ${EndIf}
    Pop $0
  FunctionEnd

  ; Roda antes do "Executar" da pagina final: o app ja sobe com a escolha gravada.
  Function AiosonAutostartFinishLeave
    Push $0
    ${NSD_GetState} $AiosonAutostartCheckbox $AiosonAutostartState
    ${If} $AiosonAutostartState == ${BST_CHECKED}
      WriteRegStr HKCU "${AIOSON_RUN_KEY}" "${AIOSON_AUTOSTART_ENTRY}" '"$INSTDIR\${MAINBINARYNAME}.exe" ${AIOSON_AUTOSTART_ARGUMENT}'
      WriteRegBin HKCU "${AIOSON_STARTUP_APPROVED_KEY}" "${AIOSON_AUTOSTART_ENTRY}" 020000000000000000000000
    ${Else}
      DeleteRegValue HKCU "${AIOSON_RUN_KEY}" "${AIOSON_AUTOSTART_ENTRY}"
      DeleteRegValue HKCU "${AIOSON_STARTUP_APPROVED_KEY}" "${AIOSON_AUTOSTART_ENTRY}"
    ${EndIf}
    ${IfNot} ${FileExists} "${AIOSON_FIRST_RUN_MARKER}"
      CreateDirectory "${AIOSON_SETTINGS_DIR}"
      ; Mesmo conteudo de atomic_file::set_marker.
      FileOpen $0 "${AIOSON_FIRST_RUN_MARKER}" w
      FileWrite $0 "keep-v1$\n"
      FileClose $0
    ${EndIf}
    Pop $0
  FunctionEnd
!macroend
