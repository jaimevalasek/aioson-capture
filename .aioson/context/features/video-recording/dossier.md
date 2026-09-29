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

<!-- sha256:685e6c3b5f78798753d5fb198c756fcbc8ab2e24c3f9660c0f045c76f6a551aa -->
**2026-09-23T19:56:13.048Z** | @dev | _Agent Trail_

2026-09-23 correção pedida pelo dono: a barra principal expõe Gravar vídeo com texto e aciona beginVideoRecording nas telas editor, review, history, account e video-ready; editor salva edições pendentes antes de sair. Cadência MP4 30→20 fps em encoder.rs; contratos de linha do tempo atualizados. npm run build PASS; chrome.test 6/6 PASS; video_contract 29/29 PASS; native_video_probe 5 s (101 quadros, 5070 ms) e 30 s (601 quadros, 30074 ms, 991828 B, áudio sistema+microfone ativos) PASS. Probe passou a iniciar o temporizador depois do ready, pois a inicialização fria do Media Foundation não pertence à duração da gravação. ac:test-audit 19/19 PASS. Build do instalador em andamento; interface nativa não acionada por automação porque a instalação anterior está aberta e o antivírus bloqueia input sintético.

<!-- sha256:522226c3493e4ef9dc6fa11dea2985e37db14554ca1134ea4ab4aecfc6eefd29 -->
**2026-09-23T20:06:40.326Z** | @dev | _Agent Trail_

2026-09-23 fechamento da correção: npm run test 146/146 PASS; npm run tauri -- build PASS, executável release e instalador NSIS em src-tauri/target/release/bundle/nsis/Aioson Capture_0.3.0_x64-setup.exe (3382435 B). git diff --check PASS. O app instalado anterior segue aberto no Windows; o novo binário não substituiu essa sessão e o clique pela janela final ainda requer reiniciar/instalar.

<!-- sha256:26729f0848fb5fd4ba4ccb2cbadbd39e6989b77bc27ab97d512404f394c1ab43 -->
**2026-09-23T20:12:33.551Z** | @dev | _Agent Trail_

2026-09-23 novo pedido do dono: após Iniciar, oferecer Pausar e Continuar para omitir intervalos inúteis do mesmo vídeo. Interpretação respaldada pelo pedido: não registrar imagem nem áudio durante a pausa; manter um MP4 com os trechos anterior/posterior e duração gravada. Escopo novo: HUD (src/video-overlay.ts), ponte TS/Tauri (src/native-bridge.ts, src/models.ts, src-tauri/src/commands.rs, src-tauri/src/shell.rs) e linha do tempo/encoder (src-tauri/src/video/session.rs). PRD/AC atuais só definem Running→Stop/Cancel e relógio contínuo; Product precisa incorporar pausa e critérios para duração, áudio, parar/cancelar em pausa e retomada. Nenhum código de pausa foi iniciado.

<!-- sha256:9d1422c1c847aa50f23f00a7b74f3ea3e83565087a5a9b2c990e71faca37d1ef -->
**2026-09-23T20:20:10.525Z** | @product | _What_

PRD de video-recording atualizado em .aioson/context/prd-video-recording.md para Pausar/Continuar no HUD do MP4: omitir imagem, audio e duracao das pausas no mesmo arquivo; incluir pausa imediata, ciclos, Parar/Cancelar em pausa, recuperacao e falha ao retomar. CAP-video-recording-pause required, AC-20 a AC-23, RULE-14 e BR-15 a BR-17. Fora de escopo: editor posterior, pausa da sequencia PNG e novo atalho global. Classificacao MEDIUM; Product review PASS; kind=prd advisory limpo; Sheldon pendente.

<!-- sha256:3a9de383a9b3514bbdbecd007495d67e3dc9eef518230d8665ca73ff5ca81e70 -->
**2026-09-23T20:34:36.716Z** | @sheldon | _What_

PRD aprovado no proprio arquivo apos revisao independente de duas passagens. Ajustes: eliminadas afirmacoes externas absolutas e referencias obsoletas; 20 fps atuais preservados; pausa imediata sem quadros nao entrega MP4 vazio; parcial gravado permanece reproduzivel; transicoes pendentes/duplicadas e mudo na retomada especificados; duracao do arquivo, HUD, pronto e historico exclui pausas. CAP/AC mantidos, classificacao MEDIUM, kind=prd limpo e review PASS. Prototipo de aioson-capture excluido por nao pertencer a video-recording; sem decisao bloqueante. Risco de implementacao para Planner: relogio unico de video/audio e encerramento durante pausa.

<!-- sha256:a06547244998563fd61b3a6c1de0ca5aca807c3ee531f76091fa874878d0b686 -->
**2026-09-23T21:54:38.822Z** | @planner | _Code Map_

Plano aprovado: .aioson/context/implementation-plan-video-recording.md. Entrada real Tauri: src/quick-launcher.ts e src/chrome.ts -> src/capture-overlay.ts -> src-tauri/src/commands.rs -> src-tauri/src/video/session.rs/encode_loop -> src/video-overlay.ts, src/video-ready.ts e src/history.ts. Uma fase vertical cobre os seis CAPs; delta modifica HUD, ponte TS/Tauri, controle atomico, linha do tempo e contratos/probe existentes; encoder, audio, biblioteca e entrada sao reutilizados. Controle critico: fechar quadro pendente na pausa, parar/reabrir WASAPI no encoder para descartar amostras antigas, manter PTS sem pausa, permitir Parar/Cancelar pausado. Gate C aprovado; prototipo historico excluido.

<!-- sha256:bf0833fa4b77a7e3e93e147008300ab00f329699d27f509a0c09990fc0527d1a -->
**2026-09-23T22:02:58.007Z** | @dev | _Agent Trail_

Phase 1 preflight: CAP-video-recording-pause/AC-20..23 plus regression CAP-01..19; write paths session.rs, mod.rs, shell.rs, commands.rs, models.ts, native-bridge.ts, video-overlay.ts/.test.ts, capture.css, video_contract.rs, native_video_probe.rs; focused checks cargo test --test video_contract and npm run test -- src/video-overlay.test.ts; smoke Tauri HUD->IPC->worker->MP4->result/history; controls: atomic terminal transitions, ordered encoder pause boundary, active PTS, WASAPI release/reopen, empty/partial recovery. Existing plan/dossier paths match; dev:resume-data points to stale aioson-capture and is ignored in favor of active video-recording.

<!-- sha256:7097675a90f55bf4c36bb74f727befacff1bfcb535db34f0804eb9e3ea91adc3 -->
**2026-09-23T22:22:39.579Z** | @dev | _Agent Trail_

Phase 1 delivered CAP-video-recording-pause/AC-20..23 through normal Tauri release: src/video-overlay.ts/.test.ts, styles/capture.css, models.ts, native-bridge.ts, src-tauri/src/video/{mod,session}.rs, commands.rs, shell.rs, video_contract.rs, native_video_probe.rs. Added only AC-23 trace to existing asset_lifecycle_contract.rs crash-reconciliation test (technical plan path addition). Ordered Pause/Resume commands close/reopen WASAPI, active clock excludes paused wall time, atomic terminal commands accept paused/pending states. Verification: npm run test 147/147 PASS; cargo test full PASS; cargo test --test video_contract 31/31 PASS; AC audit 23/23 PASS; npm run build and npm run tauri -- build PASS; git diff --check PASS. Real desktop probe 5 s + 10 s pause + 8 s: 13 087 ms report, 13 056 ms MP4 by Windows metadata, 20 fps, 638224 bytes and no byte growth in pause, both audio sources available after resume. Normal release executable via WebView2 CDP: launcher Gravar vídeo click -> start_video_recording IPC -> video HUD Pause/Continue clicks -> paused state and clock frozen -> Stop -> ready result/history 3184 ms; Windows MP4 3157 ms; separate paused Stop yielded ready MP4 1564 ms; paused Cancel removed its file. Selection region was passed through actual Tauri command because synthetic Windows pointer input is blocked on this machine. Test catalog items were moved to app trash; older installed process restored. Manual QA still needed for audible seam, accessibility reader, two displays, long load, messenger playback and crash while paused. Historical aioson-capture prototype excluded; video-recording has none.

<!-- sha256:31c1135f5c0605c6d23681e97678c04de3814d1305fa4dbccda366afa22e10a6 -->
**2026-09-23T23:17:56.345Z** | @qa | _Agent Trail_

QA verdict: FAIL por evidencia incompleta, sem defeito de implementacao reproduzido. CAP/AC: 23/23 com testes associados; probes independentes 5+10+8 s resultaram 13080 ms no worker, 13056 ms no MP4 e bytes estaveis na pausa. Production smoke: abertura do release rejeitada pela politica de execucao; 0/6 CAP verificados pela entrada normal. Pendentes audio audivel, HUD real, 10 min, dois monitores, mensageiros e recuperacao. Gate D pendente; relatorio em .aioson/context/qa-report-video-recording.md.

<!-- sha256:6d890d190ac4eeafe70e5acd833f85ed97036ec7e49881c59c6ab1014713f11e -->
**2026-09-26T16:22:20.887Z** | @product | _What_

PRD atualizado para D4 e D5 do dono (2026-09-26): CAP-video-recording-armed-start e CAP-video-recording-selection required; AC-02 reescrito; AC-24 a AC-28; RULE-15 a 17; BR-18 a 23. Exclusões: pausa na sequência, atalho novo, contagem regressiva, imagem viva durante o arraste e mover região armada. Sheldon pendente.

<!-- sha256:e3c72c6ffc78dfc9b3cb39280583b074e38574c49684b06f2ae9541b1f95af1a -->
**2026-09-26T18:27:48.424Z** | @sheldon | _What_

PRD aprovado no proprio arquivo para D4/D5 apos revisao independente de duas passagens. Reparos: fit de sessao/HUD/pausa separa aaeff15 da arvore de trabalho; RULE-17 distingue screenshot (mesmo conteudo) de video/sequencia (mesma area, conteudo vivo); AC-17/28 explicitam ajuste par de no maximo 1 px sem deslocamento; AC-24 moldura verde fina sem sombra/rotulo/animacao; AC-25 janela de 30 s a partir do Iniciar, falha sem arquivo e troca de cor; AC-26 cobre BR-21; AC-27 cobre BR-22. Sem escopo especulativo; prototipo: nenhum (aioson-capture excluido). Risco: tela preta nao reproduz nesta maquina, AC-27 exige observacao num monitor/driver afetado.

<!-- sha256:8062290e80ee31d9a341332ad2a60c35df91e297b745bae7b4b20afd2d728e81 -->
**2026-09-26T21:38:54.335Z** | @planner | _Code Map_

Plano D4/D5 em .aioson/context/implementation-plan-video-recording.md. Fase 1: selecao sobre imagem congelada e area exata nos tres modos. Fase 2: inicio armado e regressao do ciclo de video e pausa. Nenhum arquivo novo; Dev fecha lacunas de AC-17 e AC-24 a AC-28 com testes e prova pelo release. Smoke de operador para atalho global, aparencia e tela preta.

<!-- sha256:e649ecc407b94c9fc08549289b5104bc897386c5f24b2b113fc8151ccc100b8d -->
**2026-09-26T21:55:51.006Z** | @dev | _Agent Trail_

Phase 1 preflight: CAP-video-recording-selection / AC-27, AC-28 (+AC-17 crop); write paths src/capture-overlay.ts, src/capture-overlay.test.ts, src-tauri/src/shell.rs (SelectionBackdrop), src-tauri/src/commands.rs (materialize_region_capture), src-tauri/tests/screenshot_contract.rs; focused check npm run test -- src/capture-overlay.test.ts + cargo test --test screenshot_contract; smoke release exe via CDP on 1920x1080 + 2560x1080: three modes, Tab switch, backdrop latency, PNG crop vs dragged. Controls: backdrop ownership by id/target, no-backdrop fallback to live capture, release of frozen image. Plan/dossier paths match the repository; no drift.

<!-- sha256:c2288e09da5151a12afddfe5dd1f1ec178492ead271d3c56cfce2938bab94d02 -->
**2026-09-26T22:11:18.371Z** | @dev | _Agent Trail_

Phase 1 (CAP-video-recording-selection, AC-27/28, AC-17) and Phase 2 (CAP-video-recording-armed-start, AC-02/24/25/26 + regression AC-01..23) delivered. Code: src/capture-overlay.ts (createBackdropPainter, regionSelectionFor), src/armed-overlay.ts (armedPanelView; size label now 'W × H px'; focus back to Iniciar after a failed start), src-tauri/src/shell.rs (SelectionBackdrop::local_region, duration_hotkey_action, recording_close_action, active_surface), src-tauri/src/commands.rs (materialize uses local_region; start_sequence reads storage before the session exists and no longer leaves a session without worker; start_video routes the join error through teardown; post-start emits and recording-starting are best-effort so a lost event cannot strand the armed region or report a failure of a running recording). Tests: src/capture-overlay.test.ts (+6), src/armed-overlay.test.ts (+6), src-tauri/tests/screenshot_contract.rs (+3), src-tauri/tests/quick_access_contract.rs (+7). Verification: npm run test 170/170 PASS; npm run build PASS; cargo test -j 2 full PASS (82 unit + all contracts; quick_access 20/20, screenshot 14/14, video 31/31, lifecycle 18/18); ac:test-audit --strict 28/28 PASS; git diff --check PASS; npm run tauri -- build PASS (NSIS 0.3.0). Native probe 5 s + 10 s pause + 8 s: 13 089 ms recorded, wall 23 166 ms, 261 frames. Production smoke on the release exe via CDP Input.dispatch* (renderer input through the real overlay/panel; OS SendInput is blocked here), two displays 1920x1080 + 2560x1080 @100%: 54/54 checks PASS — selection in the three modes, also after a recording: backdrop painted 217–303 ms after the entry, Tab 171–199 ms, client area = display on both monitors, canvas = display size with content; screenshot drag 401x233 → PNG 401x233 whose RGBA SHA-256 equals the frozen image in the dragged area; video: armed 3 s+ with no session/file/history item and 4 native frame bars, panel 'Vídeo pronto para gravar · 640 × 360 px · Ctrl+Shift+6', focus on Iniciar, Enter starts, pause/continue/stop → ready MP4 640x360, 6 331 ms (Windows metadata 6 315 ms) excluding armed wait and pause, frame gone after stop; sequence: startedAtMs 6 ms after the Iniciar click, first PNG 47 ms after it, armed wait 4.5 s excluded; Esc, Cancelar and window close (CloseRequested = Alt+F4 path) disarm with no file/item and frame gone, mode hotkey opens a new selection after; screenshot/sequence entry and launcher with a region armed → capture_busy/ok, selection window stays hidden, armed panel visible, region kept. Smoke items moved to the app trash; installed instance restored. Operator-only (not observable here): global hotkeys with focus in another app, green→red frame colour on screen, screen reader on the panel, black-screen monitor/driver, 4K latency, WhatsApp/Telegram playback, 10 min under load. Deviations: none from the plan; small pure-function extractions in shell.rs (~60 lines) to make BR-21/Alt+F4/hotkey routing testable.

<!-- sha256:cc44229710e85cfcd9facd87a79d0471ce95696ed1ed4a4ca516c6112c235020 -->
**2026-09-27T00:28:44.731Z** | @qa | _Agent Trail_

QA verdict: FAIL by pending operator evidence; no implementation defect reproduced. 20/28 AC PASS on the release exe driven through CDP renderer input (real overlay/panel/HUD): selection 224-303 ms, window = display on both monitors, PNG = dragged area, MP4 frame aligned (0,0) with pointer at cursor, 10-min runs idle 600.0 s and 16-thread load 599.1 s = HUD clock, 1.4-3.2 MB/min, pause/mute/cancel/double-start, crash during recording and pause leaves playable partial reconciled in history, library keep/preview/trash. Owner confirmed AC-27 (no black screen incl. affected monitor) and AC-19 (double-click opens Windows player). Pending operator: AC-04, 05, 06, 13, 20, 22, 24, 25 (global hotkeys with focus elsewhere, frame colour on screen, Narrator, mic narration/disconnect, real failure, WhatsApp/Telegram) — install the new NSIS first (installed app is the 2026-09-23 build). Low notes: pre-existing intermittent asset_lifecycle test (1/3); recovered partial shows durationMs 0. New owner ideas (Ctrl+Space select-then-choose; in-app video preview + copy file) routed to @product. Report: .aioson/context/qa-report-video-recording.md
