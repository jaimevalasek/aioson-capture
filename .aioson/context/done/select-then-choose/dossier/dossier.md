---
feature_slug: select-then-choose
schema_version: "1.2"
created_by: dossier-init
created_at: 2026-12-08T21:09:01.164Z
status: active
classification: MEDIUM
last_updated_by: dossier-init
last_updated_at: 2026-12-08T21:09:01.164Z
bootstrap_hash: 08ce6db3e767
---
## Why

_(não encontrado — preencher manualmente)_

## What

1. O atalho `launcher` (padrão `Ctrl+Shift+Space`) abre a seleção de região sem modo definido, sobre a imagem congelada do monitor sob o cursor, com troca de monitor por Tab ou pelo cursor.
2. Soltar o mouse (ou Enter) marca a região com a moldura verde, deixa a tela livre e abre o painel "Região pronta" com o tamanho da região, as três escolhas (Print, 30 s, Vídeo) e Cancelar.
3. Cada escolha tem clique, tecla no painel (Alt+1, Alt+2, Alt+3, na mesma ordem do launcher) e o atalho direto do modo, que funciona com o foco em qualquer janela. O foco inicial fica em Print.
4. Print gera o PNG da imagem congelada e segue o fluxo atual do screenshot.
5. 30 s e Vídeo começam na hora, com o primeiro quadro posterior à escolha, e seguem o fluxo atual de cada modo.
6. Cancelar, Esc ou Alt+F4 encerram sem arquivo nem item de histórico.
7. O campo do atalho nas configurações e os textos que citam o launcher passam a descrever "Selecionar e escolher".

## Code Map

```yaml
files: []
modules: []
patterns: []
```

## Rules & Design-Docs aplicáveis

_(populado via dossier:link-rule)_

## Agent Trail

- **2026-12-08T21:09:01.164Z** | @product | _prd_

<!-- sha256:27df0d7c83cf2902f205ba1c74942b46aff8324976681865c6dabb85bc36aced -->
**2026-12-08T21:09:01.180Z** | @sheldon | _Agent Trail_

Revisao 2026-12-08 NAO aprovada; sheldon_review voltou a pending. O PRD descreve o painel 'Regiao pronta' sobre a tela livre e exclui mover/redimensionar, mas a adjustable-selection (done 2026-12-02) entregou a regiao ajustavel sobre a imagem congelada com a barra Copiar/Salvar/Cancelar, e a decisao F2 do dono manda 30 s e Video entrarem nessa mesma barra reabrindo esta feature. CAP-print (Print -> editor), AC-10 (screenshot ao soltar o mouse) e as linhas de Current System Fit ficaram falsas. Rota: @product reabre o escopo; decisoes abertas: escolher 30 s/Video arma a regiao (tela livre + Iniciar) ou inicia direto; quais entradas mostram 30 s/Video na barra; o que muda em Ctrl+Shift+5/6. Dependencia: video-recording continua com QA FAIL por smoke de operador pendente.

<!-- sha256:12fa258663b8bc09b81b13369aad3426b5ccd0e1f2b5af15bfdeb49292f96386 -->
**2026-12-08T21:22:49.016Z** | @product | _Agent Trail_

PRD reaberto: .aioson/context/prd-select-then-choose.md; resultado: Ctrl+Shift+Space abre a regiao ajustavel congelada com a barra Copiar/Salvar/30 s/Video/Cancelar (F2 da adjustable-selection); D2: 30 s/Video armam a regiao (tela livre + Iniciar); D3: so o atalho do fluxo mostra 30 s/Video; cortados: painel 'Regiao pronta' na tela livre, inicio direto, Alt+1/2/3, 30 s/Video na barra do Ctrl+Shift+4; CAPs preservados: entry, chooser, print, start, hotkeys; 10 ACs, 4 RULE, 9 BR; MEDIUM; plano antigo obsoleto para o @planner refazer

<!-- sha256:55b951214c44943185ec5a156ea46608793ebff78c23088bf1b4ef2d9a359de4 -->
**2026-12-08T21:36:36.875Z** | @sheldon | _Agent Trail_

PRD enriquecido em lugar e aprovado; delta: fluxo sobrevive ao Tab, video arma com lado par (-1 px), atalhos antes da regiao so focam (BR-10), preview do Play fica com os padroes, chave interna launcher preservada, barra de cinco controles dentro do display com foco e reduced-motion; oportunidade: nenhuma supera a forma aprovada (voltar do armado a barra adiado); prototipo: none; risco: QA de video-recording com smoke pendente e plano antigo obsoleto

<!-- sha256:f4e866fda94957d5ccbf74795e2ec1e77dbf7468ec8253c5f955840ae3aeb49c -->
**2026-12-08T21:52:11.373Z** | @planner | _Code Map_

Plan: .aioson/context/implementation-plan-select-then-choose.md (substitui o plano de setembro); production entry: shell.rs::run (atalho launcher -> begin_choice_selection) -> capture-overlay.ts (barra com 30 s/Video) -> commands::arm_recording(mode) -> armed-overlay.ts; vertical phases: 1) atalho, barra de quatro escolhas e armar pelo clique com rollback que mantem a regiao; 2) Ctrl+Shift+5/6 escolhem sobre a regiao (capture-choose-mode) e textos 'Selecionar e escolher'; logica nova em src/region-choice.ts e src-tauri/src/region_choice.rs; execution: single

<!-- sha256:ae715b47e6a0dd66b9d0456347abe4fd05f8fb4367b2850d4a4645d086b9a4f5 -->
**2026-12-08T21:56:25.144Z** | @dev | _Agent Trail_

Phase 1 preflight: CAP entry/chooser/print/start/hotkeys; AC-01,02,03,04,05,07,08,09; write paths src-tauri/src/{region_choice.rs,shell.rs,commands.rs,lib.rs}, src-tauri/tests/quick_access_contract.rs, src/{region-choice.ts,region-choice.test.ts,models.ts,native-bridge.ts,region-adjust.ts,region-adjust.test.ts,capture-overlay.ts,capture-overlay.test.ts,quick-launcher.ts,styles/capture.css}; focused check npm run test -- region-adjust region-choice capture-overlay then cargo test --test quick_access_contract -j 2; smoke Ctrl+Shift+Space no release (operador)

<!-- sha256:1c3266e2fc7e7b9de74f8ebb0fb3fb7a9a7f3f91ed1ed22730b40628a51b46e7 -->
**2026-12-08T22:07:53.218Z** | @dev | _Agent Trail_

Phase 1 implemented CAP entry/chooser/print/start (AC-01,02,03,04,05,07,08,09) via src-tauri/src/{region_choice.rs (resolve_arm_mode), shell.rs (choose_mode, CaptureSelectionContext::moved_to, begin_choice_selection/open_selection, launcher hotkey -> begin_choice_selection, CaptureCoordinator::return_to_selecting, return_to_choice), commands.rs (arm_recording mode: Option<CaptureMode>, choice branch releases backdrop only after show_armed_surfaces, rollback via return_to_choice)}, src/{region-choice.ts (labels, status, CHOICE_ARMING_NOTE, choiceAllowed, armRegionChoice, createRegionChooser, offersChoice), region-adjust.ts (arm-recording/arm-video hidden buttons, armDisabled, pendingNote), capture-overlay.ts (wiring), models.ts, native-bridge.ts armRecording(selection, mode?), quick-launcher.ts export iconForMode, styles/capture.css max-width calc(100% - 8px)}; verification: vitest focused 133/133, full 290/290, tsc ok; cargo quick_access_contract 26/26, full suite green except preexisting video_contract CRLF test (OBS-95039e, file untouched); production smoke: pending release build after Phase 2 (one tauri build for both phases on this low-memory machine; operator smoke required, antivirus blocks synthetic input); deviations: overlay lock for arming reuses phase 'saving' (same lock as Copy/Save) instead of the duration-mode busy flag; toolbar max-width raised so five controls fit

<!-- sha256:b596946440c64c2ba0cf8910314f3965b0a6c0a3b3f7ce28a0043ed95862e6ce -->
**2026-12-08T22:07:54.145Z** | @dev | _Agent Trail_

Phase 1 closed; next: phase 2. Decisions not on disk: Trava do armado na barra = fase saving (mesma de Copiar/Salvar); CHOOSE_FLOW_LABEL deve morar em hotkeys.ts e ser reexportado por region-choice.ts para evitar ciclo hotkeys<->region-choice; arquivos do checkout sao CRLF (autocrlf=true), testes por include_str! precisam normalizar

<!-- sha256:9b0cd70e7c4a1e7e08926b443544389dba699592bc927c38c4d6552289fcd5a6 -->
**2026-12-08T22:11:11.194Z** | @dev | _Agent Trail_

Phase 2 preflight: CAP hotkeys/chooser/entry; AC-06, AC-10; write paths src-tauri/src/{shell.rs,commands.rs,assets/mod.rs}, src-tauri/tests/quick_access_contract.rs, src/{region-choice.ts,region-choice.test.ts,native-bridge.ts,capture-overlay.ts,capture-overlay.test.ts,hotkeys.ts,hotkeys.test.ts,editor.ts,app.ts,quick-launcher.ts,quick-launcher.test.ts}; focused check npm run test -- region-choice capture-overlay hotkeys quick-launcher then cargo test --test quick_access_contract -j 2; smoke release Ctrl+Shift+5/6 on the marked region, settings label and conflict (operator)

<!-- sha256:8cf8f246acdf42ac6ba36da2a31d487e610eb85e279639b6e4886017791d47c9 -->
**2026-12-08T22:33:07.153Z** | @dev | _Agent Trail_

Phase 2 implemented CAP hotkeys/chooser/entry (AC-06, AC-10) via src-tauri/src/shell.rs (duration_hotkey_action choice_open -> ChooseOnRegion, choice_open, choose_on_region: focus_active + emit_to capture 'capture-choose-mode'), src-tauri/src/assets/mod.rs (CHOOSE_FLOW_LABEL, HOTKEY_CONFLICT_MESSAGE; key 'launcher' unchanged), src-tauri/src/commands.rs (parse_hotkey_settings labels/conflict), src/hotkeys.ts (CHOOSE_FLOW_LABEL moved here, HOTKEY_FIELD_LABELS, captureEntryHint), src/region-choice.ts (re-export label, choiceHotkeyIntent, createChoiceHotkeyHandler), src/native-bridge.ts (onCaptureChooseMode), src/capture-overlay.ts (event -> same chooseRecording), src/editor.ts (field label + empty state), src/app.ts (Play strip label, default keys kept), src/quick-launcher.ts (card 'Marque a regiao e escolha Copiar ou Salvar.'); tests src/hotkeys.test.ts (new), region-choice/capture-overlay/quick-launcher tests, quick_access_contract (3 new); verification: vitest focused 97/97, full 311/311, tsc ok; cargo quick_access_contract 29/29, full green except preexisting video_contract CRLF (OBS-95039e, file untouched); rules:check RULES=OK; ac:test-audit 10/10 PASS; corepack pnpm tauri build OK (release exe + NSIS 0.4.0); production smoke: operator smoke on release pending (antivirus blocks synthetic input; installed app instance running must be closed first); OBS-094b05 resolved as fixed; deviations: none

<!-- sha256:f8a0bd4a0f9ff20cf19035c3a00927e67b4dd15be393fcdb8c97815dc2350d49 -->
**2026-12-08T22:35:30.657Z** | @dev | _Agent Trail_

Release smoke via CDP (target/release/aioson-capture.exe, WEBVIEW2 remote debugging, operator profile launcher=Ctrl+Shift+1 screenshot=Ctrl+Space recording=Ctrl+Shift+3 video=Ctrl+Shift+6 saved by the installed build): settings field 'Selecionar e escolher' bound to data-hotkey=launcher shows saved Ctrl+Shift+1 after restart (key preserved); save_hotkey_settings with a duplicate -> hotkey_conflict 'Selecionar e escolher, screenshot, gravacao e video precisam de atalhos diferentes.', profile unchanged; editor empty state 'Use Ctrl Space para capturar uma regiao ou Ctrl Shift 1 (Selecionar e escolher) para decidir o que fazer com ela.'; show_launcher -> cards with configured keys (Ctrl Space/Ctrl Shift 3/Ctrl Shift 6) and 'Marque a regiao e escolha Copiar ou Salvar.'; capture overlay arm buttons aria/title carry configured keys (Ctrl+Shift+3, Ctrl+Shift+6); no 'launcher' in visible editor/launcher text. Pending operator: hotkey gestures (Selecionar e escolher entry, 5/6-equivalent arming, hold/no-start, race, focus-only, idle arming, reopen)

<!-- sha256:df9b00c5ee2db0148a894649243f65814df4fdee937b1aae0d831bc94d6a19df -->
**2026-12-09T15:39:49.644Z** | @dev | _Agent Trail_

Operator smoke OK 2026-12-09 on src-tauri/target/release/aioson-capture.exe (operator keys: choose=Ctrl+Shift+1, print=Ctrl+Space, 30s=Ctrl+Shift+3, video=Ctrl+Shift+6): Phase 1 items 1-7 (entry on both monitors and after Tab, adjust without recording, full toolbar at edges, Copy/Save parity with print, 30 s armed by click with first PNG after Start, video odd region -> even size and MP4 excludes wait, Esc on bar and armed, entry during video only focuses) and Phase 2 items 8-13 (arm then start by hotkey, hold does not start, click+hotkey arms one mode, hotkeys before drag or with print bar only focus, idle arming unchanged, reopen shows launcher) all passed; deviations: none

<!-- sha256:d3f43042ed8708f9ad74881e60129e999978d0a43fc60d30c6f718d2c4a28c37 -->
**2026-12-09T15:40:17.319Z** | @dev | _Agent Trail_

Phase 2 closed; next: QA. Decisions not on disk: none

<!-- sha256:5031e9ddeb56fb6266013234759ddc474461e6bd0c8fc1260db01eb339dac444 -->
**2026-12-09T17:20:42.631Z** | @qa | _Agent Trail_

QA verdict: PASS; CAP/AC evidence: 10/10 ACs no release real (atalho Selecionar e escolher -> barra Copiar/Salvar/30 s/Video/Cancelar; Copiar/Salvar com clipboard, toast, editor e historico; 30 s e Video armados na regiao ajustada, nada gravado antes do Iniciar, MP4 400x300 6038 ms sem a espera; Esc/Cancelar/Alt+F4 sem arquivo; atalhos dos modos na regiao, corrida -> um armado; barra do print e Ctrl+Shift+3 ocioso inalterados; launcher ao reabrir; configuracoes e conflito) + vitest 160/160 + cargo quick_access_contract 29/29 + rules OK + Gate D PASS; production smoke: target/release/aioson-capture.exe via keybd_event + CDP, timeline em reviews/reports/qa-runtime-timeline-2026-12-09.log; blockers: none; nao bloqueante OBS-b9a0aa (Ctrl+Shift+1 do operador e consumido pelo Windows; o smoke do Dev com essa tecla fisica nao e reproduzivel)

## Revision Requests

_(vazio)_
