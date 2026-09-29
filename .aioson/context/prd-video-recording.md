---
feature: video-recording
classification: MEDIUM
feature_completeness: required
product_scope: approved
prd_ready: approved
sheldon_review: approved
prototype: null
prototype_status: none
prototype_feature: null
identity: .aioson/context/identity.md
identity_status: project
---

# PRD — Gravação de vídeo real

## Visão

O Aioson Capture reúne PNG, sequência de frames e vídeo MP4 de uma região da tela,
com áudio e path pronto para compartilhar. O vídeo registra movimento que os PNGs
não mostram, como um bug em transição ou um fluxo de várias telas.

Durante uma gravação de vídeo, o operador precisa poder deixar de gravar uma espera
ou um trecho sem interesse e continuar no mesmo arquivo. O resultado contém apenas
os intervalos úteis, em ordem, com imagem e áudio sincronizados, pronto para enviar
a uma IA ou a outra pessoa por WhatsApp ou Telegram.

A gravação começa quando o operador decide, não quando ele solta o mouse. Escolher a
região e começar a gravar são dois gestos: entre eles a tela fica livre para
preparar o conteúdo. Ao escolher a região, o operador vê o conteúdo real do monitor
em que está, e o arquivo contém exatamente a área que ele arrastou.

## Problema e usuários

**Usuário:** o desenvolvedor no Windows que já usa o app, alterna entre IDE,
browser e terminal e grava demonstrações ou falhas para compartilhar.

**Problema observado:** o modo de vídeo grava continuamente do início ao fim.
Quando há uma espera ou um trecho sem interesse, o arquivo inclui imagem e áudio
desnecessários. O modo `Gravar 30 s`, que produz PNGs por mudança, não resolve
essa necessidade de um vídeo contínuo com os trechos úteis unidos.

**Custo atual:** arquivo maior e mais demorado para assistir ou enviar, ou edição
posterior em outra ferramenta para remover os trechos sem interesse.

**Problemas observados pelo dono em 2026-09-26:**

- Em Gravar vídeo e Gravar 30 s, soltar o mouse já iniciava a gravação. Os primeiros
  segundos do arquivo mostravam o operador indo até a janela que queria gravar, e na
  sequência de 30 s esse deslocamento consumia parte do tempo disponível.
- Em alguns monitores a seleção de região deixava a tela inteira preta. O operador não
  via o conteúdo que queria gravar ou capturar em PNG.
- A seleção ficava deslocada do monitor: a área gravada ou capturada não coincidia
  exatamente com a arrastada.

## Origem e promessas

Fontes diretas: pedido inicial do dono em 2026-09-02 (`SRC-owner-request`), pedido
de Pausar/Continuar em 2026-09-23 (`SRC-owner-pause`) e pedido de 2026-09-26 sobre o
início da gravação e a seleção de região (`SRC-owner-armed-start` e
`SRC-owner-selection-black`, decisões D4 e D5). Todos estão registrados verbatim em
`.aioson/context/features/video-recording/owner-decisions.md`. Não há briefing nem
protótipo para esta feature.

D4 e D5 alcançam também os outros modos porque a seleção é compartilhada. O início
armado vale para Gravar vídeo e para Gravar 30 s, que o dono citou juntos. A seleção
sem tela preta vale para os três modos, incluindo o screenshot ("para gravar ou tirar
print").

| Promessa | Decisão de produto | CAP / AC | Evidência ou justificativa |
|---|---|---|---|
| PROM-video-recording-01 — "gravar pequenos vídeos reais" | required | CAP-video-recording-session / AC-video-recording-01, AC-video-recording-02 | Vídeo reproduzível, não sequência de frames |
| PROM-video-recording-02 — "qualidade excelente e tamanho bem pequeno" | required | CAP-video-recording-artifact / AC-video-recording-06, AC-video-recording-07 | Traduzida em piso de legibilidade e teto de tamanho mensuráveis |
| PROM-video-recording-03 — "sem limite de tempo" | required | CAP-video-recording-session / AC-video-recording-03; CAP-video-recording-hud / AC-video-recording-09 | Sem teto de duração; o custo passa a ser visível em vez de limitado |
| PROM-video-recording-04 — "enviar para a IA analisar" | required | CAP-video-recording-artifact / AC-video-recording-06, AC-video-recording-08 | Arquivo MP4 e path copiável permitem entregar o vídeo ao destino escolhido pelo operador |
| PROM-video-recording-05 — "mostrar alguma funcionalidade e enviar via WhatsApp ou Telegram" | required | CAP-video-recording-artifact / AC-video-recording-06; CAP-video-recording-audio / AC-video-recording-04 | O formato MP4 decidido em D1 é verificado nos dois destinos; áudio permite narrar a demonstração |
| D1 — container/codec MP4/H.264 | required | CAP-video-recording-artifact / AC-video-recording-06 | Decisão do dono; fecha o conflito entre ".webm" pedido e o destino WhatsApp |
| D2 — áudio do sistema + microfone | required | CAP-video-recording-audio / AC-video-recording-04, AC-video-recording-05 | Decisão do dono |
| D3 — sem limite de tempo | required | CAP-video-recording-session / AC-video-recording-03 | Decisão do dono |
| PROM-video-recording-06 — "pausar e continuar após clicar em iniciar" | required | CAP-video-recording-pause / AC-video-recording-20, AC-video-recording-21, AC-video-recording-22, AC-video-recording-23 | `SRC-owner-pause`; excluir os intervalos inúteis de imagem e áudio do mesmo MP4 |
| PROM-video-recording-07 — "no video e gravar não dá o play automatico para ter a tecla para iniciar a gravação" | required | CAP-video-recording-armed-start / AC-video-recording-02, AC-video-recording-24, AC-video-recording-25, AC-video-recording-26 | `SRC-owner-armed-start`; vale para Gravar vídeo e Gravar 30 s |
| PROM-video-recording-08 — "em alguns casos ele até está deixando a tela toda preta daí não dá para ver o conteúdo a ser selecionado para gravar ou tirar print" | required | CAP-video-recording-selection / AC-video-recording-27, AC-video-recording-28 | `SRC-owner-selection-black`; vale para os três modos |
| PROM-video-recording-09 — "tente melhorar a questão da área selecionada dos monitores" | required | CAP-video-recording-selection / AC-video-recording-27, AC-video-recording-28 | `SRC-owner-selection-black`; a região entregue coincide com a arrastada em cada monitor |
| D4 — início armado | required | CAP-video-recording-armed-start / AC-video-recording-24, AC-video-recording-25 | Decisão do dono; o atalho global de cada modo seleciona, inicia e para |
| D5 — seleção sobre imagem congelada e moldura fora da captura | required | CAP-video-recording-selection / AC-video-recording-27, AC-video-recording-28; CAP-video-recording-armed-start / AC-video-recording-24 | Decisão do dono; o screenshot sai da mesma imagem vista ao arrastar |

## Feature Capability Map

| CAP | Resultado prometido | Ator / gatilho | Decisão de escopo | Justificativa |
|---|---|---|---|---|
| CAP-video-recording-session | Gravar a região selecionada como vídeo, do início ao fim, sem teto de duração, com o ponteiro do mouse visível e em tempo real | Operador, pelo launcher ou por atalho global | required | É a capacidade pedida; sem ela nada mais existe. Sem ponteiro não se demonstra funcionalidade, e sem tempo real o arquivo mente sobre o que aconteceu |
| CAP-video-recording-audio | Capturar áudio do sistema e do microfone na mesma gravação, com mudo independente por fonte | Operador, antes ou durante a gravação | required | D2; sem áudio a demonstração para uma pessoa perde metade do sentido. O mudo por fonte vai além da promessa literal e fica por consequência de D3: sem teto de duração, uma notificação sonora ou alguém entrando na sala arruinaria uma gravação longa que não se refaz de graça |
| CAP-video-recording-artifact | Produzir um `.mp4` H.264 reproduzível, legível e pequeno, com path absoluto copiável | Sistema, ao encerrar a gravação | required | D1 + PROM-02/04/05; é o que o operador de fato envia |
| CAP-video-recording-hud | Mostrar ao vivo o custo da gravação (tempo, tamanho em disco, fontes de áudio ativas) e permitir parar ou cancelar | Operador, durante a gravação | required | Sem limite de tempo, o feedback de custo substitui o teto que foi removido |
| CAP-video-recording-library | Tratar o vídeo como os demais ativos: histórico, retenção, manter, lixeira, cópia permanente, abrir pasta | Operador, na biblioteca | required | Um arquivo fora do catálogo repete o problema que motivou a feature |
| CAP-video-recording-pause | Pausar e continuar uma gravação em curso, omitindo do MP4 imagem, áudio e duração dos intervalos pausados | Operador, no HUD após iniciar o vídeo | required | Evita enviar espera e trechos inúteis sem exigir editor de vídeo posterior |
| CAP-video-recording-armed-start | Depois de escolher a região em Gravar vídeo ou Gravar 30 s, manter a região marcada e a tela utilizável até o operador iniciar pelo atalho global do modo, pelo Enter ou pelo botão Iniciar | Operador, entre soltar o mouse e iniciar | required | D4. O operador prepara a janela a gravar antes do primeiro quadro, e a sequência de 30 s não perde tempo com isso |
| CAP-video-recording-selection | Mostrar na seleção de região o conteúdo real do monitor ativo, cobrindo exatamente esse monitor, e entregar no arquivo a área exata que foi arrastada | Operador, ao abrir a seleção em qualquer um dos três modos | required | D5. Sem ver o conteúdo o operador não consegue escolher a região; uma região deslocada entrega um arquivo diferente do escolhido |

## Current System Fit

| CAP | Existing behavior / evidence | Fit decision | Required product delta |
|---|---|---|---|
| CAP-video-recording-session | `src/quick-launcher.ts` oferece três modos; `src-tauri/src/video/session.rs::run` grava até Parar/Cancelar, sem teto; `src-tauri/src/video/encoder.rs::VIDEO_FRAMES_PER_SECOND` vale 30 no commit `aaeff15` e 20 na árvore de trabalho (ajuste de 2026-09-23 registrado no dossiê). No commit `aaeff15`, soltar o mouse chamava `start_video_recording` e a gravação começava na hora | extend | Preservar ponteiro, cadência e os outros dois modos. A sessão passa a nascer do início armado (CAP-video-recording-armed-start), não de soltar o mouse |
| CAP-video-recording-audio | `src-tauri/src/video/audio.rs` captura sistema e microfone; `src-tauri/src/video/session.rs::encode_loop` entrega uma faixa mixada | reuse | Preservar as duas fontes, o mudo por fonte e sua indicação no HUD |
| CAP-video-recording-artifact | `src-tauri/src/video/encoder.rs` produz MP4 H.264 fragmentado; `src-tauri/src/commands.rs` entrega path copiável e resultado ao parar | reuse | Preservar formato, arquivo parcial reproduzível, legibilidade e ciclo de conclusão |
| CAP-video-recording-hud | `src/video-overlay.ts::videoHudMarkup` mostra relógio, disco, fontes, Parar e Cancelar. No commit `aaeff15` não oferece Pausar; a árvore de trabalho já o oferece (ver CAP-video-recording-pause) | reuse | Preservar os controles e indicadores atuais, sem prometer teto de duração |
| CAP-video-recording-library | `src/history.ts`, `src-tauri/src/assets/catalog.rs` e `src-tauri/src/assets/lifecycle.rs` já tratam vídeo, retenção, lixeira e player do sistema | reuse | Preservar histórico e política de retenção para o mesmo MP4 após pausas |
| CAP-video-recording-pause | No commit `aaeff15`, `src/video-overlay.ts` não oferece Pausar/Continuar, `src-tauri/src/shell.rs` só sinaliza running/stop/cancel, `src-tauri/src/video/session.rs` usa um relógio contínuo para quadros e áudio e `src/models.ts::VideoProgress` não distingue pausa. A árvore de trabalho já tem a pausa entregue por @dev em 2026-09-23 (`pause_video_recording`/`resume_video_recording` em `src-tauri/src/commands.rs`, `videoPauseAction` em `src/video-overlay.ts`, `VideoProgress.phase`), com QA FAIL por evidência de runtime incompleta e sem defeito reproduzido | extend | Expor pausa e retomada no HUD; durante a pausa não acrescentar imagem nem áudio ao vídeo, manter o tempo gravado parado e retomar no mesmo arquivo sem intervalo vazio |
| CAP-video-recording-armed-start | No commit `aaeff15`, `src/capture-overlay.ts::finishSelection` chamava `startVideoRecording`/`startSequenceRecording` no `pointerup`, e o atalho global de vídeo ou de sequência em `src-tauri/src/shell.rs::run` só abria a seleção ou parava a gravação. A árvore de trabalho já tem o início armado, entregue por @dev a pedido direto do dono (`arm_recording`, `start_armed_recording`, `src/armed-overlay.ts`, `src-tauri/src/region_frame.rs`), pendente de Sheldon e QA | extend | Soltar o mouse passa a marcar a região. O painel do modo oferece Iniciar e Cancelar, e o mesmo atalho global do modo ganha a ação de iniciar entre abrir a seleção e parar. Nenhum atalho novo é criado |
| CAP-video-recording-selection | No commit `aaeff15`, o overlay (`src/capture-overlay.ts`, janela `capture` de `src-tauri/src/shell.rs`) era transparente sobre a tela viva e alternava "ignorar o mouse" entre gravações. Medição no app real em 2026-09-26 mostrou a área útil da janela em (8, 1) em relação ao monitor, 8 px dentro do monitor vizinho. A árvore de trabalho já pinta a imagem congelada do monitor (`read_capture_backdrop`) e alinha a janela ao monitor, pendente de Sheldon e QA | extend | A seleção mostra a imagem do monitor tirada no instante do atalho, cobre exatamente o monitor ativo e mapeia o arraste para a área física exata. O screenshot sai da mesma imagem vista |

## Escopo do MVP

1. Terceiro modo de captura ("Gravar vídeo") no launcher e em atalho global próprio, usando a seleção de região que já existe.
2. Gravação sem teto de duração, encerrada por Parar, por Cancelar ou pelo atalho de gravação.
3. Áudio do sistema e do microfone capturados na mesma gravação, cada um com mudo independente e estado visível.
4. Saída `.mp4` H.264 reproduzível em tempo real, com ponteiro do mouse, faixa de áudio única e path absoluto copiável pelo mesmo gesto dos PNGs.
5. HUD ao vivo com tempo efetivamente gravado, tamanho já escrito em disco e fontes de áudio ativas.
6. Vídeo no histórico com retenção, manter, lixeira, cópia permanente e abrir pasta, como os demais ativos.
7. Estado "vídeo pronto" ao parar, com duração, tamanho e cópia do path, sem passar pela revisão de frames.
8. Degradação explícita e visível quando uma fonte de áudio, o encoder ou o espaço em disco falta, e arquivo reproduzível mesmo depois de uma queda do app.
9. Pausar/Continuar no HUD do vídeo após Iniciar, quantas vezes necessário, omitindo os intervalos pausados do mesmo MP4. O relógio mostra a duração efetivamente gravada.
10. Início armado em Gravar vídeo e Gravar 30 s. Soltar o mouse marca a região com uma moldura fora da captura e abre um painel com o modo, o tamanho da região, Iniciar, Cancelar e o atalho configurado. A gravação começa pelo atalho global do modo, pelo Enter no painel ou por Iniciar.
11. Seleção de região sobre a imagem do monitor tirada no instante do atalho, nos três modos, cobrindo exatamente o monitor ativo e acompanhando a troca de monitor. A área gravada ou capturada é a arrastada, e o screenshot sai dessa mesma imagem.

## Fora de escopo

- Edição posterior de vídeo: cortar, aparar, anotar, acelerar, legendar. Pausar durante a captura é parte do fluxo de gravação, sem editor posterior.
- Exportar para `.webm`, GIF ou qualquer segundo formato. Decidido em D1; reabrir exige nova decisão do dono.
- Gravar tela inteira ou janela específica sem passar pela seleção de região.
- Escolher dispositivo de áudio, medir nível de entrada ou mixar volumes por fonte — o MVP usa os dispositivos padrão do sistema e oferece apenas mudo.
- Webcam, picture-in-picture, marca d'água, realce de cliques ou ponteiro ampliado. O ponteiro comum é gravado (RULE-video-recording-11); o que fica de fora é qualquer efeito sobre ele.
- Reproduzir o vídeo dentro do app com controles próprios; abrir no player do sistema resolve o MVP.
- Upload, compartilhamento direto para mensageiros ou integração com API de IA.
- Transcrição ou extração automática de frames a partir do vídeo.
- Controle de pausa para a sequência de PNGs de 30 s; a pausa pedida se aplica somente ao vídeo MP4 e fica no HUD. A sequência compartilha apenas o início armado (D4).
- Qualquer atalho global novo. Iniciar reaproveita o atalho que cada modo já tem.
- Contagem regressiva antes do início, início agendado ou início por outra tecla fixa.
- Atualizar a imagem da seleção enquanto o operador arrasta. Ela é a do instante do atalho; o conteúdo vivo volta a aparecer quando a região é armada.
- Mover ou redimensionar a região depois de armada. Para refazer, o operador cancela e seleciona de novo.

## Fluxos do usuário

### Gravar e enviar

1. O operador aciona "Gravar vídeo" no launcher ou pelo atalho global.
2. A seleção de região abre exatamente como nos outros modos, incluindo troca de monitor. O fundo é a imagem do monitor tirada no instante do atalho, com o conteúdo visível.
3. Ao soltar o mouse (ou Enter), a região fica armada. A seleção sai da frente, uma moldura marca a região sem entrar na captura e o painel mostra "Vídeo pronto para gravar", o tamanho, Iniciar, Cancelar e o atalho de vídeo configurado. Nada está gravando: o operador clica, troca de janela e prepara o conteúdo.
4. O operador inicia pelo atalho de vídeo (com o foco em qualquer janela), pelo Enter no painel ou por Iniciar. A moldura passa ao estado de gravação e o painel vira o HUD de vídeo. Se o início falhar, a região continua armada e o painel mostra o motivo, para tentar de novo ou cancelar.
5. Durante a gravação o HUD mostra tempo gravado, tamanho em disco e quais fontes de áudio estão ativas; o operador pode silenciar o microfone ou o áudio do sistema sem interromper.
6. Ao chegar a um trecho sem interesse, o operador aciona Pausar. O HUD anuncia o estado pausado e mantém o relógio de tempo gravado parado. Continuar retoma imagem e som no mesmo arquivo; o operador pode repetir o ciclo.
7. O operador para pela HUD ou pelo atalho, inclusive quando pausado. **Sucesso:** aparece o estado "vídeo pronto" com duração efetivamente gravada, tamanho e path absoluto copiável em um gesto. O vídeo não passa pela revisão de frames, que existe para escolher PNGs e não tem o que decidir aqui.
8. O operador cola o path no terminal para a IA, ou abre a pasta e arrasta o arquivo para o WhatsApp ou Telegram.

### Gravar 30 s e screenshot

- **Gravar 30 s** segue os passos 1 a 4 com o painel "Sequência pronta para gravar" e o atalho de sequência. Depois de iniciada, a sequência continua como hoje.
- **Screenshot** usa a mesma seleção do passo 2. Ao soltar o mouse, o PNG sai da imagem vista no arraste e abre no editor, sem estado armado.

### Falhas visíveis

- **Encoder indisponível:** a gravação não começa e a mensagem diz que o Windows desta máquina não oferece o encoder de vídeo, sem deixar arquivo pela metade.
- **Microfone ausente ou negado:** a gravação começa mesmo assim, o HUD mostra a fonte como indisponível e o vídeo sai com o áudio que existia. Nunca falha silenciosamente com áudio mudo.
- **Áudio do sistema indisponível:** mesmo tratamento do microfone.
- **Espaço em disco acabando:** o HUD avisa antes de o disco encher e a gravação encerra sozinha preservando o que já foi escrito, em vez de corromper o arquivo.
- **Cancelar:** nenhum arquivo permanece; o comportamento é o mesmo do cancelamento da sequência atual.
- **Região desaparece durante a gravação** (monitor desconectado, sessão bloqueada): a gravação encerra preservando o que já foi escrito e a mensagem diz por quê.
- **Região indisponível ao continuar:** o app preserva o trecho gravado antes da pausa, se houver, e informa por que não retomou; não insere tela preta nem silêncio que simule gravação.
- **Falha ao pausar ou continuar:** o HUD mostra a falha e o estado real da sessão, sem anunciar uma transição que não ocorreu.
- **Falha ao iniciar a região armada:** a região continua armada, o painel mostra o motivo e Iniciar e Cancelar continuam disponíveis. Nenhum arquivo ou item de histórico fica para trás.
- **Imagem do monitor indisponível ao abrir a seleção:** a seleção abre mesmo assim, sobre a tela ao vivo, e o screenshot é capturado ao confirmar. A falha da imagem nunca impede selecionar.
- **Cancelar a região armada:** Cancelar ou Esc no painel encerra sem arquivo nem item no histórico; moldura e painel somem e a janela principal volta se estava aberta.

### Biblioteca

- O vídeo aparece no histórico com seu próprio rótulo, duração e tamanho, filtrável como os demais tipos.
- Manter, mandar para a lixeira, copiar path, abrir pasta e salvar permanentemente funcionam sem exceção para vídeo.
- A retenção configurada vale para vídeo igual aos PNGs.

## Acceptance Criteria

| AC | CAP | Comportamento observável | Evidência |
|---|---|---|---|
| AC-video-recording-01 | CAP-video-recording-session | O launcher oferece três modos e "Gravar vídeo" abre a mesma seleção de região dos outros modos, inclusive troca de monitor | Teste focado dos modos do launcher + smoke no app real com 2 monitores |
| AC-video-recording-02 | CAP-video-recording-session, CAP-video-recording-armed-start | Confirmar a região apenas a arma; a gravação começa no Iniciar (atalho de vídeo, Enter no painel ou botão) e o primeiro quadro do arquivo é posterior a esse gesto. Parar encerra e produz um arquivo reproduzível do início ao fim, sem frames faltando no meio · prova RULE-video-recording-04, RULE-video-recording-07 e RULE-video-recording-15 | Teste focado do ciclo armar → iniciar → parar + smoke: armar, esperar alguns segundos, iniciar, gravar 30 s e reproduzir; a duração do arquivo não inclui a espera armada |
| AC-video-recording-03 | CAP-video-recording-session | Uma gravação de 10 minutos contínuos termina apenas quando o operador manda parar; nenhum teto de duração interrompe · prova RULE-video-recording-01 | Smoke de 10 min no app real; nenhum limite codificado no caminho de gravação |
| AC-video-recording-04 | CAP-video-recording-audio | O vídeo contém o áudio do sistema e o do microfone em uma faixa única mixada, os dois audíveis, e ao final de uma gravação de 10 minutos som e imagem continuam alinhados sem defasagem perceptível · prova RULE-video-recording-09 | Smoke de 10 min com som na máquina e narração; conferir o alinhamento no início, no meio e no fim, e o número de faixas do arquivo |
| AC-video-recording-05 | CAP-video-recording-audio | Silenciar uma fonte no HUD tira só aquela fonte do arquivo, sem interromper a gravação; uma fonte ausente aparece como indisponível no HUD e não impede a gravação · prova RULE-video-recording-03 | Teste focado do estado das fontes + smoke com microfone desconectado |
| AC-video-recording-06 | CAP-video-recording-artifact | O arquivo é `.mp4` H.264 e abre sem conversão no player do Windows, no Telegram e no WhatsApp · prova RULE-video-recording-02 | Smoke: enviar o arquivo pelos dois mensageiros e reproduzir |
| AC-video-recording-07 | CAP-video-recording-artifact | Texto de terminal e de IDE permanece legível na reprodução em tamanho real, e um minuto de tela típica de trabalho não passa de 10 MB | Smoke com região contendo terminal + medição do arquivo gerado |
| AC-video-recording-08 | CAP-video-recording-artifact | Ao terminar, o path absoluto do vídeo é copiável em um gesto, no mesmo formato entre aspas que os PNGs usam | Teste focado da cópia de path + smoke: colar no terminal |
| AC-video-recording-09 | CAP-video-recording-hud | Durante a gravação o HUD mostra tempo efetivamente gravado e tamanho já escrito em disco, atualizados enquanto a sessão grava, e não promete um teto que não existe · prova RULE-video-recording-08 | Teste focado dos textos do HUD + smoke visual |
| AC-video-recording-10 | CAP-video-recording-hud | Parar e Cancelar respondem imediatamente com estado visível de encerramento; Cancelar não deixa arquivo · prova RULE-video-recording-05 | Teste focado do estado `closing` + smoke dos dois gestos |
| AC-video-recording-11 | CAP-video-recording-library | O vídeo aparece no histórico com rótulo próprio, duração e tamanho, é filtrável por tipo, mostra uma miniatura coerente no painel de prévia em vez de painel vazio ou imagem quebrada, e sobrevive a reiniciar o app | Teste focado do catálogo com o novo tipo + smoke: prévia do item e reinício do app |
| AC-video-recording-12 | CAP-video-recording-library | Manter, lixeira, copiar path, abrir pasta, salvar permanentemente e a retenção configurada funcionam para vídeo como para os demais ativos · prova RULE-video-recording-06 | Testes focados do ciclo de vida + smoke de cada ação |
| AC-video-recording-13 | CAP-video-recording-session | Encoder ausente, região perdida ou disco acabando produzem mensagem específica e, quando já havia gravação, preservam o arquivo até o ponto gravado | Testes focados de cada falha + smoke de ao menos uma |
| AC-video-recording-14 | CAP-video-recording-session | O ponteiro do mouse aparece no vídeo, na posição correta, durante toda a gravação · prova RULE-video-recording-11 | Smoke: mover o ponteiro dentro da região e conferir na reprodução |
| AC-video-recording-15 | CAP-video-recording-session | A duração do arquivo bate com o tempo efetivamente gravado que o HUD marcou, com folga de 1 s em 10 minutos de gravação; sob carga o vídeo perde suavidade mas nunca acelera nem arrasta · prova RULE-video-recording-10 | Smoke de 10 min gravados comparando relógio do HUD com a duração do arquivo, um deles com a máquina sob carga |
| AC-video-recording-16 | CAP-video-recording-artifact | Depois do primeiro quadro gravado, o arquivo já escrito é reproduzível até o último ponto gravado mesmo quando o app é encerrado à força · prova RULE-video-recording-12 | Teste focado do encerramento abrupto + smoke: matar o processo após gravar alguns segundos e reproduzir o que ficou |
| AC-video-recording-17 | CAP-video-recording-artifact | Uma região com largura ou altura ímpar grava sem erro e o vídeo mostra a região selecionada sem faixa preta, deslocamento ou distorção; o ajuste para dimensão par descarta no máximo 1 px da borda direita ou inferior | Teste focado do ajuste de dimensão + smoke com região arrastada à mão |
| AC-video-recording-18 | CAP-video-recording-hud | Ao parar, o estado "vídeo pronto" mostra duração, tamanho e path copiável em um gesto, sem passar pela revisão de frames | Teste focado do estado de conclusão + smoke: parar e copiar o path |
| AC-video-recording-19 | CAP-video-recording-library | Abrir um item de vídeo no histórico, por duplo clique ou pelo botão, leva ao player do sistema; nenhuma ação de edição de imagem é oferecida para vídeo · prova RULE-video-recording-13 | Teste focado do destino por tipo de item + smoke: duplo clique em vídeo e em screenshot |
| AC-video-recording-20 | CAP-video-recording-pause | Após Iniciar, o HUD oferece Pausar; durante a transição mostra ação em andamento e impede acionamentos repetidos. Só depois da confirmação da sessão mostra "Pausado" e Continuar, mantendo Parar e Cancelar disponíveis e o relógio de tempo gravado parado. Ao continuar, volta a mostrar Pausar e o relógio avança do valor anterior; o mudo de cada fonte permanece como estava. Os controles têm nomes acessíveis e estado visível; erro de transição mostra o estado real sem anunciar sucesso | Testes focados dos estados, comandos duplicados e mudo + smoke de clique, teclado e leitor de tela no HUD real |
| AC-video-recording-21 | CAP-video-recording-pause | Pausas não acrescentam imagem nem áudio ao mesmo MP4. Por exemplo, 5 s gravados, 10 s pausados e 8 s gravados produzem cerca de 13 s de reprodução, sem prolongar o último quadro ou inserir silêncio para ocupar os 10 s omitidos e sem salto de sincronização na emenda. A duração do arquivo, do estado "vídeo pronto", do histórico e do HUD diferem menos de 1 s · prova RULE-video-recording-14 | Teste focado da linha do tempo de vídeo/áudio com múltiplas pausas + smoke de reprodução com som nos dois lados da emenda e conferência das durações exibidas |
| AC-video-recording-22 | CAP-video-recording-pause | O operador pode pausar e continuar mais de uma vez. Parar enquanto pausado preserva num único MP4 os trechos já gravados; Cancelar enquanto pausado descarta o arquivo como no fluxo atual. O atalho de vídeo mantém sua ação atual de Parar também no estado pausado. Se a pausa ocorrer antes de existir qualquer quadro gravado, Parar não entrega um arquivo vazio e informa que não houve vídeo | Testes focados de transições e finalização + smoke de Parar, Cancelar e atalho durante a pausa, inclusive pausa imediata |
| AC-video-recording-23 | CAP-video-recording-pause | Se o app cair durante a pausa após ter gravado quadros, o parcial continua reproduzível e aparece no histórico ao reabrir; se a região não estiver disponível ao Continuar, o trecho anterior é preservado com motivo visível. Sem quadros gravados, não se oferece arquivo vazio. Nenhum intervalo pausado aparece no parcial | Testes focados de recuperação + smoke de encerramento abrupto e de região perdida durante a pausa |
| AC-video-recording-24 | CAP-video-recording-armed-start | Em Gravar vídeo e em Gravar 30 s, soltar o mouse ou Enter na seleção não cria sessão, arquivo nem item de histórico. A região fica marcada por uma moldura fina no verde de acento, sem sombra, rótulo ou animação, que não aparece em vídeo, PNG ou captura de tela, e o resto da tela fica visível e clicável. O painel mostra, em texto, qual modo está pronto, o tamanho em pixels da região, Iniciar, Cancelar e o atalho configurado do modo, sem depender só de cor. Iniciar recebe o foco, e os controles têm nomes acessíveis · prova RULE-video-recording-15 e RULE-video-recording-16 | Teste focado da transição seleção → armado sem sessão + smoke no app real nos dois modos: armar, clicar em outra janela sob a região, esperar e conferir que nada foi gravado; leitor de tela no painel |
| AC-video-recording-25 | CAP-video-recording-armed-start | Com a região armada, o atalho global do modo inicia a gravação mesmo com o foco em outra janela. Enter no painel e o botão Iniciar também iniciam. Dois pedidos quase simultâneos iniciam uma única gravação. Enquanto inicia, o painel mostra a ação em andamento e impede repetição. Ao iniciar, a moldura passa ao vermelho de gravação. Em Gravar 30 s, a janela de 30 s conta a partir do Iniciar e o primeiro PNG é posterior a ele. Depois, o mesmo atalho para a gravação (BR-video-recording-09). Se o início falhar, a região continua armada, o painel mostra o motivo sem anunciar sucesso, Iniciar e Cancelar continuam disponíveis e nenhum arquivo ou item de histórico fica para trás | Testes focados de início único, falha com retorno ao estado armado sem arquivo e textos do painel + smoke no app real do atalho de vídeo e do atalho de sequência com foco em outro app, conferindo que a sequência não perde tempo com a espera armada |
| AC-video-recording-26 | CAP-video-recording-armed-start | Cancelar ou Esc no painel armado, ou fechar o painel (Alt+F4), encerra sem arquivo nem item de histórico. Moldura e painel somem, a janela principal volta se estava aberta, e o atalho do modo volta a abrir uma nova seleção. Com a região armada, o atalho de outro modo, o launcher ou o menu da bandeja trazem o painel armado para a frente e não abrem outra seleção por cima | Teste focado do cancelamento a partir do estado armado e da recusa de nova seleção + smoke dos três gestos e do atalho de screenshot com a região armada |
| AC-video-recording-27 | CAP-video-recording-selection | Nos três modos, a seleção abre com o conteúdo real do monitor sob o cursor visível como fundo, nunca uma tela preta. Isso vale inclusive depois de gravações anteriores e ao trocar de monitor por Tab ou pelo cursor, em monitores de tamanho e escala diferentes. O overlay cobre exatamente o monitor ativo, sem invadir o vizinho nem deixar faixa descoberta. O conteúdo do monitor anterior nunca aparece sobre o novo. Com a imagem disponível, ela aparece em até 1 s depois do atalho num monitor de até 3840×2160. Sem a imagem (BR-video-recording-22), a seleção abre sobre a tela ao vivo, o arraste funciona e o screenshot é capturado ao confirmar | Teste focado de que o fundo exibido pertence à seleção corrente e do caminho sem imagem + smoke no app real com 2 monitores: abrir a seleção nos três modos, repetir após uma gravação, trocar de monitor e medir janela, área útil e tempo até a imagem |
| AC-video-recording-28 | CAP-video-recording-selection | A área gravada ou capturada é a área física arrastada, sem deslocamento de origem, em cada monitor e escala; no vídeo vale apenas o ajuste de dimensão par de AC-video-recording-17. O screenshot sai da mesma imagem exibida durante o arraste, incluindo menus e tooltips que estavam abertos no instante do atalho. Uma escala desatualizada da janela ao trocar de monitor não desloca a região · prova RULE-video-recording-17 | Teste focado do mapeamento arraste → área física, com escala atual e desatualizada + smoke: capturar e gravar uma região com bordas reconhecíveis em cada monitor e comparar o arquivo com o que foi arrastado |

## Business Rules

| RULE | Enunciado | Tipo | Aplica-se a | Origem |
|---|---|---|---|---|
| RULE-video-recording-01 | A gravação de vídeo não tem teto de duração; termina por Parar, Cancelar ou falha que impeça continuar, como falta de espaço, perda da região ou interrupção do encoder | invariante | CAP-video-recording-session | D3 / PROM-03 |
| RULE-video-recording-02 | A saída é sempre `.mp4` H.264; nenhum segundo formato é produzido ou oferecido | invariante | CAP-video-recording-artifact | D1 |
| RULE-video-recording-03 | Uma fonte de áudio ausente ou negada nunca impede a gravação; ela é registrada como indisponível e a gravação segue com o que existe | invariante | CAP-video-recording-audio | D2 + fluxo de falhas |
| RULE-video-recording-04 | Toda gravação encerrada por qualquer motivo que não seja Cancelar preserva o arquivo reproduzível até o ponto já escrito se houver pelo menos um quadro; sem quadros, não entrega arquivo vazio e informa o motivo | invariante | CAP-video-recording-session, CAP-video-recording-pause | Fluxo de falhas e `src-tauri/src/commands.rs::finalize_video` |
| RULE-video-recording-05 | Cancelar não deixa arquivo algum, igual ao cancelamento da sequência atual | invariante | CAP-video-recording-session | `src-tauri/src/commands.rs::finalize_video` |
| RULE-video-recording-06 | O vídeo obedece à mesma retenção, lixeira e cópia permanente configuradas para os demais ativos; não tem política própria | invariante | CAP-video-recording-library | `settings.rs:31`, `assets/lifecycle.rs` |
| RULE-video-recording-07 | A própria interface do app não aparece na gravação | invariante | CAP-video-recording-session | Paridade com `shell::exclude_chrome_from_capture` |
| RULE-video-recording-08 | O HUD nunca exibe progresso rumo a um fim que não existe; mostra tempo gravado e tamanho em disco sem retroceder, com o relógio parado durante a pausa | invariante | CAP-video-recording-hud, CAP-video-recording-pause | RULE-video-recording-01 + identidade do projeto |
| RULE-video-recording-09 | O arquivo tem exatamente uma faixa de áudio, com sistema e microfone já mixados | invariante | CAP-video-recording-audio | Uma faixa com as duas fontes evita depender da seleção de trilha no destino de compartilhamento |
| RULE-video-recording-10 | O tempo do vídeo é a soma dos intervalos em gravação; pausas não contam. Dentro de cada intervalo, queda de desempenho reduz a suavidade, nunca acelera nem encurta o trecho | invariante | CAP-video-recording-session, CAP-video-recording-pause | Preserva a duração real dos trechos úteis e exclui os intervalos que o dono pediu para omitir |
| RULE-video-recording-11 | O ponteiro do mouse é sempre gravado | invariante | CAP-video-recording-session | PROM-05: demonstrar funcionalidade exige apontar |
| RULE-video-recording-12 | Depois do primeiro quadro gravado, o arquivo em disco é reproduzível até o ponto escrito, inclusive depois de uma queda do app durante a gravação ou a pausa | invariante | CAP-video-recording-artifact, CAP-video-recording-pause | Sem teto de duração, perder uma demonstração longa numa queda é dano real |
| RULE-video-recording-13 | Vídeo nunca é oferecido ao editor de imagem nem à revisão de frames | invariante | CAP-video-recording-library | `src/history.ts::#openInEditor` distingue vídeo e abre no player do sistema |
| RULE-video-recording-14 | Pausar e Continuar não criam outro arquivo, não acrescentam imagem nem áudio ao vídeo no intervalo pausado e não deixam lacuna temporal na reprodução | invariante | CAP-video-recording-pause | `SRC-owner-pause`: o trecho inútil deve ficar fora do vídeo enviado |
| RULE-video-recording-15 | Nenhuma gravação, de vídeo ou de sequência, começa sem um gesto explícito de início do operador depois de escolher a região | invariante | CAP-video-recording-armed-start, CAP-video-recording-session | D4 / `SRC-owner-armed-start` |
| RULE-video-recording-16 | Com a região armada ou gravando, nada do app cobre a tela além da moldura e do painel. A moldura nunca entra no vídeo, nos PNGs nem em capturas de tela | invariante | CAP-video-recording-armed-start | D5; o operador precisa usar a tela para preparar o conteúdo |
| RULE-video-recording-17 | O que o operador vê ao selecionar é o que o arquivo recebe. O screenshot recebe o mesmo conteúdo, na mesma área física do monitor; vídeo e sequência recebem a mesma área física, com o conteúdo vivo a partir do Iniciar | invariante | CAP-video-recording-selection | D5 / `SRC-owner-selection-black` |

## Decision Branches

| BR | Condição | Comportamento esperado | AC |
|---|---|---|---|
| BR-video-recording-01 | O encoder de vídeo do Windows não está disponível na máquina | A gravação não começa; mensagem específica dizendo que esta máquina não oferece o encoder; nenhum arquivo é criado | AC-video-recording-13 |
| BR-video-recording-02 | O microfone está ausente, em uso exclusivo ou com permissão negada | A gravação começa; o HUD mostra a fonte como indisponível; o vídeo sai com as fontes que existiam | AC-video-recording-05 |
| BR-video-recording-03 | O áudio do sistema não pode ser capturado | Mesmo tratamento de BR-video-recording-02 | AC-video-recording-05 |
| BR-video-recording-04 | O operador silencia uma fonte durante a gravação | Só aquela fonte deixa de entrar no arquivo, a partir daquele ponto; a gravação não é interrompida | AC-video-recording-05 |
| BR-video-recording-05 | O espaço em disco entra na faixa de risco durante a gravação | O HUD avisa antes de encher; se continuar caindo, a gravação encerra sozinha preservando o arquivo | AC-video-recording-13 |
| BR-video-recording-06 | A região deixa de existir (monitor desconectado, sessão bloqueada) | A gravação encerra preservando o que foi escrito; a mensagem diz o motivo | AC-video-recording-13 |
| BR-video-recording-07 | O operador aciona Cancelar | Encerramento imediato com estado visível; nenhum arquivo permanece | AC-video-recording-10 |
| BR-video-recording-08 | O operador aciona Parar (HUD ou atalho) | Estado visível de encerramento; ao terminar, path absoluto copiável em um gesto | AC-video-recording-08, AC-video-recording-10 |
| BR-video-recording-09 | Uma gravação de vídeo está ativa e o atalho de vídeo é acionado de novo | O atalho encerra a gravação em curso, como o atalho de gravação já faz com a sequência | AC-video-recording-10 |
| BR-video-recording-10 | O app é reiniciado depois de uma gravação concluída | O vídeo continua no histórico com duração e tamanho | AC-video-recording-11 |
| BR-video-recording-11 | O app ou a máquina cai durante a gravação | O arquivo já escrito continua reproduzível até o último ponto; ao reabrir, ele está no histórico | AC-video-recording-16 |
| BR-video-recording-12 | A região selecionada tem largura ou altura ímpar | Grava a região exata, sem erro, faixa preta ou distorção | AC-video-recording-17 |
| BR-video-recording-13 | O operador dá duplo clique num item de vídeo no histórico | Abre no player do sistema, nunca no editor de imagem ou na revisão de frames | AC-video-recording-19 |
| BR-video-recording-14 | A máquina não sustenta a cadência de captura durante a gravação | O vídeo mantém o tempo real e perde suavidade; a duração final continua igual ao relógio do HUD | AC-video-recording-15 |
| BR-video-recording-15 | O operador aciona Pausar ou Continuar | O HUD só confirma o novo estado depois de a sessão mudar; o relógio fica parado na pausa e retoma sem contar o intervalo omitido | AC-video-recording-20, AC-video-recording-21 |
| BR-video-recording-16 | O operador aciona Parar, Cancelar ou o atalho de vídeo enquanto pausado | Parar e o atalho finalizam o que já foi gravado; Cancelar descarta tudo; nenhum gesto exige continuar antes | AC-video-recording-22 |
| BR-video-recording-17 | A região some ou o app cai durante a pausa | Se havia quadros gravados, o trecho anterior continua reproduzível; perda da região ao retomar gera motivo visível e queda do app é reconciliada no histórico. Sem quadros, não há arquivo vazio | AC-video-recording-23 |
| BR-video-recording-18 | O operador solta o mouse em Gravar vídeo ou Gravar 30 s | A região fica armada; nenhuma sessão, arquivo ou item de histórico existe até o início | AC-video-recording-24 |
| BR-video-recording-19 | O atalho do modo é acionado com a região armada | Inicia a gravação daquela região; acionado de novo durante a gravação, para | AC-video-recording-25 |
| BR-video-recording-20 | O início da região armada falha | A região continua armada com o motivo visível; nada fica em disco | AC-video-recording-25 |
| BR-video-recording-21 | Com a região armada, o operador aciona outro atalho de captura ou o launcher | Traz o painel armado para a frente; não abre outra seleção por cima | AC-video-recording-26 |
| BR-video-recording-22 | A imagem do monitor não pode ser obtida ao abrir a seleção | A seleção abre sobre a tela ao vivo e o screenshot é capturado ao confirmar; selecionar nunca fica bloqueado | AC-video-recording-27 |
| BR-video-recording-23 | O operador leva a seleção a outro monitor (Tab ou cursor) | O overlay passa a cobrir exatamente o novo monitor com a imagem dele; a imagem anterior some antes de a nova aparecer | AC-video-recording-27, AC-video-recording-28 |

## Métricas de sucesso

- O operador consegue gravar, parar e colar o path sem sair do app em uma única tentativa.
- Um minuto de tela de trabalho fica abaixo de 10 MB mantendo o texto legível.
- Nenhuma gravação encerrada normalmente produz arquivo irreproduzível.
- Nenhuma falha de áudio, encoder ou disco termina em arquivo corrompido sem mensagem.
- O operador consegue atravessar uma espera por Pausar/Continuar e recebe um único MP4 sem esse intervalo de imagem, áudio ou duração.
- Nenhum vídeo ou sequência começa com o trecho em que o operador ainda prepara a tela.
- Nenhuma seleção de região, em nenhum monitor, deixa o operador sem ver o conteúdo a escolher.
- A área entregue coincide com a arrastada em todos os monitores do operador.

## Contrato de protótipo

- `status: none`
- `prototype: none`
- `manifest: none`
- `excluded historical references`: `.aioson/briefings/aioson-capture/prototype.html` → dono `aioson-capture`, status `in_progress`. Pertence àquela feature e **não** governa esta; foi citado apenas como exclusão explícita.
- Baseline visual: o comportamento já existente no repositório — HUD de vídeo (`src/video-overlay.ts`), painel armado (`src/armed-overlay.ts`), seleção de região (`src/capture-overlay.ts`), launcher (`src/quick-launcher.ts`), histórico (`src/history.ts`) e a folha de estilos (`src/styles/`).
- `identity: .aioson/context/identity.md` (`identity_status: project`).

## Identidade visual

A identidade compartilhada do projeto governa esta feature: instrumento de bancada, a interface some durante o trabalho e aparece com precisão quando há algo a decidir. Para o vídeo isso restringe o HUD a informação de custo e controle: tempo gravado, tamanho, fontes, pausar/continuar, parar e cancelar. O estado pausado precisa ser inequívoco sem depender só de cor. O estado armado também: ele usa o verde de acento, não o vermelho de gravação, e o painel diz em texto que nada está gravando ainda. A moldura é uma linha fina na cor do estado, sem sombra, rótulo ou animação sobre o conteúdo. Não há cronômetro decorativo, prévia ao vivo ou barra de progresso que finja um fim que não existe. O item de vídeo no histórico segue a mesma hierarquia dos itens atuais; nenhum componente novo de player entra na biblioteca.

## Perguntas em aberto

Nenhuma bloqueante para Pausar/Continuar. O atalho global existente continua como Parar; a pausa fica no HUD. Miniatura, retenção, espaço em disco e mudo por fonte seguem as decisões da gravação já entregue.

Nenhuma bloqueante para D4 e D5. Uma pendência de evidência não bloqueia a especificação, mas precisa ser fechada pelo QA ou pelo dono: a tela preta não se reproduz nesta máquina, e as janelas do app não aparecem em captura de tela. A prova de AC-video-recording-27 exige observação humana num monitor e driver onde o problema aparecia.
