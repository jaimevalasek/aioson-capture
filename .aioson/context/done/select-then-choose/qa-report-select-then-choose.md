---
feature: select-then-choose
verdict: pass
verified_at: 2026-12-09T17:18:32Z
production_entry: src-tauri/target/release/aioson-capture.exe (build de 2026-12-08 19:32, mais novo que todo o código alterado) acionado pelo atalho global "Selecionar e escolher" (chave `launcher`; perfil do operador = Ctrl+Shift+1)
---

# QA Report — select-then-choose

## Verdict and blocking findings

**Verdict: PASS.** Os 10 ACs têm evidência independente no app release real (atalhos globais por entrada de teclado do Windows, overlay e painel dirigidos pelo WebView2 via CDP, estado lido pelo IPC real a cada ~200 ms), além dos testes focados.

Blocking findings: nenhum.

Não bloqueantes (registrados, fora do escopo da entrega):

- **OBS-b9a0aa (risk):** o valor personalizado salvo no perfil do operador (`Ctrl+Shift+1`) registra sem erro, mas o Windows consome a tecla física para trocar o layout do teclado. Por isso o atalho físico parece morto, embora o mesmo acorde por `keybd_event` abra o fluxo. O padrão da feature (`Ctrl+Shift+Space`) não tem esse conflito. Recomendação ao operador: trocar o valor nas Configurações.
- **Evidência do Dev:** o dossiê registra "smoke de operador OK" com a entrada por `Ctrl+Shift+1`, o que a tecla física não alcança. Este veredito não usa esse registro: toda a evidência abaixo foi reproduzida pelo QA.

## CAP/AC evidence table

| CAP | AC | Result | Evidence |
|---|---|---|---|
| CAP-select-then-choose-entry | AC-select-then-choose-01 | PASS | `cargo test --test quick_access_contract` (`the_choice_hotkey_opens_the_frozen_selection_instead_of_the_launcher`, `the_choice_flow_survives_a_display_change`) + `npm run test` (region-choice entry). Runtime: o valor personalizado `Ctrl+Shift+1` abriu `phase=selecting`, `activeMode=screenshot`, `data-choice=true`, sem o launcher, com o app ocioso (15:47, 17:10:28) e com a revisão aberta (17:11:18, 17:12:56, 17:13:12). Tab levou a seleção de DISPLAY2 para DISPLAY1 com `choice=true`, e a barra no outro monitor trouxe `copy,save,arm-recording,arm-video,cancel` (17:14:52–55). O status do arraste diz "Solte o mouse para marcar a região e depois escolha o que fazer com ela; nada é gravado ainda." |
| CAP-select-then-choose-chooser | AC-select-then-choose-02 | PASS | `npm run test -- region-adjust region-choice capture-overlay` (rótulos, mínimo, ocupado). Runtime: a barra veio na ordem `copy,save,arm-recording,arm-video,cancel`. Os `aria-label` são "Copiar (Ctrl+C)", "Salvar (Enter)", "Preparar 30 s (Ctrl+Shift+3)", "Preparar vídeo (Ctrl+Shift+6)" e "Cancelar (Esc)", com as teclas configuradas. Salvar mantém `capture-action--save`, e todos os botões têm 32 px de altura. O status diz "Região marcada. Nada foi gravado ainda. … 30 s e Vídeo preparam a gravação sem começá-la." Uma região de 6 × 6 desligou as quatro ações com "A região mínima é 12 × 12 px". No canto inferior direito do display de 2560 × 1080, a barra ficou inteira (2087..2556 × 895..985). Com uma ação em andamento, todos os botões ficaram `(off)`. Marcar e esperar não criou arquivo (contagem em D:\Prints\Capturas inalterada). `:focus-visible` e `prefers-reduced-motion` cobrem `.capture-action` em `src/styles/capture.css` |
| CAP-select-then-choose-print | AC-select-then-choose-03 | PASS | `npm run test -- capture-overlay` (Copiar/Salvar com `chooseMode`). O diff não cria desvio em `commitRegion`, e a imagem congelada vem do mesmo `open_selection`/`capture_backdrop` do `Ctrl+Shift+4`. Runtime Copiar (Ctrl+C, 17:12:59): o status ficou "Copiado." e o painel mostrou "Copiado \"D:\Prints\Capturas\capture-20261209-171259-cf7383fb….png\"". O clipboard ficou com `image=True` e o caminho em texto, e o item `cf7383fb` entrou no histórico. Runtime Salvar (Enter, 17:13:08): o status ficou "Captura salva.", a fase passou a `review`, o editor mostrou "Carregando captura" e o item `7e280380` entrou no histórico. A nota de área protegida ("…o caminho alternativo (GDI) entregou os pixels.") aparece na barra do fluxo |
| CAP-select-then-choose-print | AC-select-then-choose-08 | PASS | `npm run test -- region-choice` ("warns that without a frozen image the print comes from the live screen") + `npm run test -- capture-overlay` (falha de Copiar/Salvar mantém a região com o motivo). Runtime: a recusa real de `arm_recording` (`invalid_mode`/`invalid_selection`) deixou a região do fluxo marcada em `selecting`, com Copiar e Salvar ainda disponíveis. O Copiar seguinte da mesma barra criou só o item `cf7383fb`. A recuperação de área protegida apareceu na barra ("…o caminho alternativo (GDI) entregou os pixels.") sem bloquear Copiar nem Salvar. A falta de imagem congelada não pode ser provocada no release; está provada pelo teste focado e por `choiceAdjustingStatus(false)` |
| CAP-select-then-choose-start | AC-select-then-choose-04 | PASS | `npm run test -- capture-overlay region-choice` (escolha arma a região ajustada) + `cargo test` (`only_the_choice_flow_picks_the_armed_mode`, `a_recording_region_is_armed_before_it_starts`). Runtime: o clique em 30 s (17:13:22) armou `recording 2220,300 400x260`, a mesma região marcada. O painel mostrou "Sequência pronta para gravar 400 × 260 px · Cancelar · Iniciar · Prepare a tela · Ctrl+Shift+3 ou Iniciar começa", sem sessão nem arquivo. Um novo toque em `Ctrl+Shift+3` às 17:13:41.5 criou a sessão `startedAtMs=17:13:42.136`, com o primeiro frame em offset 0,0 s. O HUD de 30 s apareceu, e o atalho parou a gravação às 17:13:48 com revisão de 7 PNGs (item `9c1adb02`). Também às 15:59: região ajustada de 1012 para 922 × 525, armada às 15:59:03.8 e iniciada às 15:59:05.9 |
| CAP-select-then-choose-start | AC-select-then-choose-05 | PASS | `npm run test -- capture-overlay` + `cargo test` (`video::frame::even_region` no armado do fluxo). Runtime: com a região de 401 × 301 marcada no fluxo, `Ctrl+Shift+6` segurado (25 keydowns de auto-repeat) armou `video 3067,211 400x300` com o painel "Vídeo pronto para gravar 400 × 300 px" (17:11:25) e nada começou. O Iniciar às 17:11:30.8 gerou um MP4 `capture-20261209-171130-d0345d34….mp4` de 400 × 300, com `durationMs=6038` para ~6,7 s entre o Iniciar e o Parar. A espera de ~5 s no armado e a da barra ficaram fora. O clique em Vídeo também armou `video 400x260` (17:13:31) |
| CAP-select-then-choose-hotkeys | AC-select-then-choose-06 | PASS | `cargo test` (`mode_hotkeys_choose_on_the_flow_region_and_keep_the_print_bar_as_before`, `the_mode_hotkey_in_the_flow_only_focuses_and_asks_the_overlay`, `a_marked_region_is_armed_once`) + `npm run test -- region-choice` (intenção por fase, dois pedidos → um `armRecording`). Runtime: com a região marcada no fluxo, `Ctrl+Shift+3` armou 30 s sobre ela (17:10:31) e `Ctrl+Shift+6` armou Vídeo. `Ctrl+Space` com a região marcada manteve região e barra (17:11:2x). Com a seleção aberta e sem região, `Ctrl+Shift+3`, `Ctrl+Shift+6` e `Ctrl+Space` não mudaram nada (17:17:19–27). Clique em 30 s e `Ctrl+Shift+6` quase juntos armaram um só modo (`recording`, 17:17:30). Segurar `Ctrl+Shift+6` armou sem iniciar |
| CAP-select-then-choose-chooser | AC-select-then-choose-06 | PASS | `npm run test -- region-choice capture-overlay` (escolha só na fase `adjusting`, trava `saving`, dois pedidos → um `armRecording`). Runtime: na barra do fluxo, o clique em 30 s junto com `Ctrl+Shift+6` produziu um único armado (`recording 2220,300 400x260`, 17:17:30). Durante o armado, a barra ficou toda `(off)`, e o `Ctrl+Shift+6` seguinte não trocou o modo. Sem região marcada, os atalhos dos modos não armaram (17:17:19–27) |
| CAP-select-then-choose-chooser | AC-select-then-choose-07 | PASS | `cargo test` (`cancel_returns_to_idle_without_materializing_work`, `closing_the_armed_panel_disarms_like_escape`) + overlay tests. Runtime: Esc na barra (17:13:16) e o botão Cancelar (17:15:10) levaram a `idle` sem arquivo nem item. No armado vindo da barra, Esc (17:13:24), Alt+F4 (17:13:33) e o botão Cancelar do painel (17:17:47) levaram a `idle` sem voltar à barra e sem arquivo. Depois disso, o atalho do fluxo abriu seleções novas (17:13:27, 17:13:36), e `Ctrl+Shift+3` com o app ocioso abriu uma seleção nova (15:56:52). A imagem congelada é `Arc<RgbaFrame>` em memória (`SelectionBackdrop`), nunca gravada em disco |
| CAP-select-then-choose-start | AC-select-then-choose-08 | PASS | `npm run test -- region-choice` ("keeps the region marked with the backend's reason", "explains an unexpected failure without announcing success", "lets the operator choose again after a refusal", "warns that without a frozen image the print comes from the live screen") + `cargo test` (`a_failed_choice_arm_returns_to_the_marked_region`, `a_failed_choice_arm_keeps_the_frozen_image_and_the_region`, `a_failed_start_returns_to_the_armed_region_and_cancel_releases_it`). Runtime: com a região do fluxo marcada, o `arm_recording` real recusou `mode=screenshot` com `invalid_mode` "Escolha 30 s ou Vídeo para preparar a gravação." e recusou outro display com `invalid_selection`. A fase continuou `selecting`, sem armado e sem arquivo, e a região seguiu marcada. Limitação: a falha de `show_armed_surfaces` e a ausência de imagem congelada não podem ser provocadas no release sem injeção de falha; ficam provadas pelos testes focados e pela leitura de `arm_recording`/`return_to_choice` |
| CAP-select-then-choose-hotkeys | AC-select-then-choose-09 | PASS | `cargo test` (`another_capture_entry_brings_the_armed_panel_forward_without_disarming`, `only_one_selection_can_be_active`). Runtime: o atalho do fluxo com a seleção de vídeo aberta não abriu outra seleção (17:11:44). O atalho do fluxo durante uma sequência em curso (17:13:44) não interrompeu nada: os frames continuaram de 3 para 7 até o Parar. `Ctrl+Space`, o mesmo `begin_selection(Screenshot)` da bandeja, manteve a região do fluxo |
| CAP-select-then-choose-hotkeys | AC-select-then-choose-10 | PASS | `cargo test --test quick_access_contract` (`hotkey_messages_name_the_choice_flow_and_the_saved_key_stays_launcher`, `mode_hotkeys_choose_on_the_flow_region_and_keep_the_print_bar_as_before`) + `npm run test -- hotkeys` (rótulos sem "launcher", dica com teclas configuradas). Runtime: com a barra do print aberta, `Ctrl+Shift+3` não armou (17:13:54–58). Com o app ocioso, `Ctrl+Shift+3` armou direto (15:56:25, 15:56:52). O conflito real de atalhos foi recusado com a mensagem "Selecionar e escolher, screenshot, gravação e vídeo precisam de atalhos diferentes." e o perfil ficou inalterado. O campo "Selecionar e escolher" mostra a chave `launcher` com o valor salvo `Ctrl+Shift+1`. Os cartões do launcher e os `aria-label` de 30 s/Vídeo usam as teclas configuradas (Ctrl Space, Ctrl+Shift+3, Ctrl+Shift+6) |
| CAP-select-then-choose-entry | AC-select-then-choose-10 | PASS | `npm run test -- hotkeys quick-launcher` + `cargo test` (`hotkey_messages_name_the_choice_flow_and_the_saved_key_stays_launcher`, `hotkey_profiles_persist_and_keep_the_last_complete_configuration`). Runtime: a barra do `Ctrl+Space` (print) veio `copy,save,cancel`, e `Ctrl+Shift+3` com ela aberta não armou (17:13:54–58). `Ctrl+Shift+3` com o app ocioso armou direto (15:56:25, 15:56:52). Reabrir o exe com o app ocioso mostrou o launcher de 576 × 195 com "Capturar região — Marque a região e escolha Copiar ou Salvar. Ctrl Space", "Gravar 30 s … Ctrl Shift 3" e "Gravar vídeo … Ctrl Shift 6". Nas Configurações → Atalhos globais, o campo "Selecionar e escolher" fica em `data-hotkey="launcher"` com o valor salvo `Ctrl+Shift+1`. `save_hotkey_settings` com repetido foi recusado com `hotkey_conflict` "Selecionar e escolher, screenshot, gravação e vídeo precisam de atalhos diferentes." e o perfil ficou inalterado. "launcher" não aparece em texto visível no editor nem no launcher. A faixa do preview do Play só é coberta por código/teste (superfície de navegador) |

## Commands executed and results

- `aioson preflight . --agent=qa --feature=select-then-choose`: artefatos e Gates A–C aprovados; bloqueio só pela falta deste relatório.
- `aioson prototype:check . --feature=select-then-choose --strict`: `not_applicable` (sem protótipo vinculante).
- `aioson ac:test-audit . --feature=select-then-choose --strict`: PASS, 10/10 ACs cobertos. A "admission" do oráculo (`src-tauri/src/shell.rs:2052`) pertence a `subscriber-gate-autostart`, não a esta feature.
- `aioson feature:trace . --feature=select-then-choose --json`: 5 CAPs required, 10 ACs, `gaps: []`.
- `npm run test -- region-adjust region-choice capture-overlay hotkeys quick-launcher`: PASS, 5 arquivos, 160/160 (exit 0).
- `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test quick_access_contract`: PASS, 29/29 (exit 0).
- `aioson rules:check . --changed`: `RULES=OK`. Só MED/LOW consultivos de tamanho de arquivo/função já existentes, sem bloqueio.
- Runtime: `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222 src-tauri/target/release/aioson-capture.exe`. Atalhos por `keybd_event`; Enter, Esc e Alt+F4 só eram enviados com uma janela do app em primeiro plano. Arraste e clique foram feitos no WebView2 do overlay/painel via CDP `Input.dispatchMouseEvent`. Um observador gravou a fase, o armado, as sessões, o histórico, os arquivos e os textos do overlay e do painel: `.aioson/context/features/select-then-choose/reviews/reports/qa-runtime-timeline-2026-12-09.log` e `qa-runtime-batch-2026-12-09.txt`.

## Production-path smoke

- Entry: `src-tauri/target/release/aioson-capture.exe` (release de 2026-12-08 19:32), com o perfil real do operador (Selecionar e escolher = Ctrl+Shift+1, print = Ctrl+Space, 30 s = Ctrl+Shift+3, Vídeo = Ctrl+Shift+6) e sessão `connected`
- Trigger: atalho global "Selecionar e escolher" (`Ctrl+Shift+1` por `keybd_event`), arraste no overlay congelado, depois Copiar (Ctrl+C), Salvar (Enter), 30 s/Vídeo (clique e atalhos `Ctrl+Shift+3`/`Ctrl+Shift+6`), Iniciar e Parar pelo atalho do modo, e Esc, Cancelar ou Alt+F4
- Real boundary: handler `shell::run` → `begin_choice_selection` → `open_selection(Screenshot, choose_mode=true)`; IPC `copy_region_capture`/`complete_region_capture`; IPC `arm_recording(selection, mode)` → `region_choice::resolve_arm_mode` → `CaptureCoordinator::arm_recording` → `show_armed_surfaces`; evento `capture-choose-mode`; `start_armed` → worker de sequência e de vídeo
- State change: `runtime_snapshot` foi de `idle`/`review` para `selecting`, depois `armed` (`recording 2220,300 400x260`, `video 3067,211 400x300`), `recording`, `review` e `idle`. Itens novos no histórico: `cf7383fb` (Copiar), `7e280380` (Salvar), sequência `9c1adb02` e MP4 `d0345d34` (400 × 300, 6038 ms). Nenhum arquivo foi criado ao marcar, escolher, armar ou cancelar
- Visible result: barra "Copiar · Salvar · 30 s · Vídeo · Cancelar" sobre a região ajustável; toast "Copiado" com o caminho e clipboard com imagem e caminho; editor aberto no Salvar; painéis "Sequência pronta para gravar 400 × 260 px" e "Vídeo pronto para gravar 400 × 300 px" com Iniciar; HUD de 30 s e de vídeo; revisão com 7 frames; launcher com os três modos ao reabrir; Configurações com "Selecionar e escolher"

## Prototype fidelity and approved deviations

Sem protótipo (`prototype_status: none`): a entrega foi comparada ao PRD, ao plano e ao comportamento atual do repositório. Ícones e rótulos de 30 s e Vídeo vêm de `iconForMode` do launcher, e a barra é a de `regionToolbarMarkup` com dois botões a mais.

Desvios declarados pelo Dev:

- a trava do armado na barra reusa a fase `saving`. O efeito observado confere: todas as ações ficam bloqueadas durante o armado;
- `max-width` da barra passou a `calc(100% - 8px)`. A barra coube inteira no canto do display.

Nenhum dos dois contradiz AC.

## Prototype binding resolution

- Current owner/path: none. O PRD declara `status: none`, e `prototype:check --strict` retorna `not_applicable`.
- Excluded historical references (não usadas como autoridade):
  - `.aioson/briefings/aioson-capture/prototype.html` (dono `aioson-capture`);
  - `.aioson/context/done/adjustable-selection/briefings/prototype.html` (dono `adjustable-selection`).

## Engineering-control evidence

| Concern | Evidence | Result |
|---|---|---|
| compatibility (chave `launcher`) | O app aberto do zero carregou o valor salvo `Ctrl+Shift+1`, e ele abriu o fluxo. O campo "Selecionar e escolher" mantém `data-hotkey="launcher"`. Teste `hotkey_profiles_persist_and_keep_the_last_complete_configuration` verde | PASS |
| compatibility (IPC aditivo) | `arm_recording` com `mode: None` no caminho direto de `Ctrl+Shift+3` continuou armando (15:56:25). `chooseMode` ausente equivale a seleção comum (barra do print sem 30 s/Vídeo) | PASS |
| validation (`resolve_arm_mode`) | Recusa real de `mode=screenshot` com `invalid_mode` no fluxo. Matriz em `only_the_choice_flow_picks_the_armed_mode` | PASS |
| concurrency | Clique e `Ctrl+Shift+6` juntos produziram um só armado. Testes `a_marked_region_is_armed_once` (50 corridas) e "arms once when two choices arrive together" | PASS |
| failure/recovery | Recusa do backend manteve `selecting`, sem armado nem arquivo. A ordem "superfícies → rollback → liberar a imagem" e `return_to_choice` sem `set_backdrop`/`capture-context` foram verificadas por `a_failed_choice_arm_keeps_the_frozen_image_and_the_region` e pela leitura do código. Recuperação: a região continua marcada, e cancelar a libera sem arquivo | PASS |
| accessibility | `aria-label`/`title` com as teclas configuradas no DOM do release. `:focus-visible` e `prefers-reduced-motion` em `.capture-action`. Leitor de tela (NVDA) não executado; os nomes acessíveis foram lidos no DOM | PASS (com limitação registrada) |

## Regression/security notes

- Regressões fora do fluxo: barra do print inalterada, `Ctrl+Shift+3/6` com o app ocioso inalterados, launcher ao reabrir inalterado, sequência e vídeo a partir do Iniciar idênticos aos de `video-recording`.
- Dependência de `video-recording` registrada no PRD: nenhuma pendência dela afetou os ACs de 30 s e Vídeo nesta verificação (armado, Iniciar, HUD, parar pelo atalho, revisão e MP4 `ready`).
- Scope drift (`workflow:next`, advisory): falso positivo.
  - `src/armed-overlay.ts` sem mudança é o "reuse — nada muda depois do armado" do plano.
  - Os 13 arquivos "fora do plano" (LICENSE, README, manifest, `capture/mod.rs`, scripts…) vêm dos commits `3697299` (adjustable-selection) e `20a2007` (docs).
  - O único pendente fora do plano, `src-tauri/Cargo.toml`, difere só no fim de linha.
- Superfície sensível: nenhuma nova. Sem rede, sem autenticação nova e sem persistência nova; a imagem congelada fica só em memória.
- Observações abertas fora do escopo:
  - `OBS-95039e`: teste CRLF já existente em `video_contract`;
  - `OBS-17d41b`: processo; o plano foi refeito e está vinculado ao hash atual do PRD, o que verifiquei;
  - `OBS-b9a0aa`: novo, conflito de `Ctrl+Shift+<dígito>` com o Windows.
- Efeitos no ambiente do operador durante o QA: itens de teste no histórico (2 PNGs do QA; sequências e MP4 do QA e do operador entre 15:59 e 17:17; expiram pela retenção de 24 h) e o clipboard sobrescrito pelo Copiar.
