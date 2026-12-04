---
feature_slug: adjustable-selection
schema_version: "1.2"
created_by: dossier-init
created_at: 2026-12-01T15:08:39.028Z
status: active
classification: SMALL
last_updated_by: dossier-init
last_updated_at: 2026-12-01T15:08:39.028Z
---
## Why


Quem captura uma região para colar numa LLM ou num chat raramente acerta a borda no primeiro arraste. Hoje um arraste impreciso vira, na hora, um PNG no histórico e no editor. Para corrigir, o operador recorta no editor ou cancela e seleciona de novo. Cada captura imprecisa custa um ciclo extra, e o histórico ganha PNGs descartáveis.

O fluxo também obriga a passar pelo editor. Quem só quer copiar a região para colar em outro lugar abre o editor e clica em copiar, quando poderia fazer tudo na própria seleção.

Há ainda uma lacuna de confiabilidade: em certas áreas que o Windows protege, o AIOSON Capture não entrega o conteúdo e o Lightshot entrega. O dono volta à ferramenta antiga justamente nesses casos.

## What


Depois que o mouse é solto, a seleção não captura. Ela fica **ajustável** sobre a imagem congelada, ao estilo Lightshot, e uma **barra de ações** ancorada a ela decide o que acontece:

1. **Ajustar:** arrastar o interior move a seleção. Alças nos cantos e nas bordas redimensionam. O tamanho em pixels acompanha o ajuste. O teclado também move e redimensiona (as teclas exatas ficam para o Product).
2. **Copiar:** grava o PNG e põe no clipboard, ao mesmo tempo, a imagem e o caminho absoluto (decisão D2). O terminal da LLM cola o caminho e o navegador ou chat cola a imagem. Não abre o editor.
3. **Salvar (ícone de disquete):** faz o que o fluxo atual faz ao soltar o mouse. Grava o PNG e abre o editor, com histórico e retenção iguais aos de hoje.
4. **Cancelar / Esc:** fecha sem arquivo.
5. **Captura de áreas protegidas:** investigar por que o conteúdo protegido sai preto ou bloqueado e se um caminho de captura alternativo o entrega. A hipótese inicial está em `## Risks`.

Pela D1, a seleção ajustável é a base comum. A `select-then-choose` será reaberta depois para que a mesma barra ofereça 30 s e Vídeo ao lado de Copiar e Salvar. O formato dessa convergência está em `solution-options.md` (opções A–C). Nada ali está aprovado.

## Code Map

```yaml
files: []
modules: []
patterns: []
```

## Rules & Design-Docs aplicáveis

_(vazio — populado a partir da Phase 2)_

## Agent Trail

_(vazio — populado a partir da Phase 2)_

_(13 older Agent Trail entries, 2026-12-01 to 2026-12-01, are in [dossier-trail-archive.md](dossier-trail-archive.md); phases they name: 1, 2, 3. Read it for an earlier phase's evidence, verdict or decision.)_

<!-- sha256:2993cf467ee92f7f274aa807b22275a328da8afaef44027e43a843fbdd1d9795 -->
**2026-12-01T19:21:32.157Z** | @dev | _Agent Trail_

Phase 3 implemented CAP-adjustable-selection-protected (AC-16, AC-17, RULE-06) via src-tauri/src/capture/protection.rs (pure merge_black_pixels with 32px tiles, tile counts as recovered at >=1/4 pixels swapped; blocked_regions = declared windows minus >=50% recovered coverage; Windows enumeration EnumWindows + GetWindowDisplayAffinity != WDA_NONE, skipping own process, invisible/iconic/cloaked, and windows fully inside an opaque window above), capture/mod.rs (capture_frame_with_notes), windows_dxgi.rs (capture_region_with_recovery: GDI capture + merge whenever the DXGI frame has black pixels; GDI error only fatal for an all-black frame; ProtectedContentMaskedOut no longer aborts), shell.rs (CaptureSelectionContext.capture_notes from capture_backdrop, also on retarget), models.ts (CaptureNotes), region-adjust.ts (warning tone, captureNote slot below error), capture-overlay.ts (protectedAreaNote by intersection), styles/capture.css (warning/info tones), scripts/protected-window-surface.ps1, Cargo.toml (+Win32_Graphics_Dwm feature). Verification: cargo screenshot_contract 25/25 + trust_contract 4/4 + --lib 88/88; npm run test 238/238; tsc ok; clippy clean on new code; rules:check RULES=OK. Production smoke on release exe (corepack pnpm tauri build), Ctrl+Space, UIA readout: WDA_MONITOR window on display 2 -> warning shown before action, Copiar/Salvar enabled, PNG black at window; WDA_EXCLUDEFROMCAPTURE -> same warning, PNG shows video behind; region away from window -> no note; black non-protected window (terminal-like) -> no note, PNG black; minimized protected window -> no note. Owner real case (AIOSON Play on display 1) -> frozen image + Ctrl+C PNG now have content (Phases 1-2: error/black), but no info note: the merge recovered no qualifying block there, so the fix came from no longer aborting on ProtectedContentMaskedOut; the info note (AC-16 bar text) is proven only by tests, QA records limitation. Latency hotkey->overlay (scratchpad probe, 15 samples; plan's verify-runtime benchmark is stale: Ctrl+Shift+4 + pre-Phase-1 drag->editor flow): display 2 p50 81->125 ms, p95 171->159 ms; display 1 p50 63->109 ms (before: no frozen image produced there). Deviations: Win32_Graphics_Dwm feature; warning text follows AC-17 ('preta ou mostrando o que está atrás') over prototype 'vai sair preta'; recovered note text says 'Parte da região' (not 'janela protegida') since merge is not tied to a declared window; trust_contract test changed from 'masked content errors' to 'masked content goes through merge' per F4; protectedAreaNote placed in capture-overlay.ts per plan (file now ~600 logic lines). Residual risk: undeclared DRM content with no GDI pixels comes out black silently (previously an explicit error). Smoke PNGs left in D:\Prints\Capturas (24h retention).

<!-- sha256:aa3620ac7850a3c78e709d75c73adb6c7f685ba06ebb505330c9f7e20baaa428 -->
**2026-12-01T19:21:40.534Z** | @dev | _Agent Trail_

Phase 3 closed; next: phase 4. Decisions not on disk: Smoke on this machine: launching test WinForms via Start-Process -WindowStyle Minimized minimizes the form itself; restore it with ShowWindow(SW_RESTORE) before capturing. Scratchpad probes (overlay-latency.ps1, protected-smoke.ps1 with UIA note/button readout) are session-only. verify-runtime.ps1 benchmark scenario is stale for the adjustable flow (needs Ctrl+Space and no drag->editor) - Phase 4 regression should not rely on it as-is. AIOSON Play on display 1 now captures fine without GDI merge; the info note was never seen live. OBS-6bda20 is addressed by Phase 3 code; leave its dismissal to QA after verification.

<!-- sha256:cd7575d7d85629fb68d843882257d28aae6b52deff13bbb779a07b9b8329be34 -->
**2026-12-01T19:33:43.269Z** | @dev | _Agent Trail_

Phase 4 preflight: CAP-adjustable-selection-hold regression AC-01..22; write paths .aioson/plans/adjustable-selection/harness-contract.json, scripts/verify-runtime.ps1 (adjustable scenario + -StartBinary), src/quick-launcher.ts(+test) and src-tauri/src/shell.rs (AC-02 seams), src/capture-overlay.test.ts (AC-20); focused check npm run test then cargo test (full, sequential); smoke harness:check RG-build tauri build -> RG-boot resident -> RG-smoke adjustable on release exe.

<!-- sha256:9fae69f89ca30dc1d62e8b4b4b7e0e58b64f8840a80792eb8c5b91a4af502b08 -->
**2026-12-01T19:53:56.413Z** | @dev | _Agent Trail_

Phase 4 implemented CAP-adjustable-selection-hold regression + runtime contract via .aioson/plans/adjustable-selection/harness-contract.json (C1 npm run test, C2 cargo test, RG-build corepack pnpm tauri build, RG-migrate n/a with reason, RG-boot verify-runtime resident -StartBinary, RG-smoke verify-runtime adjustable -StartBinary), scripts/verify-runtime.ps1 (adjustable scenario: configured screenshot hotkey from settings snapshot, release keeps region with Copiar/Salvar/Cancelar enabled and no PNG/item, Esc no file, Ctrl+C PNG+CF_DIB+quoted path+history item with PNG size == dragged physical size, Enter saves+item+editor; -StartBinary launches/pins the release exe; generic IsHotkeyOccupied/SendChord), AC-02 seams src/quick-launcher.ts beginLauncherMode(+test) and shell.rs tray_capture_mode(+test), AC-20 CSS reduced-motion test in src/capture-overlay.test.ts. REGRESSION FOUND AND FIXED: adjustable path ignored pointerup coordinates (pre-feature code used them), so a release arriving with the last move lost the final drag segment (smoke: 576x324 for a 640x360 drag, deterministic); fix src/capture-overlay.ts regionAfterDrag + endRegionDrag(releasePoint) applied on pointerup (pointercancel keeps last move). Verification: npm run test 245/245 (approx; full suite green), cargo test all green (lib 89), tsc ok, rules:check RULES=OK, ac:test-audit 22/22 PASS, harness:check 5/5 (RG-build 166s). Production smoke: release exe from cold start, Ctrl+Space on display 1, copy and save 640x360 after fix (3/3). Deviations: plan listed only the contract file; verify-runtime.ps1 extended because the existing scenarios were stale for the adjustable flow; RG-smoke subsumes the plan's 'verify-runtime -Scenario screenshot' (same Test-CaptureFile check on the copied PNG). Renamed 2 pre-existing pt-BR test titles in quick-launcher.test.ts (rules HIGH). Manual for QA: AC-02 launcher/tray live, AC-06 at 150%, AC-09 paste per target, AC-11 two displays, AC-16 owner case, AC-20 visual, AC-21 30s/Video live (recording hotkey here is Ctrl+Shift+3), AC-22.

<!-- sha256:3c88956a8b0ca9d10be2c01a671e0ae84b11a389173f2969be2ae088d51bf824 -->
**2026-12-01T20:03:21.870Z** | @dev | _Agent Trail_

Phase 4 closed; next: QA. Decisions not on disk: Smoke on this machine: screenshot hotkey Ctrl+Space, recording Ctrl+Shift+3 (read from settings/hotkeys snapshot); verify-runtime adjustable drives display 1 at 100%. workflow:next --complete=dev re-runs harness:check incl. tauri build, so stop aioson-capture.exe first or the exe is locked. Validator flagged: RG-smoke does not exercise move/handles/arrows/double-click live, and 'Enter opens editor' passes trivially if the editor was already open - QA covers both manually. ac:test-audit oracle-admission warning at shell.rs tray tooltip test belongs to subscriber-gate-autostart AC wording, not this feature.

<!-- sha256:f1bafb5073f0b2997addf4713b73572cf0cbcd168a949b5e16600a62b21385ad -->
**2026-12-02T03:11:43.864Z** | @qa | _Agent Trail_

QA FAIL após reprodução independente do AC-16: 576 pixels restaurados sem retângulo de aviso. 149 testes focados existentes passaram. Pacote de correção e verificações nativas pendentes em .aioson/context/qa-report-adjustable-selection.md.

<!-- sha256:7c9b18af9f1bb976156a877dd87b69a8320d0910b79950b494bc5132233d21d0 -->
**2026-12-02T03:12:57.766Z** | @dev | _Agent Trail_

Preflight da correção QA AC-16: preservar metadados de recuperação de uma área válida na borda dos blocos. Escopo: src-tauri/src/capture/protection.rs e src-tauri/tests/screenshot_contract.rs. Verificação: screenshot_contract e smoke no executável release com a área que aciona o caminho alternativo.

<!-- sha256:30917fd974edf4a3444bf145e37473fef3e633d07fe558599c9f267499039bd8 -->
**2026-12-02T03:17:41.332Z** | @dev | _Agent Trail_

Correção AC-16 aplicada em protection.rs e screenshot_contract.rs. Os retângulos agora refletem os limites dos pixels recuperados e preservam regiões válidas que cruzam blocos. Regressão falhou antes e passou depois, cobrindo 12 × 12 e 24 × 24. Suítes: Rust 207 aprovados (4 ignorados por padrão), Vitest 245 aprovados. Validação do binário release e aviso na janela pendentes. A instância de teste do operador segue aberta.

<!-- sha256:935c71fd86b7bb2bd82bdbfd08a157d135f8673cb9a8e7505f2c8145e1129f4a -->
**2026-12-02T03:18:20.508Z** | @dev | _Agent Trail_

Teste nativo de DXGI executado diretamente no desktop interativo e aprovado, sem salvar imagem ou enviar entrada. O smoke resident confirmou uma única instância do release anterior. O novo release ainda precisa de rebuild e verificação da barra após liberar a instância em uso.

<!-- sha256:3a3b9d111d4f1d93011f4c7624239cd7af85cbda89c928a56411174d8b727e17 -->
**2026-12-02T03:57:30.891Z** | @dev | _Agent Trail_

Release 0.4.0 validado no executável NSIS x64. Smoke normal: Ctrl+Space, região mantida, Esc sem artefato, Ctrl+C com PNG e clipboard, Enter com PNG e histórico. Reprodução AC-16 validou aviso GDI e PNG 24x24 RGB 200,10,90 no executável real. AC-17 mostra aviso com WDA_MONITOR e EXCLUDEFROMCAPTURE quando a janela está à frente. Escala real 150% mediu régua/PNG 180x140 e janela retornada a 100%.

<!-- sha256:dbee2f515d99162c428a8bf17f11f53538fdc322c20269c71697ff204a393c88 -->
**2026-12-02T04:04:37.612Z** | @dev | _Agent Trail_

A validação nativa encontrou AC-07: WebView2 entrega dblclick ao overlay após pointer capture. O manipulador agora delega na superfície, confirma a posição no conteúdo da seleção e ignora alças. O smoke padrão verifica duplo clique do mouse, PNG válido e novo item. Testes focados de região e overlay: 88 aprovados.

<!-- sha256:0d11b69639250996ae06eefe30f1163fddad8613c60fcf5e7dbfd771c7d23995 -->
**2026-12-02T04:16:21.967Z** | @qa | _Agent Trail_

QA PASS no release 0.4.0: 22 critérios, dupla captura nativa com aviso GDI e PNG correto, ambos modos de proteção, colagem em PowerShell/Windows Terminal/Paint, escalas reais 100/150, recuperação de falhas e duplo clique validado pelo smoke final.

## Revision Requests

_(vazio — populado a partir da Phase 2)_
