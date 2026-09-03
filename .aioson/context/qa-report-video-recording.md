---
feature: video-recording
verdict: fail
verified_at: 2026-09-03T01:00:17Z
production_entry: "src-tauri/target/debug/aioson-capture.exe (janela `launcher` → seleção de região → gravação); execução da janela real recusada nesta sessão — ver Production-path smoke"
---

# QA — video-recording

## Verdict e achados bloqueantes

**FAIL.** A entrega corresponde à **Fase 1 de 4** do plano aprovado. Três das cinco
capacidades obrigatórias não existem no repositório — não estão parciais, estão
ausentes — e sete critérios de aceite não têm nenhuma implementação por trás.

| # | Severidade | Achado |
|---|---|---|
| B1 | Critical | **CAP-video-recording-audio ausente.** `src-tauri/src/video/audio.rs` não existe. `session.rs:442-459` escreve **silêncio puro** na faixa de áudio até o relógio. Nenhum cliente WASAPI, nenhum microfone, nenhum áudio de sistema em todo `src-tauri/src/`. AC-04 e AC-05 sem entrega. Isso derruba PROM-video-recording-05 (demonstrar por WhatsApp/Telegram com narração), que é metade do objetivo declarado pelo dono. |
| B2 | Critical | **CAP-video-recording-library ausente.** `assets/catalog.rs:28` ainda declara exatamente `Screenshot` e `Sequence`. `lifecycle.rs`, `src/history.ts` e `src/viewer.ts` não têm uma única referência a vídeo. O `.mp4` **nunca entra no catálogo**: não aparece no histórico, não é filtrável, não sobrevive a reiniciar o app como item, e nenhuma ação do ciclo de vida (manter, lixeira, cópia permanente, abrir pasta pelo histórico) o alcança. AC-11, AC-12 e AC-19 sem entrega. |
| B3 | High | **Retenção prometida e não aplicável.** `commands.rs:691` grava `expires_at_ms = started_at + retention_ms` no `VideoAsset`, mas como o ativo nunca é catalogado, `cleanup_expired` jamais o enxerga. O arquivo **nunca expira e nunca é apagado**: cada gravação fica no diretório de capturas para sempre, invisível ao app. Contradiz RULE-video-recording-06, e o payload declara hoje uma expiração que nada pode cumprir. |
| B4 | High | **CAP-video-recording-hud ausente.** `src/video-overlay.ts` e `src/video-overlay.test.ts` não existem. `shell::show_video_surfaces` (`shell.rs:971-983`) mostra apenas o overlay `capture`, que é click-through (`set_ignore_cursor_events(true)`), e mantém a janela `recording` escondida. Não há tempo corrido, tamanho em disco nem chips de fonte durante a gravação. AC-09 sem entrega. |
| B5 | High | **Cancelar não tem gesto de operador.** Com a janela `recording` escondida e o overlay `capture` click-through, nem o botão nem o `CloseRequested` de `shell.rs:601-617` são alcançáveis. O único gesto vivo é o atalho de vídeo, que em `shell.rs:493-494` mapeia para `RECORDING_STOP`. `cancel_video_recording` e `NativeBridge.cancelVideoRecording` existem sem chamador de UI. BR-video-recording-07 e AC-10 sem caminho de produção. |
| B6 | Medium | **Cobertura de teste falsamente creditada em AC-04.** `aioson ac:test-audit` marca AC-04 como coberto por `video_contract.rs`, mas o teste `the_audio_timeline_stays_aligned_after_ten_minutes` só verifica a aritmética de `audio_frames_until` — a grade de silêncio. Nada ali toca fonte de áudio, mixagem ou audibilidade. O sinal do audit não pode ser lido como prova de AC-04. |

Achados não bloqueantes registrados sem virar escopo: o `verify:artifact` visual é
`advisory/pass` com avisos de tipografia e ritmo que já valem para o app inteiro e não
são promessa desta feature.

## CAP/AC evidence table

| CAP | AC | Result | Evidence |
|---|---|---|---|
| CAP-video-recording-session | AC-video-recording-01 | PARTIAL | `npm run test` (123/123) cobre `src/quick-launcher.test.ts` com os três modos; `quick-launcher.ts:28` declara `mode: "video"`, `capture-overlay.ts:142-146` ramifica para `bridge.startVideoRecording` e `commands.rs:170` chama `shell::begin_selection(CaptureMode::Video)`. **Falta** o smoke do operador com 2 monitores pela janela real |
| CAP-video-recording-session | AC-video-recording-02 | PARTIAL | `cargo test … --test native_video_probe -- --ignored` gravou a mesa real por `video::session::run` (o mesmo caminho do comando): 142 quadros / 4 778 ms e 893 quadros / 29 798 ms (~30 fps). Varredura independente do arquivo: 100 pares `moof/mdat`, `fully parsed: true`, nenhuma caixa cortada. **Falta** reproduzir o arquivo com olhos humanos e disparar pelo launcher |
| CAP-video-recording-session | AC-video-recording-03 | PARTIAL | `no_duration_ceiling_is_coded_into_the_recording_path` (PASS) é varredura de fonte + exaustividade de `classify_finish`, não prova comportamental. Gravação contínua verificada até **30 s**; os 10 min do AC não foram executados |
| CAP-video-recording-audio | AC-video-recording-04 | **FAIL** | `src-tauri/src/video/audio.rs` não existe. `session.rs:445` escreve `vec![0_u8; …]` — silêncio. A varredura do MP4 confirma 2 `trak` (`avc1` + `mp4a`, uma única faixa de áudio, RULE-09 estruturalmente ok) mas **sem conteúdo**: nenhum áudio de sistema, nenhum microfone |
| CAP-video-recording-audio | AC-video-recording-05 | **FAIL** | Nenhum estado de fonte, nenhum mudo por fonte, nenhum teste. `models.ts` e `native-bridge.ts` não expõem mudo |
| CAP-video-recording-artifact | AC-video-recording-06 | PARTIAL | `the_only_output_is_a_fragmented_mp4_with_h264` (PASS) + varredura independente: `ftyp uuid pdin moov moof×100 mdat×100 mfra`, `avc1` presente, nenhum segundo formato. **Falta** o envio real por WhatsApp e Telegram |
| CAP-video-recording-artifact | AC-video-recording-07 | PARTIAL | Medição real: 2 628 198 B em 29,8 s de mesa 960×540 = **5,0 MB/min**, abaixo do teto de 10 MB. O piso de legibilidade de texto de terminal **não** foi verificado — exige olho humano na reprodução |
| CAP-video-recording-artifact | AC-video-recording-08 | PASS | `npm run test` cobre `src/video-ready.test.ts` (`videoPathPreview` no formato entre aspas dos PNGs); `commands.rs:616-627` (`copy_video_path`) valida por `assets::validate_exact_video` e copia o path absoluto pelo mesmo gesto |
| CAP-video-recording-hud | AC-video-recording-09 | **FAIL** | `src/video-overlay.ts` não existe; `shell.rs:971-983` esconde a janela `recording` durante o vídeo. Não há HUD algum |
| CAP-video-recording-hud | AC-video-recording-10 | **FAIL** | Sem HUD não há estado visível de encerramento; Cancelar não é alcançável por gesto nenhum (ver B5). O ramo `Cancelled` de `finalize_video` (`commands.rs:666-673`) apaga o arquivo corretamente, mas só é atingível por código |
| CAP-video-recording-library | AC-video-recording-11 | **FAIL** | `catalog.rs:28` sem `CatalogKind::Video`; `src/history.ts` sem uma linha de vídeo. O item não existe no histórico, logo não tem rótulo, duração, filtro, miniatura nem sobrevivência a reinício |
| CAP-video-recording-library | AC-video-recording-12 | **FAIL** | `lifecycle.rs` sem qualquer ramo de vídeo; nenhuma ação de ciclo de vida alcança o `.mp4` |
| CAP-video-recording-session | AC-video-recording-13 | PARTIAL | `every_ending_but_cancel_hands_over_the_video_recorded_so_far`, `a_recording_without_a_single_frame_reports_the_reason_instead_of_an_empty_file` e `a_screenshot_during_a_video_recording_is_refused_instead_of_silently_black` (PASS). O probe emitiu `disco em risco: false` a cada tique, provando o canal do aviso vivo. **Falta** injeção real de ao menos uma falha |
| CAP-video-recording-session | AC-video-recording-14 | PARTIAL | `the_pointer_reaches_the_encoded_frame_at_the_reported_position` (PASS) prova a composição no quadro codificado. **Falta** conferir a posição do ponteiro na reprodução |
| CAP-video-recording-session | AC-video-recording-15 | PARTIAL (forte) | Duas execuções reais medidas por mim: 5 s → arquivo 222 ms mais curto; 30 s → 202 ms mais curto. O desvio é **offset constante de partida** (preparação do device antes de o relógio começar), **não proporcional**, então projeta ~0,2 s em 10 min, dentro da folga de 1 s. Duração do contêiner conferida direto no `mvhd`: 1 429 503 / 48 000 = 29,78 s. A comparação **com o relógio do HUD** é impossível hoje: não há HUD |
| CAP-video-recording-artifact | AC-video-recording-16 | PARTIAL (forte) | Varredura independente do arquivo sem `Finalize`: `ftyp uuid pdin moov moof×8 mdat×8`, `fully parsed: true`, **nenhuma caixa cortada**, 60 754 B. Estruturalmente reproduzível até o último fragmento. **Falta** abrir o parcial num player |
| CAP-video-recording-session | AC-video-recording-17 | PASS | `an_odd_region_records_without_a_black_bar_or_a_shifted_origin` e `the_smallest_allowed_selection_still_records` (PASS); `commands.rs:478` aplica `video::frame::even_region` no caminho de produção |
| CAP-video-recording-artifact | AC-video-recording-18 | PARTIAL | `src/video-ready.test.ts` cobre duração, tamanho e cópia; `workspace.ts` roteia `video-ready` e `commands.rs:698-700` emite para a janela `editor` sem passar pela revisão de frames. **Falta** exercitar na janela real |
| CAP-video-recording-library | AC-video-recording-19 | **FAIL** | `src/history.ts` intocado; `#handleDoubleClick` continua mandando qualquer item para `#openInEditor`. Não existe item de vídeo para dar duplo clique, e nenhum destino por tipo foi criado |

**Cobertura de capacidade executada: 0/5 verificadas ponta a ponta pelo app; 2/5
implementadas (session, artifact), 3/5 ausentes (audio, hud, library).**

## Commands executed and results

- `aioson preflight . --agent=qa --feature=video-recording`: **Readiness BLOCKED** — arquivos planejados ausentes para `CAP-video-recording-audio` (`video/audio.rs`) e `CAP-video-recording-hud` (`video-overlay.ts`, `video-overlay.test.ts`); cobertura executada 0/5
- `aioson prototype:check . --feature=video-recording --strict`: `not_applicable` (a feature declara ausência de protótipo); identidade `project`
- `aioson ac:test-audit . --feature=video-recording --strict`: **BLOCKED** — 13/19 cobertos; faltam AC-05, 09, 10, 11, 12, 19. *Ressalva do QA:* o crédito de AC-04 é falso positivo (ver B6), então a cobertura real é 12/19
- `npm run test`: **PASS** (exit code 0) — 123 testes, 13 arquivos, 3,31 s
- `cargo test --manifest-path src-tauri/Cargo.toml -j 2`: **PASS** (exit code 0) — 64 unitários + 78 de contrato (11+4+9+2+11+9+4+24+4), 0 falhas. Os 9 contratos anteriores seguem verdes; só `quick_access_contract.rs` mudou (dois literais de struct pelo campo novo `HotkeySettings.video`), confirmando que o `MediaKind` preservou o caminho PNG
- `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test native_video_probe -- --ignored --nocapture --test-threads=1`: **PASS** (exit code 0) — 3 encoders H.264 na máquina (`H264 Encoder MFT`, `AMDh264Encoder` ×2); mesa real gravada por `video::session::run`
- `AIOSON_PROBE_SECONDS=30 cargo test … --test native_video_probe -- --ignored … native_video_probe_records_the_real_desktop_through_the_session`: **PASS** (exit code 0) — 893 quadros / 29 798 ms / 2 628 198 B (execução minha, para medir se o desvio de AC-15 é constante ou proporcional)
- Varredura própria de caixas MP4 (script Node independente do código do produto) sobre os três arquivos gerados: estrutura, contagem de `trak`, `avc1`/`mp4a`, `mvhd` timescale/duração — resultados na tabela acima
- `aioson rules:check . --changed`: nenhum checker determinístico declarado nos 211 documentos de governança; sem sinal automático
- **Não executado:** lançar `src-tauri/target/debug/aioson-capture.exe`. A permissão foi **negada** nesta sessão; não repeti a tentativa

## Production-path smoke

- **Entry:** `src-tauri/target/debug/aioson-capture.exe` — janela `launcher`, opção "Gravar vídeo", ou o quarto acelerador global (padrão `Ctrl+Shift+6`). **A execução desta entrada foi recusada nesta sessão**, então o smoke pela janela real **não foi reproduzido pelo QA**.
- **Trigger:** substituto executado — `video::session::run(region, path, control, ready, tick)` acionado pelo probe `#[ignore]`, com `control` recebendo `RECORDING_STOP` por outra thread; é o mesmo `run` e o mesmo protocolo de parada que `commands.rs:512` usa no worker de produção. Código de produto, não fixture.
- **Real boundary:** DXGI Desktop Duplication → composição de ponteiro → NV12 → `IMFSinkWriter` (Media Foundation, contêiner fMP4 declarado por atributo) → arquivo no disco. Nenhum mock em nenhum ponto.
- **State change:** `C:\Users\jaime\AppData\Local\Temp\aioson-video-probe-desktop.mp4`, 2 628 198 bytes, criado do zero e crescendo a cada tique (83 → 450 338 bytes observados no run de 5 s), 100 fragmentos `moof/mdat`, `mvhd` timescale 48 000 / duração 1 429 503 (29,78 s), fim `Stopped`.
- **Visible result:** arquivo `.mp4` H.264 (`avc1`) com faixa AAC (`mp4a`), lido inteiro pela varredura independente sem caixa truncada. **O que o operador veria — três modos no launcher, HUD, estado "vídeo pronto", item no histórico — não foi observado**, e três desses quatro nem existem no código.

**Conclusão do smoke:** a espinha captura→encoder→arquivo é real e funciona. O *caminho
do operador* de ponta a ponta não é reproduzível hoje, porque metade dele (HUD, cancelar,
biblioteca) ainda não foi construída.

## Prototype fidelity and approved deviations

`prototype_status: none`. Verificado contra PRD, plano, repositório e comportamento de
produção, sem comparar a nenhuma exclusão histórica.

Os quatro desvios que @dev registrou no dossiê foram revisados de forma independente:

1. `MediaKind` antecipado da Fase 2 para a Fase 1 — confirmado: `assets/mod.rs` parametriza extensão/teto/assinatura e os nomes `_png` são invólucros; os 9 contratos anteriores passam sem edição, provando que o caminho PNG não mudou.
2. Janela `recording` escondida durante o vídeo em vez de exibir o HUD de sequência — a justificativa (RULE-video-recording-08 proíbe prometer um teto que não existe) é correta, **mas o custo é B4 e B5**: a Fase 1 fica sem HUD e sem Cancelar alcançável.
3. Rotação de display por `crop_rotate_bgra` — além do plano, sem prejuízo a nenhum AC.
4. `src-tauri/.cargo/config.toml` citado pelo plano **não existe** — confirmado; o limite real (`jobs`) está em `~/.cargo/config.toml`, fora do repo. Nada foi alterado. É correção de fato no plano, não na implementação.

## Prototype binding resolution

- Owner/path corrente: **none** (`prototype: null`, `prototype_status: none`, `prototype_feature: null`).
- Referência histórica **excluída**: `.aioson/briefings/aioson-capture/prototype.html`, dono `aioson-capture`, status `in_progress` — pertence a outra feature e não governa esta. Não foi usada como critério.
- Identidade: `.aioson/context/identity.md`, `identity_status: project`.

## Engineering-control evidence and recovery result

| Controle | Resultado | Evidência |
|---|---|---|
| compatibility — quarto atalho com `serde(default)` | **PASS** | `a_settings_snapshot_written_before_video_keeps_its_three_hotkeys` e `the_four_hotkeys_must_differ_from_one_another` (PASS); `shell.rs:470` desestrutura os quatro aceleradores |
| concurrency — guard da duplicação exclusiva | **PASS** | `a_screenshot_during_a_video_recording_is_refused_instead_of_silently_black` e `the_duplication_guard_is_declared_where_the_silent_gdi_fallback_lives` (PASS): o screenshot recusa com erro em vez de cair no GDI e devolver quadro preto |
| performance — duração real sob carga | **PASS (medido)** | Desvio constante de ~0,2 s em execuções de 5 s e 30 s; `a_machine_under_load_never_produces_a_faster_video_than_the_clock` e `a_dropped_slot_stretches_the_previous_frame_instead_of_shortening_the_video` (PASS) |
| failure/retry — `ACCESS_LOST` sem furo na linha do tempo | **NÃO VERIFICADO** | O código recalcula a região local a cada `Recovered` (correção que @dev registrou), mas nenhuma execução provocou `ACCESS_LOST`. O smoke com prompt de UAC segue pendente |
| data change/recovery — o arquivo é o recurso desde o primeiro byte | **PASS + recuperação provada** | `the_video_file_is_reserved_under_its_final_name_before_the_first_byte` e `reserving_a_name_that_already_exists_is_refused_instead_of_overwriting` (PASS); recuperação: o arquivo sem `Finalize` foi parseado por mim e está íntegro até o 8º fragmento, sem caixa cortada |
| data change/recovery — item pulado pela varredura de expiração / reconciliação `Recording→Interrupted` | **NÃO ENTREGUE** | Fase 2; ver B2 e B3 |
| compatibility — catálogo sem bump de versão | **NÃO ENTREGUE** | Fase 2; `catalog.rs` intocado |
| dependency risk — nenhuma dependência nova | **PASS** | `trust_contract.rs` verde (4/4); `Cargo.toml` cresceu 2 linhas, só features do crate `windows` já declarado |

## Regression/security notes

- Nenhuma regressão detectada nos caminhos existentes: `asset_lifecycle_contract`, `screenshot_contract`, `editor_contract`, `review_contract`, `sequence_contract`, `trust_contract`, `windows_contract` verdes **sem edição**.
- `trust_contract` continua provando ausência de telemetria, de host remoto na política de conteúdo e de campo de path no diagnóstico. Nenhuma dependência de rede nova.
- Não existe `.aioson/context/security-findings-video-recording.json`; não houve adjudicação a fazer e nenhum gatilho concreto pediu `@pentester`.
- **Fora do escopo desta feature, presente na árvore de trabalho:** `src/review.ts`, `src/review.test.ts`, `src/repaint.ts`, `src/repaint.test.ts` e `src/styles/workspace.css` carregam mudanças da simple-plan `review-scroll-anchor`. Não foram avaliadas aqui e não afetam este veredito, mas estão misturadas ao mesmo diff não commitado.

## Correction packet

### QA-VIDEO-01 — Áudio de sistema e microfone não existem
- **AC:** AC-video-recording-04, AC-video-recording-05 · **CAP:** CAP-video-recording-audio · **Severidade:** Critical
- **Reprodução:** `cargo test --manifest-path src-tauri/Cargo.toml -j 2 --test native_video_probe -- --ignored --nocapture native_video_probe_records_the_real_desktop_through_the_session` com som tocando na máquina; depois inspecionar a faixa de áudio do `.mp4` gerado.
- **Esperado:** faixa única com o som da máquina e a narração do microfone, audíveis, alinhados no início/meio/fim; fonte ausente aparece como indisponível e não impede a gravação.
- **Observado:** faixa AAC presente e válida, preenchida com **silêncio puro**; nenhuma fonte real é aberta.
- **Paths suspeitos:** `src-tauri/src/video/audio.rs` (ausente), `src-tauri/src/video/session.rs:400-460`, `src-tauri/src/video/encoder.rs:360-430`, `src-tauri/Cargo.toml` (falta `Win32_Media_Audio`), `src-tauri/src/commands.rs`, `src/models.ts`, `src/native-bridge.ts`.

### QA-VIDEO-02 — O vídeo nunca entra no catálogo
- **AC:** AC-video-recording-11, AC-video-recording-12, AC-video-recording-19 · **CAP:** CAP-video-recording-library · **Severidade:** Critical
- **Reprodução:** gravar pelo launcher, parar, abrir o histórico e filtrar por tipo.
- **Esperado:** item de vídeo com rótulo, duração, tamanho e miniatura no painel de prévia; manter/lixeira/copiar path/abrir pasta/permanente funcionando; duplo clique abre o player do sistema; sobrevive a reiniciar o app.
- **Observado:** `CatalogKind` (`assets/catalog.rs:28`) tem apenas `Screenshot` e `Sequence`; nenhum item é criado; `src/history.ts` não conhece vídeo; `#handleDoubleClick` continua mandando tudo para `#openInEditor`.
- **Paths suspeitos:** `src-tauri/src/assets/catalog.rs`, `src-tauri/src/assets/lifecycle.rs`, `src-tauri/src/assets/mod.rs`, `src-tauri/src/commands.rs:1048-1374`, `src-tauri/tests/asset_lifecycle_contract.rs`, `src/models.ts`, `src/native-bridge.ts`, `src/history.ts`, `src/history.test.ts`, `src/viewer.ts`.

### QA-VIDEO-03 — Expiração declarada que nada aplica
- **AC:** AC-video-recording-12 · **RULE:** RULE-video-recording-06 · **Severidade:** High
- **Reprodução:** gravar, esperar além da retenção configurada, listar o diretório de capturas.
- **Esperado:** o `.mp4` obedece à mesma retenção dos PNGs.
- **Observado:** `commands.rs:691` preenche `expires_at_ms`, mas `cleanup_expired` nunca vê o ativo (não catalogado). O arquivo **fica no disco indefinidamente**, e o payload afirma uma expiração impossível.
- **Paths suspeitos:** `src-tauri/src/commands.rs:652-701`, `src-tauri/src/assets/lifecycle.rs`.

### QA-VIDEO-04 — Nenhum HUD durante a gravação
- **AC:** AC-video-recording-09 · **CAP:** CAP-video-recording-hud · **Severidade:** High
- **Reprodução:** iniciar uma gravação de vídeo e observar a tela.
- **Esperado:** tempo corrido e tamanho em disco crescendo continuamente, chips das fontes de áudio ativas, sem barra de progresso rumo a um fim inexistente.
- **Observado:** `shell::show_video_surfaces` (`shell.rs:971-983`) esconde a janela `recording`; só o overlay `capture` click-through aparece. O evento `video-progress` é emitido para uma janela escondida.
- **Paths suspeitos:** `src/video-overlay.ts` e `src/video-overlay.test.ts` (ausentes), `src/app.ts`, `src-tauri/src/shell.rs:971-983`.

### QA-VIDEO-05 — Cancelar sem gesto de operador
- **AC:** AC-video-recording-10 · **BR:** BR-video-recording-07 · **Severidade:** High
- **Reprodução:** iniciar uma gravação e tentar cancelá-la sem matar o processo.
- **Esperado:** estado visível de encerramento e nenhum arquivo remanescente.
- **Observado:** não há botão (HUD escondido) nem `CloseRequested` alcançável (overlay click-through). O atalho de vídeo mapeia para `RECORDING_STOP` (`shell.rs:493-494`). `cancel_video_recording` e `NativeBridge.cancelVideoRecording` ficam sem chamador.
- **Paths suspeitos:** `src-tauri/src/shell.rs:485-500,601-617,971-983`, `src/video-overlay.ts` (ausente), `src/native-bridge.ts:244`.

### QA-VIDEO-06 — Crédito de teste falso em AC-04
- **AC:** AC-video-recording-04 · **Severidade:** Medium
- **Reprodução:** `aioson ac:test-audit . --feature=video-recording --strict`.
- **Esperado:** AC-04 marcado como descoberto enquanto o áudio não existir.
- **Observado:** marcado como coberto por `video_contract.rs`, cujo teste só valida `audio_frames_until` — a grade de silêncio. O comentário `// AC-video-recording-04` é o que o audit casa.
- **Paths suspeitos:** `src-tauri/tests/video_contract.rs:277-290`. Renomear/recomentar o teste para o que ele realmente prova (a linha do tempo do silêncio) e deixar AC-04 descoberto até a Fase 3.

### Smoke do operador que continua pendente (exige mãos na máquina)
Herdado do dossiê de @dev e **não** executado por mim: 10 min contínuos com só Parar
encerrando (AC-03); reproduzir o `.mp4` e enviar por WhatsApp e Telegram (AC-06);
legibilidade de texto de terminal (AC-07); ponteiro na posição certa (AC-14); matar o
processo no meio e reproduzir o que sobrou (AC-16); prompt de UAC sem derrubar a
gravação (controle `failure/retry`).

## Roteamento

Fases 2, 3 e 4 do plano aprovado permanecem por implementar. FAIL retorna a **@dev**;
o Gate D não foi executado e nenhuma aprovação foi emitida.
