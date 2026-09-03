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

O operador grava a região selecionada em `.mp4` reproduzível, com ponteiro e áudio, sem
teto de duração, e recebe o path absoluto copiável e um item de histórico com o mesmo
ciclo de vida dos demais ativos.

## Repository evidence

- Production entry point: app Tauri instalado (janela `launcher` inicia, `recording`
  acompanha, `editor` entrega). Dev: `npm run tauri dev`.
- Existing patterns to reuse:
  - Ciclo de gravação `commands.rs:260` → `:422` → `:460` → `:666` com controle
    `Arc<AtomicU8>` (`shell.rs:59-61`) por `compare_exchange`.
  - Seleção de região multi-monitor: `src/capture-overlay.ts:134-141` bifurca por
    `context.mode`; `shell.rs:758-1203` posiciona e retargeta.
  - HUD que monta uma vez e só troca texto por tique: `src/recording-overlay.ts:56-141`.
  - Roteador da janela editor por evento: `src/workspace.ts:26-46`.
  - Sidecar `{arquivo}.{sufixo}`: `assets/atomic_file.rs:165-194` (`set_marker`,
    `marker_exists`), já agnóstico de formato.
  - Abrir no player do sistema: `opener().open_path` em `commands.rs:1364`.
  - `shell::exclude_chrome_from_capture` (`shell.rs:373-397`) tira a própria UI da
    captura (RULE-video-recording-07).
  - Probe de hardware `#[ignore]`: `src-tauri/tests/native_dxgi_probe.rs`.
- Test runner: `npm run test` (Vitest, resolvido por `aioson detect:test-runner`) e
  `cargo test --manifest-path src-tauri/Cargo.toml`. `src-tauri/.cargo/config.toml` já
  fixa `jobs = 1`.

### Fatos do repositório que restringem o plano

1. `windows_dxgi.rs:203` chama `DuplicateOutput` **por frame** e a solta; serve a 1 fps e
   não a 30. Pior: `DuplicateOutput` é exclusiva por saída e processo, e a falha resultante
   cai no ramo `NativeFailure::Windows(_)`, que **degrada silenciosamente para GDI**
   (`windows_dxgi.rs:59`) — um screenshot durante a gravação devolveria quadro preto em vez
   de erro, e ainda destruiria o cache global do device.
2. A escada de validação é PNG-hardcoded (`assets/mod.rs:155-273`). Sem generalizar,
   `lifecycle.rs:59` marca o MP4 como `missing` a cada `list_history` (que roda
   `cleanup_expired`, `commands.rs:1041`) e `lifecycle.rs:123` o tira do catálogo **sem
   apagar o arquivo**. `validate_catalogued_capture_filename` (`assets/mod.rs:244-273`) já
   é agnóstico de extensão e não precisa mudar; `validate_managed_png` e `read_managed_png`
   não têm chamador algum.
3. `assets/mod.rs:71-121` devolve `hotkey_settings_corrupt` quando nenhum snapshot
   desserializa: o quarto atalho precisa de `serde(default)`.
4. `tauri.conf.json:16` não declara `media-src`; reprodução embutida está fora, como o
   PRD já decidiu.
5. `match item.kind` em `commands.rs:1061` é exaustivo: o compilador enumera o ripple.
6. `commands.rs:436` usa `spawn_blocking`, cujo pool é reutilizado entre tarefas:
   inicializar COM ali vazaria um apartamento para a próxima tarefa. A gravação precisa de
   `std::thread` própria.
7. `MIN_SELECTION_EDGE = 12` (`geometry.rs:5`) é par, então arredondar a região para baixo
   nunca empurra uma seleção válida abaixo do mínimo.

## Engineering Controls

| Concern | Evidence / trigger | Planned control | Verification | Recovery |
|---|---|---|---|---|
| compatibility | `assets/mod.rs:71-121` descarta snapshot que não desserializa e devolve `hotkey_settings_corrupt` | `HotkeySettings.video` com `#[serde(default = "default_video_hotkey")]`; `validate_text` deixa de comparar um array fixo de três | `cargo test --manifest-path src-tauri/Cargo.toml` — caso que carrega snapshot de três campos e obtém o default do quarto (Fase 1) | remover o campo restaura o formato anterior; nenhum dado migrado |
| data change / recovery | `lifecycle.rs:59` marca não-PNG como `missing`; `:123` o remove do catálogo sem apagar o arquivo | `MediaKind` parametriza só extensão, tamanho máximo e assinatura; os nomes `_png` viram wrappers de uma linha, então o comportamento PNG fica idêntico por inspeção | os 9 contratos de `src-tauri/tests/` verdes **sem edição** + casos de vídeo (Fase 2) | voltar aos wrappers `_png` restaura o comportamento atual |
| data change / recovery | fMP4 escrito direto no nome final fica 0 byte entre a criação do sink e o primeiro flush; `list_history` roda `cleanup_expired` a cada chamada | Item com `status: Recording` é pulado pela varredura de expiração e de validação | contrato que roda a varredura sobre um item em gravação (Fase 2) | remover a exceção volta ao comportamento atual, ao custo do falso `missing` |
| data change / recovery | BR-video-recording-11 exige que a gravação interrompida por queda apareça no histórico | Item de catálogo é persistido **antes do primeiro byte**; `initialize_persistence` reconcilia `Recording` → `Interrupted` (arquivo existe) ou remove o item (arquivo sumiu) | contrato de reconciliação + smoke matando o processo e reabrindo o app (Fase 2) | sem reconciliação o item fica `Recording`; nenhum dado é perdido |
| concurrency | `DuplicateOutput` é exclusiva por saída/processo e a falha degrada para GDI silenciosamente (`windows_dxgi.rs:59,203`) | `static VIDEO_SESSION_ACTIVE: AtomicBool` no próprio `windows_dxgi.rs`; com ela ligada `capture_once` devolve `NativeFailure::App(capture_busy)`, que **propaga** em vez de cair no GDI | contrato do guard + smoke tentando screenshot durante gravação (Fase 1) | desligar a flag restaura o caminho atual; a coordenação de fase já impedia o caso na prática |
| performance | AC-video-recording-15 exige duração real; RULE-video-recording-10 proíbe acelerar sob carga | `AcquireNextFrame` é o próprio escalonador (timeout até o próximo slot); PTS de um único `Instant` de início; canal `sync_channel(3)` entre captura e encoder descarta frame quando cheio; throttling do sink writer **fica ligado** como contrapressão | smoke de 10 min comparando relógio do HUD com a duração do arquivo, um deles com a máquina sob carga (Fase 1) | reduzir a taxa alvo é ajuste de constante, sem mudar contrato |
| failure / retry | `AcquireNextFrame` devolve `DXGI_ERROR_ACCESS_LOST` em prompt de UAC, tela de bloqueio, troca de resolução ou reset de driver — certo de acontecer numa gravação de 10 min | Recriar duplicação (e device, se preciso) sem parar a gravação e sem furo na linha do tempo; só encerra como `TargetLost` se a saída sumir de `EnumOutputs`, o mesmo teste que `sequence_target_available` (`commands.rs:622`) já faz | contrato da política de retentativa + smoke com prompt de UAC no meio (Fase 1) | encerrar preserva o arquivo até o ponto gravado (RULE-video-recording-04) |
| compatibility | `catalog.rs:21` versiona o catálogo e `load` rejeita versão diferente; `settings.rs:78` documenta essa exata armadilha | `video: Option<CatalogVideoMetadata>` com `skip_serializing_if`, como `sequence` já faz; **sem** bump de versão | contrato que lê snapshot sem o campo e com o campo (Fase 2) | snapshot antigo continua válido nos dois sentidos |
| dependency risk | `src-tauri/tests/trust_contract.rs:33` proíbe dependências novas de rede/telemetria | Nenhuma dependência nova: apenas features do crate `windows` 0.62 já declarado | `cargo test` roda `trust_contract` (todas as fases) | remover as features volta ao estado atual |

Não acionados, com a fronteira inspecionada: autorização/propriedade (nem `commands.rs`
nem `shell.rs` consultam estado de conta para capturar), localização (app monolíngue
pt-BR), observabilidade além de `diagnostics.rs`, que `trust_contract.rs:8` mantém sem
campo de path ou mídia.

## Implementation Delta

| CAP | Action | Existing evidence | Exact paths | Required change |
|---|---|---|---|---|
| CAP-video-recording-session | create | `capture/backend.rs:6` é one-shot; não existe caminho de captura contínua | src-tauri/src/video/mod.rs | Tipos, estado e constantes da sessão de vídeo, no molde de `capture/sequence.rs`. Sem trait de backend: uma implementação só, `cfg(windows)` com stub `capture_unavailable`, como `backend.rs:21-30` já faz |
| CAP-video-recording-session | create | Workers atuais rodam em `spawn_blocking` com pool reutilizado (`commands.rs:436`) | src-tauri/src/video/session.rs | `std::thread` nomeada com guarda RAII declarada **primeiro** (para soltar COM/MF por último), device D3D11 próprio, duplicação persistente, recuperação de `ACCESS_LOST`, cadência pelo timeout de `AcquireNextFrame` e canal limitado para o encoder |
| CAP-video-recording-session | create | `geometry.rs:115-172` converte BGRA→RGBA para PNG; nada produz NV12 | src-tauri/src/video/frame.rs | Conversão BGRA→NV12 e arredondamento par da região, puros e testáveis sem hardware. **Não** reusar `rotate_bgra_to_rgba`: trocaria vermelho e azul no caminho de vídeo |
| CAP-video-recording-session | create | Nenhum backend compõe o ponteiro (`windows_dxgi.rs`, `windows_gdi.rs`) | src-tauri/src/video/cursor.rs | Composição do ponteiro a partir da forma que a própria duplicação entrega, com cache (a forma só vem quando muda) e suporte ao tipo monocromático, que é o cursor de texto do terminal |
| CAP-video-recording-session | create | `sequence_contract.rs` é o molde de contrato; `native_dxgi_probe.rs`, o de probe manual | src-tauri/tests/video_contract.rs, src-tauri/tests/native_video_probe.rs | Contrato da sessão e probe `#[ignore]` que prova encoder disponível, container fragmentado e arquivo truncado reproduzível **antes** do código de produto |
| CAP-video-recording-session | modify | O crate `windows` não habilita Media Foundation nem COM | src-tauri/Cargo.toml | Features `Win32_Media_MediaFoundation` e `Win32_System_Com` |
| CAP-video-recording-session | modify | `lib.rs:1-21` declara os módulos | src-tauri/src/lib.rs | Declarar `pub mod video;` |
| CAP-video-recording-session | modify | `commands.rs:153-330` expõe início e parada; `:88` valida o modo do launcher contra dois valores | src-tauri/src/commands.rs | Comandos da sessão de vídeo, worker e finalize; terceiro modo aceito; `parse_hotkey_settings` passa a devolver quatro aceleradores |
| CAP-video-recording-session | modify | `shell.rs:405-432` despacha três aceleradores; `:451-505` registra comandos; `:525-543` trata fechamento | src-tauri/src/shell.rs | Quarto acelerador com o mesmo comportamento toggle, registro dos comandos novos, sinal ao fechar a janela durante vídeo, e `active_video` ao lado de `active_sequence` na guarda de sessão única |
| CAP-video-recording-session | modify | `assets/mod.rs:22-45` define `HotkeySettings` com três campos e compara um array fixo | src-tauri/src/assets/mod.rs | Campo `video` com `serde(default)` e validação de duplicidade generalizada |
| CAP-video-recording-session | modify | `windows_dxgi.rs:59,203` degrada para GDI quando a duplicação falha | src-tauri/src/capture/windows_dxgi.rs | Guard `VIDEO_SESSION_ACTIVE` que faz a captura recusar com erro explícito em vez de devolver quadro preto |
| CAP-video-recording-session | modify | `models.ts:1-2` fixa `CaptureMode` em dois valores | src/models.ts | Terceiro modo, sessão e progresso de vídeo |
| CAP-video-recording-session | modify | `native-bridge.ts:117-400` espelha comandos e eventos | src/native-bridge.ts | Métodos e eventos `video-*` próprios; reusar os nomes `sequence-*` faria o HUD atual interpretar payload alheio |
| CAP-video-recording-session | modify | `quick-launcher.ts:14-27` declara dois modos; o teste afirma exatamente dois | src/quick-launcher.ts, src/quick-launcher.test.ts | Terceira opção "Gravar vídeo" e contrato atualizado para três |
| CAP-video-recording-session | modify | `capture-overlay.ts:134-141` bifurca por `context.mode` | src/capture-overlay.ts | Terceiro ramo que inicia a gravação de vídeo |
| CAP-video-recording-session | modify | `editor.ts:364-371` tem três campos de atalho | src/editor.ts | Quarto campo "Vídeo" no painel de atalhos |
| CAP-video-recording-session | modify | `shell.css:40-44` fixa o grid do launcher em duas colunas | src/styles/shell.css | Grid de três colunas |
| CAP-video-recording-artifact | create | `capture/mod.rs:92` só sabe produzir PNG | src-tauri/src/video/encoder.rs | Sink writer criado sobre um byte stream com container fragmentado declarado por atributo — **nunca** deixando a extensão do arquivo escolher o sink, o que silenciosamente produziria MP4 comum e mataria AC-video-recording-16. Streams de vídeo e de áudio criados juntos, porque os índices congelam ao iniciar a escrita; sem fonte real o áudio recebe silêncio |
| CAP-video-recording-artifact | create | O resultado de uma gravação hoje só existe como revisão de frames (`src/review.ts`) | src/video-ready.ts, src/video-ready.test.ts | Painel "vídeo pronto" com duração, tamanho e cópia do path, e suas funções puras |
| CAP-video-recording-artifact | modify | `atomic_file.rs:13-57` só publica conteúdo já em memória, e renomear no fim esconderia a gravação interrompida do histórico | src-tauri/src/assets/atomic_file.rs | `reserve_new_path`: valida o nome, garante que não existe e devolve o path final. O encoder escreve no nome definitivo desde o primeiro byte, porque no fMP4 o arquivo parcial **é** o recurso |
| CAP-video-recording-artifact | modify | `workspace.ts:26-46` roteia `onCaptureReady` e `onSequenceReady` | src/workspace.ts | Rota `onVideoReady` para o painel de conclusão |
| CAP-video-recording-library | modify | `catalog.rs:26-31` tem dois tipos; `:60-67` é o precedente de metadados por tipo | src-tauri/src/assets/catalog.rs | `CatalogKind::Video`, `CatalogVideoMetadata` opcional com duração, região, estado e fontes de áudio, e construtor do item |
| CAP-video-recording-library | modify | `lifecycle.rs:59,123,150,194` validam PNG em todo caminho destrutivo e leem o arquivo inteiro em memória | src-tauri/src/assets/lifecycle.rs | Tipo de mídia propagado nos três pontos de validação; `copy_permanently` despacha por tipo, mantendo o caminho PNG literal e usando cópia em fluxo para vídeo; pôster sidecar apagado junto com o vídeo |
| CAP-video-recording-library | modify | `assets/mod.rs:155-242` fixa `.png` e 160 MB | src-tauri/src/assets/mod.rs | `MediaKind` parametrizando extensão, teto de tamanho e assinatura; funções `_png` viram wrappers de uma linha |
| CAP-video-recording-library | modify | `commands.rs:1048-1374` assume imagem em abrir, prever e copiar | src-tauri/src/commands.rs | Ramo de vídeo: abrir no player do sistema, prévia pelo pôster, recusa explícita na leitura de frame, e tipo propagado em copiar, manter, permanente e lixeira; reconciliação da gravação interrompida em `initialize_persistence` |
| CAP-video-recording-library | modify | `models.ts:97-118` espelha dois tipos e omite metadados | src/models.ts | Terceiro tipo e metadados de vídeo no espelho TypeScript |
| CAP-video-recording-library | modify | `native-bridge.ts:117-400` não expõe reprodução | src/native-bridge.ts | Método para abrir o vídeo no player do sistema |
| CAP-video-recording-library | modify | `history.ts:44,475,485,614,752` assume dois tipos e `image/png` | src/history.ts, src/history.test.ts | Filtro, rótulo e prévia por pôster para vídeo; "Reproduzir" no lugar de visualizar e editar |
| CAP-video-recording-library | modify | `viewer.ts:31-48` rotula não-sequência como "Screenshot" e desenha `<img>` | src/viewer.ts | Vídeo fica fora do visualizador embutido |
| CAP-video-recording-library | modify | `asset_lifecycle_contract.rs` cobre expiração, lixeira e cópia permanente só para PNG | src-tauri/tests/asset_lifecycle_contract.rs | Casos de vídeo ao lado dos de PNG, sem alterar os existentes |
| CAP-video-recording-audio | create | Nenhum comportamento de áudio existe em `src-tauri/src` | src-tauri/src/video/audio.rs | Dois clientes WASAPI (loopback e microfone) com anéis limitados e mixer guiado pela linha do tempo: a cada tique produz exatamente as amostras que faltam para alcançar o relógio, completando com silêncio. Isso resolve de uma vez loopback mudo, deriva de relógio, fonte ausente e desconexão no meio |
| CAP-video-recording-audio | modify | O crate `windows` não habilita áudio | src-tauri/Cargo.toml | Feature `Win32_Media_Audio` |
| CAP-video-recording-audio | modify | `commands.rs` ainda não expõe estado de fonte de áudio | src-tauri/src/commands.rs | Estado e mudo por fonte no progresso da sessão, com mensagem própria para acesso ao microfone bloqueado pela política do Windows |
| CAP-video-recording-audio | modify | `models.ts` não tem estado de áudio | src/models.ts | Estado das fontes no espelho TypeScript |
| CAP-video-recording-audio | modify | `native-bridge.ts` não expõe mudo | src/native-bridge.ts | Comando de mudo por fonte |
| CAP-video-recording-hud | create | `recording-overlay.ts` promete teto de 5 min e 30 frames, que não existem em vídeo | src/video-overlay.ts, src/video-overlay.test.ts | HUD de vídeo com tempo corrido, tamanho em disco, chips de fonte e mudo, e o estado de encerramento; funções puras testadas como as de `recording-overlay.ts` |
| CAP-video-recording-hud | modify | `app.ts:57-85` escolhe o que montar por superfície | src/app.ts | Superfície `recording` monta o HUD conforme a sessão ativa |

## Capability Delivery Plan

| CAP | Phase | Files | Verification |
|---|---|---|---|
| CAP-video-recording-session | 1 | src-tauri/src/video/mod.rs, src-tauri/src/video/session.rs, src-tauri/src/video/frame.rs, src-tauri/src/video/cursor.rs, src-tauri/tests/video_contract.rs, src-tauri/tests/native_video_probe.rs, src-tauri/Cargo.toml, src-tauri/src/lib.rs, src-tauri/src/commands.rs, src-tauri/src/shell.rs, src-tauri/src/assets/mod.rs, src-tauri/src/capture/windows_dxgi.rs, src/models.ts, src/native-bridge.ts, src/quick-launcher.ts, src/quick-launcher.test.ts, src/capture-overlay.ts, src/editor.ts, src/styles/shell.css | `npm run test` + `cargo test --manifest-path src-tauri/Cargo.toml` + smoke: launcher → região → gravar 10 min → parar pelo atalho; screenshot recusado com mensagem durante a gravação; prompt de UAC no meio não derruba a gravação |
| CAP-video-recording-artifact | 1 | src-tauri/src/video/encoder.rs, src/video-ready.ts, src/video-ready.test.ts, src-tauri/src/assets/atomic_file.rs, src/workspace.ts | `npm run test` + `cargo test --manifest-path src-tauri/Cargo.toml` + smoke: reproduzir o `.mp4`, enviar por WhatsApp e Telegram, matar o processo no meio e reproduzir o que sobrou, colar o path no terminal |
| CAP-video-recording-library | 2 | src-tauri/src/assets/catalog.rs, src-tauri/src/assets/lifecycle.rs, src-tauri/src/assets/mod.rs, src-tauri/src/commands.rs, src-tauri/tests/asset_lifecycle_contract.rs, src/models.ts, src/native-bridge.ts, src/history.ts, src/history.test.ts, src/viewer.ts | `cargo test --manifest-path src-tauri/Cargo.toml` com os 9 contratos existentes verdes sem edição + `npm run test` + smoke de cada ação do histórico, duplo clique abrindo o player, e queda no meio da gravação com o parcial aparecendo no histórico ao reabrir |
| CAP-video-recording-audio | 3 | src-tauri/src/video/audio.rs, src-tauri/Cargo.toml, src-tauri/src/commands.rs, src/models.ts, src/native-bridge.ts | `cargo test --manifest-path src-tauri/Cargo.toml` (mixer e alinhamento) + smoke de 10 min com som na máquina e narração conferindo início, meio e fim e o número de faixas; microfone desconectado no meio |
| CAP-video-recording-hud | 4 | src/video-overlay.ts, src/video-overlay.test.ts, src/app.ts | `npm run test` + smoke: tempo e tamanho crescendo, chips das fontes reais, mudo por fonte sem interromper, Parar com estado visível e Cancelar sem deixar arquivo |

## Phase 1 — Gravar do launcher e ter o `.mp4` que reproduz

- CAP/AC: CAP-video-recording-session, CAP-video-recording-artifact;
  AC-video-recording-01, 02, 03, 06, 07, 08, 13, 14, 15, 16, 17
- User-visible outcome: o operador escolhe "Gravar vídeo" no launcher, arrasta a região,
  grava pelo tempo que quiser, para pelo atalho e recebe um `.mp4` que reproduz, mostra o
  ponteiro e cujo path ele cola no terminal. O vídeo sai mudo nesta fase; a faixa de áudio
  já existe, preenchida com silêncio.
- Implementation, nesta ordem:
  1. **Probe primeiro.** `native_video_probe.rs` (`#[ignore]`, rodado à mão) enumera os
     encoders H.264 disponíveis, monta o sink writer fragmentado, escreve frames
     sintéticos, aborta no meio e deixa o arquivo para conferência manual no player do
     Windows, no WhatsApp e no Telegram. Se o parcial não for aceito pelos destinos, **parar
     e voltar ao dono**: a escolha do container é dele, e nenhum código de produto foi
     escrito ainda.
  2. Features do crate `windows`; módulo `video` com a thread dedicada, guarda RAII de
     COM/MF declarada primeiro, device próprio e duplicação persistente.
  3. Conversão BGRA→NV12 e arredondamento par (puros, com testes unitários), composição do
     ponteiro a partir da forma entregue pela duplicação.
  4. Encoder: byte stream + container fragmentado por atributo, streams de vídeo e áudio
     criados juntos, PTS do relógio de início, throttling mantido como contrapressão.
  5. Comandos, quarto acelerador, terceiro modo no launcher e no overlay, guard de
     duplicação, painel "vídeo pronto". Parar e cancelar nesta fase são o atalho e o
     fechamento da janela de gravação, que `shell.rs:525-543` já trata; o HUD próprio chega
     na Fase 4.
- Create: src-tauri/src/video/mod.rs, src-tauri/src/video/session.rs,
  src-tauri/src/video/frame.rs, src-tauri/src/video/cursor.rs,
  src-tauri/src/video/encoder.rs, src-tauri/tests/video_contract.rs,
  src-tauri/tests/native_video_probe.rs, src/video-ready.ts, src/video-ready.test.ts
- Modify: src-tauri/Cargo.toml, src-tauri/src/lib.rs, src-tauri/src/commands.rs,
  src-tauri/src/shell.rs, src-tauri/src/assets/mod.rs,
  src-tauri/src/assets/atomic_file.rs, src-tauri/src/capture/windows_dxgi.rs,
  src/models.ts, src/native-bridge.ts, src/quick-launcher.ts, src/quick-launcher.test.ts,
  src/capture-overlay.ts, src/workspace.ts, src/editor.ts, src/styles/shell.css
- Reuse: `src/capture-overlay.ts` para a seleção de região,
  `shell::show_recording_surfaces` e `exclude_chrome_from_capture`, o controle
  `Arc<AtomicU8>` e `CoordinatorPhase::Recording` sem renomear nada
- Verification: `npm run test`; `cargo test --manifest-path src-tauri/Cargo.toml`;
  `npm run build`; smoke pela entrada de produção — gravar 30 s e reproduzir; gravar
  10 min e comparar a duração do arquivo com o relógio, uma vez com a máquina sob carga;
  enviar por WhatsApp e Telegram; matar o processo no meio e reproduzir o que sobrou;
  região de largura ímpar; screenshot recusado durante a gravação; prompt de UAC no meio.
- Done when: o `.mp4` gravado pelo launcher abre nos dois mensageiros, dura o mesmo que o
  relógio marcou, mostra o ponteiro e continua reproduzível depois de um encerramento
  forçado.

## Phase 2 — Biblioteca

- CAP/AC: CAP-video-recording-library; AC-video-recording-11, 12, 19
- User-visible outcome: o vídeo aparece no histórico com rótulo, duração e tamanho, abre
  no player do sistema, sobrevive a reiniciar o app, e manter, lixeira, copiar path, abrir
  pasta e salvar permanentemente funcionam nele como nos PNGs. Uma gravação interrompida
  por queda aparece no histórico ao reabrir.
- Implementation: `CatalogKind::Video` com metadados próprios; o item é persistido **antes
  do primeiro byte** com estado de gravação, e `initialize_persistence` reconcilia na
  abertura; escada de validação recebe o tipo de mídia com os nomes PNG preservados como
  wrappers; a varredura de expiração pula item em gravação; pôster gravado no encerramento
  a partir do último frame capturado, como sidecar do vídeo, apagado pelos mesmos dois
  caminhos que apagam o vídeo; histórico ganha filtro, rótulo, prévia pelo pôster e
  "Reproduzir".
- Create: nenhum arquivo novo
- Modify: src-tauri/src/assets/catalog.rs, src-tauri/src/assets/lifecycle.rs,
  src-tauri/src/assets/mod.rs, src-tauri/src/commands.rs,
  src-tauri/tests/asset_lifecycle_contract.rs, src/models.ts, src/native-bridge.ts,
  src/history.ts, src/history.test.ts, src/viewer.ts
- Reuse: `lifecycle::copy_permanently` no caminho PNG literal, `set_item_kept`,
  `purge_trashed`, o marcador `.keep` de `atomic_file::set_marker` (já agnóstico de
  formato), `editor::make_preview_png` sobre o pôster, `opener().open_path`
- Verification: `cargo test --manifest-path src-tauri/Cargo.toml` com os 9 contratos
  existentes verdes **sem edição**, provando que o comportamento PNG não regrediu;
  `npm run test`; smoke de cada ação do histórico sobre um vídeo; matar o processo durante
  a gravação, reabrir e encontrar o parcial no histórico.
- Done when: um vídeo percorre todo o ciclo de vida do histórico sem exceção, o parcial de
  uma queda aparece ao reabrir, e o comportamento dos PNGs continua idêntico.

## Phase 3 — Áudio do sistema e do microfone

- CAP/AC: CAP-video-recording-audio; AC-video-recording-04, 05
- User-visible outcome: o vídeo sai com o som da máquina e a narração de quem grava,
  audíveis em qualquer player, e uma fonte ausente ou desconectada não derruba a gravação.
- Implementation: dois clientes WASAPI, com o microfone convertido pelo próprio motor de
  áudio para a taxa do loopback (nenhum resampler escrito à mão); mixer guiado pela linha
  do tempo, que a cada tique produz exatamente as amostras faltantes e completa com
  silêncio — é o que faz loopback mudo, deriva e desconexão deixarem de ser casos
  especiais; soma em ponto flutuante com corte, sem atenuar as fontes; a thread de áudio é
  a dona exclusiva do encoder e a de vídeo lhe entrega quadros por canal limitado. O
  gerador de silêncio da Fase 1 é substituído pelas fontes reais, sem mexer na estrutura
  do sink writer.
- Create: src-tauri/src/video/audio.rs
- Modify: src-tauri/Cargo.toml, src-tauri/src/commands.rs, src/models.ts,
  src/native-bridge.ts (e a extensão de `src-tauri/src/video/session.rs` e `encoder.rs`,
  criados na Fase 1)
- Verification: `cargo test --manifest-path src-tauri/Cargo.toml` (mixer, alinhamento e
  degradação por fonte); `npm run test`; smoke de 10 min com som na máquina e narração
  conferindo alinhamento no início, no meio e no fim e o número de faixas do arquivo;
  smoke com o microfone desconectado no meio e com o acesso ao microfone bloqueado nas
  configurações do Windows.
- Done when: um vídeo de 10 min tem os dois áudios audíveis em **uma** faixa, ainda
  alinhados no fim, e nenhuma falha de fonte interrompe a gravação.

## Phase 4 — HUD ao vivo e encerramento visível

- CAP/AC: CAP-video-recording-hud; AC-video-recording-09, 10, 18
- User-visible outcome: durante a gravação o operador vê tempo corrido, tamanho já escrito
  em disco e quais fontes de áudio estão ativas; silencia uma fonte sem interromper; Parar
  e Cancelar respondem na hora com estado visível, e Cancelar não deixa arquivo.
- Implementation: HUD de vídeo na janela `recording` que já existe, montado uma vez e
  atualizado por tique como o de sequência, sem barra de progresso rumo a um fim que não
  existe; a janela é redimensionada antes de mostrar, e `position_recording_hud` já lê
  `outer_size()`, então não precisa mudar; o painel de conclusão ganha a forma final.
- Create: src/video-overlay.ts, src/video-overlay.test.ts
- Modify: src/app.ts (e a extensão de `src/video-ready.ts`, criado na Fase 1)
- Reuse: `src/recording-overlay.ts` como molde de HUD que não repinta,
  `shell::position_recording_hud`
- Verification: `npm run test` (funções puras de formatação, cópia e estado); smoke dos
  dois gestos e do mudo por fonte durante uma gravação real.
- Done when: o HUD mostra apenas grandezas que crescem, os chips refletem as fontes reais,
  o mudo não interrompe a gravação e Cancelar não deixa arquivo.
