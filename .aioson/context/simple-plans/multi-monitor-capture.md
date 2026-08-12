---
slug: multi-monitor-capture
status: done
owner: dev
created_at: 2026-08-12
updated_at: 2026-08-12
classification: MICRO
risk: low
source: direct-user-request
---

# Simple Plan — Captura em qualquer monitor

## Problema

Ao acionar screenshot ou gravação, o overlay de seleção abre **apenas no display sob o
cursor** (`begin_selection` → `display_under_cursor`, `shell.rs:766`) e fica preso nele:
para capturar outro monitor é preciso cancelar, mover o mouse e acionar de novo.

O backend **não** é a limitação: o DXGI localiza o output que contém a região em qualquer
monitor (`windows_dxgi.rs:222-277`). Só falta a UX do overlay alcançar os outros displays.

## Scope

Com múltiplos monitores, o overlay de seleção (screenshot e gravação) segue o cursor
entre displays e alterna via Tab, sem cancelar e reabrir. A seleção continua contida em
um display por vez (contrato do DXGI + DPI exato — mensagem já existente em
`capture-overlay.ts:64-66`).

## Context selected

- `context:select` executado (2026-08-12); relevantes: `output-brevity`,
  `simple-plan-lane`, `design-docs/file-size.md`.
- Padrão existente a seguir: lookup Win32 cru de cursor→monitor com DPI por monitor
  (`cursor_monitor_target`, `shell.rs:914-984`, comentário sobre mixed-DPI em 920-925);
  evento `capture-context` + `acceptContext` no overlay (`capture-overlay.ts:201-220`),
  que **já** reseta seleção/estado ao receber novo contexto — o retarget frontend é
  quase de graça.
- Prewarm do output DXGI por região: `prewarm_capture_target` (`shell.rs:614`,
  `windows_dxgi.rs:165`).

## Implementation intelligence

- **Refactor mínimo:** extrair `target_from_monitor(HMONITOR) -> CaptureTarget` de
  `cursor_monitor_target`; serve o lookup por cursor e a enumeração p/ Tab
  (`EnumDisplayMonitors`, mesmo racional Win32 do comentário em `shell.rs:922-925`;
  não usar tao/tauri para geometria de monitor em mixed-DPI).
- **Retarget central:** helper `retarget_selection(app, target)` em `shell.rs`:
  `set_position` + `set_size` da janela `capture`, `state.set_active_selection`,
  `emit("capture-context")`, re-prewarm. Métodos de janela do Tauri v2 podem ser
  chamados fora da main thread (fazem proxy).
- **Seguir o cursor:** thread de sondagem (~120 ms) iniciada em `begin_selection` e
  encerrada quando `coordinator.phase() != Selecting`; guarda de instância única
  (generation counter). Pular iteração quando: botão esquerdo pressionado
  (`GetAsyncKeyState(VK_LBUTTON)` — arraste em andamento), `capture_in_flight`, ou
  monitor sob o cursor == alvo atual. Só roda com 2+ monitores.
- **Tab:** comando novo `cycle_capture_display` (em `commands.rs`, registro no
  `generate_handler` de `shell.rs:432`): enumera monitores, escolhe o próximo após o
  `target.id` ativo, chama o mesmo `retarget_selection`. Frontend: keydown Tab →
  bridge; HUD passa a mostrar o nome do display ativo e "Tab troca de display".
- **Gravação:** retarget só existe na fase Selecting; `show_recording_surfaces` e a
  validação de display desconectado (`commands.rs:483`) permanecem intactas.
- Non-Windows: comando responde `capture_unavailable` (backend já é Windows-only).

## Done criteria

1. Com 2+ displays, mover o cursor para outro monitor (sem arraste ativo) move o
   overlay para lá; HUD mostra o nome do novo display; captura/gravação produzem os
   pixels daquele display com DPI e rotação corretos.
2. Tab alterna para o próximo display sem mover o mouse.
3. Durante um arraste o overlay não troca de display.
4. Com um único monitor, comportamento idêntico ao atual (sondagem nem inicia).
5. Esc continua cancelando de qualquer display.

## Useful options considered

- **Include now:** seguir o cursor + Tab + indicador de display no HUD; re-prewarm no
  retarget.
- **Defer:** overlays simultâneos em todos os displays (estilo ShareX, N janelas
  prewarmed com roteamento por label) — evolução natural se o follow-cursor não bastar;
  picker visual de monitores no launcher; seleção cruzando displays (exigiria costura
  de outputs DXGI e política de DPI misto — fora do contrato atual).
- **Escalate:** nenhum (sem superfície sensível).

## Out of scope

- Seleção atravessando a borda entre displays.
- Mudanças no pipeline de gravação/sequência.

## Expected files

- `src-tauri/src/shell.rs` — behavior (refactor target_from_monitor, retarget, sondagem)
- `src-tauri/src/commands.rs` — behavior (`cycle_capture_display`)
- `src/capture-overlay.ts` — behavior (Tab + HUD do display ativo)
- `src/native-bridge.ts` — behavior (binding do comando)
- `src/capture-overlay.test.ts` — support
- Testes inline em `shell.rs` — support

## Verification

```bash
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

Smoke com 2 displays (ideal FHD + 4K mixed-DPI): hotkey → mover cursor entre monitores
→ overlay segue → capturar; Tab alterna; gravar no segundo display; Esc cancela.

## Session state

Concluído. Smoke do operador em 2026-08-12: troca de monitor funcionando (cursor e
Tab). A piscada na troca é esperada — a janela fullscreen é reposicionada para um
display de DPI diferente e o WebView re-renderiza; eliminar exigiria o overlay
simultâneo por monitor que ficou em Defer.

## Verificação executada (2026-08-12)

- `npm test` → 87 passando (novos: hint do Tab só com 2+ displays; status ensina a
  troca de monitor).
- `cargo test` → todas as suítes passando (novos: ciclo do Tab na ordem visual com
  wrap; display único sem destino; alvo desconectado recai no primeiro; ordenação
  esquerda→direita, cima→baixo).
- `cargo clippy --all-targets -- -D warnings` → limpo.
- `npm run build` (tsc + vite) → limpo.
- Smoke com 2 displays pendente do operador (esta máquina de build não confirma o
  cenário físico).

## Notes

- `CaptureSelectionContext` ganhou `displayCount` (serde `default = 1` para
  compatibilidade); único construtor Rust era `begin_selection`.
- Seguidor de cursor: thread com geração (`selection_epoch` em `RuntimeState`) —
  nova seleção invalida o thread anterior; disparo por borda (só a *mudança* de
  display do cursor reposiciona), então a troca via Tab não é desfeita pela sondagem.
- Arraste protegido por `GetAsyncKeyState(VK_LBUTTON|VK_RBUTTON)` (botões físicos —
  cobre mouse com botões trocados); feature `Win32_UI_Input_KeyboardAndMouse`
  adicionada ao Cargo.toml.
- windows 0.62: `BOOL` mora em `windows::core`, não em `Win32::Foundation`
  (`TRUE`/`LPARAM`/`RECT` continuam na Foundation).
- `CaptureTarget` ganhou `PartialEq` (necessário para os asserts; inócuo).
- Fases pós-seleção intactas: o retarget exige `Selecting` e sem captura em voo;
  gravação/review encerram o seguidor no próximo tick.
