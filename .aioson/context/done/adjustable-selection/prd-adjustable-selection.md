---
feature: adjustable-selection
classification: MEDIUM
feature_completeness: required
product_scope: approved
prd_ready: approved
sheldon_review: approved
prototype: .aioson/briefings/adjustable-selection/prototype.html
prototype_status: current
prototype_feature: adjustable-selection
identity: .aioson/context/identity.md
identity_status: project
---

# PRD: Seleção ajustável antes de capturar

## Visão

Soltar o mouse deixa de tirar o print. A região marcada fica sobre a imagem congelada do instante do atalho. O operador a corrige ao pixel, movendo e redimensionando, e só então decide o que ela vira: **Copiar** põe a imagem e o caminho do PNG no clipboard, para colar direto no terminal da LLM ou num chat, sem abrir o editor; **Salvar** (disquete) faz o que o app já faz hoje, gravando o PNG e abrindo o editor. Quando o Windows protege parte da tela, o app tenta o caminho de captura alternativo e, se mesmo assim não houver pixels, avisa antes da ação, em vez de entregar uma mancha preta sem explicação.

## Problema e usuários

**Usuário:** o desenvolvedor no Windows que usa o AIOSON Capture para levar evidência visual (erro de teste, tela quebrada, log) a um agente no terminal ou a um chat. Ele usou o Lightshot por muito tempo.

**Situação:** ao arrastar a região, a borda raramente sai certa no primeiro gesto. Hoje o `pointerup` já grava o PNG e abre o editor (`src/capture-overlay.ts::finishSelection` → `completeRegionCapture`).

**Custo atual:**

- Cada arraste impreciso vira um PNG no histórico. Para corrigir, o operador recorta no editor ou cancela e refaz a seleção.
- Quem só quer colar a imagem ou o caminho precisa passar pelo editor e clicar em copiar.
- Em áreas que o Windows protege, a captura sai preta. O dono volta ao Lightshot justamente nesses casos.

## Origem e promessas

Fonte: briefing aprovado `.aioson/briefings/adjustable-selection/briefings.md` (aprovado pelo dono em 2026-12-01). A rodada 1 de refino foi aplicada com as 9 recomendações aceitas pelo dono (`.aioson/briefings/adjustable-selection/refinement-feedback.applied-round1.json`, relatório `refinement-report.md`). O protótipo aprovado está em `.aioson/briefings/adjustable-selection/prototype.html`.

Decisões vinculantes da revisão aplicada (rodada 1):

| Achado | Opção aceita | Efeito neste PRD |
|---|---|---|
| F1 | `enter-saves` | Enter e duplo clique dentro da seleção salvam; Ctrl+C copia; Ctrl+S salva |
| F2 | `phased-screenshot-first` | Esta entrega cobre o modo print. 30 s e Vídeo continuam como hoje e entram na mesma barra numa fase 2, pela reabertura da `select-then-choose` |
| F3 | `copy-closes-history` | Copiar fecha a seleção, cria o item no histórico com a retenção atual e mostra a confirmação "Copiado" |
| F4 | `fallback-then-warn` | Tentar o caminho alternativo na área protegida; sem pixels, avisar em texto |
| F5 | `ignore-outside` | Clique ou arraste fora da região marcada não faz nada |
| F6 | `tab-resets` | Com a região marcada, o Tab troca de display e descarta a região. As setas movem e Ctrl+setas redimensionam |
| F7 | recomendação aceita | Critério de aceite por destino de colagem; o editor mantém "Copiar caminho" e "Copiar imagem" |
| F8 | recomendação aceita | Contratos de interação viram critérios de aceite observáveis |
| F9 | recomendação aceita | Nenhuma outra função do Lightshot neste ciclo |

## Feature Capability Map

| CAP | Promised outcome | Actor / trigger | Scope decision | Rationale |
|---|---|---|---|---|
| CAP-adjustable-selection-hold | Soltar o mouse marca a região sem gravar nada; a região fica sobre a imagem congelada com alças, etiqueta de pixels físicos e a barra Copiar / Salvar / Cancelar | Operador, ao soltar o arraste em qualquer entrada do modo print (atalho, launcher, bandeja) | required | É o pedido central: decidir depois de ver a região. Também é a base comum da D1 para a fase 2 |
| CAP-adjustable-selection-adjust | Mover e redimensionar a região marcada pelo mouse (interior e 8 alças) e pelo teclado, sempre dentro do display, com a etiqueta mostrando o tamanho que o PNG terá | Operador, com a região marcada | required | Corrigir a borda antes de existir arquivo elimina o retrabalho no editor |
| CAP-adjustable-selection-copy | Copiar grava o PNG da região, põe a imagem e o caminho absoluto no clipboard numa única ação, cria o item no histórico, fecha a seleção e confirma "Copiado" | Operador, pelo botão Copiar ou Ctrl+C | required | Cola direto no terminal (caminho) ou no chat (imagem) sem passar pelo editor (D2, F3) |
| CAP-adjustable-selection-save | Salvar (disquete, Enter, Ctrl+S ou duplo clique na região) gera o mesmo PNG e o mesmo fluxo de hoje: editor aberto e item no histórico | Operador, com a região marcada | required | Preserva o fluxo atual com um gesto a mais (F1) |
| CAP-adjustable-selection-protected | Onde o primeiro caminho de captura entrega uma área preta e o caminho alternativo entrega pixels, o PNG usa os pixels do alternativo; quando uma janela que o Windows declara protegida continua sem pixels, a barra avisa em texto antes da ação | Operador, ao marcar uma região sobre conteúdo protegido | required | É o caso em que o dono volta ao Lightshot (PROM-06, F4) |

## Source Coverage

| Promise | Product decision | CAP / AC | Evidence / rationale |
|---|---|---|---|
| PROM-adjustable-selection-01 | required | CAP-adjustable-selection-hold / AC-adjustable-selection-01, AC-adjustable-selection-02 | "não tirasse o print de imediato": soltar só marca a região |
| PROM-adjustable-selection-02 | required | CAP-adjustable-selection-adjust / AC-adjustable-selection-03, AC-adjustable-selection-05 | "mover a seleção": arraste do interior e setas |
| PROM-adjustable-selection-03 | required | CAP-adjustable-selection-adjust / AC-adjustable-selection-04, AC-adjustable-selection-05, AC-adjustable-selection-06 | "alterar o tamanho": 8 alças e Ctrl+setas, com a etiqueta física |
| PROM-adjustable-selection-04 | required | CAP-adjustable-selection-copy / AC-adjustable-selection-08, AC-adjustable-selection-09, AC-adjustable-selection-14 | "opção copiar": imagem e caminho juntos (D2), fecha e entra no histórico (F3) |
| PROM-adjustable-selection-05 | required | CAP-adjustable-selection-save / AC-adjustable-selection-07, AC-adjustable-selection-15 | "disquete salvar ... como é hoje": mesmo PNG, editor e histórico |
| PROM-adjustable-selection-06 | required | CAP-adjustable-selection-protected / AC-adjustable-selection-16, AC-adjustable-selection-17 | "parte que o windows não deixou capturar": caminho alternativo, senão aviso (F4) |
| PROM-adjustable-selection-07 | deferred | — | Decisão do usuário na rodada 1 (F9 aceito): nenhuma outra função do Lightshot neste ciclo. O editor já tem as ferramentas de desenho (`src/editor-tools.ts:4`); envio, busca e impressão ficam fora da missão local |
| PROM-adjustable-selection-08 | required | CAP-adjustable-selection-hold / AC-adjustable-selection-01, AC-adjustable-selection-21 | Base comum (D1): toda seleção do modo print usa a região ajustável; a fase 2 em que 30 s e Vídeo entram na mesma barra é decisão do usuário (F2) |

## Current System Fit

| CAP | Existing behavior / evidence | Fit decision | Required product delta |
|---|---|---|---|
| CAP-adjustable-selection-hold | `src/capture-overlay.ts::finishSelection` grava o PNG no `pointerup` do modo screenshot (`bridge.completeRegionCapture`) e o status diz "Solte o mouse para abrir o editor." (`overlayReleaseStatus`, `src/capture-overlay.ts:175`). O atalho `screenshot`, o launcher (`src-tauri/src/shell.rs:642`, `show_launcher(app, "screenshot")`) e a bandeja abrem o mesmo overlay. A imagem congelada vem de `src-tauri/src/shell.rs::capture_backdrop` | extend | No modo print, soltar o mouse marca a região e mostra alças, etiqueta e barra; nada é gravado. Os textos de status passam a descrever a região ajustável. Os modos 30 s e Vídeo mantêm o comportamento atual de armar a região |
| CAP-adjustable-selection-adjust | O overlay atual só desenha a seleção durante o arraste. Antes de confirmar, as setas movem uma seleção padrão (Shift: 10 px); Tab troca de display (`cycleCaptureDisplay`); o mínimo é `MIN_SELECTION_EDGE = 12`, hoje comparado em px CSS (`selectionIsLargeEnough` sobre a seleção em CSS, `src/capture-overlay.ts:275`); o mapeamento CSS → pixel físico é `physicalRectFromCss` / `cssToPhysicalScale`, coberto por `src/capture-overlay.test.ts` | extend | A região marcada ganha mover pelo interior, 8 alças de redimensionamento, Ctrl+setas para redimensionar e etiqueta em pixels físicos. O limite do display e o mapeamento DPI continuam valendo; o mínimo de 12 px passa a ser medido em pixels físicos, os mesmos da etiqueta. Tab descarta a região marcada ao trocar de display |
| CAP-adjustable-selection-copy | `src-tauri/src/clipboard.rs` escreve um formato por vez: `copy_path` (texto com o caminho entre aspas) ou `copy_png` (imagem). O editor expõe "Copiar caminho" (Ctrl+C, `src/editor.ts:269`) e "Copiar imagem" (`src/editor.ts:356`). O histórico registra screenshots por `src-tauri/src/commands.rs::record_screenshot`, e a retenção vem de `src-tauri/src/settings.rs::retention_ms` (padrão de 24 h) | extend | Uma nova ação, disparada pela região marcada, grava o PNG, registra o item e escreve **imagem e caminho na mesma operação de clipboard**, sem abrir o editor. O editor continua com as duas cópias separadas |
| CAP-adjustable-selection-save | `src-tauri/src/commands.rs::complete_region_capture` → `materialize_region_capture` corta o PNG da imagem congelada (ou captura ao vivo sem ela), chama `record_screenshot`, abre o editor (`src-tauri/src/shell.rs::show_editor`) e emite `capture-ready`. Em falha, `src-tauri/src/shell.rs::restore_selection_window` devolve a seleção | reuse | O mesmo fluxo, agora disparado pelo disquete, Enter, Ctrl+S ou duplo clique, com a região final ajustada |
| CAP-adjustable-selection-protected | `src-tauri/src/capture/windows_dxgi.rs::capture_region` só cai para o GDI (`windows_gdi.rs`, `BitBlt` + `CAPTUREBLT`) quando o quadro DXGI **inteiro** é preto (`frame_contains_desktop_pixels`). Uma janela protegida dentro de uma tela normal vira uma mancha preta sem fallback nem aviso (OBS-6bda20). A imagem congelada usa o mesmo caminho | extend | Na região, onde o primeiro caminho entrega preto e o alternativo entrega pixels, usar os do alternativo (texto da opção F4 aceita), sem depender de a janela declarar proteção. Quando uma janela declarada protegida continua sem pixels, mostrar o aviso na barra antes de Copiar ou Salvar. Constraint: com `WDA_MONITOR` a janela sai preta; com `WDA_EXCLUDEFROMCAPTURE` ela some da captura e aparece o que está atrás |

## Escopo do MVP

1. Em toda seleção do modo print (atalho `Ctrl+Shift+4`, launcher, bandeja), soltar o mouse marca a região e não grava nada.
2. A região marcada mostra 8 alças, a etiqueta "largura × altura" em pixels físicos (e a posição) e a barra Copiar / Salvar (disquete) / Cancelar, com o nome e o atalho de cada ação no tooltip.
3. Mover pelo interior, redimensionar pelas alças, setas (1 px), Shift+setas (10 px) e Ctrl+setas (redimensionar pela borda direita e inferior), sempre dentro do display atual.
4. Salvar (disquete, Enter, Ctrl+S, duplo clique na região) segue o fluxo atual: PNG da imagem congelada recortado na região final, editor e histórico.
5. Copiar (botão ou Ctrl+C) grava o PNG, cria o item no histórico com a retenção atual, põe a imagem e o caminho entre aspas no clipboard, fecha a seleção e mostra "Copiado" com o caminho.
6. Cancelar, Esc e Alt+F4 fecham sem arquivo nem item. Clique ou arraste fora da região não fazem nada. Tab troca de display (com mais de um) e descarta a região.
7. Conteúdo protegido: onde o primeiro caminho entrega preto e o alternativo entrega pixels, o PNG usa o alternativo; janela declarada protegida sem pixels gera aviso textual na barra, com as ações habilitadas.
8. Falhas (clipboard recusado, PNG não gravado, região abaixo do mínimo) aparecem na barra em texto e mantêm a região marcada.

## Fora de escopo

- 30 s e Vídeo na barra. Pela decisão do usuário (F2), `Ctrl+Shift+5/6` continuam armando a região como hoje. A fase 2 reabre a `select-then-choose`, que fica pausada antes do planner até esta feature fechar.
- Ferramentas de desenho, upload, compartilhamento, busca de imagem semelhante e impressão no overlay (decisão do usuário, F9; o editor já tem as ferramentas).
- Redesenhar uma região nova clicando fora da atual (F5).
- Encaixe automático em janelas ao passar o mouse.
- Contornar proteções que o Windows não libera por nenhum caminho de captura do sistema: nesse caso o produto só avisa.
- Mudanças no editor, no histórico ou nas configurações. Nenhuma opção nova de configuração.

## Fluxos do usuário

### Ajustar e copiar

1. O operador aperta `Ctrl+Shift+4`. A seleção abre sobre a imagem congelada do display sob o cursor, como hoje.
2. Arrasta e solta. A região fica marcada com alças, etiqueta de pixels físicos e a barra. O status diz que nada foi gravado.
3. Corrige a borda arrastando uma alça ou com Ctrl+setas; move com o interior ou as setas.
4. Aperta Ctrl+C. **Sucesso:** a seleção fecha, aparece "Copiado" com o caminho, o item entra no histórico e o terminal cola o caminho entre aspas, enquanto um app de imagem cola a imagem.

### Ajustar e salvar

1. a 3. iguais.
4. Aperta Enter (ou o disquete, Ctrl+S, duplo clique). Enquanto o PNG é gravado (estado de loading), a barra mostra "Gravando PNG local…" e as ações ficam desabilitadas. **Sucesso:** o editor abre com o PNG da região final, como no fluxo de hoje.

### Falhas e interrupções visíveis

- **Região menor que 12 × 12 px:** a barra mostra "A região mínima é 12 × 12 px." e Copiar e Salvar ficam desabilitados até a região crescer.
- **Clipboard recusou:** a barra mostra o motivo; a região continua marcada; nenhum arquivo nem item fica para trás.
- **PNG não gravado:** a barra mostra o motivo; a região continua marcada; nenhum arquivo parcial.
- **Janela protegida sem pixels:** a barra avisa que parte da região vai sair sem o conteúdo dessa janela (preta ou mostrando o que está atrás) e sugere mover a região. Copiar e Salvar continuam disponíveis.
- **Atalho de novo com a região marcada:** o atalho do print, o launcher e a bandeja trazem o overlay para a frente e mantêm a região como está.
- **Imagem congelada indisponível:** a região ajustável funciona sobre a tela ao vivo. O status avisa que o print sai da tela no momento de Copiar ou Salvar.
- **Esc, Cancelar, Alt+F4:** fecham sem arquivo nem item.
- **Tab:** com dois ou mais displays, troca de display e descarta a região; com um display, não faz nada.
- **Permissão negada:** não se aplica. A captura é local, sem contas nem permissões de usuário.

## Business Rules

| Rule | Statement | Kind | Applies to | Source |
|---|---|---|---|---|
| RULE-adjustable-selection-01 | Soltar o mouse, ajustar, cancelar, Esc, Alt+F4 e Tab nunca gravam PNG nem criam item no histórico; só Copiar e Salvar concluídos criam | invariant | feature-wide | PROM-01, F3 |
| RULE-adjustable-selection-02 | O PNG é recortado da imagem congelada do instante do atalho, na região final ajustada; sem imagem congelada, da tela ao vivo no momento da ação | invariant | CAP-adjustable-selection-save, CAP-adjustable-selection-copy | RULE-video-recording-17, BR-video-recording-22 |
| RULE-adjustable-selection-03 | A região tem no mínimo 12 × 12 px físicos e nunca sai do display em que foi marcada | rule | CAP-adjustable-selection-adjust | `MIN_SELECTION_EDGE` |
| RULE-adjustable-selection-04 | O tamanho mostrado na etiqueta é exatamente o tamanho em pixels do PNG gerado | invariant | CAP-adjustable-selection-adjust | Assinatura do protótipo (régua de pixels físicos) |
| RULE-adjustable-selection-05 | Copiar escreve imagem e caminho numa só operação de clipboard; se ela falhar, nenhum arquivo nem item permanece | rule | CAP-adjustable-selection-copy | D2, F3, protótipo `#/clipboard-erro` |
| RULE-adjustable-selection-06 | O aviso de conteúdo protegido só aparece quando o Windows reporta a proteção de uma janela na região; conteúdo naturalmente preto nunca gera aviso | rule | CAP-adjustable-selection-protected | F4 |

## Decision Branches

| Branch | Condition | Expected behavior | AC |
|---|---|---|---|
| BR-adjustable-selection-01 | A região fica abaixo de 12 × 12 px | Ações desabilitadas e mensagem de mínimo; ajustar para cima reabilita | AC-adjustable-selection-13 |
| BR-adjustable-selection-02 | Uma área da região sai preta no primeiro caminho e o caminho alternativo entrega pixels nela | O PNG traz os pixels do alternativo nessa área; a barra informa que o caminho alternativo foi usado | AC-adjustable-selection-16 |
| BR-adjustable-selection-03 | A região contém uma janela que o Windows declara protegida e nenhum caminho entrega os pixels dela | Aviso em texto antes da ação; ações habilitadas; a janela sai sem conteúdo (preta ou mostrando o que está atrás) | AC-adjustable-selection-17 |
| BR-adjustable-selection-04 | A imagem congelada não existe | Ajuste sobre a tela ao vivo; o status avisa que o print sai no momento da ação | AC-adjustable-selection-18 |
| BR-adjustable-selection-05 | O clipboard recusa a escrita | Erro na barra; região mantida; nenhum arquivo nem item | AC-adjustable-selection-14 |
| BR-adjustable-selection-06 | A gravação do PNG falha | Erro na barra; região mantida; nenhum arquivo parcial | AC-adjustable-selection-15 |
| BR-adjustable-selection-07 | Tab com dois ou mais displays | Troca de display e descarta a região | AC-adjustable-selection-11 |
| BR-adjustable-selection-08 | Tab com um display | Nada acontece | AC-adjustable-selection-11 |
| BR-adjustable-selection-09 | O atalho do print, o launcher ou a bandeja são acionados com a região marcada | O overlay vem para a frente e a região continua igual; nenhuma seleção nova é aberta | AC-adjustable-selection-22 |

## Acceptance Criteria

| AC | CAP | Observable behavior | Evidence |
|---|---|---|---|
| AC-adjustable-selection-01 | CAP-adjustable-selection-hold | Com `Ctrl+Shift+4`, arrastar e soltar deixa a região marcada com 8 alças, etiqueta de tamanho e a barra Copiar / Salvar / Cancelar; nenhum PNG novo existe na pasta de capturas e o histórico não muda. O status não diz mais "Solte o mouse para abrir o editor." (RULE-adjustable-selection-01) · interação: `arrastar-para-marcar`, `soltar-nao-grava` | teste automatizado do overlay + smoke no app real |
| AC-adjustable-selection-02 | CAP-adjustable-selection-hold | Pelo launcher e pela bandeja, a seleção do modo print se comporta igual ao AC-01 | smoke no app real |
| AC-adjustable-selection-03 | CAP-adjustable-selection-adjust | Arrastar o interior da região a move; a região para na borda do display e nunca a ultrapassa (RULE-adjustable-selection-03) · interação: `mover-arrastando-interior` | teste automatizado do overlay + smoke no app real |
| AC-adjustable-selection-04 | CAP-adjustable-selection-adjust | Cada uma das 8 alças redimensiona pelo seu canto ou borda; inverter a alça além da borda oposta não produz largura ou altura negativa · interação: `redimensionar-pelas-alcas` | teste automatizado do overlay |
| AC-adjustable-selection-05 | CAP-adjustable-selection-adjust | Seta move 1 px físico, Shift+seta move 10 px e Ctrl+seta redimensiona pela borda direita ou inferior; a etiqueta muda na mesma proporção · interação: `setas-movem-1px-shift-10px`, `ctrl-setas-redimensionam` | teste automatizado do overlay |
| AC-adjustable-selection-06 | CAP-adjustable-selection-adjust | Em monitor de 100 % e de 150 %, a largura × altura da etiqueta é idêntica às dimensões do PNG gerado (RULE-adjustable-selection-04) | teste automatizado do mapeamento + smoke no app real em 150 % |
| AC-adjustable-selection-07 | CAP-adjustable-selection-save | Disquete, Enter, Ctrl+S e duplo clique dentro da região mostram "Gravando PNG local…" com as ações desabilitadas e gravam o PNG da região final recortado da imagem congelada, criam o item no histórico e abrem o editor com esse PNG (RULE-adjustable-selection-02) · interação: `enter-salva`, `duplo-clique-salva`, `ctrl-s-salva`, `salvar-abre-editor` | teste automatizado do comando + smoke no app real |
| AC-adjustable-selection-08 | CAP-adjustable-selection-copy | Copiar (botão ou Ctrl+C) grava o PNG, cria o item no histórico com a retenção atual, fecha a seleção sem abrir o editor e mostra "Copiado" com o caminho · interação: `ctrl-c-copia-imagem-e-caminho`, `copiar-fecha-e-cria-historico` | teste automatizado do comando + smoke no app real |
| AC-adjustable-selection-09 | CAP-adjustable-selection-copy | Depois de Copiar, Ctrl+V no PowerShell e no Windows Terminal cola o caminho absoluto entre aspas, e Ctrl+V no Paint cola a imagem | smoke manual por destino |
| AC-adjustable-selection-10 | CAP-adjustable-selection-hold | Esc, Cancelar e Alt+F4 fecham a seleção sem PNG nem item novo; clicar ou arrastar fora da região marcada não muda a região · interação: `esc-cancela-sem-arquivo`, `clique-fora-ignorado` | teste automatizado do overlay + smoke no app real |
| AC-adjustable-selection-11 | CAP-adjustable-selection-adjust | Com dois displays, Tab leva a seleção ao outro display e descarta a região marcada; com um display, Tab não muda nada · interação: `tab-troca-display-e-descarta` | teste automatizado do overlay + smoke no app real |
| AC-adjustable-selection-12 | CAP-adjustable-selection-hold | A barra e a etiqueta ficam inteiras dentro do display com uma região de 40 × 40 px encostada em cada um dos quatro cantos | teste automatizado de posicionamento |
| AC-adjustable-selection-13 | CAP-adjustable-selection-adjust | Abaixo de 12 × 12 px, Copiar e Salvar ficam desabilitados e a barra mostra "A região mínima é 12 × 12 px."; ao crescer, voltam a funcionar · interação: `regiao-minima-12px` | teste automatizado do overlay |
| AC-adjustable-selection-14 | CAP-adjustable-selection-copy | Se o clipboard recusar a escrita, a barra mostra o motivo, a região continua marcada e nenhum PNG nem item novo permanece (RULE-adjustable-selection-05) · interação: `erro-clipboard-preserva-regiao` | teste automatizado do comando |
| AC-adjustable-selection-15 | CAP-adjustable-selection-save | Se o PNG não puder ser gravado, a barra mostra o motivo, a região continua marcada e nenhum arquivo parcial fica na pasta de capturas | teste automatizado do comando |
| AC-adjustable-selection-16 | CAP-adjustable-selection-protected | Quando uma área da região sai preta no primeiro caminho e o caminho alternativo entrega pixels nela, o PNG mostra esses pixels (não preto) e a barra informa o uso do caminho alternativo; uma área preta igual nos dois caminhos fica como está | teste automatizado da decisão com quadros sintéticos + smoke manual com o caso real do dono; sem o caso real, o QA registra a limitação e não marca PASS só pelo teste |
| AC-adjustable-selection-17 | CAP-adjustable-selection-protected | Quando nenhum caminho entrega os pixels da janela protegida, a barra avisa antes da ação que essa janela sairá sem conteúdo (preta ou mostrando o que está atrás), e Copiar e Salvar continuam disponíveis; uma região com conteúdo naturalmente preto, sem janela protegida, não mostra aviso (RULE-adjustable-selection-06) · interação: `aviso-area-protegida` | teste automatizado da decisão + smoke manual |
| AC-adjustable-selection-18 | CAP-adjustable-selection-hold | Sem imagem congelada, a região ajustável funciona sobre a tela ao vivo e o status avisa que o print sairá da tela no momento de Copiar ou Salvar | teste automatizado do overlay |
| AC-adjustable-selection-19 | CAP-adjustable-selection-hold | O fluxo completo (marcar com as setas, ajustar, Copiar, Salvar, Cancelar) funciona só pelo teclado; cada botão tem nome acessível, tooltip com o atalho e foco visível | teste automatizado do overlay + inspeção visual |
| AC-adjustable-selection-20 | CAP-adjustable-selection-hold | Com `prefers-reduced-motion`, a entrada da barra e o pulso da etiqueta não animam | inspeção visual |
| AC-adjustable-selection-21 | CAP-adjustable-selection-hold | `Ctrl+Shift+5` e `Ctrl+Shift+6` continuam armando a região como hoje, sem a barra Copiar / Salvar | teste automatizado do overlay + smoke no app real |
| AC-adjustable-selection-22 | CAP-adjustable-selection-hold | Com a região marcada, acionar `Ctrl+Shift+4`, o launcher ou a bandeja traz o overlay para a frente com a mesma região e a mesma barra; nenhuma segunda seleção abre | teste automatizado do coordenador + smoke no app real |

## Métricas de sucesso

- **Retrabalho:** em uma semana de uso real, o dono não precisa refazer um print por causa da borda (relato do dono; nenhuma instrumentação nova).
- **Copiar até colar:** depois de soltar o mouse, dois gestos (Ctrl+C, Ctrl+V) levam a imagem ou o caminho ao destino.
- **Salvar:** o fluxo para o editor custa um gesto a mais que hoje (Enter).
- **Área protegida:** no caso real informado pelo dono, o app entrega os pixels ou avisa; nunca uma mancha preta silenciosa.

## Prototype contract

- status: current
- feature: adjustable-selection
- prototype: .aioson/briefings/adjustable-selection/prototype.html
- manifest: .aioson/briefings/adjustable-selection/prototype-manifest.md
- manifest_status: approved
- identity: .aioson/context/identity.md
- Interações vinculantes: as 18 interações da seção `## Core interactions` do manifesto (marcar, soltar sem gravar, mover, 8 alças, setas, Ctrl+setas, Enter, duplo clique, Ctrl+S, Ctrl+C, Copiar fecha e cria item, Salvar abre o editor, Esc, Tab, clique fora ignorado, mínimo de 12 px, aviso de área protegida, erro do clipboard).
- Estados vinculantes (entrada, empty, loading, error e success): `#/`, `#/selecionar`, `#/ajustar`, `#/protegida`, `#/erro`, `#/clipboard-erro`, `#/gravando`, `#/copiado`, `#/salvo`.
- Desvios aprovados:
  - os controles marcados como "Simulação" (janela protegida e clipboard) só existem no protótipo;
  - a lista lateral de histórico representa o histórico existente do app, que não muda;
  - o editor do protótipo é um substituto; o editor real continua o de hoje;
  - a posição da confirmação "Copiado" segue a superfície de toast que o app já usa; o protótipo a mostra no canto inferior direito da página;
  - o monitor simulado e o fator de 150 % são cenário de demonstração.

## Identidade visual

`identity: .aioson/context/identity.md` (`identity_status: project`). Ela vincula a paleta (verde-sinal para seleção e ação primária, âmbar para aviso, vermelho para erro), a tipografia (Segoe UI Variable na interface, Cascadia Mono para tamanhos e caminhos), profundidade só por bordas, controles de 32 px e movimento de 120 a 160 ms desligado por `prefers-reduced-motion`. A composição fica com o protótipo aprovado.

## Perguntas em aberto

1. **[testable, não bloqueante]** Qual app ou site o Windows bloqueou no caso do dono? Ele é necessário para o smoke manual de AC-adjustable-selection-16 e AC-adjustable-selection-17; sem ele, o QA usa uma janela com proteção de captura declarada para o AC-17 e registra o AC-16 como limitado ao teste automatizado.
2. **[testable, não bloqueante]** O que Claude Code CLI, chat web e Slack colam quando o clipboard traz imagem e caminho juntos? O QA registra o observado; só PowerShell, Windows Terminal e Paint são critério de aceite.
