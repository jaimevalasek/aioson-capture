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

O Aioson Capture já transforma tela em evidência estática: PNG único ou uma
sequência de frames com paths prontos para colar no terminal. O que ele ainda não
faz é entregar **movimento**. Um bug que só aparece em transição, uma animação
que trava, um fluxo de três telas que precisa ser mostrado para outra pessoa — nada
disso cabe em frames soltos.

Esta feature acrescenta um terceiro modo de captura: gravar a região selecionada
como um arquivo de vídeo reproduzível, com o áudio do que está acontecendo e a
narração de quem grava, sem teto de duração, pronto para dois destinos que hoje
exigem ferramenta externa — mandar para uma IA analisar e mandar para uma pessoa
por WhatsApp ou Telegram.

## Problema e usuários

**Usuário:** o mesmo desenvolvedor no Windows que já usa o app — alterna entre IDE,
browser e terminal, tem baixa tolerância a interrupção, e hoje sai do Aioson
Capture para gravar qualquer coisa em movimento.

**Problema observado:** a gravação atual (`Gravar 30 s`) produz até 30 PNGs por
detecção de mudança. É excelente para dar contexto textual a um agente, e inútil
quando a evidência **é** o movimento ou quando o destinatário é uma pessoa em um
mensageiro. O usuário precisa de uma segunda ferramenta, aprende outro fluxo, e o
arquivo sai fora da política de retenção e do histórico do app.

**Custo atual:** ferramenta externa, arquivo perdido fora do catálogo local, e
nenhum path copiável no formato que o resto do app já garante.

## Origem e promessas

Fonte única: pedido direto do dono do produto em 2026-09-02, registrado verbatim em
`.aioson/context/features/video-recording/owner-decisions.md` (`SRC-owner-request`).
Não há briefing nem protótipo para esta feature; as promessas abaixo foram
extraídas do pedido e das três decisões que o dono fechou na mesma sessão.

| Promessa | Decisão de produto | CAP / AC | Evidência ou justificativa |
|---|---|---|---|
| PROM-video-recording-01 — "gravar pequenos vídeos reais" | required | CAP-video-recording-session / AC-video-recording-01, AC-video-recording-02 | Vídeo reproduzível, não sequência de frames |
| PROM-video-recording-02 — "qualidade excelente e tamanho bem pequeno" | required | CAP-video-recording-artifact / AC-video-recording-06, AC-video-recording-07 | Traduzida em piso de legibilidade e teto de tamanho mensuráveis |
| PROM-video-recording-03 — "sem limite de tempo" | required | CAP-video-recording-session / AC-video-recording-03; CAP-video-recording-hud / AC-video-recording-09 | Sem teto de duração; o custo passa a ser visível em vez de limitado |
| PROM-video-recording-04 — "enviar para a IA analisar" | required | CAP-video-recording-artifact / AC-video-recording-06, AC-video-recording-08 | MP4/H.264 é aceito por todos os provedores; path copiável como nos PNGs |
| PROM-video-recording-05 — "mostrar alguma funcionalidade e enviar via WhatsApp ou Telegram" | required | CAP-video-recording-artifact / AC-video-recording-06; CAP-video-recording-audio / AC-video-recording-04 | MP4 é o único formato aceito nativamente pelos dois; áudio permite narrar a demonstração |
| D1 — container/codec MP4/H.264 | required | CAP-video-recording-artifact / AC-video-recording-06 | Decisão do dono; fecha o conflito entre ".webm" pedido e o destino WhatsApp |
| D2 — áudio do sistema + microfone | required | CAP-video-recording-audio / AC-video-recording-04, AC-video-recording-05 | Decisão do dono |
| D3 — sem limite de tempo | required | CAP-video-recording-session / AC-video-recording-03 | Decisão do dono |

## Feature Capability Map

| CAP | Resultado prometido | Ator / gatilho | Decisão de escopo | Justificativa |
|---|---|---|---|---|
| CAP-video-recording-session | Gravar a região selecionada como vídeo, do início ao fim, sem teto de duração, com o ponteiro do mouse visível e em tempo real | Operador, pelo launcher ou por atalho global | required | É a capacidade pedida; sem ela nada mais existe. Sem ponteiro não se demonstra funcionalidade, e sem tempo real o arquivo mente sobre o que aconteceu |
| CAP-video-recording-audio | Capturar áudio do sistema e do microfone na mesma gravação, com mudo independente por fonte | Operador, antes ou durante a gravação | required | D2; sem áudio a demonstração para uma pessoa perde metade do sentido. O mudo por fonte vai além da promessa literal e fica por consequência de D3: sem teto de duração, uma notificação sonora ou alguém entrando na sala arruinaria uma gravação longa que não se refaz de graça |
| CAP-video-recording-artifact | Produzir um `.mp4` H.264 reproduzível, legível e pequeno, com path absoluto copiável | Sistema, ao encerrar a gravação | required | D1 + PROM-02/04/05; é o que o operador de fato envia |
| CAP-video-recording-hud | Mostrar ao vivo o custo da gravação (tempo, tamanho em disco, fontes de áudio ativas) e permitir parar ou cancelar | Operador, durante a gravação | required | Sem limite de tempo, o feedback de custo substitui o teto que foi removido |
| CAP-video-recording-library | Tratar o vídeo como os demais ativos: histórico, retenção, manter, lixeira, cópia permanente, abrir pasta | Operador, na biblioteca | required | Um arquivo fora do catálogo repete o problema que motivou a feature |

## Current System Fit

| CAP | Existing behavior / evidence | Fit decision | Required product delta |
|---|---|---|---|
| CAP-video-recording-session | `src/quick-launcher.ts:15` expõe exatamente dois modos (`screenshot`, `recording`); `src-tauri/src/commands.rs:260` inicia a sequência e `commands.rs:460` roda o worker com teto de 30 frames / 5 min; a seleção de região multi-monitor já existe (`src/capture-overlay.ts`, `src-tauri/src/shell.rs`) e `capture::capture_frame` (`src-tauri/src/capture/mod.rs:68`) já devolve os pixels da região sem tocar disco | extend | Preservar os dois modos atuais intactos e acrescentar um terceiro modo de captura que reusa a mesma seleção de região e o mesmo gesto de parar, sem teto de duração. Nenhum backend de captura compõe o ponteiro do mouse hoje (`src-tauri/src/capture/windows_dxgi.rs` e `windows_gdi.rs` não tratam cursor), então o ponteiro é delta novo; e nenhum caminho atual precisa de cadência temporal, porque o PNG não tem tempo |
| CAP-video-recording-audio | Nenhum comportamento de áudio existe no app: `src-tauri/Cargo.toml` não declara nenhuma feature de áudio e não há captura, dispositivo ou permissão de microfone em `src-tauri/src/` | new | Fronteira inspecionada e ausente: introduzir captura de áudio de sistema e de microfone como parte da sessão de gravação, com estado visível e degradação explícita quando uma fonte não existe. As duas fontes precisam chegar ao arquivo como uma faixa única mixada, porque o destino declarado (WhatsApp, Telegram, celular) reproduz só a primeira faixa |
| CAP-video-recording-artifact | `capture::store_frame` (`src-tauri/src/capture/mod.rs`) grava PNG por `assets::atomic_file` e devolve um `CaptureAsset` com path, dimensões e expiração; `commands.rs:944` (`copy_asset_path`) já copia path absoluto para o clipboard | extend | Preservar o contrato `CaptureAsset` (path absoluto, retenção, cópia) para um ativo cujo arquivo é `.mp4` em vez de `.png`, incluindo o que a UI precisa mostrar de um ativo que não é imagem |
| CAP-video-recording-hud | `src/recording-overlay.ts:57` monta um HUD que já mostra relógio, progresso, contagem, Parar e Cancelar, e já trata o estado `closing` sem repintar (`recording-overlay.ts:65`) | extend | Preservar o HUD e o gesto de parar; trocar "progresso até 30 frames" por indicadores adequados a uma gravação sem teto (tempo corrido, tamanho em disco, fontes de áudio) |
| CAP-video-recording-library | `src-tauri/src/assets/catalog.rs:28` define `CatalogKind` com exatamente `Screenshot` e `Sequence`; `src/history.ts:44` filtra por esses dois; retenção, manter, lixeira e cópia permanente já existem (`src-tauri/src/assets/lifecycle.rs`, `settings.rs:31`) | extend | Preservar todo o ciclo de vida existente e acrescentar o vídeo como terceiro tipo de item, incluindo o que a linha e o detalhe do histórico mostram de um ativo reproduzível. `src/history.ts:553` (`#handleDoubleClick`) manda hoje qualquer item para `#openInEditor`, que só sabe abrir imagem ou revisão de frames: o vídeo precisa de destino próprio antes de entrar no catálogo |

## Escopo do MVP

1. Terceiro modo de captura ("Gravar vídeo") no launcher e em atalho global próprio, usando a seleção de região que já existe.
2. Gravação sem teto de duração, encerrada por Parar, por Cancelar ou pelo atalho de gravação.
3. Áudio do sistema e do microfone capturados na mesma gravação, cada um com mudo independente e estado visível.
4. Saída `.mp4` H.264 reproduzível em tempo real, com ponteiro do mouse, faixa de áudio única e path absoluto copiável pelo mesmo gesto dos PNGs.
5. HUD ao vivo com tempo corrido, tamanho já escrito em disco e fontes de áudio ativas.
6. Vídeo no histórico com retenção, manter, lixeira, cópia permanente e abrir pasta, como os demais ativos.
7. Estado "vídeo pronto" ao parar, com duração, tamanho e cópia do path, sem passar pela revisão de frames.
8. Degradação explícita e visível quando uma fonte de áudio, o encoder ou o espaço em disco falta, e arquivo reproduzível mesmo depois de uma queda do app.

## Fora de escopo

- Edição de vídeo de qualquer natureza: cortar, aparar, anotar, acelerar, legendar.
- Exportar para `.webm`, GIF ou qualquer segundo formato. Decidido em D1; reabrir exige nova decisão do dono.
- Gravar tela inteira ou janela específica sem passar pela seleção de região.
- Escolher dispositivo de áudio, medir nível de entrada ou mixar volumes por fonte — o MVP usa os dispositivos padrão do sistema e oferece apenas mudo.
- Webcam, picture-in-picture, marca d'água, realce de cliques ou ponteiro ampliado. O ponteiro comum é gravado (RULE-video-recording-11); o que fica de fora é qualquer efeito sobre ele.
- Reproduzir o vídeo dentro do app com controles próprios; abrir no player do sistema resolve o MVP.
- Upload, compartilhamento direto para mensageiros ou integração com API de IA.
- Transcrição ou extração automática de frames a partir do vídeo.

## Fluxos do usuário

### Gravar e enviar

1. O operador aciona "Gravar vídeo" no launcher ou pelo atalho global.
2. A seleção de região abre exatamente como nos outros modos, incluindo troca de monitor.
3. Ao confirmar a região, a gravação começa e o HUD aparece fora da captura.
4. Durante a gravação o HUD mostra tempo corrido, tamanho em disco e quais fontes de áudio estão ativas; o operador pode silenciar o microfone ou o áudio do sistema sem interromper.
5. O operador para pela HUD ou pelo atalho. **Sucesso:** aparece o estado "vídeo pronto" com duração, tamanho e path absoluto copiável em um gesto. O vídeo não passa pela revisão de frames, que existe para escolher PNGs e não tem o que decidir aqui.
6. O operador cola o path no terminal para a IA, ou abre a pasta e arrasta o arquivo para o WhatsApp ou Telegram.

### Falhas visíveis

- **Encoder indisponível:** a gravação não começa e a mensagem diz que o Windows desta máquina não oferece o encoder de vídeo, sem deixar arquivo pela metade.
- **Microfone ausente ou negado:** a gravação começa mesmo assim, o HUD mostra a fonte como indisponível e o vídeo sai com o áudio que existia. Nunca falha silenciosamente com áudio mudo.
- **Áudio do sistema indisponível:** mesmo tratamento do microfone.
- **Espaço em disco acabando:** o HUD avisa antes de o disco encher e a gravação encerra sozinha preservando o que já foi escrito, em vez de corromper o arquivo.
- **Cancelar:** nenhum arquivo permanece; o comportamento é o mesmo do cancelamento da sequência atual.
- **Região desaparece durante a gravação** (monitor desconectado, sessão bloqueada): a gravação encerra preservando o que já foi escrito e a mensagem diz por quê.

### Biblioteca

- O vídeo aparece no histórico com seu próprio rótulo, duração e tamanho, filtrável como os demais tipos.
- Manter, mandar para a lixeira, copiar path, abrir pasta e salvar permanentemente funcionam sem exceção para vídeo.
- A retenção configurada vale para vídeo igual aos PNGs.

## Acceptance Criteria

| AC | CAP | Comportamento observável | Evidência |
|---|---|---|---|
| AC-video-recording-01 | CAP-video-recording-session | O launcher oferece três modos e "Gravar vídeo" abre a mesma seleção de região dos outros modos, inclusive troca de monitor | Teste focado dos modos do launcher + smoke no app real com 2 monitores |
| AC-video-recording-02 | CAP-video-recording-session | Confirmar a região inicia a gravação; Parar encerra e produz um arquivo reproduzível do início ao fim, sem frames faltando no meio · prova RULE-video-recording-04 e RULE-video-recording-07 | Teste focado do ciclo da sessão + smoke: gravar 30 s e reproduzir |
| AC-video-recording-03 | CAP-video-recording-session | Uma gravação de 10 minutos contínuos termina apenas quando o operador manda parar; nenhum teto de duração interrompe · prova RULE-video-recording-01 | Smoke de 10 min no app real; nenhum limite codificado no caminho de gravação |
| AC-video-recording-04 | CAP-video-recording-audio | O vídeo contém o áudio do sistema e o do microfone em uma faixa única mixada, os dois audíveis, e ao final de uma gravação de 10 minutos som e imagem continuam alinhados sem defasagem perceptível · prova RULE-video-recording-09 | Smoke de 10 min com som na máquina e narração; conferir o alinhamento no início, no meio e no fim, e o número de faixas do arquivo |
| AC-video-recording-05 | CAP-video-recording-audio | Silenciar uma fonte no HUD tira só aquela fonte do arquivo, sem interromper a gravação; uma fonte ausente aparece como indisponível no HUD e não impede a gravação · prova RULE-video-recording-03 | Teste focado do estado das fontes + smoke com microfone desconectado |
| AC-video-recording-06 | CAP-video-recording-artifact | O arquivo é `.mp4` H.264 e abre sem conversão no player do Windows, no Telegram e no WhatsApp · prova RULE-video-recording-02 | Smoke: enviar o arquivo pelos dois mensageiros e reproduzir |
| AC-video-recording-07 | CAP-video-recording-artifact | Texto de terminal e de IDE permanece legível na reprodução em tamanho real, e um minuto de tela típica de trabalho não passa de 10 MB | Smoke com região contendo terminal + medição do arquivo gerado |
| AC-video-recording-08 | CAP-video-recording-artifact | Ao terminar, o path absoluto do vídeo é copiável em um gesto, no mesmo formato entre aspas que os PNGs usam | Teste focado da cópia de path + smoke: colar no terminal |
| AC-video-recording-09 | CAP-video-recording-hud | Durante a gravação o HUD mostra tempo corrido e tamanho já escrito em disco, atualizados continuamente, e não promete um teto que não existe · prova RULE-video-recording-08 | Teste focado dos textos do HUD + smoke visual |
| AC-video-recording-10 | CAP-video-recording-hud | Parar e Cancelar respondem imediatamente com estado visível de encerramento; Cancelar não deixa arquivo · prova RULE-video-recording-05 | Teste focado do estado `closing` + smoke dos dois gestos |
| AC-video-recording-11 | CAP-video-recording-library | O vídeo aparece no histórico com rótulo próprio, duração e tamanho, é filtrável por tipo, mostra uma miniatura coerente no painel de prévia em vez de painel vazio ou imagem quebrada, e sobrevive a reiniciar o app | Teste focado do catálogo com o novo tipo + smoke: prévia do item e reinício do app |
| AC-video-recording-12 | CAP-video-recording-library | Manter, lixeira, copiar path, abrir pasta, salvar permanentemente e a retenção configurada funcionam para vídeo como para os demais ativos · prova RULE-video-recording-06 | Testes focados do ciclo de vida + smoke de cada ação |
| AC-video-recording-13 | CAP-video-recording-session | Encoder ausente, região perdida ou disco acabando produzem mensagem específica e, quando já havia gravação, preservam o arquivo até o ponto gravado | Testes focados de cada falha + smoke de ao menos uma |
| AC-video-recording-14 | CAP-video-recording-session | O ponteiro do mouse aparece no vídeo, na posição correta, durante toda a gravação · prova RULE-video-recording-11 | Smoke: mover o ponteiro dentro da região e conferir na reprodução |
| AC-video-recording-15 | CAP-video-recording-session | A duração do arquivo bate com o tempo que o HUD marcou, com folga de 1 s em 10 minutos; sob carga o vídeo perde suavidade mas nunca acelera nem arrasta · prova RULE-video-recording-10 | Smoke de 10 min comparando relógio do HUD com a duração do arquivo, um deles com a máquina sob carga |
| AC-video-recording-16 | CAP-video-recording-artifact | O arquivo já escrito é reproduzível até o último ponto gravado mesmo quando o app é encerrado à força durante a gravação · prova RULE-video-recording-12 | Teste focado do encerramento abrupto + smoke: matar o processo durante a gravação e reproduzir o que ficou |
| AC-video-recording-17 | CAP-video-recording-artifact | Uma região com largura ou altura ímpar grava sem erro e o vídeo mostra exatamente a região selecionada, sem faixa preta, corte ou distorção | Teste focado do ajuste de dimensão + smoke com região arrastada à mão |
| AC-video-recording-18 | CAP-video-recording-hud | Ao parar, o estado "vídeo pronto" mostra duração, tamanho e path copiável em um gesto, sem passar pela revisão de frames | Teste focado do estado de conclusão + smoke: parar e copiar o path |
| AC-video-recording-19 | CAP-video-recording-library | Abrir um item de vídeo no histórico, por duplo clique ou pelo botão, leva ao player do sistema; nenhuma ação de edição de imagem é oferecida para vídeo · prova RULE-video-recording-13 | Teste focado do destino por tipo de item + smoke: duplo clique em vídeo e em screenshot |

## Business Rules

| RULE | Enunciado | Tipo | Aplica-se a | Origem |
|---|---|---|---|---|
| RULE-video-recording-01 | A gravação de vídeo não tem teto de duração; só Parar, Cancelar, falta de espaço ou perda da região a encerram | invariante | CAP-video-recording-session | D3 / PROM-03 |
| RULE-video-recording-02 | A saída é sempre `.mp4` H.264; nenhum segundo formato é produzido ou oferecido | invariante | CAP-video-recording-artifact | D1 |
| RULE-video-recording-03 | Uma fonte de áudio ausente ou negada nunca impede a gravação; ela é registrada como indisponível e a gravação segue com o que existe | invariante | CAP-video-recording-audio | D2 + fluxo de falhas |
| RULE-video-recording-04 | Toda gravação encerrada por qualquer motivo que não seja Cancelar preserva o arquivo até o ponto já escrito, reproduzível | invariante | CAP-video-recording-session | Fluxo de falhas |
| RULE-video-recording-05 | Cancelar não deixa arquivo algum, igual ao cancelamento da sequência atual | invariante | CAP-video-recording-session | Paridade com `commands.rs:666` (`finalize_sequence`) |
| RULE-video-recording-06 | O vídeo obedece à mesma retenção, lixeira e cópia permanente configuradas para os demais ativos; não tem política própria | invariante | CAP-video-recording-library | `settings.rs:31`, `assets/lifecycle.rs` |
| RULE-video-recording-07 | A própria interface do app não aparece na gravação | invariante | CAP-video-recording-session | Paridade com `shell::exclude_chrome_from_capture` |
| RULE-video-recording-08 | O HUD nunca exibe progresso rumo a um fim que não existe; só grandezas que crescem (tempo, tamanho) | invariante | CAP-video-recording-hud | RULE-video-recording-01 + identidade do projeto |
| RULE-video-recording-09 | O arquivo tem exatamente uma faixa de áudio, com sistema e microfone já mixados | invariante | CAP-video-recording-audio | Destinos declarados reproduzem só a primeira faixa; duas faixas fazem metade do áudio sumir no celular |
| RULE-video-recording-10 | O tempo do vídeo é o tempo real decorrido; queda de desempenho reduz a suavidade, nunca a duração | invariante | CAP-video-recording-session | Sem isso, uma gravação de 10 min pode virar um arquivo de 4 min acelerado |
| RULE-video-recording-11 | O ponteiro do mouse é sempre gravado | invariante | CAP-video-recording-session | PROM-05: demonstrar funcionalidade exige apontar |
| RULE-video-recording-12 | O arquivo em disco é reproduzível a qualquer instante, inclusive depois de uma queda do app durante a gravação | invariante | CAP-video-recording-artifact | Consequência direta de RULE-video-recording-01: sem teto de duração, perder 40 minutos numa queda é dano real |
| RULE-video-recording-13 | Vídeo nunca é oferecido ao editor de imagem nem à revisão de frames | invariante | CAP-video-recording-library | `src/history.ts:553` manda todo item para `#openInEditor` hoje |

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

## Métricas de sucesso

- O operador consegue gravar, parar e colar o path sem sair do app em uma única tentativa.
- Um minuto de tela de trabalho fica abaixo de 10 MB mantendo o texto legível.
- Nenhuma gravação encerrada normalmente produz arquivo irreproduzível.
- Nenhuma falha de áudio, encoder ou disco termina em arquivo corrompido sem mensagem.

## Contrato de protótipo

- `status: none`
- `prototype: none`
- `manifest: none`
- `excluded historical references`: `.aioson/briefings/aioson-capture/prototype.html` → dono `aioson-capture`, status `in_progress`. Pertence àquela feature e **não** governa esta; foi citado apenas como exclusão explícita.
- Baseline visual: o comportamento já existente no repositório — HUD de gravação (`src/recording-overlay.ts`), launcher (`src/quick-launcher.ts`), histórico (`src/history.ts`) e a folha de estilos (`src/styles/`).
- `identity: .aioson/context/identity.md` (`identity_status: project`).

## Identidade visual

A identidade compartilhada do projeto governa esta feature: instrumento de bancada, a interface some durante o trabalho e aparece com precisão quando há algo a decidir. Para o vídeo isso restringe o HUD a informação de custo e controle — tempo, tamanho, fontes, parar, cancelar — sem cronômetro decorativo, sem prévia ao vivo e sem barra de progresso que finja um fim que não existe. O item de vídeo no histórico segue a mesma hierarquia dos itens atuais; nenhum componente novo de player entra na biblioteca.

## Perguntas em aberto

Nenhuma bloqueante.

1. (não bloqueante) O atalho global de vídeo deve ser um quarto acelerador configurável ou um modificador do atalho de gravação atual? Resolvido por evidência para quarto acelerador próprio — `src-tauri/src/shell.rs:414` já lê exatamente três aceleradores e o padrão de configuração aceita mais um sem mudar a forma. Confirmar com o dono ao configurar.
2. (não bloqueante) A miniatura do vídeo no histórico usa o primeiro frame ou um frame do meio? Primeiro frame é o suficiente e mais barato; revisar se na prática ele cair quase sempre em tela ainda em transição.
3. (não bloqueante) O aviso de espaço em disco tem limiar fixo ou proporcional ao ritmo de escrita observado? Fixo resolve o MVP.
4. (não bloqueante) A retenção padrão de 24 h apaga vídeo igual apaga PNG (RULE-video-recording-06), mas o custo de perder é assimétrico: refazer um print é trivial, refazer uma demonstração narrada de dez minutos não. Recomendação por evidência: manter a política única no MVP, porque `kept` já existe (`capture/mod.rs`, `set_asset_kept`) e resolve o caso; reavaliar se o dono relatar perda real.
5. (não bloqueante) O mudo por fonte durante a gravação foi acrescentado por Sheldon a partir de D3, não pedido explicitamente. Se o dono preferir MVP menor, ele sai sem tocar em nenhum outro CAP: bastam AC-video-recording-05 reduzido ao indicador de fonte indisponível e a remoção de BR-video-recording-04.
