---
slug: installer-autostart-option
status: done
lane: simple-plan
owner: dev
created_at: 2026-12-09
requested_by: owner
reason_for_simple_plan: "Uma opção a mais na tela final do instalador já existente, gravando a mesma entrada de registro que o app já grava. O dono já decidiu formato (checkbox na tela final) e padrão (ligado). Nenhuma regra de negócio, integração ou mudança no app."
---

# Simple Plan — Opção "Iniciar com o Windows" no instalador

## Objetivo

Na tela final do instalador NSIS, um checkbox "Iniciar com o Windows", marcado por padrão numa instalação nova, decide se o Aioson Capture sobe no login, e o app respeita essa escolha.

## Pedido do dono (2026-12-09)

> "Queria que já na instalação quando for instalar ele já seja adicionado isso como opção"

Decisões do dono na mesma conversa:

- formato: checkbox na tela final, junto de "Criar atalho" e "Executar", aceitando manter uma cópia do template NSIS do Tauri;
- padrão: ligado.

## Implementation intelligence (leia antes de codar)

- **Por que não basta o `hooks.nsh`.** O template do Tauri (CLI 2.11.4, extraído do binário em `node_modules/.pnpm/@tauri-apps+cli-win32-x64-msvc@2.11.4`) já usa os dois checkboxes que a página final do MUI2 oferece:
  - `MUI_FINISHPAGE_RUN` → "Executar";
  - `MUI_FINISHPAGE_SHOWREADME` → "Criar atalho".

  Um terceiro só entra pelo `MUI_PAGE_CUSTOMFUNCTION_SHOW` da página final. Esse define é consumido pela primeira página inserida depois dele, e o `!include` dos hooks (linha 34) vem antes da página de boas-vindas. Por isso, a cópia do template recebe dois defines logo antes de `!insertmacro MUI_PAGE_FINISH`.
- **Onde a lógica mora.** O `hooks.nsh` é incluído antes de `MAINBINARYNAME`/`BUNDLEID` e de `MUI_LANGUAGE`. As funções e os `LangString` ficam num macro `AIOSON_AUTOSTART_OPTION` do `hooks.nsh`, inserido pelo template depois do bloco de idiomas. O template carrega só três linhas marcadas `AIOSON-CAPTURE`.
- **Ordem garantida pelo MUI2** (`NSIS-3.13/Contrib/Modern UI 2/Pages/Finish.nsh`):
  - o SHOW custom roda depois de criar os controles e antes de `nsDialogs::Show`;
  - o LEAVE custom roda antes do "Executar" (`MUI_FINISHPAGE_RUN_FUNCTION`).

  Assim, o registro e o marcador existem antes de o app subir pela primeira vez.
- **Layout.** Com o template do Tauri, "Executar" fica em 90u e "Criar atalho" em 110u (texto termina em 85u, +5, +20). O novo checkbox vai em 130u, com a mesma largura (195u) e o mesmo `SetCtlColors`/`SetWindowTheme` de alto contraste.
- **Mesma entrada que o app grava** (`src-tauri/src/autostart.rs`):
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, valor `Aioson Capture` (`AUTOSTART_ENTRY_NAME`);
  - comando `quoted_run_command(exe, "--autostart")` → `"$INSTDIR\${MAINBINARYNAME}.exe" --autostart`;
  - o `auto-launch` também grava `Explorer\StartupApproved\Run` com `02 00…00` (12 bytes) ao ligar; o instalador faz o mesmo.

  Ao desmarcar, os dois valores saem, como no hook de desinstalação.
- **O app não pode desfazer a escolha.** Em release, `ensure_first_run_registration` registra na primeira execução se o marcador `%LOCALAPPDATA%\com.aioson.capture\settings\autostart.first-run` não existir. O LEAVE grava esse marcador com o mesmo conteúdo do app (`keep-v1\n`, `atomic_file::set_marker`). Assim, "desmarcado" sobrevive à primeira execução, e nenhum código Rust muda.
- **Reinstalar e atualizar.**
  - Com o marcador presente (o app já rodou), o checkbox abre refletindo o registro atual; sem ele, abre marcado.
  - Instalação silenciosa (`/S`), passiva (`/P`) e atualização pelo updater (`/UPDATE /P`) não mostram a página final, então nada muda: a instalação nova continua com o autostart da primeira execução (padrão ligado), e a atualização preserva a escolha.
- **Idioma.** O instalador usa o padrão do Tauri (English; `languages` não configurado em `tauri.conf.json`), então o rótulo é "Start with Windows". O `LangString` em PortugueseBR ("Iniciar com o Windows") fica pronto, guardado por `!ifdef LANG_PORTUGUESEBR`.

## Context selected

- `.aioson/rules/simple-plan-lane.md` (orçamento), `.aioson/rules/source-code-language-convention.md`, `.aioson/rules/output-brevity.md`, `.aioson/rules/disk-first-artifacts.md`.
- `.aioson/context/project.context.md`: comentários em pt-BR, identificadores em inglês técnico.
- Código: `src-tauri/src/autostart.rs`, `src-tauri/src/settings.rs`, `src-tauri/src/assets/atomic_file.rs`, `src-tauri/nsis/hooks.nsh`, `src-tauri/tauri.conf.json`.
- Framework: template NSIS do Tauri CLI 2.11.4 e `Finish.nsh` do NSIS 3.13.
- Lição de `OBS-95039e`: testes com `include_str!` normalizam `\r\n`.

## Expected paths

| Path | Tipo |
|---|---|
| `src-tauri/nsis/installer.nsi` (novo: template do Tauri 2.11.4 + 3 linhas `AIOSON-CAPTURE`) | behavior |
| `src-tauri/nsis/hooks.nsh` (macro `AIOSON_AUTOSTART_OPTION`) | behavior |
| `src-tauri/tauri.conf.json` (`bundle.windows.nsis.template`) | support |
| `src-tauri/tests/installer_contract.rs` (novo) | support |
| `.aioson/context/simple-plans/installer-autostart-option.md` | support |

Dentro do orçamento: 2 behavior, 5 no total, 1 módulo (instalador).

## Useful options considered

- **Include now:**
  - checkbox na página final, padrão ligado, refletindo o registro numa reinstalação;
  - gravar o marcador para o app respeitar a escolha;
  - teste que trava a versão do Tauri CLI, para o template copiado não ficar velho em silêncio.
- **Defer:**
  - instalador em PortugueseBR (`languages` no `tauri.conf.json`), porque muda todas as telas do instalador;
  - pergunta equivalente para instalações silenciosas (`/AUTOSTART=0`).
- **Escalate:** nenhuma.

## Verification

1. `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test installer_contract`.
2. `corepack pnpm tauri build` com `CARGO_BUILD_JOBS=2`: o makensis compila o template e os hooks e gera `Aioson Capture_0.4.0_x64-setup.exe`.
3. Smoke de operador: rodar o instalador, ver os três checkboxes na tela final e concluir com "Start with Windows" marcado. O QA confere `HKCU\...\Run\Aioson Capture` = `"<INSTDIR>\aioson-capture.exe" --autostart`, `StartupApproved` ligado e o marcador presente. Reinstalar com o checkbox desmarcado remove os dois valores.

## Done when

A tela final do instalador mostra "Start with Windows" marcado numa instalação nova. Concluir com ele marcado registra o autostart, desmarcado não registra, e a primeira execução do app não desfaz a escolha. O teste de contrato e o build do instalador passam.

## Status

- 2026-12-09: in_progress.
- 2026-12-09: done.
  - `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test installer_contract`: 6/6.
  - `aioson rules:check . --changed`: RULES=OK.
  - `CARGO_BUILD_JOBS=2 corepack pnpm tauri build`: exit 0; o makensis compilou o template e os hooks e gerou `Aioson Capture_0.4.0_x64-setup.exe`.
  - Smoke no instalador real (reinstalação sobre a versão instalada, com o marcador de agosto e sem autostart antes):
    - a tela final mostrou "Start with Windows" abaixo de "Create desktop shortcut", **desmarcado**, como manda o caminho de reinstalação;
    - o operador marcou e concluiu;
    - depois: `HKCU\...\Run\Aioson Capture` = `"C:\Users\jaime\AppData\Local\Aioson Capture\aioson-capture.exe" --autostart`, `StartupApproved` = `02 00…00`, o marcador intacto e o app atualizado rodando.
  - O padrão marcado (instalação nova) e o caminho desmarcado (remove os dois valores) ficam provados pelo teste de contrato, não pelo runtime.
- Escrita do template: cópia ASCII do embutido no CLI 2.11.4, com LF.
