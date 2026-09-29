---
feature: video-recording
status: approved
source_prd: .aioson/context/prd-video-recording.md
source_briefing: none
sheldon_review: required
prototype: null
prototype_status: none
prototype_feature: null
---

# Implementation Plan — video-recording

## Objective

Nos três modos, o operador escolhe a região sobre o conteúdo real do monitor e recebe exatamente a área arrastada. Em Gravar vídeo e Gravar 30 s, a gravação só começa quando ele aciona o atalho do modo, o Enter ou Iniciar.

## Repository evidence

- Production entry point: app Tauri 2 (`src-tauri/src/shell.rs::run`). Atalhos globais e menu da bandeja chamam `shell::begin_selection`; o launcher (`src/quick-launcher.ts`) e a barra principal (`src/chrome.ts`) chamam `beginRegionCapture`/`beginRecording`/`beginVideoRecording`. O overlay `capture` (`src/capture-overlay.ts`) confirma a região: screenshot vai a `complete_region_capture` e editor; vídeo e sequência vão a `arm_recording`, painel armado (`src/armed-overlay.ts`, janela `recording`) e `start_armed_recording`/`commands::spawn_start_armed`. Dev: `npm run tauri dev` (exige Vite em `http://127.0.0.1:1420`); smoke no build de release, que embute `dist`.
- Estado de partida: o commit `aaeff15` iniciava a gravação no `pointerup` e usava overlay transparente. A árvore de trabalho já contém o início armado e a seleção sobre imagem congelada, entregues por @dev em 2026-09-26 a pedido direto do dono, e a pausa entregue em 2026-09-23. Nada disso está commitado. Este plano fecha as lacunas que a revisão do Sheldon acrescentou (AC-17, AC-24 a AC-28) e produz a evidência pelo caminho de produção que o QA de 2026-09-23 apontou como ausente.
- Existing patterns to reuse:
  - `CaptureCoordinator`, com fases `Selecting`/`Armed`/`Recording` e `StartDecision::FocusExisting` em `src-tauri/src/shell.rs`.
  - `RuntimeState::take_armed`, que impede início duplo.
  - `shell::capture_backdrop` + `commands::read_capture_backdrop`, com `id` que descarta imagem de seleção anterior.
  - `shell::place_capture_window` + `client_offset`.
  - `capture::geometry::crop_rgba` e `capture::capture_frame`.
  - `src-tauri/src/region_frame.rs`: quatro faixas Win32 com `WDA_EXCLUDEFROMCAPTURE` e clique passante.
  - `physicalRectFromCss`/`cssToPhysicalScale` e `backdropMatches` em `src/capture-overlay.ts`.
  - `mountRecordingSurface` em `src/app.ts`, que alterna painel armado, HUD de sequência e HUD de vídeo na mesma janela.
  - `video::frame::even_region`.
  - `SequenceSession::new(..., now_ms())`, criado só em `commands::start_sequence`.
  - A limpeza `abandon`/`teardown` de `commands::start_video`.
- Framework/package versions inspected: `src-tauri/Cargo.toml` declara `tauri` 2.11.5 e o crate `windows` já usado pela moldura e pela captura. `package.json` declara `@tauri-apps/api` 2.11.1 e `vitest` 4.1.10. Nenhuma dependência nova.
- Test runner: `npm run test` (Vitest, confirmado por `aioson detect:test-runner .`) e `cargo test --manifest-path src-tauri/Cargo.toml`. QA reutiliza os mesmos comandos. A prova nativa de vídeo usa o probe `#[ignore]` de `src-tauri/tests/native_video_probe.rs`.
- Limites desta máquina (dev-state, 2026-09-26):
  - As janelas do app têm `set_content_protected(true)` e não aparecem em captura de tela; a inspeção visual é por CDP (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`).
  - O antivírus bloqueia input sintético, então atalho global e gestos de mouse reais são smoke de operador.
  - Os monitores são 1920×1080 e 2560×1080, sem 4K.
  - A tela preta não se reproduz aqui.
- Product authority: PRD aprovado, com Sheldon PASS vinculado ao hash (`aioson review:status`). Não há briefing nem protótipo; o protótipo de `aioson-capture` continua excluído. Interpretação registrada: em AC-video-recording-25, "a janela de 30 s" é o modo Gravar 30 s. O tempo (`started_at_ms`) e o limite de 30 quadros de `src-tauri/src/capture/sequence.rs` contam a partir do Iniciar; nenhum limite muda.

## Engineering Controls

| Concern | Evidence / trigger | Planned control | Verification | Recovery |
|---|---|---|---|---|
| Concorrência do início armado | `shell::run` chama `commands::spawn_start_armed` pelo atalho enquanto o painel pode chamar `start_armed_recording`; `start_armed` usa `take_armed` e devolve a região armada em caso de falha | Manter uma única reserva: só quem tomou `armed` inicia; um segundo pedido recebe `recording_not_armed`, que o painel não mostra como falha. Toda saída de erro de `start_video`/`start_sequence` antes do primeiro quadro volta a `Armed`, reapresenta moldura verde e painel, e remove arquivo reservado e item de catálogo (`forget_video`). Só `teardown`, com worker vivo, encerra a região | `cargo test --manifest-path src-tauri/Cargo.toml --test quick_access_contract`; `npm run test -- src/armed-overlay.test.ts`; smoke de operador: atalho e Iniciar quase juntos criam um único item no histórico | Falha de início devolve o estado armado; Cancelar libera. Nada persiste em disco nem no catálogo |
| Foco e reentrada com região armada | `begin_selection` devolve `FocusExisting(Armed)`, e `show_launcher` e o menu da bandeja chamam `focus_active`, que mostra a janela `recording` | Cobrir por teste as entradas de BR-video-recording-21: atalho de outro modo, launcher e bandeja trazem o painel armado para a frente, sem nova seleção e sem desarmar. Alt+F4 (`CloseRequested` com `Armed`) cancela como Esc | `cargo test --manifest-path src-tauri/Cargo.toml --test quick_access_contract`; smoke de operador do atalho de screenshot, do launcher e da bandeja com a região armada | Sem estado persistente; Esc ou Cancelar sempre volta a `Idle` pela `shell::cancel_selection` |
| Fidelidade geométrica | Bug medido em 2026-09-26: área cliente em (8, 1), corrigido por `shadow(false)` e `client_offset`. A escala do webview pode atrasar na troca de monitor. `even_region` descarta 1 px em dimensão ímpar | Preservar `place_capture_window` e o mapeamento por `cssToPhysicalScale`. Testar o recorte do screenshot a partir do fundo congelado (`crop_rgba` com origem local) em monitor de origem negativa e escala ≠ 1. Garantir que o vídeo perde no máximo 1 px à direita ou embaixo e nunca desloca a origem | `cargo test --manifest-path src-tauri/Cargo.toml`; `npm run test -- src/capture-overlay.test.ts`; smoke no release pelos dois monitores: janela = área cliente = display (CDP), PNG e MP4 de uma região com bordas reconhecíveis comparados ao arrastado | Reverter o delta de posicionamento restaura o overlay anterior; nenhum dado persistido muda |
| Memória e latência da imagem congelada | `capture_backdrop` guarda o display inteiro em RGBA (≈33 MB em 3840×2160) em `RuntimeState`, e `read_capture_backdrop` o transfere por IPC binário | Liberar a imagem ao armar, cancelar, concluir o screenshot e trocar de display, como `set_backdrop(None)` já faz; nunca manter duas imagens vivas. Medir o tempo entre o atalho e o fundo pintado no maior monitor disponível; se passar de 1 s, reduzir cópias no caminho existente, sem nova dependência | `npm run test -- src/capture-overlay.test.ts` (descarte de resposta atrasada); smoke no release com carimbo de tempo por CDP no 2560×1080 e registro do valor. 3840×2160 fica como risco declarado ao QA se não houver monitor 4K | A falha em obter a imagem cai no fundo transparente (BR-video-recording-22) sem bloquear a seleção |
| Caminho sem imagem | `capture_backdrop` devolve `None` em falha de `capture_frame` ou dimensão divergente; a janela `capture` continua `transparent(true)` e o canvas fica `hidden`; `materialize_region_capture` volta a `capture_and_store` | Cobrir por teste que, sem imagem, o overlay abre, o arraste funciona e o screenshot é capturado ao confirmar | `npm run test -- src/capture-overlay.test.ts`; `cargo test --manifest-path src-tauri/Cargo.toml` para o ramo sem imagem de `materialize_region_capture` | Nada persiste; o caminho é o mesmo de antes de D5 |
| Captura sem a UI do app | RULE-video-recording-07/16; `region_frame` usa `WDA_EXCLUDEFROMCAPTURE`; `show_video_surfaces` esconde HUD e moldura quando a exclusão falha; a sequência usa `set_recording_chrome_visible` na sondagem | Preservar. O estado armado pode mostrar moldura e painel mesmo sem exclusão, porque nada é gravado. Ao iniciar, vale o tratamento atual de cada modo | `cargo test --manifest-path src-tauri/Cargo.toml` (testes de `region_frame`); smoke: MP4 e PNGs gravados com moldura e painel na tela não os contêm | Reverter a moldura nativa volta ao overlay; nenhum formato muda |
| Tamanho de arquivo | `src-tauri/src/shell.rs` (1814 linhas) e `src-tauri/src/commands.rs` (2293 linhas) já passam do limite de `.aioson/design-docs/file-size.md` | Nenhuma refatoração nesta feature. As correções de lacuna entram como poucas linhas nos pontos existentes; lógica nova com mais de ~30 linhas vai para `src-tauri/src/region_frame.rs` (moldura) ou para `src/armed-overlay.ts` (painel), não para `shell.rs`/`commands.rs` | Revisão do diff pelo QA | Não aplicável |
| Regressão da pausa e do vídeo | A pausa (AC-20 a AC-23) e o ciclo de vídeo (AC-01 a AC-19) estão na árvore de trabalho sem evidência de produção completa (QA FAIL de 2026-09-23). O início armado muda a porta de entrada de `start_video` | Não alterar `session.rs`, `encoder.rs`, `audio.rs`, biblioteca nem HUD de vídeo. Provar que o vídeo iniciado a partir do estado armado mantém pausa, áudio, parcial e histórico | `cargo test --manifest-path src-tauri/Cargo.toml --test video_contract`; `npm run test -- src/video-overlay.test.ts`; probe nativo; smoke de produção da Fase 2 | Reverter o delta de D4 restaura o início anterior; pausa e catálogo não mudam de formato |

## Implementation Delta

| CAP | Action | Existing evidence | Exact paths | Required change |
|---|---|---|---|---|
| CAP-video-recording-selection | modify | `begin_selection` captura a imagem antes de mudar o foco; `place_capture_window` + `client_offset` alinham a janela; `cycle_selection_display` e `spawn_display_follow` trocam de monitor; `read_capture_backdrop` e `materialize_region_capture` recortam o PNG da imagem; o overlay pinta o canvas e mapeia CSS para pixels físicos | src-tauri/src/shell.rs, src-tauri/src/commands.rs, src/capture-overlay.ts, src/capture-overlay.test.ts, src/models.ts, src/native-bridge.ts, src/styles/capture.css | Preservar o delta de D5. Acrescentar testes do caminho sem imagem, do recorte local com origem negativa e escala ≠ 1, e da troca de monitor sem imagem anterior. Corrigir o que esses testes ou o smoke revelarem; medir a latência da imagem |
| CAP-video-recording-selection | reuse | `crop_rgba`, `capture_frame`, `store_frame` e a captura DXGI já entregam o recorte e o PNG | src-tauri/src/capture/geometry.rs, src-tauri/src/capture/mod.rs, src-tauri/src/capture/windows_dxgi.rs | Sem mudança |
| CAP-video-recording-armed-start | modify | `CaptureCoordinator::arm_recording`/`return_to_armed`, atalhos que armam, iniciam e param, `show_armed_surfaces`, `cancel_selection` e `CloseRequested` em `shell.rs`; `arm_recording`, `start_armed`, `spawn_start_armed`, `start_sequence` e `start_video` em `commands.rs`; moldura em `region_frame.rs`; painel em `armed-overlay.ts`; montagem em `app.ts`; `finishSelection` chama `armRecording` | src-tauri/src/shell.rs, src-tauri/src/commands.rs, src-tauri/src/region_frame.rs, src-tauri/src/lib.rs, src/armed-overlay.ts, src/armed-overlay.test.ts, src/app.ts, src/capture-overlay.ts, src/models.ts, src/native-bridge.ts, src/styles/capture.css, src-tauri/tests/quick_access_contract.rs | Preservar o delta de D4. Cobrir por teste: foco do painel com outra entrada (BR-21), Alt+F4 armado, falha de início sem arquivo nem item de catálogo, sequência com `started_at_ms` no Iniciar, troca verde→vermelho da moldura. Corrigir o que falhar; texto e acessibilidade do painel conforme AC-24 |
| CAP-video-recording-armed-start | reuse | O HUD de sequência continua o mesmo depois do início | src/recording-overlay.ts, src-tauri/src/capture/sequence.rs | Sem mudança |
| CAP-video-recording-session | reuse | Três modos no launcher e na barra principal; `session::run` grava sem teto a 20 quadros/s | src/quick-launcher.ts, src/chrome.ts, src-tauri/src/video/session.rs | Sem mudança; regressão pela entrada armada |
| CAP-video-recording-audio | reuse | `AudioCapture`/`AudioControl` mixam sistema e microfone e preservam o mudo | src-tauri/src/video/audio.rs | Sem mudança |
| CAP-video-recording-artifact | reuse | fMP4 H.264, `even_region`, resultado e tela de pronto | src-tauri/src/video/encoder.rs, src-tauri/src/video/frame.rs, src/video-ready.ts | Sem mudança; AC-17 com ajuste de no máximo 1 px verificado no smoke |
| CAP-video-recording-hud | reuse | `videoHudMarkup` com relógio, disco, fontes, Pausar, Parar e Cancelar | src/video-overlay.ts, src/video-overlay.test.ts | Sem mudança |
| CAP-video-recording-library | reuse | `CatalogKind::Video`, retenção, pôster e player do sistema | src-tauri/src/assets/catalog.rs, src-tauri/src/assets/lifecycle.rs, src/history.ts | Sem mudança |
| CAP-video-recording-pause | reuse | Comandos de pausa e retomada, relógio ativo e reabertura do WASAPI na árvore de trabalho | src-tauri/src/video/mod.rs, src-tauri/tests/video_contract.rs, src-tauri/tests/native_video_probe.rs | Sem mudança; regressão pelo vídeo iniciado a partir do estado armado |

## Capability Delivery Plan

| CAP | Phase | Files | Verification |
|---|---|---|---|
| CAP-video-recording-selection | 1 | src-tauri/src/shell.rs, src-tauri/src/commands.rs, src/capture-overlay.ts, src/capture-overlay.test.ts, src/models.ts, src/native-bridge.ts, src/styles/capture.css, src-tauri/src/capture/geometry.rs, src-tauri/src/capture/mod.rs, src-tauri/src/capture/windows_dxgi.rs | `npm run test -- src/capture-overlay.test.ts`; `cargo test --manifest-path src-tauri/Cargo.toml`; smoke no release com dois monitores |
| CAP-video-recording-armed-start | 2 | src-tauri/src/shell.rs, src-tauri/src/commands.rs, src-tauri/src/region_frame.rs, src-tauri/src/lib.rs, src/armed-overlay.ts, src/armed-overlay.test.ts, src/app.ts, src/capture-overlay.ts, src/models.ts, src/native-bridge.ts, src/styles/capture.css, src-tauri/tests/quick_access_contract.rs, src/recording-overlay.ts, src-tauri/src/capture/sequence.rs | `cargo test --manifest-path src-tauri/Cargo.toml --test quick_access_contract`; `npm run test -- src/armed-overlay.test.ts`; smoke no release + smoke de operador do atalho |
| CAP-video-recording-session | 2 | src/quick-launcher.ts, src/chrome.ts, src-tauri/src/video/session.rs | `npm run test`; smoke: Gravar vídeo pelo launcher e pela barra principal até o MP4 |
| CAP-video-recording-audio | 2 | src-tauri/src/video/audio.rs | `cargo test --manifest-path src-tauri/Cargo.toml --test video_contract`; smoke com som do sistema e narração |
| CAP-video-recording-artifact | 2 | src-tauri/src/video/encoder.rs, src-tauri/src/video/frame.rs, src/video-ready.ts | `cargo test --manifest-path src-tauri/Cargo.toml --test video_contract`; abrir o MP4 no player e conferir o estado pronto |
| CAP-video-recording-hud | 2 | src/video-overlay.ts, src/video-overlay.test.ts | `npm run test -- src/video-overlay.test.ts`; smoke do HUD depois do início armado |
| CAP-video-recording-library | 2 | src-tauri/src/assets/catalog.rs, src-tauri/src/assets/lifecycle.rs, src/history.ts | `cargo test --manifest-path src-tauri/Cargo.toml --test asset_lifecycle_contract`; histórico após reinício |
| CAP-video-recording-pause | 2 | src-tauri/src/video/mod.rs, src-tauri/tests/video_contract.rs, src-tauri/tests/native_video_probe.rs | `cargo test --manifest-path src-tauri/Cargo.toml --test video_contract`; probe nativo; smoke de pausa pelo HUD real |

## Phase 1 — Seleção sobre o conteúdo real e área exata nos três modos

- CAP/AC: CAP-video-recording-selection (AC-video-recording-27, AC-video-recording-28), com AC-video-recording-17 no recorte de vídeo.
- User-visible outcome: pelo atalho, launcher, barra principal ou bandeja, a seleção de qualquer modo abre sobre a imagem do monitor sob o cursor, cobrindo exatamente esse monitor. Tab ou o cursor levam a seleção ao outro monitor com a imagem dele. O PNG é o recorte exato do que foi arrastado, com os menus e tooltips abertos no instante do atalho.
- Implementation:
  1. Preservar o fluxo `begin_selection` → `capture_backdrop` → `capture-context` → `read_capture_backdrop` → canvas.
  2. Acrescentar ao teste de overlay:
     - o caminho sem imagem: canvas oculto, arraste e confirmação funcionam;
     - a troca de monitor que descarta a imagem anterior antes de pintar a nova.
  3. Acrescentar teste do recorte local de `materialize_region_capture` com origem negativa e escala ≠ 1, e do ramo sem imagem que volta a `capture_and_store`.
  4. Medir no release o tempo entre o atalho e o fundo pintado.
  5. Corrigir apenas o que os testes ou o smoke contrariarem.
- Create/modify/reuse/retire:
  - Create: nenhum.
  - Modify: src-tauri/src/shell.rs, src-tauri/src/commands.rs, src/capture-overlay.ts, src/capture-overlay.test.ts, src/models.ts, src/native-bridge.ts, src/styles/capture.css.
  - Reuse: src-tauri/src/capture/geometry.rs, src-tauri/src/capture/mod.rs, src-tauri/src/capture/windows_dxgi.rs.
  - Retire: nenhum.
- Verification:
  - Testes: `npm run test -- src/capture-overlay.test.ts`; `cargo test --manifest-path src-tauri/Cargo.toml`; `npm run build`; `npm run tauri -- build`.
  - Pelo executável de release, com CDP, nos dois monitores:
    - abrir a seleção nos três modos, inclusive depois de uma gravação;
    - conferir janela = área cliente = display;
    - conferir que o fundo pintado pertence à seleção corrente;
    - trocar de monitor por Tab;
    - registrar o tempo até o fundo;
    - capturar um PNG de região com bordas reconhecíveis e comparar com o arrastado.
- Done when: AC-video-recording-27 e AC-video-recording-28 passam pelos testes e pelo release nos dois monitores. O caminho sem imagem está coberto por teste. A latência medida está registrada. A observação num monitor e driver onde a tela preta aparecia fica nomeada como pendência do dono ou do QA.

## Phase 2 — Início armado em Gravar vídeo e Gravar 30 s, com o ciclo completo do vídeo

- CAP/AC:
  - CAP-video-recording-armed-start (AC-video-recording-02, AC-video-recording-24, AC-video-recording-25, AC-video-recording-26).
  - Regressão: CAP-video-recording-session (AC-video-recording-01, AC-video-recording-03, AC-video-recording-13, AC-video-recording-14, AC-video-recording-15), CAP-video-recording-audio (AC-video-recording-04, AC-video-recording-05), CAP-video-recording-artifact (AC-video-recording-06, AC-video-recording-07, AC-video-recording-08, AC-video-recording-16, AC-video-recording-17), CAP-video-recording-hud (AC-video-recording-09, AC-video-recording-10, AC-video-recording-18), CAP-video-recording-library (AC-video-recording-11, AC-video-recording-12, AC-video-recording-19), CAP-video-recording-pause (AC-video-recording-20, AC-video-recording-21, AC-video-recording-22, AC-video-recording-23).
- User-visible outcome:
  - Soltar o mouse em Gravar vídeo ou Gravar 30 s marca a região com uma moldura verde fina. O painel diz em texto o modo, o tamanho, Iniciar, Cancelar e o atalho; nada grava e a tela continua clicável.
  - O atalho do modo (com foco em qualquer app), o Enter ou Iniciar começam a gravação: a moldura fica vermelha e o painel vira o HUD. O mesmo atalho depois para.
  - Uma falha ao iniciar mantém a região armada, mostra o motivo e não deixa arquivo. Esc, Cancelar ou Alt+F4 desarmam sem arquivo.
  - Com a região armada, o atalho de outro modo, o launcher ou a bandeja trazem o painel para a frente.
  - O vídeo iniciado assim mantém áudio, pausa, parcial, estado pronto e histórico.
- Implementation:
  1. Preservar o delta de D4.
  2. Acrescentar a `src-tauri/tests/quick_access_contract.rs`:
     - reentrada com região armada devolve `FocusExisting(Armed)` sem desarmar;
     - falha de início volta a `Armed` e Cancelar vai a `Idle`;
     - `take_armed` único sob dois pedidos.
  3. Cobrir por teste Rust ou do painel:
     - falha de início que remove o item reservado do catálogo e o arquivo;
     - `start_sequence` como único ponto que cria `SequenceSession` (tempo contado do Iniciar);
     - `FrameTone` armado ≠ gravando.
  4. Em `src/armed-overlay.test.ts`, cobrir foco em Iniciar, nomes acessíveis, estado "Iniciando…" e motivo visível da falha sem anunciar sucesso.
  5. Corrigir o que falhar, sem tocar sessão, encoder, áudio, biblioteca ou HUD de vídeo.
- Create/modify/reuse/retire:
  - Create: nenhum.
  - Modify: src-tauri/src/shell.rs, src-tauri/src/commands.rs, src-tauri/src/region_frame.rs, src-tauri/src/lib.rs, src/armed-overlay.ts, src/armed-overlay.test.ts, src/app.ts, src/capture-overlay.ts, src/models.ts, src/native-bridge.ts, src/styles/capture.css, src-tauri/tests/quick_access_contract.rs.
  - Reuse: src/recording-overlay.ts, src-tauri/src/capture/sequence.rs, src/quick-launcher.ts, src/chrome.ts, src-tauri/src/video/session.rs, src-tauri/src/video/audio.rs, src-tauri/src/video/encoder.rs, src-tauri/src/video/frame.rs, src/video-ready.ts, src/video-overlay.ts, src/video-overlay.test.ts, src-tauri/src/assets/catalog.rs, src-tauri/src/assets/lifecycle.rs, src/history.ts, src-tauri/src/video/mod.rs, src-tauri/tests/video_contract.rs, src-tauri/tests/native_video_probe.rs.
  - Retire: nenhum.
- Verification:
  - Testes e builds:
    - `cargo test --manifest-path src-tauri/Cargo.toml --test quick_access_contract`
    - `npm run test -- src/armed-overlay.test.ts`
    - `cargo test --manifest-path src-tauri/Cargo.toml --test video_contract`
    - `cargo test --manifest-path src-tauri/Cargo.toml --test asset_lifecycle_contract`
    - `npm run test`
    - `cargo test --manifest-path src-tauri/Cargo.toml`
    - `npm run build`
    - `npm run tauri -- build`
    - `git diff --check`
  - Probe nativo: `cargo test --manifest-path src-tauri/Cargo.toml --test native_video_probe native_video_probe_records_the_real_desktop_through_the_session -- --ignored --nocapture`.
  - Pelo executável de release, com CDP:
    - armar vídeo e sequência, esperar alguns segundos e conferir que não há sessão, arquivo nem item;
    - iniciar por Iniciar e por Enter;
    - conferir que a duração do MP4 exclui a espera armada e que o primeiro PNG da sequência é posterior ao Iniciar;
    - pausar, continuar e parar;
    - Cancelar e Esc a partir do estado armado;
    - comparar a área do MP4 com a arrastada.
  - Smoke de operador (o dono, porque o input sintético é bloqueado nesta máquina):
    - atalho global de vídeo e de sequência com foco em outro app;
    - atalho, launcher e bandeja com a região armada;
    - moldura verde que fica vermelha, vista na tela;
    - Alt+F4 no painel;
    - leitor de tela no painel;
    - reprodução com som no WhatsApp e no Telegram;
    - 10 min sob carga.
- Done when:
  - AC-video-recording-02 e AC-video-recording-24 a AC-video-recording-26 passam nos testes e no release, com o atalho global confirmado pelo operador.
  - Nenhum caminho de falha de início deixa arquivo ou item de histórico.
  - A suíte completa (`npm run test` e `cargo test`) está verde.
  - O vídeo iniciado a partir do estado armado reproduz AC-video-recording-01 a AC-video-recording-23 pelo caminho real.
  - O que só o operador pode observar está listado com resultado ou como pendência explícita para o QA.
