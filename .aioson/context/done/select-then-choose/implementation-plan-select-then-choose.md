---
feature: select-then-choose
status: approved
plan_contract: 2
source_briefing: none
sheldon_review: required
prototype: null
prototype_status: none
prototype_feature: null
execution: single
source_prd: .aioson/context/prd-select-then-choose.md
source_prd_sha256: c01e1dd4f9f8a730a4ace2f55a2b6aa91dc5f1c599d4ce95bc93be741730e7ed
---

# Implementation Plan — select-then-choose

## Objective

`Ctrl+Shift+Space` abre a região ajustável sobre a imagem congelada, com a barra Copiar · Salvar · 30 s · Vídeo · Cancelar. Copiar e Salvar funcionam como no print. 30 s e Vídeo armam a região ajustada no estado armado de hoje, pelo clique ou pelo atalho do modo.

## Repository evidence

- Production entry point: o app Tauri 2 construído com `corepack pnpm tauri build` (`src-tauri/tauri.conf.json`: `beforeBuildCommand: corepack pnpm build`, `frontendDist: ../dist`), executável `src-tauri/target/release/aioson-capture.exe`.
  - O handler de atalhos globais fica em `src-tauri/src/shell.rs::run` (linha 660). Ele compara o acelerador com `commands::parse_hotkey_settings`, e o atalho `launcher` chama `show_launcher(app, "screenshot")` (linha 676).
  - A seleção nasce em `shell::begin_selection` (linha 1067). Essa função congela a imagem (`capture_backdrop`), guarda o `CaptureSelectionContext` (linha 54) em `RuntimeState` e emite `capture-context` para o overlay `capture`.
  - O overlay (`src/capture-overlay.ts`) só fica ajustável quando `context.mode === "screenshot"` (linha 390).
- Existing patterns to reuse:
  - Região ajustável: `src/region-adjust.ts` (`regionToolbarMarkup`, `regionToolbarView`, `placeToolbar`, que prende a barra ao viewport por `clampBox`, `adjustingStatus`) e `src/capture-overlay.ts`:
    - `commitRegion` (linha 518) chama `copyRegionCapture`/`completeRegionCapture`;
    - `armSelection` (linha 562) chama `bridge.armRecording`;
    - `acceptContext` (linha 856);
    - a trava `busy`.
  - Troca de display: `shell::retarget_selection` (linha 1753) clona o contexto ativo e só troca `target`, `backdrop` e `capture_notes`. Um campo novo no contexto sobrevive ao Tab sem código extra.
  - Estado armado:
    - `commands::arm_recording` (linha 401) recusa contexto `Screenshot`, aplica `video::frame::even_region` ao vídeo, faz `coordinator.arm_recording()`, `set_armed`, `set_backdrop(None)` e `shell::show_armed_surfaces` (linha 1399);
    - em falha das superfícies, chama `shell::cancel_selection`;
    - o painel `src/armed-overlay.ts` oferece Iniciar, Enter e o atalho do modo.
  - Restauro do overlay sem perder a região: `shell::restore_selection_window` (linha 1294), já usado na falha de Salvar.
  - Roteamento por fase:
    - `CaptureCoordinator::request_selection` (linha 179) devolve `FocusExisting` em `Selecting`, `Armed` e `Recording`;
    - `shell::duration_hotkey_action` (linha 1166) decide parar, iniciar o armado ou abrir uma seleção.
  - Atalhos: `HotkeySettings` em `src-tauri/src/assets/mod.rs` (chave persistida `launcher`, padrão `Ctrl+Shift+Space` na linha 96, mensagem de conflito em `validate_text`). Também `commands::parse_hotkey_settings` (linha 2228), `formatHotkey` em `src/hotkeys.ts` e `bridge.getHotkeySettings`/`onHotkeysUpdated` em `src/native-bridge.ts`.
  - Ícones e rótulos dos modos: `LAUNCHER_OPTIONS` e `iconForMode` (privado, linha 74) em `src/quick-launcher.ts`.
  - Estilos dos botões da barra: `.capture-action`, `:focus-visible` e as regras de movimento em `src/styles/capture.css`.
- Framework/package versions inspected: `tauri` 2 com `tauri-plugin-global-shortcut`. O `global-hotkey` 0.8.0 (`src-tauri/Cargo.lock`) registra os atalhos com `MOD_NOREPEAT` no Windows (`platform_impl/windows/mod.rs:78`), então segurar um atalho não gera repetições. O Vitest 4 roda em `environment: "node"`, então os testes de front cobrem funções puras e markup. Nenhuma dependência nova.
- Test runner: `npm run test` (Vitest, `--maxWorkers=1`, resolvido com `aioson detect:test-runner .`). No Rust: `cargo test --manifest-path src-tauri/Cargo.toml -j 2`, com `jobs = 1` já fixado em `.cargo/config.toml`. Nesta máquina, npm e cargo rodam em sequência, nunca juntos. QA reutiliza os mesmos comandos.
- Limites desta máquina, herdados de `video-recording` e `adjustable-selection`:
  - as janelas do app têm `set_content_protected(true)`, então a inspeção visual é por CDP (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`);
  - o antivírus bloqueia input sintético do Windows, então atalho global e gestos reais são smoke de operador;
  - os monitores são de 1920×1080 e 2560×1080.
- Tamanho de arquivos: `src/capture-overlay.ts` tem 888 linhas, `src-tauri/src/shell.rs` 2106 e `src-tauri/src/commands.rs` 2448, todos acima do alerta de 500 linhas de `.aioson/design-docs/file-size.md`. A lógica nova fica em módulos novos e pequenos (`src/region-choice.ts`, `src-tauri/src/region_choice.rs`). Os arquivos grandes recebem só a ligação.

## Engineering Controls

| Concern | Evidence / trigger | Planned control | Verification | Recovery |
|---|---|---|---|---|
| compatibility | `HotkeySettings.launcher` é persistido (`src-tauri/src/assets/mod.rs`). AC-select-then-choose-01 e AC-select-then-choose-10 exigem que o valor salvo continue valendo | A chave e o campo continuam `launcher`. Mudam só os rótulos e as mensagens visíveis, na Fase 2 | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract` (`hotkey_profiles_persist_and_keep_the_last_complete_configuration` sem mudança + teste novo da mensagem). Smoke: atalho personalizado salvo, app reiniciado, fluxo abre | Reverter os textos. Nenhum formato persistido muda |
| compatibility | `CaptureSelectionContext` cruza o IPC (`capture-context`, `active_capture_context`), e `arm_recording` é chamado por `armSelection` com um argumento só | `choose_mode: bool` entra com `#[serde(default)]` no Rust e `chooseMode?: boolean` em `src/models.ts`. `arm_recording` ganha `mode: Option<CaptureMode>`, e os chamadores de hoje mandam `None` | `npm run test -- capture-overlay` (o caminho de `Ctrl+Shift+5/6` continua armando sem modo) + `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract` | Campos aditivos. Reverter remove o campo, sem migração |
| validation | O webview passa a escolher o modo ao armar (RULE-select-then-choose-04) | `region_choice::resolve_arm_mode` é a única autoridade:<br>- contexto `Screenshot` com `choose_mode` aceita só `Recording`/`Video`;<br>- contexto `Screenshot` sem `choose_mode` continua `invalid_mode`;<br>- contexto `Recording`/`Video` aceita `None` ou o próprio modo.<br>Alvo e região continuam validados como hoje | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract` (matriz de `resolve_arm_mode`) | Sem estado |
| concurrency | Clique, `Ctrl+Shift+5` e `Ctrl+Shift+6` podem chegar juntos (RULE-select-then-choose-03). `coordinator.arm_recording` só sai de `Selecting` uma vez | O overlay ignora qualquer escolha com `busy` ligado ou fora da fase `adjusting`. O backend recusa o segundo armado (`capture_state_changed`), e o overlay já fechado o ignora | `npm run test -- capture-overlay region-choice` (dois pedidos, um `armRecording`) + teste de coordenador `a_marked_region_is_armed_once`. Smoke: clique e atalho quase juntos armam um só modo | Sem estado persistente |
| failure/recovery | Hoje `arm_recording` descarta a imagem congelada antes de mostrar as superfícies e cancela a seleção se elas falharem. AC-select-then-choose-08 exige que a região do fluxo continue marcada | Para contexto com `choose_mode`:<br>- `set_backdrop(None)` só depois de `show_armed_surfaces` dar certo;<br>- em falha, `CaptureCoordinator::return_to_selecting` (novo, `Armed` → `Selecting`), `set_armed(None)`, `region_frame::hide` e `restore_selection_window`, devolvendo o erro;<br>- o overlay mantém a região e mostra o motivo na barra.<br>O caminho de `Ctrl+Shift+5/6` não muda | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract` (transição + ordem do código por `function_body`) + `npm run test -- capture-overlay` (falha mantém região e mensagem) | A região volta a ficar marcada. Nenhum arquivo ou item é criado |
| accessibility | AC-select-then-choose-02: nome acessível, tecla no tooltip, foco visível e movimento reduzido nos botões novos | 30 s e Vídeo usam `.capture-action` (mesmo tamanho, `:focus-visible` e regra de movimento de `src/styles/capture.css`). `aria-label` e `title` são montados por `region-choice.ts` com o atalho configurado | `npm run test -- region-choice region-adjust capture-overlay` (rótulos, ordem e `reduced motion on the marked region`) + CDP no release | Sem estado |

## Implementation Delta

| CAP | Action | Existing evidence | Exact paths | Required change |
|---|---|---|---|---|
| CAP-select-then-choose-entry | modify | `shell.rs::run` manda o atalho `launcher` para `show_launcher`; `begin_selection(app, mode)` cria o contexto | src-tauri/src/shell.rs | `CaptureSelectionContext.choose_mode` com `#[serde(default)]`. `begin_choice_selection(app)` reaproveita a abertura de `begin_selection` com `CaptureMode::Screenshot` e `choose_mode: true`. O atalho `launcher` passa a chamá-la. Com operação ativa, `request_selection` já traz a superfície para a frente |
| CAP-select-then-choose-entry | modify | `CaptureSelectionContext` (TS) não tem o campo | src/models.ts | `chooseMode?: boolean` no contexto |
| CAP-select-then-choose-entry | modify | Testes do coordenador e dos atalhos em `quick_access_contract.rs` | src-tauri/tests/quick_access_contract.rs | Fase 1: o contexto do fluxo nasce com `choose_mode` e o mantém depois de `retarget_selection`; `resolve_arm_mode`; `return_to_selecting`. Fase 2: `ChooseOnRegion` e as mensagens |
| CAP-select-then-choose-entry | modify | `acceptContext` define instrução, dica e status por modo | src/capture-overlay.ts | Com `chooseMode`, marca `surface.dataset.choice` e usa `choiceReleaseStatus`, sem prometer só o print ou o editor |
| CAP-select-then-choose-entry | modify | `src/capture-overlay.test.ts` cobre os fluxos print e armado | src/capture-overlay.test.ts | Contexto `chooseMode` abre a barra com quatro escolhas e as mantém após um contexto novo de outro display |
| CAP-select-then-choose-chooser | modify | `regionToolbarMarkup` tem Copiar, Salvar e Cancelar; `regionToolbarView` devolve `saveDisabled`/`copyDisabled` | src/region-adjust.ts | Dois botões ocultos por padrão, `data-action="arm-recording"` e `data-action="arm-video"`, entre Salvar e o separador, com os ícones de `iconForMode`. `ToolbarView.armDisabled` segue a mesma regra de mínimo e ocupado |
| CAP-select-then-choose-chooser | modify | `src/region-adjust.test.ts` cobre a barra e `placeToolbar` | src/region-adjust.test.ts | `armDisabled` abaixo de 12 px e ocupado; a barra mais larga encostada em cada borda fica dentro do viewport |
| CAP-select-then-choose-chooser | create | Nenhum módulo de escolha depois de inspecionar `region-adjust.ts` e `quick-launcher.ts` | src/region-choice.ts | Funções puras:<br>- `choiceActionLabel(mode, hotkeys)`;<br>- `choiceAdjustingStatus(hasBackdrop)`;<br>- `choiceReleaseStatus()`;<br>- `CHOICE_ARMING_NOTE`;<br>- `choiceHotkeyIntent({ phase, busy, regionOk })`;<br>- `CHOOSE_FLOW_LABEL = "Selecionar e escolher"` |
| CAP-select-then-choose-chooser | create | Sem testes de escolha | src/region-choice.test.ts | Rótulos com o atalho configurado, textos de status e intenção do atalho por fase |
| CAP-select-then-choose-chooser | modify | `renderRegion` liga os botões pela `ToolbarView`; o clique da barra roteia por `data-action` | src/capture-overlay.ts | Mostra os dois botões quando `chooseMode`, aplica `armDisabled`, roteia `arm-recording`/`arm-video` para `chooseRecording(mode)` e usa `choiceAdjustingStatus` |
| CAP-select-then-choose-chooser | modify | `iconForMode` é privado; o cartão "Capturar região" diz "Arraste e siga direto para o editor." | src/quick-launcher.ts | Fase 1: exporta `iconForMode`. Fase 2: o cartão passa a descrever a barra Copiar / Salvar |
| CAP-select-then-choose-chooser | reuse | `.capture-action`, `:focus-visible` e as regras de movimento já estilizam a barra | src/styles/capture.css | Os botões novos herdam a classe. Nenhuma regra nova se o CDP mostrar a barra sem corte |
| CAP-select-then-choose-print | modify | `commitRegion` já serve Copiar e Salvar no contexto `screenshot`; `complete_region_capture` e `copy_region_capture` aceitam `CaptureMode::Screenshot` | src/capture-overlay.ts | Nenhum caminho novo: o contexto do fluxo é `screenshot` e usa `commitRegion` sem desvio |
| CAP-select-then-choose-print | modify | Testes de "Copy and Save from the marked region" | src/capture-overlay.test.ts | Os mesmos casos com `chooseMode: true` chamam `copyRegionCapture`/`completeRegionCapture` com a mesma região |
| CAP-select-then-choose-start | create | `arm_recording` decide o modo pelo contexto e recusa `Screenshot` | src-tauri/src/region_choice.rs | `resolve_arm_mode(context_mode, choose_mode, requested) -> AppResult<CaptureMode>` |
| CAP-select-then-choose-start | modify | Lista de módulos públicos | src-tauri/src/lib.rs | `pub mod region_choice;` |
| CAP-select-then-choose-start | modify | `arm_recording(app, state, selection)` | src-tauri/src/commands.rs | Recebe `mode: Option<CaptureMode>` e usa `resolve_arm_mode`. No contexto do fluxo, descarta a imagem congelada só depois das superfícies e faz o rollback de "Failure/recovery" |
| CAP-select-then-choose-start | modify | `CaptureCoordinator` não volta de `Armed` para `Selecting` | src-tauri/src/shell.rs | `return_to_selecting()` (`Armed` → `Selecting`) |
| CAP-select-then-choose-start | modify | `armRecording(selection)` | src/native-bridge.ts | `armRecording(selection, mode?)`, que repassa `mode` só quando existe |
| CAP-select-then-choose-start | modify | `armSelection` arma pelo modo do contexto | src/capture-overlay.ts | `chooseRecording(mode)`:<br>- exige fase `adjusting`, `busy` desligado e mínimo;<br>- liga `busy` e mostra `CHOICE_ARMING_NOTE`;<br>- envia `regionSelectionFor(context, cssRectFromPhysical(region))` com o modo;<br>- no sucesso, `resetRegion` e `paintBackdrop(null)`;<br>- na falha, mantém a região com o motivo na barra |
| CAP-select-then-choose-start | modify | Testes do armado | src/capture-overlay.test.ts | Escolher 30 s/Vídeo chama `armRecording` com a região ajustada e o modo; a falha mantém a região e a mensagem |
| CAP-select-then-choose-start | reuse | Painel armado com Iniciar, Enter e atalho do modo | src/armed-overlay.ts | Nada muda depois do armado |
| CAP-select-then-choose-hotkeys | modify | `duration_hotkey_action(mode, recording_active, armed_mode)` devolve `BeginSelection` com uma seleção ativa | src-tauri/src/shell.rs | Ganha `choice_open: bool` (fase `Selecting` com `choose_mode`) e devolve `ChooseOnRegion`. O handler traz o overlay para a frente e emite `capture-choose-mode` com o modo. Fora do fluxo, o comportamento não muda |
| CAP-select-then-choose-hotkeys | modify | O bridge não assina eventos de escolha | src/native-bridge.ts | `onCaptureChooseMode(handler)` |
| CAP-select-then-choose-hotkeys | modify | O overlay não escuta escolha vinda do backend | src/capture-overlay.ts | Ao receber `capture-choose-mode`, aplica `choiceHotkeyIntent`: arma com região marcada e livre, ignora sem região ou ocupado |
| CAP-select-then-choose-hotkeys | modify | Sem casos de atalho no fluxo | src/capture-overlay.test.ts | Evento com região marcada arma uma vez; sem região ou ocupado, não arma |
| CAP-select-then-choose-hotkeys | create | Sem intenção de atalho; o arquivo nasce na Fase 1 e a Fase 2 o completa | src/region-choice.ts | `choiceHotkeyIntent` |
| CAP-select-then-choose-hotkeys | create | Sem testes de intenção; o arquivo nasce na Fase 1 e a Fase 2 o completa | src/region-choice.test.ts | Casos `adjusting`, `selecting`, `drawing`, `saving` e `busy` |
| CAP-select-then-choose-hotkeys | modify | `formatHotkey` é o único utilitário | src/hotkeys.ts | `HOTKEY_FIELD_LABELS`, com `launcher` → `CHOOSE_FLOW_LABEL`, e `captureEntryHint(settings)` para o estado vazio do editor |
| CAP-select-then-choose-hotkeys | create | Sem testes para `src/hotkeys.ts` | src/hotkeys.test.ts | Os rótulos não contêm "launcher"; a dica usa os valores configurados |
| CAP-select-then-choose-hotkeys | modify | `src/editor.ts:367` ("Launcher"), `:290` e `:1553` ("abra o launcher") | src/editor.ts | O rótulo vem de `HOTKEY_FIELD_LABELS` e o estado vazio de `captureEntryHint`. O `data-hotkey="launcher"` continua |
| CAP-select-then-choose-hotkeys | modify | `src/app.ts:41` mostra "launcher" na faixa do preview | src/app.ts | Rótulo `CHOOSE_FLOW_LABEL`. As teclas continuam as padrão, em texto fixo |
| CAP-select-then-choose-hotkeys | modify | `parse_hotkey_settings` diz "O atalho de launcher…" e "Launcher, screenshot, gravação e vídeo…" | src-tauri/src/commands.rs | Rótulo "Selecionar e escolher" nas duas mensagens |
| CAP-select-then-choose-hotkeys | modify | `validate_text` repete a mensagem de conflito | src-tauri/src/assets/mod.rs | Mesma mensagem nova. Chave e ordem de `values()` não mudam |
| CAP-select-then-choose-hotkeys | modify | `quick-launcher.test.ts` cobre os três modos | src/quick-launcher.test.ts | A descrição do cartão do print não promete o editor direto |
| CAP-select-then-choose-hotkeys | modify | Testes de atalho em `quick_access_contract.rs` | src-tauri/tests/quick_access_contract.rs | `ChooseOnRegion` só com o fluxo aberto. Com a barra do print aberta (`choice_open: false`), o atalho do modo mantém `BeginSelection` (BR-09). Mensagens sem "Launcher" |

## Capability Delivery Plan

| CAP | Phase | Files | Verification |
|---|---|---|---|
| CAP-select-then-choose-entry | 1, 2 | src-tauri/src/shell.rs, src/models.ts, src-tauri/tests/quick_access_contract.rs, src/capture-overlay.ts, src/capture-overlay.test.ts | `npm run test -- capture-overlay`; depois `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract`; smoke do atalho nos dois monitores e com atalho personalizado no release |
| CAP-select-then-choose-chooser | 1, 2 | src/region-adjust.ts, src/region-adjust.test.ts, src/region-choice.ts, src/region-choice.test.ts, src/capture-overlay.ts, src/quick-launcher.ts, src/styles/capture.css | `npm run test -- region-adjust region-choice capture-overlay`; CDP no release (barra inteira nas bordas, foco visível) |
| CAP-select-then-choose-print | 1 | src/capture-overlay.ts, src/capture-overlay.test.ts | `npm run test -- capture-overlay`; smoke de menu aberto: Copiar e Salvar pelo fluxo comparados ao `Ctrl+Shift+4` |
| CAP-select-then-choose-start | 1 | src-tauri/src/region_choice.rs, src-tauri/src/lib.rs, src-tauri/src/commands.rs, src-tauri/src/shell.rs, src/native-bridge.ts, src/capture-overlay.ts, src/capture-overlay.test.ts, src/armed-overlay.ts | `npm run test -- capture-overlay`; depois `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract`; smoke de 30 s e Vídeo pelo clique no release |
| CAP-select-then-choose-hotkeys | 1, 2 | src-tauri/src/shell.rs, src/native-bridge.ts, src/capture-overlay.ts, src/capture-overlay.test.ts, src/region-choice.ts, src/region-choice.test.ts, src/hotkeys.ts, src/hotkeys.test.ts, src/editor.ts, src/app.ts, src-tauri/src/commands.rs, src-tauri/src/assets/mod.rs, src/quick-launcher.test.ts, src-tauri/tests/quick_access_contract.rs | `npm run test -- region-choice capture-overlay hotkeys quick-launcher`; depois `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract`; smoke dos atalhos com a região marcada e da tela de configurações no release |

## Phase 1 — `Ctrl+Shift+Space` leva à barra com quatro escolhas, e 30 s ou Vídeo pelo clique armam a região ajustada

- CAP/AC: CAP-select-then-choose-entry, CAP-select-then-choose-chooser, CAP-select-then-choose-print, CAP-select-then-choose-start, CAP-select-then-choose-hotkeys / AC-select-then-choose-01, AC-select-then-choose-02, AC-select-then-choose-03, AC-select-then-choose-04, AC-select-then-choose-05, AC-select-then-choose-07, AC-select-then-choose-08, AC-select-then-choose-09.
- User-visible outcome: no app ocioso ou com a revisão aberta, `Ctrl+Shift+Space` abre a seleção congelada sem a janela do launcher. Soltar o mouse marca a região com a barra Copiar · Salvar · 30 s · Vídeo · Cancelar. Copiar e Salvar entregam o mesmo resultado do print. 30 s e Vídeo pelo clique armam a região ajustada e mostram o painel com Iniciar. Com uma operação ativa, o atalho só traz a superfície para a frente.
- Implementation:
  1. Rust:
     - `choose_mode` no `CaptureSelectionContext`;
     - `begin_choice_selection` e o atalho `launcher` ligado a ela;
     - `region_choice::resolve_arm_mode`;
     - `arm_recording(mode)` com o rollback do fluxo;
     - `CaptureCoordinator::return_to_selecting`.
  2. TS: `chooseMode` no modelo e `armRecording(selection, mode?)`.
  3. `region-adjust.ts`: botões ocultos e `armDisabled`. `region-choice.ts`: rótulos, status e nota.
  4. `capture-overlay.ts`:
     - contexto do fluxo, botões visíveis e textos neutros;
     - `chooseRecording(mode)` pelo clique, com a trava `busy`.
  5. Testes de front e de contrato.
- Create/modify/reuse/retire:
  - create:
    - src-tauri/src/region_choice.rs
    - src/region-choice.ts
    - src/region-choice.test.ts
  - modify:
    - src-tauri/src/shell.rs
    - src-tauri/src/commands.rs
    - src-tauri/src/lib.rs
    - src-tauri/tests/quick_access_contract.rs
    - src/models.ts
    - src/native-bridge.ts
    - src/region-adjust.ts
    - src/region-adjust.test.ts
    - src/capture-overlay.ts
    - src/capture-overlay.test.ts
    - src/quick-launcher.ts (só exportar `iconForMode`)
  - reuse:
    - src/armed-overlay.ts
    - src/styles/capture.css
- Verification:
  - `npm run test -- region-adjust region-choice capture-overlay`. Depois, em sequência, `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract`. Por fim, `npm run test` e `cargo test --manifest-path src-tauri/Cargo.toml -j 2` completos para regressão.
  - `corepack pnpm tauri build` e smoke de operador em `src-tauri/target/release/aioson-capture.exe`:
    1. `Ctrl+Shift+Space` nos dois monitores, inclusive depois do Tab e com um atalho personalizado;
    2. marcar, ajustar e esperar sem gravar nada;
    3. com um menu aberto, Copiar e Salvar comparados ao `Ctrl+Shift+4`;
    4. 30 s pelo clique, clicar em outra janela, Iniciar e conferir o horário do primeiro PNG;
    5. Vídeo pelo clique numa região de lado ímpar: o painel mostra o tamanho par e a duração do MP4 não inclui a espera;
    6. Esc na barra e no armado;
    7. `Ctrl+Shift+Space` durante um vídeo.
  - CDP no release (porta 9222): a barra de cinco controles fica inteira com a região encostada em cada borda nos dois monitores, e cada botão tem `aria-label` com a tecla e foco visível.
- Runtime: no walkthrough: o overlay e o painel armado são janelas WebView2 do Tauri sobre a imagem congelada do desktop, fora do alcance do `aioson browser:run`; o smoke é manual no executável construído por `corepack pnpm tauri build`, com CDP só para inspecionar o DOM.
- Done when: pelo atalho do fluxo, o operador chega a Copiar, Salvar, 30 s armado e Vídeo armado na mesma barra. Nada é gravado antes de Copiar, Salvar ou Iniciar. Uma falha ao armar mantém a região com o motivo. As suítes completas de Vitest e de cargo passam.

## Phase 2 — Os atalhos dos modos escolhem sobre a região marcada e o atalho passa a se chamar "Selecionar e escolher"

- CAP/AC: CAP-select-then-choose-hotkeys, CAP-select-then-choose-chooser, CAP-select-then-choose-entry / AC-select-then-choose-06, AC-select-then-choose-10.
- User-visible outcome:
  - com a região marcada no fluxo, `Ctrl+Shift+5`/`6` armam 30 s ou Vídeo, e um novo toque no mesmo atalho inicia;
  - sem região marcada, ou com a barra do print aberta, os atalhos só trazem o overlay para a frente;
  - nas configurações, nas mensagens de atalho, no estado vazio do editor e no preview do Play, o atalho se chama "Selecionar e escolher";
  - o cartão "Capturar região" descreve a barra Copiar / Salvar.
- Implementation:
  1. `duration_hotkey_action` com `choice_open` e `ChooseOnRegion`. O handler foca o overlay e emite `capture-choose-mode`.
  2. `onCaptureChooseMode` no bridge, e `choiceHotkeyIntent` aplicado no overlay com a mesma `chooseRecording`.
  3. Textos:
     - `HOTKEY_FIELD_LABELS` e `captureEntryHint` em `src/hotkeys.ts`, usados por `src/editor.ts`;
     - `CHOOSE_FLOW_LABEL` em `src/app.ts`;
     - mensagens em `commands.rs` e `assets/mod.rs`;
     - descrição do cartão em `quick-launcher.ts`.
  4. Testes.
- Create/modify/reuse/retire:
  - create:
    - src/hotkeys.test.ts
    - src/region-choice.ts e src/region-choice.test.ts (criados na Fase 1, completados aqui)
  - modify:
    - src-tauri/src/shell.rs
    - src-tauri/src/commands.rs
    - src-tauri/src/assets/mod.rs
    - src-tauri/tests/quick_access_contract.rs
    - src/native-bridge.ts
    - src/capture-overlay.ts
    - src/capture-overlay.test.ts
    - src/hotkeys.ts
    - src/editor.ts
    - src/app.ts
    - src/quick-launcher.ts
    - src/quick-launcher.test.ts
- Verification:
  - `npm run test -- region-choice capture-overlay hotkeys quick-launcher`. Depois, em sequência, `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract`. Por fim, as duas suítes completas.
  - `corepack pnpm tauri build` e smoke de operador:
    1. marcar no fluxo e apertar `Ctrl+Shift+5`, conferindo que só armou;
    2. segurar `Ctrl+Shift+6` ao armar e conferir que nada começou, depois um novo toque inicia;
    3. clique e atalho quase juntos armam um só modo;
    4. `Ctrl+Shift+4/5/6` antes de arrastar e com a barra do print aberta só focam;
    5. `Ctrl+Shift+5/6` com o app ocioso armam direto como hoje;
    6. reabrir o app mostra o launcher com os três modos;
    7. tela de configurações com o rótulo novo, um conflito de atalhos e um atalho personalizado salvo depois de reiniciar.
- Runtime: no walkthrough: atalhos globais e janelas WebView2 do Tauri não são alcançáveis pelo `aioson browser:run`; o smoke é manual no executável de `corepack pnpm tauri build`.
- Done when: o fluxo inteiro funciona pelo teclado. Nenhum texto visível chama o atalho de "launcher", e a chave salva continua valendo. `Ctrl+Shift+4/5/6` fora do fluxo se comportam como antes, e as suítes completas passam.
