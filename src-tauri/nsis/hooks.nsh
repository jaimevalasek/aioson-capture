; Hooks do instalador NSIS do Aioson Capture.
;
; O app registra a inicializacao automatica em
; HKCU\Software\Microsoft\Windows\CurrentVersion\Run com o valor "Aioson Capture"
; (ver src-tauri/src/autostart.rs, AUTOSTART_ENTRY_NAME). O desinstalador gerado
; pelo Tauri nao conhece esse valor: sem este hook, desinstalar deixaria uma
; entrada orfa apontando para um executavel que nao existe mais, e o Windows
; tentaria inicia-la a cada login (AC-SUBSCRIBER-GATE-AUTOSTART-BOOT-02).

!macro NSIS_HOOK_PREUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Aioson Capture"
  ; O Gerenciador de Tarefas guarda o estado de habilitado em uma chave paralela;
  ; o `auto-launch` escreve nela ao ligar, entao ela sai junto.
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "Aioson Capture"
!macroend
