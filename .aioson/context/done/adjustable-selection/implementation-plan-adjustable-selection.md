---
feature: adjustable-selection
status: approved
plan_contract: 2
source_briefing: .aioson/briefings/adjustable-selection/briefings.md
sheldon_review: required
prototype: .aioson/briefings/adjustable-selection/prototype.html
prototype_status: current
prototype_feature: adjustable-selection
execution: single
runtime_contract: required
source_prd: .aioson/context/prd-adjustable-selection.md
source_prd_sha256: 0c3997edbf54cf18ebdfde7b761a8c7caf7fa98b6837aa7bf6560d84a1bee838
---

# Implementation Plan — adjustable-selection

## Objective

No modo print, soltar o mouse marca uma região ajustável sobre a imagem congelada. A partir dela, Salvar segue o fluxo atual até o editor e Copiar põe imagem e caminho no clipboard com a confirmação "Copiado". Nas áreas que o primeiro caminho de captura entrega pretas, o caminho alternativo é usado quando entrega pixels, e há aviso para janelas declaradas protegidas que continuam sem pixels.

## Repository evidence

- **Entrada de produção:** o app Tauri construído com `corepack pnpm tauri build` (`src-tauri/tauri.conf.json`: `beforeBuildCommand: corepack pnpm build`, `frontendDist: ../dist`). Sobe o executável `src-tauri/target/release/aioson-capture.exe`.
  - O atalho `screenshot` (`Ctrl+Shift+4`), o launcher (`src-tauri/src/shell.rs:642`) e a bandeja (`src-tauri/src/shell.rs:940`) chamam `shell::begin_selection(app, CaptureMode::Screenshot)`.
  - O overlay é a janela `capture` (`src/app.ts` → `mountCaptureOverlay`).
- **Padrões reutilizados:**
  - `src/capture-overlay.ts` (estado da seleção, `physicalRectFromCss`, `cssToPhysicalScale`, `regionSelectionFor`, pintura da imagem congelada);
  - `src-tauri/src/commands.rs::complete_region_capture` / `materialize_region_capture` / `record_screenshot`;
  - `src-tauri/src/shell.rs::restore_selection_window`, `cancel_selection`, `CaptureCoordinator`, `spawn_display_follow`, `position_recording_hud`;
  - `src-tauri/src/clipboard.rs::quote_absolute_path` e `decode_png_for_clipboard`;
  - `src-tauri/src/capture/windows_dxgi.rs` e `windows_gdi.rs` (caminhos DXGI e GDI);
  - `src/app.ts::mountRecordingSurface` (painéis da janela `recording`, que tem `set_content_protected(true)`);
  - `src/styles/capture.css` e os tokens de `src/styles/tokens.css`.
- **Test runner:** `npm run test` (Vitest 4, `--maxWorkers=1`, detectado por `aioson detect:test-runner`). No Rust: `cargo test --manifest-path src-tauri/Cargo.toml`. O build já é limitado a `jobs = 1` em `.cargo/config.toml`.
- **Máquina com pouca memória:** os comandos npm e cargo de cada verificação rodam **em sequência, nunca ao mesmo tempo**. Ao iterar, prefira o filtro de arquivo/módulo.
- **Protótipo vinculante:** `.aioson/briefings/adjustable-selection/prototype.html` (manifest aprovado). Interações e estados obrigatórios em `prototype-manifest.md` (`## Core interactions`, `## Runtime matrix`).

## Engineering Controls

| Concern | Evidence / trigger | Planned control | Verification | Recovery |
|---|---|---|---|---|
| concurrency | `src-tauri/src/shell.rs::spawn_display_follow` troca o display da seleção quando o cursor cruza de monitor em `CoordinatorPhase::Selecting`. Com a região marcada isso descartaria o ajuste e violaria RULE-adjustable-selection-03 | A Fase 1 acrescenta um flag "região marcada" no `RuntimeState`, ligado pelo overlay ao entrar no ajuste e desligado ao sair. O seguidor ignora o cursor enquanto o flag está ativo; o Tab (`cycle_capture_display`) continua trocando e descarta a região | teste do seguidor/flag em `src-tauri/src/shell.rs` (`cargo test --manifest-path src-tauri/Cargo.toml --lib shell::tests`) + smoke com dois monitores | reverter o flag; o seguidor volta ao comportamento atual |
| compatibility | `src/capture-overlay.ts` atende os três modos; 30 s e Vídeo armam a região no `pointerup` (`bridge.armRecording`) | O ajuste e a barra só existem para `context.mode === "screenshot"`; o caminho de `recording`/`video` permanece byte a byte no mesmo fluxo | testes de modo em `src/capture-overlay.test.ts` (AC-adjustable-selection-21) | nenhuma; mudança aditiva por modo |
| data/recovery | Copiar grava o PNG antes de escrever no clipboard; `copy_asset_image` já usa `catalog::persist_then_external` | `copy_region_capture` só registra o item depois de o clipboard aceitar. Em falha do clipboard, remove o PNG e chama `restore_selection_window` (RULE-adjustable-selection-05) | teste da ordem commit/rollback em `src-tauri/src/commands.rs` (`cargo test ... --lib commands::tests`) | o arquivo removido não deixa item; o histórico fica intacto |
| performance | A imagem congelada (`shell.rs::capture_backdrop`) hoje captura só pelo DXGI e cai para o GDI apenas com o quadro inteiro preto | A Fase 3 faz uma captura GDI da mesma região só quando o quadro DXGI tem pixels pretos, e a mescla vale apenas para esses pixels | `scripts/verify-runtime.ps1 -Scenario screenshot` antes e depois da Fase 3, registrando a latência no QA | desligar a mescla mantendo o fallback atual de quadro inteiro |
| dependency | O clipboard com imagem e texto numa só operação não existe em `tauri-plugin-clipboard-manager` (`clipboard.rs` escreve um formato por vez); o crate `windows 0.62.2` já está no projeto | Acrescentar só as features `Win32_System_DataExchange`, `Win32_System_Memory` e `Win32_System_Ole` em `src-tauri/Cargo.toml`; nenhum crate novo | `cargo build --manifest-path src-tauri/Cargo.toml` + teste de formatos em `src-tauri/tests/screenshot_contract.rs` | remover as features e voltar a escrever um formato |
| accessibility | Contrato do protótipo: foco visível, nome acessível e `prefers-reduced-motion` (AC-adjustable-selection-19, AC-adjustable-selection-20) | Botões reais com `aria-label`/`title` com o atalho, toolbar com `role="toolbar"`, transições sob `@media (prefers-reduced-motion: reduce)` em `src/styles/capture.css` | testes de DOM em `src/capture-overlay.test.ts` + inspeção visual no app construído | não aplicável: só marcação e CSS, sem estado persistente; reverter o CSS |
| privacy | O toast "Copiado" mostra um caminho local e não pode aparecer numa captura | O painel usa a janela `recording`, que já tem `set_content_protected(true)` (`shell.rs`) | smoke: capturar a tela com o toast visível e conferir que ele não aparece no PNG | não aplicável: nenhuma persistência nova; a janela já é protegida |

## Implementation Delta

| CAP | Action | Existing evidence | Exact paths | Required change |
|---|---|---|---|---|
| CAP-adjustable-selection-hold | create | Não há módulo de geometria de ajuste; `src/capture-overlay.ts` já tem 411 linhas e só `rectFromPoints`/clamp | src/region-adjust.ts | Funções puras: mover, redimensionar por alça, empurrar por tecla, limitar ao display, mínimo físico e posição da barra e da etiqueta |
| CAP-adjustable-selection-hold | create | Os testes de geometria atuais ficam em `src/capture-overlay.test.ts` (`describe("free drag selection")`), sem cobertura de ajuste | src/region-adjust.test.ts | Testes das funções puras (AC-04, AC-05, AC-06, AC-12, AC-13) |
| CAP-adjustable-selection-hold | modify | `finishSelection` chama `completeRegionCapture` no `pointerup` do modo screenshot; `overlayReleaseStatus` diz "Solte o mouse para abrir o editor." | src/capture-overlay.ts | Modo screenshot: estado `adjusting` com alças, etiqueta física, barra, teclado, clique fora ignorado, status sem imagem congelada; os modos de gravação ficam como estão |
| CAP-adjustable-selection-hold | modify | Testes existentes do overlay em `describe("release behaviour")` | src/capture-overlay.test.ts | Atualizar a expectativa do texto de soltar; testes de não gravar ao soltar, Esc, clique fora, Tab e modos de gravação |
| CAP-adjustable-selection-hold | modify | `.capture-selection` tem só dois cantos decorativos | src/styles/capture.css | Alças, etiqueta, barra, notas e entrada sob `prefers-reduced-motion`, com os tokens existentes |
| CAP-adjustable-selection-hold | modify | O bridge expõe `completeRegionCapture`, `cancelRegionCapture` e `cycleCaptureDisplay` | src/native-bridge.ts | `setSelectionPinned(pinned)` |
| CAP-adjustable-selection-hold | modify | `cancel_region_capture` e `cycle_capture_display` são comandos finos sobre o `shell` | src-tauri/src/commands.rs | Comando `set_selection_pinned` |
| CAP-adjustable-selection-hold | modify | `RuntimeState` + `spawn_display_follow` + registro dos comandos em `invoke_handler` (`shell.rs:702`) | src-tauri/src/shell.rs | Flag de região marcada, seguidor que o respeita, limpeza do flag em cancel/complete/retarget, registro do comando e testes |
| CAP-adjustable-selection-adjust | modify | O overlay já converte CSS → físico (`physicalRectFromCss`) e compara o mínimo em CSS (`src/capture-overlay.ts:275`) | src/capture-overlay.ts | Ajuste por mouse e teclado ligado ao `region-adjust`, com mínimo e etiqueta em pixels físicos |
| CAP-adjustable-selection-adjust | create | `physicalRectFromCss` e `cssToPhysicalScale` existem em `src/capture-overlay.ts` | src/region-adjust.ts | A geometria de ajuste consome as conversões existentes, sem duplicá-las |
| CAP-adjustable-selection-adjust | create | Testes de mapeamento DPI existentes em `src/capture-overlay.test.ts` (`describe("selection mapped by the real overlay size")`) | src/region-adjust.test.ts | Casos de 100 % e 150 % para etiqueta = PNG |
| CAP-adjustable-selection-save | modify | `complete_region_capture` recorta da imagem congelada, registra e abre o editor; em erro, `restore_selection_window` | src-tauri/src/commands.rs | Mesmo contrato, chamado com a região final ajustada; limpa o flag de região marcada |
| CAP-adjustable-selection-save | modify | `finishSelection` dispara Salvar no `pointerup` | src/capture-overlay.ts | Salvar por disquete, Enter, Ctrl+S e duplo clique; estado "Gravando PNG local…"; em erro mantém a região |
| CAP-adjustable-selection-save | modify | `src/capture-overlay.test.ts` cobre hoje o texto de soltar e a confirmação sem imagem congelada | src/capture-overlay.test.ts | Testes de Salvar (atalhos, carregamento, erro mantém a região) |
| CAP-adjustable-selection-copy | modify | `clipboard.rs` tem `copy_path` (texto) e `copy_png` (imagem) separados | src-tauri/src/clipboard.rs | `copy_png_and_path`: uma sessão do clipboard com DIB, formato "PNG" registrado e `CF_UNICODETEXT` com o caminho entre aspas |
| CAP-adjustable-selection-copy | modify | Features `windows` atuais sem DataExchange | src-tauri/Cargo.toml | Features `Win32_System_DataExchange`, `Win32_System_Memory`, `Win32_System_Ole` |
| CAP-adjustable-selection-copy | modify | `complete_region_capture` valida e materializa | src-tauri/src/commands.rs | Comando `copy_region_capture`: mesma validação e materialização, clipboard antes do registro, rollback em falha, fechamento sem editor e toast |
| CAP-adjustable-selection-copy | modify | O coordenador tem `complete_review` (Selecting → Review) | src-tauri/src/shell.rs | `CaptureCoordinator::complete_copy` (Selecting → Idle), `show_copied_toast` posicionado pela lógica de `position_recording_hud`, registro do comando e restauração do editor como no cancelamento |
| CAP-adjustable-selection-copy | modify | O bridge tem `copyAssetImage`/`copyAssetPath` do editor | src/native-bridge.ts | `copyRegionCapture(selection)` e `onCaptureCopied(handler)` |
| CAP-adjustable-selection-copy | modify | O overlay só tem as ações Esc/Tab/Enter/setas (`src/capture-overlay.ts`, keydown) | src/capture-overlay.ts | Botão Copiar e Ctrl+C; erro do clipboard na barra |
| CAP-adjustable-selection-copy | modify | `src/capture-overlay.test.ts` não cobre nenhuma ação de cópia | src/capture-overlay.test.ts | Testes de Copiar (fecha, erro mantém a região) |
| CAP-adjustable-selection-copy | create | A janela `recording` só tem painéis de armado, sequência e vídeo | src/copied-toast.ts | Painel temporário "Copiado" com o caminho, que some sozinho em ~3 s |
| CAP-adjustable-selection-copy | create | Os painéis da janela `recording` são testados em `src/recording-overlay.test.ts` e `src/armed-overlay.test.ts`; não há teste de confirmação de cópia | src/copied-toast.test.ts | Testes do painel (texto, caminho, sumir) |
| CAP-adjustable-selection-copy | modify | `mountRecordingSurface` alterna os painéis | src/app.ts | Painel `copied` montado e exibido no evento `capture-copied` |
| CAP-adjustable-selection-copy | modify | `.surface--recording` e os HUDs são estilizados em `src/styles/capture.css` | src/styles/capture.css | Estilo do painel "Copiado" |
| CAP-adjustable-selection-copy | modify | `screenshot_contract.rs` já testa `quote_absolute_path` | src-tauri/tests/screenshot_contract.rs | Teste da conversão PNG → DIB e do texto do caminho |
| CAP-adjustable-selection-protected | create | Não há detecção de proteção nem mescla parcial; `windows_dxgi.rs::frame_contains_desktop_pixels` só olha o quadro inteiro | src-tauri/src/capture/protection.rs | Mescla de pixels pretos com o GDI e retângulos recuperados (puro); janelas visíveis com `GetWindowDisplayAffinity != WDA_NONE` (Windows) e retângulos bloqueados |
| CAP-adjustable-selection-protected | modify | `capture_frame` / `capture_frame_with_backend` | src-tauri/src/capture/mod.rs | `pub mod protection;` e `capture_frame_with_notes` |
| CAP-adjustable-selection-protected | modify | `WindowsDxgiBackend::capture_region` | src-tauri/src/capture/windows_dxgi.rs | Aplicar a mescla parcial com o GDI quando o quadro tem pixels pretos (vale também para a captura ao vivo) |
| CAP-adjustable-selection-protected | reuse | `WindowsGdiBackend::capture_region` (`BitBlt` + `CAPTUREBLT`) | src-tauri/src/capture/windows_gdi.rs | Fonte do caminho alternativo |
| CAP-adjustable-selection-protected | modify | `capture_backdrop` e `CaptureSelectionContext` (`shell.rs:64`) | src-tauri/src/shell.rs | Notas de captura (`recovered`, `blocked`) no contexto da seleção |
| CAP-adjustable-selection-protected | modify | `CaptureSelectionContext` em TS | src/models.ts | Tipo `CaptureNotes` e o campo opcional no contexto |
| CAP-adjustable-selection-protected | modify | O overlay só mostra status e erro genéricos (`setStatus` em `src/capture-overlay.ts`) | src/capture-overlay.ts | Nota informativa (recuperado) e aviso (bloqueado) na barra quando a região os intersecta |
| CAP-adjustable-selection-protected | modify | `src/capture-overlay.test.ts` não cobre notas de captura | src/capture-overlay.test.ts | Testes das notas por interseção |
| CAP-adjustable-selection-protected | modify | `src-tauri/tests/screenshot_contract.rs` testa recorte e rotação com `RgbaFrame` sintético (`crop_preserves_exact_pixel_order`) | src-tauri/tests/screenshot_contract.rs | Testes da mescla com quadros sintéticos (preto igual nos dois caminhos fica preto) |
| CAP-adjustable-selection-protected | create | `scripts/visual-smoke-surface.ps1` cria uma janela WinForms de teste | scripts/protected-window-surface.ps1 | Janela de teste com `SetWindowDisplayAffinity` (`WDA_MONITOR` / `WDA_EXCLUDEFROMCAPTURE`) para o smoke do AC-17 |
| CAP-adjustable-selection-hold | create | Nenhum contrato de harness para a feature | .aioson/plans/adjustable-selection/harness-contract.json | Contrato de runtime RG-build/RG-migrate/RG-boot/RG-smoke |

## Capability Delivery Plan

| CAP | Phase | Files | Verification |
|---|---|---|---|
| CAP-adjustable-selection-hold | 1, 4 | src/region-adjust.ts, src/region-adjust.test.ts, src/capture-overlay.ts, src/capture-overlay.test.ts, src/styles/capture.css, src/native-bridge.ts, src-tauri/src/commands.rs, src-tauri/src/shell.rs, .aioson/plans/adjustable-selection/harness-contract.json | `npm run test -- region-adjust capture-overlay`, depois `cargo test --manifest-path src-tauri/Cargo.toml --lib shell::tests` + smoke no app construído |
| CAP-adjustable-selection-adjust | 1 | src/capture-overlay.ts, src/region-adjust.ts, src/region-adjust.test.ts | `npm run test -- region-adjust capture-overlay` + smoke em monitor de 150 % |
| CAP-adjustable-selection-save | 1 | src-tauri/src/commands.rs, src/capture-overlay.ts, src/capture-overlay.test.ts | `npm run test -- capture-overlay` + smoke Enter/disquete → editor |
| CAP-adjustable-selection-copy | 2 | src-tauri/src/clipboard.rs, src-tauri/Cargo.toml, src-tauri/src/commands.rs, src-tauri/src/shell.rs, src/native-bridge.ts, src/capture-overlay.ts, src/capture-overlay.test.ts, src/copied-toast.ts, src/copied-toast.test.ts, src/app.ts, src/styles/capture.css, src-tauri/tests/screenshot_contract.rs | `npm run test -- capture-overlay copied-toast`, depois `cargo test --manifest-path src-tauri/Cargo.toml --test screenshot_contract` e `--lib commands::tests` + smoke por destino |
| CAP-adjustable-selection-protected | 3 | src-tauri/src/capture/protection.rs, src-tauri/src/capture/mod.rs, src-tauri/src/capture/windows_dxgi.rs, src-tauri/src/capture/windows_gdi.rs, src-tauri/src/shell.rs, src/models.ts, src/capture-overlay.ts, src/capture-overlay.test.ts, src-tauri/tests/screenshot_contract.rs, scripts/protected-window-surface.ps1 | `cargo test --manifest-path src-tauri/Cargo.toml --test screenshot_contract`, depois `npm run test -- capture-overlay` + smoke com `scripts/protected-window-surface.ps1` |

## Phase 1 — Soltar o mouse marca uma região ajustável e Salvar abre o editor como hoje

- CAP/AC: CAP-adjustable-selection-hold, CAP-adjustable-selection-adjust, CAP-adjustable-selection-save / AC-adjustable-selection-01, AC-adjustable-selection-02, AC-adjustable-selection-03, AC-adjustable-selection-04, AC-adjustable-selection-05, AC-adjustable-selection-06, AC-adjustable-selection-07, AC-adjustable-selection-10, AC-adjustable-selection-11, AC-adjustable-selection-12, AC-adjustable-selection-13, AC-adjustable-selection-15, AC-adjustable-selection-18, AC-adjustable-selection-19, AC-adjustable-selection-20, AC-adjustable-selection-21, AC-adjustable-selection-22
- User-visible outcome: com `Ctrl+Shift+4` (ou launcher/bandeja), soltar o mouse deixa a região com 8 alças, a etiqueta física e a barra. O botão Copiar fica desabilitado até a Fase 2, com tooltip "Disponível em breve" (o protótipo é o alvo final). Ajustar por mouse e teclado, Salvar (disquete, Enter, Ctrl+S, duplo clique) abrindo o editor, Esc/Cancelar/Alt+F4 sem arquivo, clique fora ignorado, Tab troca de display e descarta, a região não pula de monitor com o cursor, e 30 s/Vídeo inalterados.
- Implementation:
  1. `src/region-adjust.ts` com a geometria pura em pixels físicos: mover, 8 alças sem largura negativa, setas 1/10 px, Ctrl+setas pela borda direita/inferior, limite do display, mínimo de 12 px físicos, posição da barra e da etiqueta dentro do display.
  2. `src/capture-overlay.ts`: no modo screenshot, o `pointerup` entra em `adjusting` e chama `setSelectionPinned(true)`, sem `completeRegionCapture`. O status troca "Solte o mouse para abrir o editor." pelo texto do protótipo; sem imagem congelada, o status avisa que o print sai no momento da ação. Salvar chama o `completeRegionCapture` existente com `regionSelectionFor` da região final, mostrando "Gravando PNG local…" com as ações desabilitadas; em erro, volta ao ajuste com a mensagem. A marcação e as classes seguem o protótipo (alças, `.ruler`, `role="toolbar"`, notas).
  3. `set_selection_pinned` em `src-tauri/src/commands.rs` + flag no `RuntimeState` (`src-tauri/src/shell.rs`). `spawn_display_follow` ignora o cursor com o flag ativo; `cancel_selection`, `complete_region_capture` e `retarget_selection` limpam o flag.
  4. CSS em `src/styles/capture.css` com os tokens existentes e `prefers-reduced-motion`.
- Create/modify/reuse/retire:
  - create: src/region-adjust.ts, src/region-adjust.test.ts
  - modify: src/capture-overlay.ts, src/capture-overlay.test.ts, src/styles/capture.css, src/native-bridge.ts, src-tauri/src/commands.rs, src-tauri/src/shell.rs
- Verification:
  - `npm run test -- region-adjust capture-overlay`; depois, em sequência, `cargo test --manifest-path src-tauri/Cargo.toml --lib shell::tests`;
  - `npm run build`;
  - `corepack pnpm tauri build` e smoke em `src-tauri/target/release/aioson-capture.exe`: marcar, ajustar com alças e teclado, Enter abre o editor com o PNG das dimensões da etiqueta (monitor de 150 %), Esc não cria arquivo, `Ctrl+Shift+4` de novo mantém a região, cursor no outro monitor não move a região, Tab troca e descarta, `Ctrl+Shift+5` arma como hoje.
- Runtime: no walkthrough: o overlay é uma janela WebView2 do Tauri sobre a imagem congelada do desktop, fora do alcance do `aioson browser:run`; o smoke é manual no executável construído por `corepack pnpm tauri build`, e o protótipo já tem walkthrough próprio em `.aioson/briefings/adjustable-selection/walkthrough.json`
- Done when: os testes passam e, no executável construído, soltar o mouse não cria PNG nem item, e Enter abre o editor com um PNG de exatamente o tamanho mostrado na etiqueta.

## Phase 2 — Copiar põe imagem e caminho no clipboard e confirma "Copiado"

- CAP/AC: CAP-adjustable-selection-copy / AC-adjustable-selection-08, AC-adjustable-selection-09, AC-adjustable-selection-14
- User-visible outcome: Copiar (botão ou Ctrl+C) fecha a seleção sem abrir o editor e cria o item no histórico. Um painel "Copiado" com o caminho aparece perto da região e some sozinho. Ctrl+V no PowerShell/Windows Terminal cola o caminho entre aspas; no Paint, cola a imagem. Se o clipboard recusar, a barra mostra o motivo e a região continua marcada, sem arquivo nem item.
- Implementation:
  1. Features `windows` em `src-tauri/Cargo.toml`.
  2. `clipboard::copy_png_and_path`: uma sessão `OpenClipboard`/`EmptyClipboard` escrevendo `CF_DIB` (a partir de `decode_png_for_clipboard`), o formato registrado "PNG" com os bytes do arquivo e `CF_UNICODETEXT` com `quote_absolute_path`. Fora do Windows, devolve o erro existente de indisponibilidade.
  3. `commands::copy_region_capture`, que reaproveita a validação de `complete_region_capture` extraída num helper comum, `materialize_region_capture` e `copy_png_and_path`. Em erro: remove o PNG, chama `restore_selection_window` e devolve o erro. Em sucesso: `record_screenshot`, `coordinator.complete_copy()`, limpa a seleção/imagem/flag, esconde `capture`, restaura o editor como `cancel_selection` faz e chama `shell::show_copied_toast`, que emite `capture-copied` para a janela `recording`, posicionada pela lógica de `position_recording_hud` e sem foco.
  4. Frontend: `copyRegionCapture` e `onCaptureCopied` no bridge; Copiar/Ctrl+C habilitados no overlay; `src/copied-toast.ts` montado em `mountRecordingSurface`.
- Create/modify/reuse/retire:
  - create: src/copied-toast.ts, src/copied-toast.test.ts
  - modify: src-tauri/Cargo.toml, src-tauri/src/clipboard.rs, src-tauri/src/commands.rs, src-tauri/src/shell.rs, src/native-bridge.ts, src/capture-overlay.ts, src/capture-overlay.test.ts, src/app.ts, src/styles/capture.css, src-tauri/tests/screenshot_contract.rs
- Verification:
  - `npm run test -- capture-overlay copied-toast`; depois, em sequência, `cargo test --manifest-path src-tauri/Cargo.toml --test screenshot_contract` e `cargo test --manifest-path src-tauri/Cargo.toml --lib commands::tests` (ordem clipboard → registro e rollback);
  - `corepack pnpm tauri build` e smoke no executável: Ctrl+C → painel "Copiado" → Ctrl+V no PowerShell e no Windows Terminal (caminho entre aspas) e no Paint (imagem); item novo no histórico; o editor não abre; o painel não aparece num print tirado enquanto está visível.
  - Registrar no QA o observado em Claude Code CLI, chat web e Slack (pergunta aberta 2 do PRD).
- Runtime: no walkthrough: o clipboard do Windows e a janela `recording` só existem no executável Tauri; o smoke é manual por destino, no build de `corepack pnpm tauri build`
- Done when: depois de Ctrl+C, o PowerShell cola o caminho entre aspas do PNG recém-criado, o Paint cola a mesma imagem, e uma falha simulada do clipboard (teste de comando) não deixa arquivo nem item.

## Phase 3 — Área protegida usa o caminho alternativo ou avisa

- CAP/AC: CAP-adjustable-selection-protected / AC-adjustable-selection-16, AC-adjustable-selection-17
- User-visible outcome:
  - Numa região com área que o DXGI entrega preta e o GDI entrega com pixels, o PNG traz os pixels e a barra informa o uso do caminho alternativo.
  - Numa janela declarada protegida sem pixels em nenhum caminho, a barra avisa antes da ação, com as ações habilitadas.
  - Conteúdo naturalmente preto não gera nota nem aviso.
- Implementation:
  1. `src-tauri/src/capture/protection.rs`:
     - função pura que mescla os pixels pretos do DXGI com os do GDI e devolve os retângulos recuperados (por blocos);
     - função pura que calcula os retângulos bloqueados (janelas declaradas menos as recuperadas);
     - no Windows, enumeração das janelas visíveis de topo no display com `GetWindowDisplayAffinity != WDA_NONE`.
  2. `windows_dxgi.rs::capture_region` aplica a mescla quando o quadro tem pixels pretos, o que também vale para a captura ao vivo sem imagem congelada.
  3. `capture::capture_frame_with_notes` em `mod.rs`; `shell::capture_backdrop` grava as notas no `CaptureSelectionContext`, e `models.ts` as espelha.
  4. O overlay mostra a nota ou o aviso quando a região final intersecta um retângulo, com os textos do protótipo (`#/protegida`).
  5. `scripts/protected-window-surface.ps1` abre uma janela de teste com `WDA_MONITOR` ou `WDA_EXCLUDEFROMCAPTURE`.
- Create/modify/reuse/retire:
  - create: src-tauri/src/capture/protection.rs, scripts/protected-window-surface.ps1
  - modify: src-tauri/src/capture/mod.rs, src-tauri/src/capture/windows_dxgi.rs, src-tauri/src/shell.rs, src/models.ts, src/capture-overlay.ts, src/capture-overlay.test.ts, src-tauri/tests/screenshot_contract.rs
  - reuse: src-tauri/src/capture/windows_gdi.rs
- Verification:
  - `cargo test --manifest-path src-tauri/Cargo.toml --test screenshot_contract` (mescla com quadros sintéticos: preto+pixels → pixels; preto+preto → preto; retângulos bloqueados); depois `npm run test -- capture-overlay` (nota e aviso por interseção);
  - `scripts/verify-runtime.ps1 -Scenario screenshot` antes e depois, para a latência do congelamento;
  - `corepack pnpm tauri build` e smoke com `scripts/protected-window-surface.ps1` nos dois modos: aviso visível, PNG sem o conteúdo da janela, ações habilitadas. Com o caso real do dono, quando houver, conferir o AC-adjustable-selection-16; sem ele, o QA registra a limitação.
- Runtime: no walkthrough: a proteção de captura é do compositor do Windows e só aparece no executável Tauri; o smoke usa `scripts/protected-window-surface.ps1` contra o build de `corepack pnpm tauri build`
- Done when: os testes da mescla passam e, com a janela de teste em `WDA_MONITOR`, a barra mostra o aviso antes de Salvar ou Copiar, enquanto uma região de terminal escuro não mostra aviso.

## Phase 4 — Integração no executável de produção, regressão e contrato de runtime

- CAP/AC: CAP-adjustable-selection-hold (regressão de todos os AC-adjustable-selection-01 a AC-adjustable-selection-22 no caminho de produção)
- User-visible outcome: o executável construído entrega o fluxo completo (marcar, ajustar, Copiar, Salvar, área protegida), e 30 s, Vídeo, editor e histórico continuam funcionando como antes.
- Implementation:
  1. DEV escreve `.aioson/plans/adjustable-selection/harness-contract.json` com:
     - RG-build: `npm run build`, depois `corepack pnpm tauri build`;
     - RG-migrate: não aplicável, sem migração; registrar o motivo;
     - RG-boot: iniciar `src-tauri/target/release/aioson-capture.exe` e `scripts/verify-runtime.ps1 -Scenario resident`;
     - RG-smoke: roteiro manual dos ACs desta feature + `scripts/verify-runtime.ps1 -Scenario screenshot`.
  2. Roda `aioson harness:check`.
  3. Corrige só regressões encontradas, nos arquivos das fases anteriores.
- Create/modify/reuse/retire:
  - create: .aioson/plans/adjustable-selection/harness-contract.json
  - modify (só se o smoke achar regressão): src/capture-overlay.ts, src-tauri/src/shell.rs, src-tauri/src/commands.rs
- Verification:
  - `npm run test` (suíte completa), depois `cargo test --manifest-path src-tauri/Cargo.toml` (suíte completa), depois `npm run build`, depois `corepack pnpm tauri build`, tudo em sequência;
  - `aioson harness:check . --feature=adjustable-selection`;
  - smoke de regressão no executável: `Ctrl+Shift+5` (30 s) e `Ctrl+Shift+6` (vídeo) armam e gravam como antes; o editor ainda copia caminho e imagem; o histórico lista os itens de Copiar e de Salvar.
- Runtime: no walkthrough: aplicativo desktop Tauri sem página servida; a verificação de runtime é o harness (RG-boot/RG-smoke) no executável de `corepack pnpm tauri build`
- Done when: as duas suítes passam, o `aioson harness:check` está limpo e o smoke no executável confirma os 22 ACs, com o AC-adjustable-selection-16 marcado como limitado ao teste automatizado se o caso real do dono não estiver disponível.
