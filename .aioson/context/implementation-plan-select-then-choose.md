---
feature: select-then-choose
status: approved
source_prd: .aioson/context/prd-select-then-choose.md
source_briefing: none
sheldon_review: required
prototype: null
prototype_status: none
prototype_feature: null
---

# Implementation Plan — select-then-choose

## Objective

O atalho `launcher` (padrão `Ctrl+Shift+Space`) abre a seleção sem modo. Ao soltar o mouse, a região fica marcada e um painel oferece Print, 30 s e Vídeo. A escolha vale por clique, por Alt+1/2/3 ou pelo atalho direto do modo, mesmo com o foco em outro app.

## Repository evidence

- Production entry point: app Tauri 2 (`src-tauri/src/shell.rs::run`). O handler de atalhos globais em `run` compara o acelerador com `commands::parse_hotkey_settings` e hoje chama `show_launcher(app, "screenshot")` para o atalho `launcher`. A seleção passa por `shell::begin_selection`, que congela a imagem do monitor (`capture_backdrop`), e pelo overlay `capture` (`src/capture-overlay.ts::finishSelection`). A região armada passa por `commands::arm_recording` e `shell::show_armed_surfaces`, que mostram a moldura verde (`src-tauri/src/region_frame.rs`) e a janela `recording`. `commands::start_armed` inicia `start_sequence` ou `start_video`. Dev: `npm run tauri dev`. Smoke no build de release.
- Pré-condição de execução (PRD, "Perguntas em aberto"): este plano depende do delta ainda não commitado de D4 (região armada) e D5 (seleção congelada) de `video-recording`, que está em QA. O @dev só começa a Fase 1 depois de `video-recording` fechar. O plano foi feito sobre a árvore de trabalho atual, que já contém esse delta.
- Existing patterns to reuse:
  - Fases de `CaptureCoordinator` em `src-tauri/src/shell.rs`. `request_selection` devolve `FocusExisting` em `Selecting`, `Armed` e `Recording`. `recording_close_action(Armed)` desarma. `active_surface(Armed)` aponta para `recording`.
  - `RuntimeState::take_armed`: uma única reserva da região armada, já provada por `simultaneous_start_requests_take_the_armed_region_once`.
  - `SelectionBackdrop::local_region`, `commands::materialize_region_capture` (recorte da imagem congelada ou captura ao vivo após 48 ms), `record_screenshot` e `begin_capture_commit`/`finish_capture_commit`.
  - `start_sequence` e `start_video` em `commands.rs`, com rollback (`return_to_armed`, `abandon`, `forget_video`, `teardown`) já coberto em `src-tauri/tests/quick_access_contract.rs`.
  - `video::frame::even_region`.
  - `mountRecordingSurface` em `src/app.ts`, com um host por painel na mesma janela.
  - `armedSizeLabel` e `isDuplicateStart` em `src/armed-overlay.ts`.
  - `LAUNCHER_OPTIONS` e os ícones de `src/quick-launcher.ts`, e as classes `.launcher-option`/`.is-preferred` de `src/styles/shell.css`. O CSS é global (`src/main.ts`).
  - `formatHotkey` em `src/hotkeys.ts`.
- Framework/package versions inspected: `tauri` 2.11.5 e o crate `windows` (`src-tauri/Cargo.toml`). `@tauri-apps/api` 2.11.1, `vitest` 4.1.10 com `environment: "node"` (`vite.config.ts`), então os testes de front testam funções puras e markup. `src-tauri/capabilities/default.json` só declara `core:default`, e os comandos do app não são filtrados por capability. Nenhuma dependência nova.
- Test runner: `npm run test` (Vitest, `aioson detect:test-runner .`) e `cargo test --manifest-path src-tauri/Cargo.toml -j 2`. QA reutiliza os mesmos comandos. Nesta máquina, npm e cargo rodam em sequência, nunca juntos.
- Limites desta máquina (dev-state de `video-recording`):
  - as janelas do app têm `set_content_protected(true)`, então a inspeção visual é por CDP (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`);
  - o antivírus bloqueia input sintético, então atalho global e gestos reais são smoke de operador;
  - os monitores são 1920×1080 e 2560×1080.
- Herança observada, fora do escopo desta feature, para o QA de `video-recording`:
  - `shell::focus_active` mostra a janela `recording` durante um vídeo mesmo quando `show_video_surfaces` a escondeu por falta de exclusão de captura. O atalho do fluxo passa pelo mesmo caminho que o launcher já usa hoje.
  - O painel armado de modo fixo (`src/armed-overlay.ts`) inicia com um Enter repetido.

## Engineering Controls

| Concern | Evidence / trigger | Planned control | Verification | Recovery |
|---|---|---|---|---|
| Concorrência da escolha (RULE-select-then-choose-03) | A escolha pode chegar pelo painel e pelo atalho global ao mesmo tempo. `start_armed` já resolve isso com `take_armed` | `region_choice::choose_marked` confere a fase `Armed` com modo `Choose` e toma a região com `take_armed` antes de qualquer efeito. O segundo pedido recebe `recording_not_armed`, que o painel trata como duplicado (`isDuplicateStart`). O painel desabilita as escolhas ao receber `region-choice-starting` | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test region_choice_contract` (corrida de duas threads + varredura de fonte) e `npm run test -- src/region-chooser.test.ts`. Smoke de operador na Fase 2: atalho e clique quase juntos criam um único item no histórico | Toda falha devolve a região `Choose` com `set_armed`. Cancelar libera. Nada persiste |
| Ciclo de vida da imagem congelada | `arm_recording` hoje faz `set_backdrop(None)` ao armar. Print precisa dessa imagem até a escolha (RULE-select-then-choose-02). Ela ocupa ≈8 MB em 1920×1080 e ≈33 MB em 3840×2160 | Só no modo `Choose` a imagem continua em `RuntimeState` enquanto a região está marcada. Ela é liberada ao concluir o Print, depois de 30 s ou Vídeo iniciarem com sucesso e no cancelamento (`cancel_selection` já faz `set_backdrop(None)`). Um início que falha mantém a imagem para o Print continuar vindo dela. Nenhum caminho grava a imagem em disco, exceto o recorte do Print | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test region_choice_contract`: armar `Choose` mantém a imagem, armar `Recording`/`Video` a libera, cancelar libera, e `region_choice.rs` não chama `store_frame` fora do Print | Sem estado persistente. Reverter volta ao `set_backdrop(None)` incondicional |
| Falha e rollback da escolha | BR-select-then-choose-03 e AC-select-then-choose-08. `start_armed` restaura o registro do modo, mas aqui precisa voltar o registro `Choose` | Print: falha em `materialize_region_capture` ou `record_screenshot` apaga o PNG (padrão de `complete_region_capture`), faz `set_armed(Some(marked))` e reapresenta moldura e painel com `show_armed_surfaces`. 30 s/Vídeo: reusa o rollback de `start_sequence`/`start_video` (item de catálogo e arquivo removidos) e, com a fase de volta em `Armed`, restaura o registro `Choose`, não o do modo | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test region_choice_contract` (varredura: todo `Err` depois de `take_armed` restaura o registro marcado) e `--test quick_access_contract` (rollback existente). Smoke: forçar uma falha de início (pasta de capturas sem permissão de escrita) e conferir motivo, três escolhas e histórico vazio | A região volta a ficar marcada. Nenhum arquivo ou item fica |
| Validação do novo comando IPC | `choose_marked_region` é um comando Tauri novo, chamado pelo webview | O comando recebe só o modo. Alvo e região vêm de `RuntimeState`, nunca do webview. `Choose` como modo escolhido é `invalid_mode`, e `start_armed` recusa uma região `Choose` | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test region_choice_contract` | Sem estado |
| Compatibilidade dos atalhos salvos | `HotkeySettings.launcher` é persistido em `settings/hotkeys`. AC-select-then-choose-01 e AC-select-then-choose-10 exigem que o valor personalizado já salvo continue valendo | O campo e a chave JSON continuam `launcher`. Mudam só os rótulos e as mensagens | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract` (`hotkey_profiles_persist_and_keep_the_last_complete_configuration` + mensagem de conflito nova). Smoke: salvar um atalho personalizado, reiniciar e usar | Reverter os textos. Nenhum formato muda |
| Teclado: Enter da seleção e repetição | AC-select-then-choose-02. O Enter que confirma no overlay deixa a tecla pressionada quando a janela `recording` ganha o foco, e o Chromium ativa o botão focado no keydown repetido | O painel de escolha ignora `keydown` com `repeat` para Enter e Alt+1/2/3, com `preventDefault` na fase de captura, para o Print focado não ser clicado. Enter fora de um botão não escolhe | `npm run test -- src/region-chooser.test.ts` (`chooserKeyChoice` com `repeat`). Smoke de operador: confirmar a seleção com Enter segurado e conferir que nada foi capturado | Sem estado |
| Layout do painel na janela `recording` | A janela é 620×92 lógica, `resizable(false)` (`create_prewarmed_windows`), e cabe o painel armado de uma linha. O painel de escolha tem três opções, Cancelar e uma linha de status ou aviso | `show_armed_surfaces` ajusta a altura da janela `recording` para o painel de escolha quando o modo é `Choose`, antes de `position_recording_hud`. Com modo fixo, a janela volta a 620×92, e o HUD herda esse tamanho ao iniciar | CDP no release, em 1920×1080 e 2560×1080: `scrollHeight <= clientHeight` no painel, com as três escolhas, os atalhos e o aviso sem corte | Sem estado persistente |
| Captura sem a UI do app | RULE-video-recording-07 e AC-select-then-choose-02. A moldura usa `WDA_EXCLUDEFROMCAPTURE`, e a janela `recording` é `set_content_protected(true)` | Preservar. No Print ao vivo (sem imagem congelada), `hide_recording_surfaces` esconde painel e moldura antes de `materialize_region_capture` | Smoke: PNG e MP4 de uma região marcada não contêm moldura nem painel | Sem estado |
| Tamanho de arquivo | `src-tauri/src/shell.rs` (1890 linhas) e `src-tauri/src/commands.rs` (2304) passam do limite de `.aioson/design-docs/file-size.md`. `src/armed-overlay.ts` tem 242 | A lógica da escolha fica em `src-tauri/src/region_choice.rs` e o painel em `src/region-chooser.ts`. `shell.rs` e `commands.rs` recebem só roteamento, variante de enum, transição de fase, visibilidade `pub(crate)` e textos | Revisão do diff pelo QA | Não aplicável |

## Implementation Delta

| CAP | Action | Existing evidence | Exact paths | Required change |
|---|---|---|---|---|
| CAP-select-then-choose-entry | modify | `CaptureMode` tem `Screenshot`/`Recording`/`Video`. O atalho `launcher` chama `show_launcher(app, "screenshot")`. `begin_selection` congela a imagem, esconde editor e launcher e segue o cursor entre monitores | src-tauri/src/shell.rs | Acrescentar `CaptureMode::Choose` (serde `"choose"`). O atalho `launcher` chama `begin_selection(app, CaptureMode::Choose)`. `show_launcher`, `focus_active_or_launcher` e `relaunch_target` não mudam |
| CAP-select-then-choose-entry | modify | `overlayReleaseStatus` e `acceptContext` escolhem textos por modo. `finishSelection` envia screenshot a `completeRegionCapture` e o resto a `armRecording` | src/capture-overlay.ts, src/capture-overlay.test.ts | Textos da seleção `choose` sem citar modo. `choose` confirma por `armRecording`. Testes dos textos |
| CAP-select-then-choose-entry | modify | `CaptureSelectionContext.mode: CaptureMode` e `RuntimeSnapshot.activeMode: CaptureMode \| null` | src/models.ts | `SelectionMode = CaptureMode \| "choose"` nos dois campos |
| CAP-select-then-choose-entry | create | Não há teste da seleção sem modo. `quick_access_contract.rs` cobre só os modos fixos | src-tauri/tests/region_choice_contract.rs | Seleção `Choose` → `Selecting` → `Armed`. Reentrada em `Armed` devolve `FocusExisting(Armed)` |
| CAP-select-then-choose-chooser | modify | `arm_recording` recusa screenshot, aplica `even_region` ao vídeo e libera a imagem. `start_armed` casa `Recording`/`Video`/`Screenshot` | src-tauri/src/commands.rs | `arm_recording` aceita `Choose`, guarda a região crua, mantém a imagem e preenche `frozen_backdrop` com `local_region(...).is_some()`. `start_armed` recusa `Choose` com `invalid_mode` |
| CAP-select-then-choose-chooser | modify | `ArmedRecording { mode, target, region }`, `show_armed_surfaces` e o `invoke_handler` em `run` | src-tauri/src/shell.rs | `#[serde(default)] frozen_backdrop: bool` em `ArmedRecording`. Altura da janela `recording` por modo em `show_armed_surfaces`. Registrar `region_choice::choose_marked_region` |
| CAP-select-then-choose-chooser | create | Nenhum módulo escolhe o modo de uma região já armada: `commands::start_armed` só inicia o modo fixado antes | src-tauri/src/region_choice.rs | Comando `choose_marked_region(mode)`, `choose_marked(app, mode)` e `spawn_choose_marked(app, mode)` para atalhos. Emite `region-choice-starting` e `region-choice-failed`. Reserva única por `take_armed`. Restaura o registro `Choose` em qualquer falha |
| CAP-select-then-choose-chooser | modify | `lib.rs` declara os módulos públicos | src-tauri/src/lib.rs | `pub mod region_choice;` |
| CAP-select-then-choose-chooser | create | `src/armed-overlay.ts` só oferece Iniciar e Cancelar para um modo fixo | src/region-chooser.ts, src/region-chooser.test.ts | Painel "Região pronta": view model, markup, `chooserKeyChoice` e `mountRegionChooser`, com testes |
| CAP-select-then-choose-chooser | modify | `mountRecordingSurface` monta os hosts `armed`, `sequence` e `video` e troca por evento | src/app.ts | Host `chooser`. `onRecordingArmed` e `activeArmedRecording` roteiam `mode === "choose"` para ele |
| CAP-select-then-choose-chooser | modify | `armRecording`, `startArmedRecording` e as assinaturas de evento `subscribe(...)` | src/native-bridge.ts | `chooseMarkedRegion(mode)`, `onRegionChoiceStarting` e `onRegionChoiceFailed` |
| CAP-select-then-choose-chooser | modify | `ArmedRecording.mode: Exclude<CaptureMode, "screenshot">` | src/models.ts | Modo `"choose"`, `frozenBackdrop?: boolean` e o payload de `region-choice-starting` |
| CAP-select-then-choose-chooser | modify | `iconForMode` é privado | src/quick-launcher.ts | Exportar `iconForMode`, sem mudar o launcher |
| CAP-select-then-choose-chooser | modify | `.recording-hud--armed` e o painel de uma linha | src/styles/capture.css | Layout compacto das três escolhas, reusando `.launcher-option` e `.is-preferred` de `src/styles/shell.css` |
| CAP-select-then-choose-chooser | modify | `quick_access_contract.rs` constrói `ArmedRecording` literal (linhas 130 e 226) | src-tauri/tests/quick_access_contract.rs | `frozen_backdrop: false` nos literais |
| CAP-select-then-choose-chooser | create | Sem cobertura da região sem modo | src-tauri/tests/region_choice_contract.rs | Armar `Choose` sem sessão e sem arquivo, com a imagem mantida. Corrida de duas escolhas. `choose_marked_region` recusa `Choose`. Cancelar e Alt+F4 (`recording_close_action`) voltam a `Idle` |
| CAP-select-then-choose-chooser | reuse | Moldura `FrameTone::Armed` com `WDA_EXCLUDEFROMCAPTURE` e clique passante | src-tauri/src/region_frame.rs | Sem mudança |
| CAP-select-then-choose-chooser | reuse | `armedSizeLabel`, `isDuplicateStart` e o painel de modo fixo | src/armed-overlay.ts | Sem mudança |
| CAP-select-then-choose-chooser | reuse | `formatHotkey` | src/hotkeys.ts | Sem mudança |
| CAP-select-then-choose-print | modify | `materialize_region_capture` e `record_screenshot` são privados. `complete_region_capture` conclui o screenshot direto | src-tauri/src/commands.rs | Visibilidade `pub(crate)`. O screenshot direto não muda |
| CAP-select-then-choose-print | modify | `CaptureCoordinator::complete_review` exige `Selecting` | src-tauri/src/shell.rs | Transição `Armed` → `Review` usada só pelo Print da região marcada |
| CAP-select-then-choose-print | create | Nenhum caminho gera PNG de uma região armada | src-tauri/src/region_choice.rs | Ramo Print: `begin_capture_commit` → `hide_recording_surfaces` → `materialize_region_capture` → `record_screenshot` → `Review`, editor e `capture-ready`, com a sequência de limpeza de `complete_region_capture` |
| CAP-select-then-choose-print | create | Sem prova de que o Print usa a imagem da seleção corrente | src-tauri/tests/region_choice_contract.rs | Varredura: o ramo Print chama `materialize_region_capture` e, em erro, restaura a região. Recorte da imagem de um display de origem negativa |
| CAP-select-then-choose-print | reuse | `crop_rgba`, `store_frame` (escrita atômica) e `capture_and_store` | src-tauri/src/capture/geometry.rs, src-tauri/src/capture/mod.rs | Sem mudança |
| CAP-select-then-choose-print | reuse | Recorte da imagem congelada já testado (`the_screenshot_is_cut_from_the_image_the_operator_dragged_over`) | src-tauri/tests/screenshot_contract.rs | Sem mudança. Regressão do screenshot direto |
| CAP-select-then-choose-start | modify | `start_sequence` e `start_video` são privados. A sessão nasce neles, no instante do início | src-tauri/src/commands.rs | Visibilidade `pub(crate)`. Nenhuma lógica muda |
| CAP-select-then-choose-start | create | `start_armed` não sabe partir de uma região `Choose` | src-tauri/src/region_choice.rs | Ramo 30 s/Vídeo: monta `ArmedRecording` do modo (Vídeo com `even_region`) e chama `commands::start_sequence`/`commands::start_video`. No sucesso, libera a imagem. Na falha, restaura o registro `Choose` |
| CAP-select-then-choose-start | create | Sem prova de que a escolha é o único início | src-tauri/tests/region_choice_contract.rs | Varredura: `region_choice.rs` não cria `SequenceSession`/`VideoSession`, não reserva arquivo e só inicia por `start_sequence`/`start_video` |
| CAP-select-then-choose-start | reuse | `even_region`, `SequenceSession` e limites de 30 s | src-tauri/src/video/frame.rs, src-tauri/src/capture/sequence.rs | Sem mudança |
| CAP-select-then-choose-start | reuse | HUDs de sequência e vídeo trocados por `sequence-started`/`video-started` | src/recording-overlay.ts, src/video-overlay.ts | Sem mudança |
| CAP-select-then-choose-start | reuse | Ciclo de vídeo, pausa e catálogo | src-tauri/tests/video_contract.rs | Sem mudança. Regressão |
| CAP-select-then-choose-hotkeys | modify | `duration_hotkey_action(mode, recording_active, armed_mode)` cobre só `Recording`/`Video`. O atalho de screenshot chama `begin_selection` direto | src-tauri/src/shell.rs | Estender para os quatro atalhos (pode virar `mode_hotkey_action`) com a variante `ChooseMarked(mode)` quando a região armada é `Choose`. O atalho de screenshot passa pela função. `ChooseMarked` chama `region_choice::spawn_choose_marked`. O atalho do fluxo é sempre `BeginSelection` e nunca para gravação |
| CAP-select-then-choose-hotkeys | modify | `parse_hotkey_settings` rotula o campo como "launcher" e a mensagem de conflito diz "Launcher, screenshot…" | src-tauri/src/commands.rs | "Selecionar e escolher" no rótulo do parse e na mensagem de conflito |
| CAP-select-then-choose-hotkeys | modify | `HotkeySettings::validate_text` repete a mensagem de conflito | src-tauri/src/assets/mod.rs | Mesma mensagem nova. O campo `launcher` fica |
| CAP-select-then-choose-hotkeys | modify | `src/editor.ts:367` rotula "Launcher". `src/editor.ts:290` e `#renderHotkeys` (`src/editor.ts:1553`) dizem "abra o launcher" | src/editor.ts, src/editor.test.ts | Rótulo "Selecionar e escolher". Estado vazio por uma função pura exportada, com os atalhos configurados de `launcher` e `screenshot`. Teste da função |
| CAP-select-then-choose-hotkeys | modify | Faixa do preview do Play com "launcher" (`src/app.ts:40`) | src/app.ts, src/app.test.ts | Faixa exportada como constante, com "selecionar e escolher". Teste de que nenhum item diz "launcher" |
| CAP-select-then-choose-hotkeys | modify | Matriz de atalhos em `each_mode_hotkey_selects_starts_and_stops_only_its_own_recording` | src-tauri/tests/quick_access_contract.rs | Matriz com `Choose` armado, reentrada por fase e mensagem de conflito nova |

## Capability Delivery Plan

| CAP | Phase | Files | Verification |
|---|---|---|---|
| CAP-select-then-choose-entry | 1 | src-tauri/src/shell.rs, src/capture-overlay.ts, src/capture-overlay.test.ts, src/models.ts, src-tauri/tests/region_choice_contract.rs | `npm run test -- src/capture-overlay.test.ts`; `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test region_choice_contract`; smoke de operador do atalho nos dois monitores |
| CAP-select-then-choose-chooser | 1 | src-tauri/src/commands.rs, src-tauri/src/shell.rs, src-tauri/src/region_choice.rs, src-tauri/src/lib.rs, src/region-chooser.ts, src/region-chooser.test.ts, src/app.ts, src/native-bridge.ts, src/models.ts, src/quick-launcher.ts, src/styles/capture.css, src-tauri/tests/quick_access_contract.rs, src-tauri/tests/region_choice_contract.rs, src-tauri/src/region_frame.rs, src/armed-overlay.ts, src/hotkeys.ts | `npm run test -- src/region-chooser.test.ts`; `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test region_choice_contract --test quick_access_contract`; CDP no release |
| CAP-select-then-choose-print | 1 | src-tauri/src/commands.rs, src-tauri/src/shell.rs, src-tauri/src/region_choice.rs, src-tauri/tests/region_choice_contract.rs, src-tauri/src/capture/geometry.rs, src-tauri/src/capture/mod.rs, src-tauri/tests/screenshot_contract.rs | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test region_choice_contract --test screenshot_contract`; smoke do menu aberto no release |
| CAP-select-then-choose-start | 1 | src-tauri/src/commands.rs, src-tauri/src/region_choice.rs, src-tauri/tests/region_choice_contract.rs, src-tauri/src/video/frame.rs, src-tauri/src/capture/sequence.rs, src/recording-overlay.ts, src/video-overlay.ts, src-tauri/tests/video_contract.rs | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test region_choice_contract --test video_contract`; smoke da espera excluída do MP4 e do primeiro PNG |
| CAP-select-then-choose-hotkeys | 2 | src-tauri/src/shell.rs, src-tauri/src/commands.rs, src-tauri/src/assets/mod.rs, src/editor.ts, src/editor.test.ts, src/app.ts, src/app.test.ts, src-tauri/tests/quick_access_contract.rs | `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract`; `npm run test -- src/editor.test.ts src/app.test.ts`; smoke de operador dos atalhos com foco em outro app |

## Phase 1 — Um atalho, uma região e três escolhas pelo painel

- CAP/AC:
  - CAP-select-then-choose-entry: AC-select-then-choose-01.
  - CAP-select-then-choose-chooser: AC-select-then-choose-02 e AC-select-then-choose-07. AC-select-then-choose-06 no painel: a reserva única e o bloqueio durante o início.
  - CAP-select-then-choose-print: AC-select-then-choose-03 e AC-select-then-choose-08 (falha do PNG e ausência de imagem congelada).
  - CAP-select-then-choose-start: AC-select-then-choose-04, AC-select-then-choose-05 e AC-select-then-choose-08 (falha de início).
- User-visible outcome:
  - `Ctrl+Shift+Space`, ou o valor salvo nesse campo, abre a seleção sobre a imagem congelada sem mostrar o launcher. Tab e o cursor trocam de monitor.
  - Soltar o mouse ou Enter marca a região com a moldura verde e abre o painel "Região pronta". O painel mostra o tamanho, Print, 30 s e Vídeo com Alt+1/2/3 e o atalho direto configurado, e Cancelar. Print está em foco e destacado.
  - Print abre no editor o PNG do instante do atalho. 30 s e Vídeo começam na hora e seguem o fluxo de sempre.
  - Falhas mostram o motivo e mantêm as três escolhas. Cancelar, Esc e Alt+F4 encerram sem arquivo.
  - Nesta fase, com a região marcada, os atalhos diretos apenas trazem o painel para a frente, como no estado armado atual.
- Implementation:
  1. Rust, entrada:
     - `CaptureMode::Choose` em `shell.rs`;
     - o atalho `launcher` em `run` chama `begin_selection(app, CaptureMode::Choose)`;
     - `start_armed` recusa `Choose`.
  2. Rust, marcação:
     - `arm_recording` aceita `Choose`: região crua, imagem mantida e `frozen_backdrop` preenchido;
     - `ArmedRecording.frozen_backdrop` com `#[serde(default)]`;
     - `show_armed_surfaces` ajusta a altura da janela `recording` pelo modo.
  3. Rust, `src-tauri/src/region_choice.rs`:
     - `choose_marked(app, mode)` recusa `Choose` e fases diferentes de `Armed` com modo `Choose`, toma a região com `take_armed` e emite `region-choice-starting`;
     - ramo Print: `begin_capture_commit`, `hide_recording_surfaces`, `materialize_region_capture` e `record_screenshot`. Depois, `Armed` → `Review`, limpeza de seleção, imagem e região, `show_editor` e `capture-ready`. Em erro, apaga o PNG, restaura a região e reapresenta as superfícies;
     - ramo 30 s/Vídeo: monta o `ArmedRecording` do modo (Vídeo com `even_region`) e chama `commands::start_sequence`/`commands::start_video`. No sucesso, `set_backdrop(None)`. Na falha, com a fase em `Armed`, restaura o registro `Choose`;
     - `spawn_choose_marked` emite `region-choice-failed` em erro, para a Fase 2;
     - registrar o comando em `run` e o módulo em `lib.rs`. Tornar `pub(crate)` os quatro helpers de `commands.rs`.
  4. Front:
     - `models.ts` e `native-bridge.ts` com os tipos, o comando e os eventos;
     - `capture-overlay.ts` com os textos de `choose`. Instrução "Arraste a região" e status de soltar sem citar modo, por exemplo "Solte o mouse para marcar a região; o formato você escolhe depois.";
     - `src/region-chooser.ts`:
       - ordem e ícones de `LAUNCHER_OPTIONS`/`iconForMode` com os rótulos do AC (Print, 30 s, Vídeo);
       - classes `.launcher-option`/`.is-preferred`, com foco inicial em Print;
       - status em texto: nada está gravando, andamento, motivo da falha e o aviso "Sem imagem congelada: o Print será da tela no momento da escolha." quando `frozenBackdrop` é falso;
       - `repeat` ignorado e duplicado silencioso;
     - `app.ts` com o host `chooser`;
     - `capture.css` com o layout compacto.
  5. Testes:
     - criar `src/region-chooser.test.ts` e `src-tauri/tests/region_choice_contract.rs`;
     - ajustar os literais de `quick_access_contract.rs`;
     - acrescentar os textos de `choose` a `src/capture-overlay.test.ts`.
- Create/modify/reuse/retire:
  - Create: src-tauri/src/region_choice.rs, src/region-chooser.ts, src/region-chooser.test.ts, src-tauri/tests/region_choice_contract.rs.
  - Modify: src-tauri/src/shell.rs, src-tauri/src/commands.rs, src-tauri/src/lib.rs, src/capture-overlay.ts, src/capture-overlay.test.ts, src/models.ts, src/native-bridge.ts, src/app.ts, src/quick-launcher.ts, src/styles/capture.css, src-tauri/tests/quick_access_contract.rs.
  - Reuse: src-tauri/src/region_frame.rs, src/armed-overlay.ts, src/hotkeys.ts, src-tauri/src/capture/geometry.rs, src-tauri/src/capture/mod.rs, src-tauri/tests/screenshot_contract.rs, src-tauri/src/video/frame.rs, src-tauri/src/capture/sequence.rs, src/recording-overlay.ts, src/video-overlay.ts, src-tauri/tests/video_contract.rs.
  - Retire: nenhum.
- Verification:
  - Testes e builds, em sequência:
    - `npm run test -- src/region-chooser.test.ts src/capture-overlay.test.ts`
    - `npm run test`
    - `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test region_choice_contract`
    - `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract`
    - `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test screenshot_contract`
    - `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test video_contract`
    - `cargo test --manifest-path src-tauri/Cargo.toml -j 2`
    - `npm run build`
    - `npm run tauri -- build` com `CARGO_BUILD_JOBS=2`
    - `git diff --check`
  - Pelo executável de release, com CDP, nos dois monitores:
    - painel sem corte (`scrollHeight <= clientHeight`), com textos, atalhos configurados, nomes acessíveis e foco em Print;
    - região marcada, espera e nenhum item novo no histórico nem arquivo novo na pasta de capturas;
    - Print por clique e Alt+1, com o PNG igual à região arrastada;
    - 30 s e Vídeo por clique, com o horário do primeiro PNG e a duração do MP4 posteriores à escolha;
    - Cancelar e Esc sem arquivo;
    - uma falha de início forçada (pasta de capturas sem escrita) mostra o motivo e as três escolhas, sem item.
  - Smoke de operador (input sintético bloqueado nesta máquina):
    - atalho do fluxo, inclusive com um valor personalizado salvo;
    - abrir um menu, apertar o atalho, selecionar, mudar a tela e escolher Print. O PNG mostra o menu;
    - confirmar a seleção com Enter segurado. Nada é capturado;
    - Alt+F4 no painel;
    - leitor de tela no painel.
- Done when:
  - AC-select-then-choose-01 a AC-select-then-choose-05, AC-select-then-choose-07 e AC-select-then-choose-08 passam nos testes e no release.
  - Nenhum caminho de falha deixa arquivo ou item de histórico.
  - O que só o operador observa está com resultado ou listado como pendência para o QA.

## Phase 2 — Atalhos diretos sobre a região marcada e o nome do atalho

- CAP/AC:
  - CAP-select-then-choose-hotkeys: AC-select-then-choose-06, AC-select-then-choose-09 e AC-select-then-choose-10.
  - Regressão de AC-select-then-choose-01 pelo mesmo roteamento.
- User-visible outcome:
  - Com a região marcada e o foco em outro app, `Ctrl+Shift+4/5/6` executam Print, 30 s ou Vídeo sobre ela e nunca abrem outra seleção.
  - Com a seleção aberta, a região marcada ou uma gravação em curso, o atalho do fluxo, o launcher ao reabrir o app e a bandeja trazem a superfície ativa para a frente.
  - Ocioso ou em revisão, os atalhos diretos seguem iguais.
  - As configurações mostram "Selecionar e escolher", e nenhum texto do atalho diz "launcher".
- Implementation:
  1. `shell.rs`:
     - estender `duration_hotkey_action` para os quatro atalhos, com `ChooseMarked(mode)` quando `armed_mode(&state) == Some(CaptureMode::Choose)` e não há gravação do modo;
     - no handler de `run`, o atalho de screenshot passa pela função, e `ChooseMarked` chama `region_choice::spawn_choose_marked(app.clone(), mode)`;
     - o atalho do fluxo resulta sempre em `BeginSelection` e cai em `FocusExisting` nas fases ativas.
  2. Textos:
     - `parse_hotkey_settings` e `HotkeySettings::validate_text` dizem "Selecionar e escolher, screenshot, gravação e vídeo precisam de atalhos diferentes.";
     - `editor.ts`: rótulo "Selecionar e escolher" e estado vazio por uma função pura com os atalhos configurados;
     - a faixa do preview em `app.ts` deixa de dizer "launcher".
  3. Testes:
     - matriz de atalhos em `quick_access_contract.rs`: `Choose` armado com screenshot, 30 s e vídeo; ocioso; revisão; gravação ativa, onde o fluxo nunca é `Stop`; mensagem de conflito;
     - funções de texto em `editor.test.ts` e `app.test.ts`.
- Create/modify/reuse/retire:
  - Create: nenhum.
  - Modify: src-tauri/src/shell.rs, src-tauri/src/commands.rs, src-tauri/src/assets/mod.rs, src/editor.ts, src/editor.test.ts, src/app.ts, src/app.test.ts, src-tauri/tests/quick_access_contract.rs.
  - Reuse: nenhum além dos listados na Fase 1.
  - Retire: nenhum.
- Verification:
  - Testes e builds, em sequência:
    - `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract`
    - `npm run test -- src/editor.test.ts src/app.test.ts`
    - `npm run test`
    - `cargo test --manifest-path src-tauri/Cargo.toml -j 2`
    - `npm run build`
    - `npm run tauri -- build` com `CARGO_BUILD_JOBS=2`
    - `git diff --check`
  - Pelo release, com CDP: campo "Selecionar e escolher", conflito de atalhos com a mensagem nova, estado vazio com os atalhos configurados, e launcher com os três modos ao reabrir o app ocioso.
  - Smoke de operador:
    - `Ctrl+Shift+4/5/6` com a região marcada e o foco em outro app;
    - atalho e clique quase juntos, com um único item no histórico;
    - atalho do fluxo, launcher e bandeja com a seleção aberta e com a região marcada;
    - atalho do fluxo durante um vídeo, que traz o HUD sem interromper;
    - atalhos diretos ociosos, com o comportamento atual;
    - atalho personalizado salvo e reinício.
- Done when:
  - AC-select-then-choose-06, AC-select-then-choose-09 e AC-select-then-choose-10 passam nos testes e no release, com os atalhos globais confirmados pelo operador.
  - A suíte completa (`npm run test` e `cargo test`) está verde.
  - A Fase 1 continua passando pelo mesmo caminho de produção.
