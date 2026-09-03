---
feature_slug: video-recording
schema_version: "1.2"
created_by: dev
created_at: 2026-09-02T00:00:00.000Z
status: active
classification: MEDIUM
last_updated_by: dev
last_updated_at: 2026-09-02T00:00:00.000Z
---
## Why

Terceiro modo de captura: gravar a região selecionada como `.mp4` H.264 reproduzível,
sem teto de duração, com ponteiro do mouse e path absoluto copiável. Fonte única:
pedido direto do dono em `owner-decisions.md` (D1 MP4/H.264, D2 áudio de sistema +
microfone, D3 sem limite de tempo).

## Code Map

```yaml
files:
  - src-tauri/src/video/mod.rs
  - src-tauri/src/video/frame.rs
  - src-tauri/src/video/cursor.rs
  - src-tauri/src/video/encoder.rs
  - src-tauri/src/video/session.rs
  - src-tauri/tests/video_contract.rs
  - src-tauri/tests/native_video_probe.rs
  - src-tauri/src/commands.rs
  - src-tauri/src/shell.rs
  - src-tauri/src/assets/mod.rs
  - src-tauri/src/assets/atomic_file.rs
  - src-tauri/src/capture/windows_dxgi.rs
  - src/models.ts
  - src/native-bridge.ts
  - src/quick-launcher.ts
  - src/capture-overlay.ts
  - src/workspace.ts
  - src/editor.ts
  - src/video-ready.ts
  - src/styles/shell.css
  - src/styles/workspace.css
modules:
  - video (captura contínua, encoder Media Foundation, linha do tempo)
patterns:
  - "MP4 fragmentado: o arquivo parcial é o recurso; nada de publicar por rename"
  - "PTS derivado do relógio, nunca de contador de quadros"
  - "Objeto COM não atravessa thread: cada thread cria o seu"
```

## Agent Trail

**2026-09-02** | @dev | _Fase 1 preflight_

CAP-video-recording-session + CAP-video-recording-artifact
(AC-01, 02, 03, 06, 07, 08, 13, 14, 15, 16, 17).
Write paths: `src-tauri/src/video/{mod,frame,cursor,encoder,session}.rs`,
`src-tauri/tests/{video_contract,native_video_probe}.rs`, `src-tauri/Cargo.toml`,
`src-tauri/src/{lib,commands,shell}.rs`, `src-tauri/src/assets/{mod,atomic_file}.rs`,
`src-tauri/src/capture/windows_dxgi.rs`, `src/{models,native-bridge,quick-launcher,
capture-overlay,workspace,editor,video-ready}.ts`, `src/styles/{shell,workspace}.css`.
Focused check: `cargo test --manifest-path src-tauri/Cargo.toml` + `npm run test`.
Smoke: launcher → região → gravar → parar pelo atalho → reproduzir o `.mp4` e colar o path.

**2026-09-02** | @dev | _Fase 1 implementada_

Implementado CAP-video-recording-session e CAP-video-recording-artifact via os paths
do Code Map.

**Probe primeiro (gate do plano).** `native_video_probe.rs` rodado à mão antes do
resto do código de produto. Três encoders H.264 na máquina (`H264 Encoder MFT`,
`AMDh264Encoder` ×2). Arquivo encerrado normalmente: `ftyp uuid pdin moov moof×10
mdat×10 mfra`, 68 639 bytes em 3 s. Arquivo solto **sem** `Finalize`: `ftyp uuid pdin
moov moof×8 mdat×8`, 60 754 bytes, **nenhuma box cortada** — o parcial é
estruturalmente válido e reproduzível até o último fragmento (AC-16 /
RULE-video-recording-12). Taxa efetiva 183 kbps = **1,31 MB/min** no pior caso
(barras de 2 px de alto contraste). A escolha do contêiner se sustenta; não foi
preciso voltar ao dono.

**Verificação.**
- `cargo test --manifest-path src-tauri/Cargo.toml`: 64 unitários + 88 de contrato,
  todos verdes. Os 9 contratos existentes passam; só `quick_access_contract.rs` teve
  dois literais de struct atualizados (campo novo `HotkeySettings.video`), sem mudança
  de comportamento. `asset_lifecycle_contract`, `screenshot_contract`, `editor_contract`,
  `review_contract`, `sequence_contract`, `trust_contract`, `windows_contract` seguem
  **sem edição**, provando que o `MediaKind` manteve o caminho PNG idêntico.
- `npm run test`: 123 testes, 13 arquivos.
- `npm run build`: typecheck + bundle OK.
- `aioson ac:test-audit`: 11/11 ACs da Fase 1 cobertos (05, 09, 10, 11, 12, 19 são das
  Fases 2–4).

**Smoke pelo caminho de produção.**
- App compilado (`cargo build`) e iniciado: processo vivo, janela `Aioson Capture`.
- Quarto acelerador **Ctrl+Shift+6** disparado por evento de teclado real: a janela
  principal sumiu e `Selecionar região` apareceu — `begin_selection(CaptureMode::Video)`
  pelo caminho de produção (AC-01, metade do atalho).
- `native_video_probe_records_the_real_desktop_through_the_session`: grava a tela de
  verdade pelo mesmo `video::session::run` que o comando usa. 139 quadros em 4 747 ms
  (~29 fps), 292 724 bytes, `ftyp uuid pdin moov moof×16 mdat×16 mfra`, fim `Stopped`,
  desvio de duração < 1 s. Cobre duplicação persistente, recorte, ponteiro, NV12,
  encoder e linha do tempo (AC-02, 14, 15).

**Deviações do plano, todas registradas:**
1. `MediaKind` (previsto para a Fase 2) entrou na Fase 1 porque a Fase 1 já precisava
   validar `.mp4` em `copy_video_path`. Escrever um `validate_exact_video` separado
   seria código duplicado que a Fase 2 apagaria. Os nomes `_png` são invólucros de uma
   linha, como o plano desenhou. A Fase 2 só precisa ligar catálogo e lifecycle.
2. O HUD de vídeo é da Fase 4. O plano dizia que na Fase 1 Parar/Cancelar seriam o
   atalho **e o fechamento da janela de gravação**. Mostrar a janela `recording` agora
   exibiria o HUD da sequência — relógio parado, teto de 30 frames e "05:00" que não
   existem no vídeo —, mentira que RULE-video-recording-08 proíbe. Na Fase 1 a janela
   `recording` fica escondida durante o vídeo e Parar é o atalho; a marca visual é a
   borda do overlay de seleção, mantida fora da captura por
   `exclude_chrome_from_capture` (RULE-07). `focus_active` também não traz a janela
   `recording` à frente durante uma sessão de vídeo. A Fase 4 devolve os dois gestos.
3. Rotação de display: o plano não pedia, mas o screenshot já suporta. Em vez de
   recusar monitor em pé, `crop_rotate_bgra` faz o mapeamento inverso e lê só os pixels
   da região — custo da região, não do monitor.
4. O plano cita `src-tauri/.cargo/config.toml` fixando `jobs = 1`; esse arquivo **não
   existe**. O limite real está em `~/.cargo/config.toml` (`jobs = 8`), fora do repo.
   Nada foi alterado.

**Correção encontrada na releitura, antes do handoff.** A região local ao display era
calculada uma vez, antes do laço. Depois de um `ACCESS_LOST` seguido de rearranjo de
monitores ou troca de resolução, o output pode voltar com outra origem no desktop
virtual — e a gravação continuaria mostrando outro pedaço da tela em silêncio, que é
pior do que encerrar. `prime` passou a receber a região em coordenadas da mesa virtual
e devolver a local já traduzida, e o laço recalcula a região local a cada `Recovered`.

**Pendente de smoke do operador (exige mãos na máquina):**
- Arrastar a região e gravar 10 min contínuos; conferir que só Parar encerra (AC-03).
- Reproduzir o `.mp4` e enviar por WhatsApp e Telegram (AC-06).
- Conferir texto de terminal legível e o minuto abaixo de 10 MB numa tela real (AC-07).
- Conferir o ponteiro na posição certa durante a reprodução (AC-14).
- Matar o processo no meio e reproduzir o que sobrou (AC-16, já provado em estrutura).
- Screenshot recusado com mensagem durante a gravação (AC-13, já provado em contrato).
- Prompt de UAC no meio sem derrubar a gravação.

<!-- sha256:0905503bd510d1424818bdac1622ec0ac20126396299604b96f6331104a53d02 -->
**2026-09-03T01:04:38.982Z** | @qa | _Agent Trail_

QA verdict: FAIL. Entrega = Fase 1 de 4. CAP entregues: session + artifact; CAP ausentes: audio (video/audio.rs inexistente, faixa AAC so com silencio em session.rs:445), hud (video-overlay.ts inexistente, janela recording escondida por show_video_surfaces) e library (CatalogKind ainda so Screenshot/Sequence; o .mp4 nunca entra no catalogo, logo nunca expira nem aparece no historico). ACs sem entrega: 04, 05, 09, 10, 11, 12, 19. Evidencia independente: npm run test 123/123 e cargo test 64+78 verdes; native_video_probe rodado por mim em 5 s (142 quadros) e 30 s (893 quadros, 2628198 B) pelo mesmo video::session::run do comando; varredura propria das caixas MP4 confirmou fMP4 valido (ftyp uuid pdin moov moof x100 mdat x100 mfra), trak avc1 + mp4a, mvhd 1429503/48000 = 29,78 s, e o arquivo sem Finalize integro ate o 8o fragmento (AC-16 estrutural). Desvio de duracao medido e offset constante (~0,2 s em 5 s e em 30 s), nao proporcional, o que sustenta AC-15. Producao smoke pela janela real NAO executado: a permissao para lancar aioson-capture.exe foi negada nesta sessao. Blockers: QA-VIDEO-01..06 no relatorio.

<!-- sha256:f800551ac2134c3de62af28ff0b45e8d981443b86a25abce586abd82adecd7b1 -->
**2026-09-03T01:20:36.214Z** | @dev | _Agent Trail_

Fase 2 preflight: CAP-video-recording-library (AC-11, 12, 19) + correcao QA-VIDEO-03. Write paths: src-tauri/src/assets/{catalog,lifecycle,mod}.rs, src-tauri/src/{commands,capture/mod}.rs, src-tauri/src/video/{mod,session}.rs, src-tauri/tests/{asset_lifecycle_contract,video_contract}.rs, src/{models,native-bridge,history,viewer}.ts, src/history.test.ts, src/styles/workspace.css. Decisao de forma: o item de video reusa CatalogItem com exatamente um CatalogFrame cujo asset e o .mp4 — assim kept/expires/trash/purge/copy ja existentes valem sem caminho paralelo; o que so o video tem (duracao, tamanho, estado) vai em CatalogVideoMetadata opcional, como sequence ja faz. Focused check: cargo test --manifest-path src-tauri/Cargo.toml -j 2 (9 contratos antigos verdes sem edicao) + npm run test. Smoke: gravar, parar, ver o item no historico, duplo clique abrindo o player, matar o processo no meio e reabrir.

<!-- sha256:d560830435705dcf5d7c0d24e26cf8be133b3c8c1851ce15965a99d087ceb7ef -->
**2026-09-03T01:32:09.620Z** | @dev | _Agent Trail_

Fase 2 implementada: CAP-video-recording-library (AC-11, 12, 19) e correcao QA-VIDEO-03. CatalogKind::Video com CatalogVideoMetadata opcional (regiao, duracao, tamanho, status, falha, audio_sources com serde default para a Fase 3); o catalogo nao mudou de versao. O item guarda um unico CatalogFrame cujo asset e o proprio .mp4, entao keep, lixeira, retencao e copiar path sao o mesmo codigo dos PNGs. Escada de validacao parametrizada por MediaKind via validate_catalogued_capture_media, com o nome _png virando wrapper. Item persistido antes do primeiro byte, best-effort para que falha de snapshot nunca custe a gravacao, e initialize_persistence reconcilia Recording para Partial com codigo recording_interrupted, removendo do catalogo a gravacao que nao deixou arquivo. Poster sidecar do ultimo quadro composto, apagado pelos mesmos dois caminhos que apagam o video. copy_permanently despacha por tipo: PNG segue publicando da memoria, video usa atomic_file stream_new_file em fluxo porque um video de 10 min nao cabe num Vec de bytes. Historico ganhou filtro Videos, selo MP4, rotulo com duracao e tamanho, previa pelo poster, Reproduzir no lugar de Visualizar e Abrir no editor, e buildViewerDeck devolve vazio para video. read_history_frame_image recusa video com codigo video_not_viewable. Verificacao: asset_lifecycle_contract 18/18 com os 11 casos PNG antigos intactos e 7 novos de video; suite cargo completa verde; npm run test 132 contra 123 antes; npm run build OK; ac:test-audit 16/19, faltando so AC-05 da Fase 3 e AC-09 e AC-10 da Fase 4. Desvio: o bloco use de asset_lifecycle_contract.rs recebeu simbolos novos; nenhum teste existente foi editado.

<!-- sha256:8b0f8753bf361d5df6c43326b904ff51eddfaf03ab66806ded7c20271bc7ad49 -->
**2026-09-03T01:45:07.743Z** | @dev | _Agent Trail_

Fase 3 implementada: CAP-video-recording-audio (AC-04, AC-05) e correcao QA-VIDEO-01 e QA-VIDEO-06. src-tauri/src/video/audio.rs com dois clientes WASAPI: loopback do endpoint de render e microfone do endpoint de captura, ambos abertos com AUTOCONVERTPCM e SRC_DEFAULT_QUALITY para que o proprio motor do Windows converta taxa e canais — nenhum resampler escrito a mao. O mixer e guiado pela linha do tempo: a cada quadro de video produz exatamente as amostras que faltam para alcancar o relogio e completa com silencio, o que faz loopback mudo, deriva, fonte ausente e desconexao no meio deixarem de ser casos especiais. Soma em ponto flutuante com corte no limite do i16, sem atenuar as fontes. Buffer por fonte limitado a 2 s, descartando o mais antigo. A thread do encoder virou dona exclusiva do sink writer e das fontes: objeto COM nao atravessa thread. AudioControl compartilhado entre HUD e encoder carrega disponibilidade, mudo e motivo; mudo e disponibilidade tem donos diferentes e nao se sobrescrevem. Comandos set_video_audio_muted e video_audio_sources registrados; VideoProgress passou a carregar audioSources. Microfone bloqueado pela politica do Windows tem mensagem propria apontando Privacidade e seguranca. Cargo.toml ganhou Win32_Media_Audio, Win32_System_Variant e Win32_System_Com_StructuredStorage, todas features do crate windows ja declarado — nenhuma dependencia nova. QA-VIDEO-06 corrigido: o teste que so validava a grade de silencio foi renomeado para the_sample_grid_is_derived_from_the_clock_instead_of_accumulated e AC-04 agora e provado por the_two_sources_are_summed_into_a_single_track_instead_of_two. Verificacao: video_contract 29/29, suite cargo completa verde, npm run build OK.

<!-- sha256:22c32130c56e698e18b92f9d3c2fc148e35fb704e7d3f14faffd1cc278c13eea -->
**2026-09-03T01:50:57.907Z** | @dev | _Agent Trail_

Fase 4 implementada: CAP-video-recording-hud (AC-09, AC-10) e correcoes QA-VIDEO-04 e QA-VIDEO-05. src/video-overlay.ts com HUD proprio: tempo corrido sem denominador, tamanho ja escrito em disco, chips das fontes de audio com mudo por clique, aviso de disco e estado visivel de encerramento. Nenhuma barra de progresso e nenhum teto — so grandezas que crescem, conforme RULE-video-recording-08. O tempo vem do worker, nao de um relogio local, entao o numero do HUD e o mesmo que a duracao do arquivo. app.ts ganhou mountRecordingSurface: os dois HUDs sao montados uma vez cada um em seu container e so a visibilidade troca, porque a janela recording e pre-aquecida muito antes de qualquer gravacao e montar sob demanda perderia o evento de inicio. shell.rs show_video_surfaces voltou a exibir a janela recording, posicionada por position_recording_hud, mas apenas quando o Windows aceitou excluir o chrome da captura — senao o proprio HUD apareceria dentro do video, o que RULE-video-recording-07 proibe. O desvio da Fase 1 em focus_active foi removido: agora existe HUD proprio para focar. Cancelar passou a ter gesto de operador. CSS dos chips em capture.css. Verificacao: video-overlay.test.ts com 14 casos; npm run test 143 arquivos 14; npm run build OK; cargo test 74 unitarios mais 90 de contrato, tudo verde; cargo build do binario OK; ac:test-audit 19/19 PASS; preflight READY. Evidencia de runtime do audio: native_video_probe_captures_real_audio_from_both_sources abriu loopback e microfone reais nesta maquina, pico 23617 com as fontes ativas e 0 com as duas mudas, provando AC-04 e BR-video-recording-04 no caminho real. O probe de desktop tambem passou a imprimir o estado das fontes por tique: Sistema ativo e Microfone ativo durante toda a gravacao.

<!-- sha256:389799e36901911adc268b161ff45507d64ae151041e6aed1ddfc973739defdc -->
**2026-09-03T06:32:39.468Z** | @dev | _Agent Trail_

Dois Simple Plans do dono executados na lane simple-plan: video-size-tuning e recording-hud-drag. Taxa do video caiu de 5,03 para 2,78 MB por minuto no mesmo probe, com as duas fontes de audio ativas. HUD dos dois modos ficou arrastavel. Verificacao: cargo 75 unitarios e 90 de contrato, npm 146 testes, build limpo, DOM real conferido por CDP. Evidencia completa nos dois arquivos em .aioson/context/simple-plans.
