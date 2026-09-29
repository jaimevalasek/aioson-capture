---
feature: video-recording
verdict: fail
verified_at: 2026-09-27T00:27:22Z
production_entry: C:\dev\playapps\aioson-capture\src-tauri\target\release\aioson-capture.exe (release 0.3.0, mesmo binário do NSIS `Aioson Capture_0.3.0_x64-setup.exe`)
---

# QA — video-recording (D4/D5 + regressão)

## Verdict and blocking findings

**FAIL por evidência de operador ainda pendente. Nenhum defeito de implementação reproduzido.**

O release abriu normalmente e foi dirigido pelo QA via CDP. A entrada no overlay e no painel foi por `Input.dispatchMouseEvent`/`dispatchKeyEvent`, isto é, a entrada do renderer que passa pelo código real. O `SendInput` do Windows é bloqueado pelo antivírus desta máquina. Resultado: **20 de 28 ACs em PASS** com evidência de produção. Os 8 restantes dependem de observação humana. O dono começou esse smoke nesta rodada e confirmou AC-27 (sem tela preta, inclusive no monitor afetado) e AC-19 (duplo clique abre o player). O restante fica para depois.

| ID | Grau | Constatação | Para resolver |
|---|---|---|---|
| QA-VIDEO-EVIDENCE-03 | Bloqueante do Gate D (não é defeito) | Faltam as observações de operador de AC-04, AC-05, AC-06, AC-13, AC-20, AC-22, AC-24 e AC-25: atalho global com foco em outro app, cor da moldura na tela, Narrador, narração no microfone, microfone desconectado, falha real, WhatsApp/Telegram | O dono executa o roteiro em "Encaminhamento" **com o NSIS novo instalado**. O app instalado hoje é de 23/09 e não tem D4/D5. |

Não há pacote de correção para @dev: nenhum comportamento contrariou o PRD.

## CAP/AC evidence table

| CAP | AC | Result | Evidence |
|---|---|---|---|
| CAP-video-recording-session | AC-video-recording-01 | PASS | No release, o clique em `[data-mode="video"]` do launcher e o clique em `[data-action="chrome-video"]` da barra principal abriram a seleção `mode: video` com a imagem do display. Com 2 monitores, Tab troca de display (168–187 ms). `src/quick-launcher.test.ts` passou. |
| CAP-video-recording-session | AC-video-recording-02 | PASS | Soltar o mouse só armou: sem sessão, arquivo ou item por mais de 2,5 s. O início veio pelo botão Iniciar e, na sequência, pelo Enter. O MP4 de 7,19 s não contém a espera armada e foi decodificado no WebView2. Contratos `only_the_start_creates_a_recording_session`, `a_failed_video_start_leaves_no_catalog_item_or_file` e `video_contract` passaram. |
| CAP-video-recording-session | AC-video-recording-03 | PASS | Duas gravações de 10 min pelo HUD real terminaram só no Parar: 600 003 ms sem carga e 599 101 ms com 16 threads a 100%. A primeira tentativa parou em 162 s por gesto do dono, confirmado por ele. O registro de ações da segunda tentativa mostra só os cliques de QA. |
| CAP-video-recording-session | AC-video-recording-13 | PENDENTE | `video_contract` 31/31 cobre encoder ausente, perda de região e disco. O smoke de uma falha real (monitor desligado ou Win+L gravando) fica com o operador. |
| CAP-video-recording-session | AC-video-recording-14 | PASS | Quadro decodificado do MP4 comparado ao PNG da mesma área: o ponteiro (mãozinha) aparece gravado na posição do cursor (128,83 local). A folha visual foi inspecionada. |
| CAP-video-recording-session | AC-video-recording-15 | PASS | Sob carga: arquivo 598 763 ms, HUD 09:58, tela de pronto 599 101 ms. O HUD avançou exatamente 30 s a cada 30 s de relógio de parede do início ao fim. Sem carga: arquivo 599 936 ms, HUD 09:59, relógio de parede 600 211 ms. |
| CAP-video-recording-audio | AC-video-recording-04 | PENDENTE | Medido no arquivo real, faixa única estéreo: só o sistema dá RMS 0,105, só o microfone 0,159 (ambiente) e as duas mudas 0,000. Probe nativo com pico de 17 599 e 0 com mudo. A narração audível e a sincronia de ouvido ficam com o operador. |
| CAP-video-recording-audio | AC-video-recording-05 | PENDENTE | O mudo por fonte no HUD real tira só aquela fonte (sistema 0,105 com o microfone mudo) e a gravação continua (`phase: recording`). O smoke com o microfone desconectado fica com o operador. |
| CAP-video-recording-artifact | AC-video-recording-06 | PENDENTE | MP4 H.264 decodificado pelo WebView2; o Windows Shell lê a duração do arquivo finalizado. O dono confirmou que abre no player do Windows. WhatsApp e Telegram ficam com o operador. |
| CAP-video-recording-artifact | AC-video-recording-07 | PASS | Quadro × PNG: diferença média de 6,9 por canal (cerca de 31 dB); texto da interface e do caminho `C:\dev\aioson` legível em tamanho real. Tamanho medido em 10 min: 1,44, 1,56 e 3,18 MB/min, abaixo de 10 MB. |
| CAP-video-recording-artifact | AC-video-recording-08 | PASS | O clique em "Copiar path" na tela de pronto deixou no clipboard `"D:\Prints\Capturas\capture-…mp4"` (absoluto, entre aspas). |
| CAP-video-recording-artifact | AC-video-recording-16 | PASS | `Stop-Process -Force` depois de 4 s gravando: o parcial reproduz no WebView2 (3,93 s, 480×270) e reaparece no histórico ao reabrir (`status: partial`, `recording_interrupted`). |
| CAP-video-recording-artifact | AC-video-recording-17 | PASS | Área arrastada de 333×211 → região armada e MP4 de 332×210 com a mesma origem. Melhor alinhamento quadro × PNG com deslocamento (0,0) e 0/210 pixels pretos na coluna direita. `video_contract` (região ímpar) passou. |
| CAP-video-recording-hud | AC-video-recording-09 | PASS | Amostras do HUD real: relógio de 00:28 a 09:58 e disco de 842 KB a 15,5 MB, sem teto nem barra de fim. `src/video-overlay.test.ts` passou. |
| CAP-video-recording-hud | AC-video-recording-10 | PASS | Parar leva ao "Vídeo pronto". Cancelar gravando e Cancelar pausado não deixaram arquivo nem item. O estado `closing` está coberto em `video-overlay.test.ts`. |
| CAP-video-recording-hud | AC-video-recording-18 | PASS | Tela de pronto: "Vídeo pronto · 7.2 s · 124 KB · Região 332 × 210 · MP4 · H.264 · Copiar path", sem revisão de frames. |
| CAP-video-recording-library | AC-video-recording-11 | PASS | Item "Vídeo · 0:07" com `durationMs` e `sizeBytes`. Ele persistiu a dois reinícios do app, e `read_history_item_preview` devolveu um PNG de pôster com 126 714 bytes. `history.test.ts` passou. |
| CAP-video-recording-library | AC-video-recording-12 | PASS | Pelos comandos reais: restaurar da lixeira, Keep (expiração nula), tirar o Keep, lixeira. Copiar path pela tela de pronto. `asset_lifecycle_contract` 18/18 (ver nota de teste intermitente). |
| CAP-video-recording-library | AC-video-recording-19 | PASS | O dono confirmou que o duplo clique no vídeo do histórico abre o player do Windows. `history.test.ts` cobre o destino por tipo. |
| CAP-video-recording-pause | AC-video-recording-20 | PENDENTE | HUD real: Pausar → "Pausado · tempo gravado congelado" com Continuar, Cancelar e Parar, e o relógio parado (00:08 → 00:08 em 2,5 s). O mudo mudou de estado sem interromper. O Narrador fica com o operador. |
| CAP-video-recording-pause | AC-video-recording-21 | PASS | Duas pausas: arquivo de 10 304 ms, pronto 10 288 ms, para 14 451 ms de relógio com 4 s pausados. Probe nativo: 13 089 ms gravados em 23 166 ms, com os 10 s de pausa excluídos. Som presente antes e depois da emenda (RMS 0,139 e 0,151). |
| CAP-video-recording-pause | AC-video-recording-22 | PENDENTE | Duas pausas no mesmo arquivo, Parar pausado entrega o MP4 e Cancelar pausado não deixa arquivo. O atalho Ctrl+Shift+6 pausado fica com o operador. |
| CAP-video-recording-pause | AC-video-recording-23 | PASS | Queda forçada durante a pausa: o arquivo não cresceu na pausa (60 934 B), o parcial reproduz 3,63 s sem o trecho pausado e aparece no histórico ao reabrir. |
| CAP-video-recording-armed-start | AC-video-recording-24 | PENDENTE | Armado sem sessão, arquivo ou item. As 4 faixas nativas têm afinidade 17 (fora da captura) e `WS_EX_TRANSPARENT` (clique passa). O painel diz "Vídeo pronto para gravar 332 × 210 px Cancelar Iniciar Prepare a tela · Ctrl+Shift+6 ou Iniciar começa · Esc cancela", com foco em Iniciar e `aria-label`. A cor verde vista na tela, o clique real sob a região e o Narrador ficam com o operador. |
| CAP-video-recording-armed-start | AC-video-recording-25 | PENDENTE | Iniciar e Enter iniciam. Dois inícios simultâneos geram `ok` + `recording_not_armed` e 1 item. A sequência tem `startedAtMs` 15 ms depois do Enter e o primeiro PNG depois dele. O HUD e a moldura ficaram com afinidade 17 ao gravar. O atalho global com foco em outro app e o vermelho na tela ficam com o operador. |
| CAP-video-recording-armed-start | AC-video-recording-26 | PASS | Cancelar, Esc e o fechamento do painel (caminho do Alt+F4) desarmam sem arquivo nem item: a moldura some, a janela principal volta e o atalho abre uma nova seleção. Com a região armada, as entradas de screenshot, de sequência e do launcher mantêm o painel à frente, sem nova seleção, e a região intacta. |
| CAP-video-recording-selection | AC-video-recording-27 | PASS | Três modos nos dois monitores (1920×1080 e 2560×1080): fundo em 224–303 ms, área cliente igual ao display, fundo do tamanho do display com conteúdo, também depois das gravações e após Tab. O dono confirmou sem tela preta nos dois monitores e no monitor/driver afetado. Latência em 4K não medida (sem monitor 4K), risco declarado. |
| CAP-video-recording-selection | AC-video-recording-28 | PASS | O PNG tem exatamente a área arrastada (333×211) e o quadro do MP4 da mesma área está alinhado (0,0). O PNG traz o tooltip aberto no instante do atalho. Recorte com origem negativa e escala 1,25 em `screenshot_contract`; escala desatualizada em `capture-overlay.test.ts`. |

## Commands executed and results

- `aioson preflight . --agent=qa --feature=video-recording`: BLOCKED por falta de evidência de QA, como esperado antes desta rodada.
- `aioson prototype:check . --feature=video-recording --strict`: not_applicable.
- `aioson ac:test-audit . --feature=video-recording --strict`: PASS 28/28.
- `aioson review:status . --feature=video-recording`: Sheldon PASS. SHA-256 atual do PRD: `45a8d96de591a501e7e24ed25833258f964bbe481640709a68510f38585fee39`.
- `npm run test -- src/capture-overlay.test.ts src/armed-overlay.test.ts src/video-overlay.test.ts src/quick-launcher.test.ts src/chrome.test.ts src/history.test.ts src/video-ready.test.ts`: PASS 92/92.
- `cargo test -j 2 --lib`: PASS 82/82.
- `cargo test -j 2 --test asset_lifecycle_contract`: 1ª execução FAIL em `purging_a_sequence_also_removes_its_now_empty_folder` (linha 140); passou isolado e passou na suíte completa em seguida (18/18).
- `cargo test -j 2 --no-fail-fast --test quick_access_contract --test screenshot_contract --test video_contract --test sequence_contract --test review_contract --test windows_contract`: PASS (20, 14, 31, 9, 2, 4).
- `cargo test --test native_video_probe native_video_probe_captures_real_audio_from_both_sources -- --ignored --nocapture`: PASS; pico de 17 599 com as fontes ativas, 0 com as duas mudas.
- Smoke do release (scripts de QA em scratchpad: `qa-smoke.mjs`, `qa-decode.mjs`, `qa-frames.mjs`, `qa-crash.mjs`, `qa-long.mjs`, `qa-more.mjs`, `qa-sources.mjs`, `qa-library.mjs`, `qa-affinity.mjs` e `smoke2.mjs` reexecutado): todas as checagens de comportamento passaram. As falhas intermediárias eram limiares ou referências do script (explicadas abaixo), não do app.

## Production-path smoke

- Entry: `src-tauri\target\release\aioson-capture.exe`, aberto normalmente com `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`, dois monitores reais.
- Trigger: clique em "Gravar vídeo" no launcher e na barra principal; arraste no overlay; clique em Iniciar e Enter no painel; Pausar, mudo, Parar e Cancelar no HUD; Copiar path na tela de pronto; queda forçada do processo.
- Real boundary: IPC Tauri → `begin_selection`/`capture_backdrop` (DXGI) → `arm_recording` → `start_armed` → `video::session::run` (DXGI + WASAPI + Media Foundation) → `finalize_video` → catálogo em disco → clipboard.
- State change: MP4s e PNGs em `D:\Prints\Capturas`; itens no catálogo (`ready`/`partial`); clipboard com o path entre aspas; nenhum arquivo depois de Cancelar.
- Visible result: overlay com a imagem do display, painel armado com texto e foco em Iniciar, HUD com relógio e disco, tela "Vídeo pronto" com duração, tamanho e path. O MP4 decodificado mostra a área arrastada, o ponteiro e o áudio.

## Prototype fidelity and approved deviations

PRD e plano declaram `prototype_status: none`. A baseline visual é o comportamento existente. Desvios aprovados no plano: nenhum. Mudança visível deste ciclo: o tamanho do painel passou a trazer "px", o que reforça o "tamanho em pixels" do AC-24.

## Prototype binding resolution

Current owner/path: none / none. Referência histórica excluída: `.aioson/briefings/aioson-capture/prototype.html`, de outra feature. Identidade: `.aioson/context/identity.md`.

## Engineering-control evidence and recovery result

- **Concorrência do início armado:** dois `start_armed_recording` simultâneos pelo release geraram `ok` + `recording_not_armed` e um único item. Contratos de `take_armed` sob corrida e de rollback (`a_failed_video_start…`, `a_failed_sequence_start…`) passaram. Um início que falha de verdade (encoder) não pôde ser forçado nesta máquina; está coberto por contrato e revisão de código.
- **Foco e reentrada:** as entradas de outro modo e o launcher mantêm o painel à frente. Cancelar, Esc e o fechamento do painel voltam a `idle`.
- **Fidelidade geométrica:** PNG = área arrastada; quadro do MP4 alinhado (0,0); ajuste par só à direita e embaixo; janela = display nos dois monitores.
- **Memória e latência da imagem congelada:** 217–303 ms no 2560×1080. 4K não disponível (risco declarado).
- **Caminho sem imagem:** coberto por `capture-overlay.test.ts` e `screenshot_contract`; não forçável no release.
- **Captura sem a UI do app:** com o app aberto, as 4 janelas estão fora da captura (afinidade 17). Durante a gravação, HUD e moldura ficaram com 17. Uma janela escondida depois de ter sido mostrada lê 0, mas volta a 17 quando visível. Rastreado passo a passo (`qa-affinity.mjs`), sem impacto no que é capturado.
- **Recuperação:** quedas durante a gravação e a pausa deixam parcial reproduzível e reconciliado no histórico.
- **Regressão de pausa e vídeo:** pausa dupla, Parar e Cancelar pausados, 10 min sem teto sob carga, áudio e mudo verificados pelo caminho armado.

## Regression and security notes

- **Low — teste intermitente pré-existente:** `asset_lifecycle_contract::purging_a_sequence_also_removes_its_now_empty_folder` falhou 1 vez em 3, na asserção `!sequence_dir.exists()`. O teste é do commit inicial e `src-tauri/src/assets/lifecycle.rs` não mudou nesta feature. Hipótese: handle transitório (antivírus) sobre PNG recém-criado sob execução paralela. Não bloqueia.
- **Low — parcial recuperado sem duração:** depois de uma queda, o item volta como "Vídeo · interrompido" com `durationMs: 0`, e o Windows Shell não lê a duração do fMP4 interrompido. O Chromium reproduz o arquivo normalmente (3,9 s e 3,6 s). O comportamento vem da reconciliação de 2026-09-23, não deste ciclo. Os ACs 16 e 23 não exigem duração no item.
- **Parada aos 162 s na 1ª rodada longa:** gesto do dono (clique ou atalho), confirmado por ele. Sem reprodução em duas rodadas de 10 min instrumentadas.
- **Falhas intermediárias do script, não do app:**
  - Limiar de ponteiro sensível a conteúdo vivo; resolvido por inspeção visual.
  - Limiar de áudio com som de fundo já tocando; resolvido medindo por fonte.
  - Relógio de parede contando o preparo do encoder.
  - Comparação com o display inicial enquanto o mouse do dono levava a seleção ao outro monitor. O app seguiu o cursor como o AC-27 pede.
  - Leitura de título acentuado pelo PowerShell.
- **Segurança:** sem superfície sensível nova. A porta de depuração do WebView2 só existiu durante o smoke e foi fechada; o app instalado foi restaurado.

## Encaminhamento

1. **Dono, antes de testar:** instalar `src-tauri\target\release\bundle\nsis\Aioson Capture_0.3.0_x64-setup.exe`. O app instalado hoje é de 23/09, sem D4/D5.
2. **Roteiro de operador pendente:**
   - AC-25/22: Ctrl+Shift+6 e Ctrl+Shift+3 iniciam com foco em outro app e param, inclusive pausado.
   - AC-24/25: moldura fina verde → vermelha na tela, sem sombra, e clique numa janela sob a região armada.
   - AC-20/24: Narrador no painel e no HUD.
   - AC-04/06: narração audível e em sincronia; envio e reprodução no WhatsApp e no Telegram.
   - AC-05/13: microfone desconectado; monitor desligado ou Win+L durante a gravação.
3. **QA seguinte:** com as respostas do dono, reavaliar só esses 8 ACs. O restante já tem PASS nesta rodada. Não há pacote para @dev.
4. **@product (pedido novo, fora deste PRD):** o dono sugeriu, verbatim:
   - "e se mudasse para ctrl + space para selecionar a área e depois ter as opções de gravar 30s, print normal e gravar o video?"
   - "o visualizador direto dentro do capture para o usuário ver na hora como ficou e opção de copiar o link ou o arquivo, link para colar no terminal o link caminho do video e copiar o video em si para enviar via whatsapp ou telegram"

   Hoje o PRD põe "Reproduzir o vídeo dentro do app com controles próprios" fora de escopo e não prevê copiar o arquivo. Isso exige nova decisão de produto antes de qualquer implementação.
