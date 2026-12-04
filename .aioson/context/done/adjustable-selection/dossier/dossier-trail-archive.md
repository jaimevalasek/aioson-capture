# Agent Trail archive — adjustable-selection

Older entries moved from dossier.md as it grew, verbatim, oldest first.

## Agent Trail

<!-- sha256:c5d5711f95c9dadad2ebf29d81871ce7d83a71e01db978f82f32ccb216149a4c -->
**2026-12-01T15:08:39.034Z** | @briefing | _Agent Trail_

Briefing criado: 7 temas, 7 riscos, 9 perguntas abertas; solution-options A-C (recomendada B)

<!-- sha256:4935a18754afe801ec58a06ee59db4e2fa74ef570c52336fa6e4ccb4b3c7cd4b -->
**2026-12-01T15:19:11.629Z** | @briefing | _Agent Trail_

Rodada 2: expansion-scout (experience map, buckets), corte das ferramentas de desenho no overlay (editor já tem), contratos de interação, lacuna de autoridade visual, OBS-6bda20

<!-- sha256:b82843ec865f260ad055ce1699c2ad873eb3733805b431ba55665b843c003745 -->
**2026-12-01T16:34:27.059Z** | @product | _Agent Trail_

PRD: .aioson/context/prd-adjustable-selection.md; resultado: região ajustável no modo print com Copiar (imagem+caminho) e Salvar (fluxo atual), aviso/fallback de área protegida; adiado: 30 s/Vídeo na barra (fase 2, F2), funções extras do Lightshot (F9); CAPs: hold, adjust, copy, save, protected; 21 ACs; MEDIUM

<!-- sha256:79f0bf9663b1a6336d3e5a742e18caaf0cf9e276d1fdd605719ce07ea93f4ce8 -->
**2026-12-01T16:41:07.526Z** | @sheldon | _Agent Trail_

PRD enriched in place; value delta: fallback de área protegida restaurado à F4 aceita (área preta + pixels GDI, não só janela declarada), aviso cobre WDA_EXCLUDEFROMCAPTURE, BR-09/AC-22 atalho repetido, mínimo físico; opportunity disposition: nenhuma expansão (escopo fechado pelo dono); prototype deviations: explícitas; remaining risks: preto silencioso para proteção não declarada sem pixels; caso real do dono não reproduzido

<!-- sha256:d297abe382c03138ca85bd0dda80074c9b18a7f9ea0316edcbf18090e4e3570f -->
**2026-12-01T17:25:14.797Z** | @planner | _Code Map_

Plan: .aioson/context/implementation-plan-adjustable-selection.md; production entry: src-tauri/target/release/aioson-capture.exe (corepack pnpm tauri build) → Ctrl+Shift+4 → shell::begin_selection → janela capture (src/capture-overlay.ts); vertical phases: 1 região ajustável + Salvar, 2 Copiar imagem+caminho + toast na janela recording, 3 mescla DXGI/GDI + aviso de proteção, 4 regressão + harness; execution: single

<!-- sha256:5697d0b67af4b13c2093084d3dc496350c4e7408244b7c51c616438136133c27 -->
**2026-12-01T17:28:34.588Z** | @dev | _Agent Trail_

Phase 1 preflight: CAP-hold/adjust/save, AC-01..07,10..13,15,18..22; write paths src/region-adjust.ts(+test), src/capture-overlay.ts(+test), src/styles/capture.css, src/native-bridge.ts, src-tauri/src/commands.rs, src-tauri/src/shell.rs; focused check npm run test -- region-adjust capture-overlay, then cargo test --lib shell::tests; smoke tauri build exe Ctrl+Shift+4 mark/adjust/Enter→editor, Esc no file.

<!-- sha256:15079c8f3e9c992115df02470afbcbcffa527aedac5081b669ce48246c970de3 -->
**2026-12-01T18:02:49.323Z** | @dev | _Agent Trail_

Phase 1 code complete (NOT yet verified on production exe): CAP-hold/adjust/save via src/region-adjust.ts(+test), src/capture-overlay.ts(+test), src/styles/capture.css, src/native-bridge.ts (setSelectionPinned), src-tauri/src/commands.rs (set_selection_pinned; save clears pin), src-tauri/src/shell.rs (selection_pinned flag, should_follow_cursor, reset on new epoch/cancel/retarget, registered command). Verification: npm run test -- region-adjust capture-overlay 73/73; cargo test --lib shell::tests 11/11; tsc + npm run build ok; rules:check RULES=OK. Pending: corepack pnpm tauri build was killed by the harness for low system memory; production smoke not run. Deviations: restore_selection_window no longer re-emits capture-context so a failed save keeps the marked region (AC-15); Copy button present but aria-disabled until Phase 2 per plan. Advisory: src/capture-overlay.ts at ~555 logic lines (>500 alert) - split decision pending with owner.

<!-- sha256:ab30db46453199035dc33e4c831d77c644819c343af27c1732973385ca31b190 -->
**2026-12-01T18:32:29.315Z** | @dev | _Agent Trail_

Phase 1 production smoke (owner, manual, src-tauri/target/release/aioson-capture.exe built by corepack pnpm tauri build): mark, move, resize, keyboard, Enter->editor, Esc, re-trigger, display handling and 30s/Video confirmed working. Expected gaps reported by owner: Copy/Ctrl+C disabled (Phase 2 by plan); AIOSON Play window comes out black in the frozen image while Lightshot (GDI) captures it = OBS-6bda20, owner's real case for AC-16 in Phase 3.

<!-- sha256:4459e23c7d0e28f57a1add8b890708b77e2658ef099f8c65694fd97448373255 -->
**2026-12-01T18:32:30.334Z** | @dev | _Agent Trail_

Phase 1 closed; next: phase 2. Decisions not on disk: Region kept in physical local px; save payload = regionSelectionFor(cssRectFromPhysical(region)) round-trips exactly. restore_selection_window no longer re-emits capture-context (would wipe region on failed save) - Phase 2 copy rollback relies on this. Copy button uses aria-disabled + COPY_AVAILABLE=false in region-adjust.ts; flip it in Phase 2. Owner real AC-16 case: AIOSON Play window black via DXGI, fine in Lightshot. capture-overlay.ts ~555 logic lines; owner not yet asked about split.

<!-- sha256:6b2336d8731c539208a0f2b5f22ab194767d7de561a67d788a2e5f80b038e704 -->
**2026-12-01T18:35:15.394Z** | @dev | _Agent Trail_

Phase 2 preflight: CAP-adjustable-selection-copy / AC-08, AC-09, AC-14; write paths src-tauri/Cargo.toml, clipboard.rs, commands.rs, shell.rs, tests/screenshot_contract.rs, src/native-bridge.ts, capture-overlay.ts(+test), region-adjust.ts, copied-toast.ts(+test), app.ts, styles/capture.css; focused check npm run test -- capture-overlay copied-toast region-adjust, then cargo test screenshot_contract and --lib commands::tests (sequential); smoke corepack pnpm tauri build -> Ctrl+C -> Copiado toast -> paste in PowerShell/Paint

<!-- sha256:21c2f968dccf69b792302057d96b3dfe8cc1241c3f121cdbb3d88a151c61c89d -->
**2026-12-01T18:59:19.985Z** | @dev | _Agent Trail_

Phase 2 implemented CAP-adjustable-selection-copy (AC-08, AC-09 automated part, AC-14) via src-tauri/Cargo.toml (DataExchange/Memory/Ole), clipboard.rs (copy_png_and_path: one OpenClipboard session with CF_DIB + registered PNG + CF_UNICODETEXT; dib_from_rgba, clipboard_text_utf16), commands.rs (screenshot_target_for shared with Save, copy_region_capture, commit_copied_capture clipboard->history with PNG removal on failure), shell.rs (complete_copy Selecting->Idle, finish_copied_selection restores editor like cancel, show_copied_toast on recording window resized 400x148 and shown without activation, hidden after 4.5s unless a new selection took over; begin_selection hides a lingering toast; HUD paths reset to 620x92), src/native-bridge.ts, models.ts (CopiedCapture), region-adjust.ts (Copy enabled), capture-overlay.ts (commitRegionSelection for Save/Copy, button + Ctrl+C), copied-toast.ts, app.ts, styles/capture.css. Verification: npm run test 232/232; cargo screenshot_contract 17/17, commands::tests 8/8, shell::tests 11/11; tsc ok. Production smoke on release exe (corepack pnpm tauri build): Ctrl+Space -> drag on display 2 -> Ctrl+C => clipboard has DeviceIndependentBitmap+PNG+UnicodeText, text = quoted D:\Prints\Capturas\capture-...png, image 400x250, PNG on disk, history item screenshot with 24h retention, editor restored (was open), toast 'Copiado' + path + hints visible above region, not foreground, absent from a GDI screen grab, hidden after 6s. Real failure path seen: region over AIOSON Play (protected) -> bar shows protection reason, region kept, no PNG. Pending manual: paste in PowerShell, Windows Terminal, Paint, Claude Code CLI, web chat, Slack (QA, PRD open question 2). Deviations: toast lasts 4.5s (prototype) instead of plan ~3s; overlay Copy tests are pure-function (no DOM lib in repo).

<!-- sha256:bde0b3f5cc9db3e341e9fa57782d4b21d0f40fbcc81435f531eaea490681b386 -->
**2026-12-01T18:59:21.768Z** | @dev | _Agent Trail_

Phase 2 closed; next: phase 3. Decisions not on disk: Recording window is resized per surface: toast 400x148 logical, HUDs reset to 620x92 in place_recording_window. Toast shown via raw ShowWindow(SW_SHOWNOACTIVATE) on main thread THEN window.show() so tao's VISIBLE flag stays in sync (raw-only show makes later hide() a no-op). Toast auto-hide is a backend thread keyed on selection_epoch + Idle/Review phase. This machine: screenshot hotkey is Ctrl+Space, captures in D:\Prints\Capturas, primary display fully covered by AIOSON Play which DXGI returns black -> smoke on display 2 (x>=1920) until phase 3. Synthetic smoke scripts with UIA readout in session scratchpad only. Toast duration 4.5s follows prototype over plan's ~3s.

<!-- sha256:2d5f7c60c6df207790c9b09ebb2783076031a36ae41ef88b03cf73252b7b26d4 -->
**2026-12-01T19:09:04.429Z** | @dev | _Agent Trail_

Phase 3 preflight (recorded after edits began): CAP-adjustable-selection-protected / AC-16, AC-17, RULE-06; write paths src-tauri/src/capture/protection.rs (new), capture/mod.rs, capture/windows_dxgi.rs, shell.rs, Cargo.toml (+Win32_Graphics_Dwm feature), tests/screenshot_contract.rs, tests/trust_contract.rs, src/models.ts, src/region-adjust.ts, src/capture-overlay.ts(+test), src/styles/capture.css, scripts/protected-window-surface.ps1 (new); focused check cargo test screenshot_contract+trust_contract then npm run test -- capture-overlay region-adjust; smoke corepack pnpm tauri build -> Ctrl+Space over protected-window-surface.ps1 (Monitor/Exclude) and over AIOSON Play on display 1; latency hotkey->overlay before/after.
