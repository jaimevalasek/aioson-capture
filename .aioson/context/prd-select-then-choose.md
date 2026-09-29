---
feature: select-then-choose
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

# PRD: Selecionar primeiro, escolher depois

## Visão

O operador aperta um único atalho, arrasta a região e só então decide o que ela vira:
um PNG, uma sequência de 30 s ou um vídeo MP4. A decisão de formato costuma depender do
que está dentro da região. Um erro parado pede print; uma transição ou um fluxo de telas
pede vídeo. Com esse fluxo, o operador decide depois de ver a região, e não antes de
escolher o atalho.

## Problema e usuários

**Usuário:** o desenvolvedor no Windows que já usa o app e alterna entre IDE, browser e
terminal.

**Problema observado:** hoje o modo é escolhido antes da região. Há três atalhos
diretos (`Ctrl+Shift+4`, `5` e `6`) e um launcher (`Ctrl+Shift+Space`) que pede o modo
antes de abrir a seleção. Quem ainda não sabe o formato precisa lembrar três
combinações ou passar pelo launcher antes de selecionar. Se escolher errado, cancela e
seleciona de novo.

**Custo atual:** um passo a mais antes de cada captura indecisa e seleção repetida
quando o modo escolhido não era o certo.

## Origem e promessas

Fonte direta: pedido do dono em 2026-09-26 (`SRC-owner-request`) e a decisão D1 sobre o
atalho, registrados verbatim em
`.aioson/context/features/select-then-choose/owner-decisions.md`. Não há briefing nem
protótipo.

| Promessa | Decisão de produto | CAP / AC | Evidência ou justificativa |
|---|---|---|---|
| PROM-select-then-choose-01: "Ctrl+Space para selecionar" | required | CAP-select-then-choose-entry / AC-select-then-choose-01, AC-select-then-choose-10 | Um atalho abre a seleção sem modo definido. A tecla padrão é `Ctrl+Shift+Space` por D1. `Ctrl+Space` roubaria o autocomplete das IDEs e do PowerShell do próprio usuário-alvo |
| PROM-select-then-choose-02: "e depois escolher print, 30 s ou vídeo" | required | CAP-select-then-choose-chooser / AC-select-then-choose-02, AC-select-then-choose-06; CAP-select-then-choose-print / AC-select-then-choose-03; CAP-select-then-choose-start / AC-select-then-choose-04, AC-select-then-choose-05 | A escolha entre os três modos acontece com a região já marcada |
| D1: atalho `Ctrl+Shift+Space` no lugar do launcher | required | CAP-select-then-choose-entry / AC-select-then-choose-01, AC-select-then-choose-10 | Decisão do dono. Nenhum atalho novo é criado |

## Feature Capability Map

| CAP | Resultado prometido | Ator / gatilho | Decisão de escopo | Justificativa |
|---|---|---|---|---|
| CAP-select-then-choose-entry | O atalho do launcher abre direto a seleção de região, sem pedir modo, com a mesma imagem congelada e troca de monitor dos outros modos | Operador, pelo atalho configurado (padrão `Ctrl+Shift+Space`) | required | É a entrada do fluxo pedido. Reaproveitar o atalho existente evita um quinto atalho e o conflito de `Ctrl+Space` |
| CAP-select-then-choose-chooser | Ao soltar o mouse, a região fica marcada com a tela livre e um painel oferece Print, 30 s, Vídeo e Cancelar sobre essa região | Operador, entre soltar o mouse e escolher | required | É a promessa central. A tela livre preserva o motivo da D4: preparar o conteúdo antes do primeiro quadro |
| CAP-select-then-choose-print | Escolher Print entrega o mesmo PNG que o atalho de screenshot entregaria para aquela região no instante do atalho, e segue para o editor | Operador, no painel ou pelo atalho de screenshot | required | O print precisa mostrar o que estava na tela ao apertar o atalho, inclusive menus e tooltips, como já faz o screenshot direto (RULE-video-recording-17) |
| CAP-select-then-choose-start | Escolher 30 s ou Vídeo inicia a gravação daquela região na hora. Daí em diante o modo se comporta exatamente como hoje | Operador, no painel ou pelo atalho do modo | required | Escolher o modo já é o gesto explícito de início (RULE-video-recording-15). Um segundo Iniciar seria um clique sem decisão |
| CAP-select-then-choose-hotkeys | Com a região marcada, os atalhos diretos escolhem o modo mesmo com o foco em outra janela, e as configurações e dicas nomeiam a nova ação do atalho | Operador, com o foco em qualquer janela ou nas configurações | required | Quem já clicou no conteúdo que vai gravar não está com o foco no painel. Sem o atalho global, a escolha exigiria voltar ao painel com o mouse, e o cursor entraria nos primeiros quadros |

## Current System Fit

| CAP | Existing behavior / evidence | Fit decision | Required product delta |
|---|---|---|---|
| CAP-select-then-choose-entry | `src-tauri/src/shell.rs:641`: o atalho `launcher` (padrão `Ctrl+Shift+Space` em `src-tauri/src/assets/mod.rs:96`) chama `show_launcher(app, "screenshot")`, e `src/quick-launcher.ts` pede o modo antes da seleção (Alt+1/2/3). `shell.rs::begin_selection` congela a imagem do monitor sob o cursor antes de mudar o foco, e `src/capture-overlay.ts` decide o destino pelo `context.mode` fixado ao abrir. `shell.rs::CaptureCoordinator::request_selection` libera uma seleção nova nas fases `Idle` e `Review` e traz a superfície ativa para a frente nas demais | extend | O atalho `launcher` passa a abrir a seleção sem modo. A seleção, a imagem congelada e a troca de monitor ficam iguais às dos outros modos. A janela do launcher continua existindo para quem reabre o app (`shell.rs::focus_active_or_launcher`) |
| CAP-select-then-choose-chooser | `src/armed-overlay.ts` mostra o painel de uma região armada para um único modo, com Iniciar e Cancelar. `src-tauri/src/commands.rs::arm_recording` aceita apenas `recording` e `video`, e `src-tauri/src/region_frame.rs` desenha a moldura verde fora da captura | extend | A região pode ficar marcada sem modo definido. O painel oferece as três escolhas e Cancelar em vez de Iniciar. Moldura, tela livre, Esc e Alt+F4 seguem o estado armado atual |
| CAP-select-then-choose-print | `src/capture-overlay.ts::finishSelection` grava o PNG da imagem congelada no `pointerup` do modo screenshot (`completeRegionCapture`) e depois descarta a imagem (`paintBackdrop(null)`). O editor abre em seguida | extend | A imagem congelada da seleção continua valendo até a escolha. Print gera dela o mesmo PNG do fluxo direto e segue para o editor, histórico e retenção como um screenshot comum |
| CAP-select-then-choose-start | `src/armed-overlay.ts` + `commands.rs::start_armed_recording` iniciam a sequência ou o vídeo da região armada. A janela de 30 s conta a partir do início (AC-video-recording-25), e HUD, pausa, parar e resultado são os de `video-recording` | reuse | Escolher 30 s ou Vídeo aciona o mesmo início da região armada, sem um passo de Iniciar. Nada muda depois do início |
| CAP-select-then-choose-hotkeys | `src-tauri/src/shell.rs::duration_hotkey_action` inicia a região armada quando o atalho é do mesmo modo e, senão, abre uma seleção. `shell.rs::show_launcher` traz a operação ativa para a frente em seleção, armado ou gravação. `src/editor.ts:367` rotula o campo como "Launcher", `src/editor.ts:290` e `src/editor.ts:1553` citam "abra o launcher", `src-tauri/src/commands.rs:2106` diz "Launcher, screenshot, gravação e vídeo precisam de atalhos diferentes" e `src/app.ts:40` mostra "launcher" na faixa de atalhos do preview do Play. O painel armado (`src/armed-overlay.ts`) trata Enter sem distinguir a repetição da tecla que confirmou a seleção | extend | Com a região marcada sem modo, `Ctrl+Shift+4/5/6` escolhem Print, 30 s ou Vídeo sobre ela. O atalho do fluxo, o launcher e a bandeja trazem o painel para a frente. O campo das configurações e os textos passam a nomear a ação nova. O valor personalizado já salvo continua valendo |

## Escopo do MVP

1. O atalho `launcher` (padrão `Ctrl+Shift+Space`) abre a seleção de região sem modo definido, sobre a imagem congelada do monitor sob o cursor, com troca de monitor por Tab ou pelo cursor.
2. Soltar o mouse (ou Enter) marca a região com a moldura verde, deixa a tela livre e abre o painel "Região pronta" com o tamanho da região, as três escolhas (Print, 30 s, Vídeo) e Cancelar.
3. Cada escolha tem clique, tecla no painel (Alt+1, Alt+2, Alt+3, na mesma ordem do launcher) e o atalho direto do modo, que funciona com o foco em qualquer janela. O foco inicial fica em Print.
4. Print gera o PNG da imagem congelada e segue o fluxo atual do screenshot.
5. 30 s e Vídeo começam na hora, com o primeiro quadro posterior à escolha, e seguem o fluxo atual de cada modo.
6. Cancelar, Esc ou Alt+F4 encerram sem arquivo nem item de histórico.
7. O campo do atalho nas configurações e os textos que citam o launcher passam a descrever "Selecionar e escolher".

## Fora de escopo

- `Ctrl+Space` como padrão. Decidido em D1; o operador pode configurá-lo por conta própria.
- Remover ou mudar os atalhos diretos `Ctrl+Shift+4/5/6` fora do estado de região marcada sem modo. Eles continuam como caminho rápido, com o comportamento atual.
- Remover a janela do launcher. Ela continua aparecendo quando o app é reaberto.
- Mudar o menu da bandeja. Ele continua com as entradas atuais.
- Print do conteúdo ao vivo no momento da escolha. O print sai sempre da imagem do instante do atalho, exceto quando essa imagem não existe (BR-select-then-choose-04).
- Lembrar o último modo escolhido ou usá-lo como padrão do Enter.
- Trocar de modo depois de escolhido, ou voltar ao painel depois de iniciar.
- Mover ou redimensionar a região marcada. Para refazer, o operador cancela e seleciona de novo.
- Novas opções de configuração.

## Fluxos do usuário

### Selecionar e escolher

1. O operador aperta `Ctrl+Shift+Space` (ou o atalho configurado para a ação) com o foco em qualquer janela.
2. A seleção abre sobre a imagem congelada do monitor sob o cursor, igual aos outros modos. O texto de status não cita modo.
3. Ao soltar o mouse (ou Enter), a seleção sai da frente e a moldura verde marca a região. O painel mostra "Região pronta", o tamanho em pixels, Print, 30 s, Vídeo e Cancelar, cada escolha com sua tecla e o atalho direto configurado. Nada está sendo gravado, e o operador pode clicar em outras janelas e preparar o conteúdo.
4. O operador escolhe:
   - **Print** (clique, Alt+1, Enter com o foco inicial ou `Ctrl+Shift+4`): moldura e painel somem e o PNG da imagem do instante do atalho abre no editor. **Sucesso:** o mesmo resultado do screenshot direto.
   - **30 s** (clique, Alt+2 ou `Ctrl+Shift+5`): a sequência começa na hora e a janela de 30 s conta a partir da escolha. A moldura passa ao vermelho e o HUD da sequência aparece. O mesmo atalho para, como hoje.
   - **Vídeo** (clique, Alt+3 ou `Ctrl+Shift+6`): o vídeo começa na hora, com o HUD de vídeo, pausa e mudo de sempre. O mesmo atalho para, como hoje.

### Falhas e interrupções visíveis

- **Falha ao iniciar 30 s ou Vídeo:** a região continua marcada e o painel volta às três escolhas com o motivo em texto. Nenhum arquivo ou item de histórico fica para trás.
- **Falha ao gravar o PNG:** o painel mostra o motivo e as três escolhas continuam disponíveis. Nenhum arquivo parcial fica em disco.
- **Imagem congelada indisponível:** a seleção abre sobre a tela ao vivo, como hoje (BR-video-recording-22). Print captura a região ao vivo no momento da escolha, e o painel avisa isso em texto antes da escolha.
- **Cancelar, Esc ou Alt+F4:** moldura e painel somem sem arquivo nem item de histórico. A janela principal volta se estava aberta.
- **Outro atalho durante o fluxo:** com a seleção aberta ou a região marcada, o atalho do fluxo, o launcher e a bandeja trazem a superfície ativa para a frente e não abrem outra seleção. Com uma gravação em curso, o atalho do fluxo traz o HUD para a frente.

## Acceptance Criteria

| AC | CAP | Comportamento observável | Evidência |
|---|---|---|---|
| AC-select-then-choose-01 | CAP-select-then-choose-entry | Com o app ocioso ou com a revisão aberta no editor (as mesmas fases em que os atalhos diretos já abrem uma seleção), o atalho `launcher` (padrão `Ctrl+Shift+Space`) abre direto a seleção de região, sem mostrar a janela do launcher. A seleção usa a imagem congelada do monitor sob o cursor e troca de monitor por Tab ou pelo cursor, como nos outros modos. Um valor personalizado já salvo nesse campo aciona o mesmo fluxo | Teste focado do roteamento do atalho ocioso + smoke no app real com 2 monitores, inclusive com um atalho personalizado |
| AC-select-then-choose-02 | CAP-select-then-choose-chooser | Soltar o mouse ou Enter não cria sessão, arquivo nem item de histórico. A moldura verde marca a região e não aparece em PNG, vídeo ou captura de tela. O resto da tela fica visível e clicável. O painel mostra em texto "Região pronta", o tamanho em pixels, Print, 30 s, Vídeo e Cancelar, cada escolha com sua tecla e o atalho direto configurado, sem depender só de cor. O foco inicial fica em Print, que recebe o mesmo destaque de modo preferido que o launcher dá hoje, e todos os controles têm nome acessível. O Enter que confirmou a seleção, inclusive a repetição de tecla segurada, nunca aciona uma escolha: só um novo pressionamento depois de o painel aparecer conta · prova RULE-select-then-choose-01 | Teste focado da transição seleção → região marcada sem sessão, dos textos do painel e de que Enter repetido não escolhe + smoke: confirmar a seleção com Enter segurado e conferir que nada foi capturado; marcar, clicar em outra janela sob a região, esperar e conferir que nada foi gravado; leitor de tela no painel |
| AC-select-then-choose-03 | CAP-select-then-choose-print | Print (clique, Alt+1, Enter no foco inicial ou `Ctrl+Shift+4` com a região marcada) gera um PNG idêntico ao que `Ctrl+Shift+4` geraria para a mesma região no instante do atalho do fluxo, incluindo menus e tooltips que estavam abertos nesse instante. Conteúdo que mudou na tela depois do atalho não entra no PNG. O PNG abre no editor, entra no histórico como screenshot e segue a retenção configurada · prova RULE-select-then-choose-02 | Teste focado de que o PNG sai da imagem congelada da seleção corrente + smoke: abrir um menu, apertar o atalho, selecionar, mudar a tela, escolher Print e comparar |
| AC-select-then-choose-04 | CAP-select-then-choose-start | Escolher 30 s (clique, Alt+2 ou `Ctrl+Shift+5` com a região marcada) inicia a sequência na hora, sem pedir Iniciar. A janela de 30 s conta a partir da escolha, e o primeiro PNG é posterior a ela. A partir daí HUD, parar pelo atalho e revisão são os de "Gravar 30 s" | Teste focado de que a escolha dispara o mesmo início da região armada + smoke: marcar, esperar alguns segundos, escolher 30 s e conferir o horário do primeiro PNG |
| AC-select-then-choose-05 | CAP-select-then-choose-start | Escolher Vídeo (clique, Alt+3 ou `Ctrl+Shift+6` com a região marcada) inicia o MP4 na hora, sem pedir Iniciar. O primeiro quadro é posterior à escolha e a duração do arquivo não inclui a espera com a região marcada. A partir daí HUD, pausa, mudo, parar pelo atalho e "vídeo pronto" são os de "Gravar vídeo" | Teste focado de que a escolha dispara o mesmo início da região armada + smoke: marcar, esperar, escolher Vídeo, gravar e comparar a duração do arquivo |
| AC-select-then-choose-06 | CAP-select-then-choose-chooser, CAP-select-then-choose-hotkeys | Com a região marcada e o foco em outro app, `Ctrl+Shift+4/5/6` executam Print, 30 s ou Vídeo sobre essa região e nunca abrem outra seleção. Duas escolhas quase simultâneas, por atalho e clique ou por dois atalhos diferentes, executam uma única ação. Enquanto ela começa, o painel mostra o andamento e bloqueia novas escolhas · prova RULE-select-then-choose-03 | Teste focado do roteamento dos atalhos no estado marcado sem modo e da corrida de duas escolhas + smoke dos três atalhos com o foco em outro app |
| AC-select-then-choose-07 | CAP-select-then-choose-chooser | Cancelar, Esc no painel ou Alt+F4 encerram sem arquivo nem item de histórico. Nem o cancelamento nem a escolha de 30 s ou Vídeo gravam em disco a imagem congelada da seleção. Moldura e painel somem e a janela principal volta se estava aberta. Depois disso, o atalho do fluxo e os atalhos diretos voltam a abrir uma nova seleção | Teste focado do cancelamento a partir da região marcada sem modo + smoke dos três gestos |
| AC-select-then-choose-08 | CAP-select-then-choose-chooser, CAP-select-then-choose-start, CAP-select-then-choose-print | Se 30 s ou Vídeo não iniciarem, a região continua marcada e o painel volta às três escolhas com o motivo em texto, sem anunciar sucesso e sem deixar arquivo ou item de histórico. Se o PNG não puder ser gravado, o painel mostra o motivo e as escolhas continuam disponíveis. Sem imagem congelada, a seleção abre sobre a tela ao vivo, o painel avisa em texto que o print será do momento da escolha, e Print captura a região ao vivo nesse momento | Testes focados de cada falha + smoke de ao menos uma falha de início |
| AC-select-then-choose-09 | CAP-select-then-choose-hotkeys | Com a seleção aberta ou a região marcada, o atalho do fluxo, a janela do launcher (ao reabrir o app) e a bandeja trazem a superfície ativa para a frente sem abrir outra seleção. Com uma gravação em curso, o atalho do fluxo traz o HUD para a frente e não interrompe a gravação | Teste focado do roteamento por fase + smoke do atalho do fluxo durante um vídeo |
| AC-select-then-choose-10 | CAP-select-then-choose-entry, CAP-select-then-choose-hotkeys | Com o app ocioso ou em revisão, `Ctrl+Shift+4/5/6` se comportam exatamente como hoje: o screenshot sai ao soltar o mouse e 30 s e Vídeo armam a região com Iniciar. Reabrir o app ocioso ainda mostra a janela do launcher com os três modos. Nas configurações, o campo do atalho do fluxo se chama "Selecionar e escolher", e a validação de atalhos repetidos continua valendo. Nenhum texto que descreve esse atalho o chama de "launcher": rótulo do campo, mensagem de conflito, estado vazio do editor e faixa de atalhos do preview do Play. Todo texto nativo que mostra a tecla usa o valor configurado | Testes focados de regressão dos atalhos diretos e dos textos + smoke dos três atalhos diretos, da tela de configurações e de um conflito de atalhos |

## Business Rules

| RULE | Enunciado | Tipo | Aplica-se a | Origem |
|---|---|---|---|---|
| RULE-select-then-choose-01 | Nenhuma captura, sequência ou vídeo acontece antes de o operador escolher o modo, e só um gesto novo depois de o painel aparecer conta como escolha. Marcar a região não produz arquivo nem item de histórico. A imagem congelada só vira arquivo quando o operador escolhe Print | invariante | CAP-select-then-choose-chooser | RULE-video-recording-15 aplicada à região sem modo |
| RULE-select-then-choose-02 | Print sai da imagem congelada no instante do atalho do fluxo, na área física arrastada. O único caso em que sai da tela ao vivo é a falta dessa imagem, e o painel avisa em texto | invariante | CAP-select-then-choose-print | RULE-video-recording-17 |
| RULE-select-then-choose-03 | Uma região marcada produz no máximo uma ação, e depois de escolhido o modo não há troca | invariante | CAP-select-then-choose-chooser, CAP-select-then-choose-hotkeys | Evita PNG e gravação da mesma região por gestos concorrentes |

## Decision Branches

| BR | Condição | Comportamento esperado | AC |
|---|---|---|---|
| BR-select-then-choose-01 | O operador aperta o atalho do fluxo com o app ocioso | Abre a seleção sem modo, sem a janela do launcher | AC-select-then-choose-01 |
| BR-select-then-choose-02 | Um atalho direto é acionado com a região marcada sem modo | Executa aquele modo sobre a região marcada | AC-select-then-choose-06 |
| BR-select-then-choose-03 | O início de 30 s ou Vídeo falha | A região continua marcada e o painel volta às escolhas com o motivo | AC-select-then-choose-08 |
| BR-select-then-choose-04 | A imagem congelada não pôde ser obtida | A seleção abre ao vivo e Print captura a região ao vivo no momento da escolha, com aviso prévio no painel | AC-select-then-choose-08 |
| BR-select-then-choose-05 | O atalho do fluxo é acionado com uma operação ativa | Traz a superfície ativa para a frente e não abre outra seleção | AC-select-then-choose-09 |

## Métricas de sucesso

- Um único atalho leva a qualquer um dos três formatos, sem cancelar e selecionar de novo.
- O PNG escolhido depois da seleção é idêntico ao do screenshot direto do mesmo instante.
- Nenhuma sequência ou vídeo começa com a espera entre marcar a região e escolher o modo.
- Os atalhos diretos e o autocomplete das IDEs e do PowerShell continuam funcionando como antes.

## Contrato de protótipo

- `status: none`
- `prototype: none`
- `manifest: none`
- `excluded historical references`: `.aioson/briefings/aioson-capture/prototype.html` → dono `aioson-capture`, status `in_progress`. Não governa esta feature e foi citado apenas como exclusão.
- Baseline visual: o comportamento atual do repositório. O painel da região armada (`src/armed-overlay.ts`) é a base do painel de escolha, com a moldura nativa (`src-tauri/src/region_frame.rs`), a seleção de região (`src/capture-overlay.ts`) e a ordem e os ícones dos modos do launcher (`src/quick-launcher.ts`).
- `identity: .aioson/context/identity.md` (`identity_status: project`).

## Identidade visual

A identidade do projeto governa esta feature com o pilar "invisível no fluxo, explícito no risco". O painel de escolha é uma variação do painel armado. Ele usa o verde de acento enquanto nada grava e diz em texto que nada começou. As três escolhas repetem a ordem, os rótulos e os ícones do launcher para não haver um segundo vocabulário. Print é a ação primária da superfície, como pede o pilar "uma ação primária inequívoca por superfície". Ele recebe o foco inicial e o mesmo destaque de modo preferido que o launcher já dá ao screenshot quando aberto pelo atalho (`is-preferred` em `src/quick-launcher.ts`). Print é o padrão porque é a escolha sem custo: não grava nada que precise ser parado. A moldura continua sendo uma linha fina na cor do estado, sem sombra, rótulo ou animação. O painel não mostra prévia da região nem cronômetro. Os antiobjetivos da identidade valem integralmente.

## Perguntas em aberto

Nenhuma bloqueante.

Uma dependência de entrega, não de especificação: o fluxo se apoia na região armada (D4) e na seleção congelada (D5) de `video-recording`. Essa feature está em QA, com ACs aguardando smoke do operador, e o código ainda não foi commitado. O planejamento pode seguir, mas a implementação desta feature deve começar depois do fechamento de `video-recording`.
