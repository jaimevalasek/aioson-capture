---
feature_slug: aioson-capture
schema_version: "1.2"
created_by: dossier-init
created_at: 2026-08-09T03:12:48.095Z
status: active
classification: MEDIUM
last_updated_by: dossier-init
last_updated_at: 2026-08-09T03:12:48.095Z
bootstrap_hash: 8778535b7041
---
## Why

O AIOSON Capture é um aplicativo desktop local para Windows 11 que transforma o estado atual da tela ou uma sequência visual curta em imagens ordenadas e imediatamente referenciáveis por agentes executados no mesmo filesystem. Seu caminho central é **capturar → selecionar/anotar → copiar referências → colar no terminal**, sem conta, upload ou navegação manual por pastas.

O primeiro release deve parecer uma ferramenta nativa e discreta: permanece residente, aparece rapidamente por atalho, torna retenção e privacidade explícitas e oferece apenas o editor necessário para explicar um problema visual.

## What

_(não encontrado — preencher manualmente)_

## Code Map

```yaml
files: []
modules: []
patterns: []
```

## Rules & Design-Docs aplicáveis

_(populado via dossier:link-rule)_

## Agent Trail

- **2026-08-09T03:12:48.095Z** | @product | _prd_

<!-- sha256:b9ac2aa837d49c502ab71da0d2a53036b047228beb202b1cdd260902b8302ed1 -->
**2026-08-09T03:24:51.737Z** | @sheldon | _What_

PRD aprovado em lugar com 27/27 PROMs, 8 CAPs, 36 ACs e protótipo current 40/40. Correções fecharam multi-DPI sem cross-display, exclusão do overlay, cópia em lote atômica, lifecycle/persistência e estados de falha; Blur, modos extras, Sessions e Smart Frames permanecem deferred. Riscos restantes: spike da casca/API nativa, hardware de benchmark e distribuição Windows.

<!-- sha256:cc5b91f84ca5dcd1c0975d17539034cf848f2a57df26f7f8606fdcfa4db22c34 -->
**2026-08-09T03:58:07.544Z** | @planner | _Code Map_

Plan: .aioson/context/implementation-plan-aioson-capture.md; production entry: pnpm tauri dev -> src-tauri/src/main.rs + src/main.ts; reused boundaries: approved prototype/identity and root manifest identity; technical path: Tauri 2 + Vanilla TypeScript/Vite + Rust windows 0.62/DXGI + local atomic JSON/PNG; vertical phases: 1 screenshot-to-path, 2 sequence-to-selected-paths, 3 trusted editor/assets/NSIS release.

<!-- sha256:8e7f391822ec78640391bff108f147e5b16d02dc74ea939fe40dcafff39ebc7b -->
**2026-08-09T05:17:41.465Z** | @dev | _Agent Trail_

Phase 1 source slice implemented for CAP-QUICK and CAP-SCREENSHOT: resident Tauri shell, dedicated prewarmed launcher/editor/capture surfaces, single-instance/tray, transactional persisted hotkeys with rollback, four-direction region selection, DXGI crop, atomic PNG, visible 24h TTL/Keep, Copy Path/Image and Open Folder. Static evidence: TypeScript noEmit PASS; Vitest 3 files/15 tests PASS; rustfmt PASS; Cargo locked metadata PASS; tauri info PASS; Gate C PASS; prototype strict 40/40. Native cargo test/clippy, pnpm tauri dev, two-instance/tray/monitor/clipboard smoke and p95 runtime samples NOT RUN by explicit user constraint; Phase 1 is not complete and Phase 2 was not started.

<!-- sha256:b4c967331e6b858b260dadf1de457dabc8376121e47f14678f2483311a0c049d -->
**2026-08-09T22:11:49.261Z** | @dev | _Agent Trail_

Correction packet from real hands-on testing (not synthetic QA smoke): fixed CAP-AIOSON-CAPTURE-SCREENSHOT overlay-exclusion regression (capture window never got set_content_protected(true) in shell.rs::create_prewarmed_windows, so the racy hide()+48ms-sleep fallback intermittently baked the green selection rectangle into the PNG - confirmed via user screenshot); fixed CAP-AIOSON-CAPTURE-QUICK/SCREENSHOT mixed-DPI multi-monitor targeting (shell::display_under_cursor/position_launcher_under_cursor relied on tao's cursor_position()/monitor_from_point(), which has documented bugs on mixed-DPI multi-monitor Windows setups; replaced with direct Win32 GetCursorPos+MonitorFromPoint+GetMonitorInfoW+GetDpiForMonitor, cfg-gated to Windows with the previous tao logic kept as non-Windows fallback); improved CAP-AIOSON-CAPTURE-EDIT/ASSETS discoverability (Copy Image, Keep/Kept, Tentar salvar novamente had no inline explanation - added tooltips and persistent inline hints, plus fixed a real bug where a second failed retry-save silently dropped the retry affordance by using #report instead of #reportSave); relocated Settings from a buried tab inside History to a persistent top-right gear icon with a submenu (Atalhos globais / Armazenamento), shared across editor/review/history via editor.ts settingsMenuMarkup()/closeSettingsMenu(). Verification: cargo check + cargo clippy --all-targets -D warnings both clean; pnpm exec tsc --noEmit, pnpm exec vitest run (33/33), pnpm build all pass. Native smoke (rebuilt exe on the user's real dual FHD+4K monitor setup) still pending user retest; original bugs were caught by the user's own hands-on use of the installed app, not by the prior QA pass.

<!-- sha256:a989b36765c71929634c078a81f86155dc82b95402ec43317927ab7e8f811850 -->
**2026-08-09T23:10:13.682Z** | @dev | _Agent Trail_

Second correction pass on settings-menu, reproduced live via WebView2 CDP debugging since app windows are content-protected and invisible to normal screenshots. Fixed two real bugs: (1) base.css .button never honored [hidden] due to CSS specificity/origin (author display:inline-flex beat UA display:none), so retry-save button was always visible - predates this session. (2) editor.ts openHotkeysPanel focused the Launcher hotkey field before the async settings fetch resolved, so the field stayed blank - a regression from this session, fixed by deferring focus until after load. Verified end-to-end via CDP DOM clicks, no exceptions. tsc/vitest/build all green.

<!-- sha256:0d633c6ec3e86483888ef1117a6cc479a92029b0aa1a296e6c8b18e3b79ccd3e -->
**2026-08-09T23:19:06.267Z** | @dev | _Agent Trail_

Third fix in the settings-menu correction pass: .editor-inspector sidebar had no overflow set, so once the hotkeys panel grew (3 fields + new hint paragraphs added this session) it visually overflowed past the footer, hiding the Salvar atalhos button behind it - matches user report 'footer para cima, botao nem aparece'. Fixed with overflow-y:auto on .editor-inspector. Verified live via CDP: inspector scrollHeight 861 vs clientHeight 662 (confirmed real overflow), save button now fully visible and reachable via the existing scrollIntoView call. pnpm build green.

## Revision Requests

_(vazio)_
