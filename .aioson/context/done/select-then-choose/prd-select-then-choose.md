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

O operador aperta `Ctrl+Shift+Space`, marca e ajusta a região sobre a imagem congelada e só então decide o que ela vira. Na mesma barra da seleção ajustável ele encontra Copiar, Salvar, 30 s e Vídeo. A decisão de formato costuma depender do que está dentro da região: um erro parado pede print, uma transição ou um fluxo de telas pede gravação. Escolher 30 s ou Vídeo não grava nada ainda. A região passa ao estado armado de hoje, com a tela livre para o operador preparar o conteúdo, e a gravação só começa no Iniciar.

## Problema e usuários

**Usuário:** o desenvolvedor no Windows que já usa o app e alterna entre IDE, browser e terminal para levar evidência visual a um agente ou a um chat.

**Problema observado:** o formato é escolhido antes da região. `Ctrl+Shift+4` leva à barra Copiar / Salvar, e `Ctrl+Shift+5` e `Ctrl+Shift+6` armam a região de uma sequência ou de um vídeo. O atalho `Ctrl+Shift+Space` só abre o launcher, que também pede o modo antes de abrir a seleção. Quem ainda não sabe o formato precisa lembrar três combinações ou passar pelo launcher. Se escolher errado, cancela e seleciona de novo.

**Custo atual:** um passo a mais antes de cada captura indecisa e uma seleção repetida quando o modo não era o certo.

## Origem e promessas

Fontes diretas, todas registradas em `.aioson/context/features/select-then-choose/owner-decisions.md`:

- o pedido do dono em 2026-09-26 (`SRC-owner-request`);
- a decisão D1 sobre o atalho;
- a reabertura de 2026-12-08, com as decisões D2 e D3.

A reabertura vem da decisão F2 da `adjustable-selection`, aceita pelo dono: 30 s e Vídeo entram na mesma barra numa fase 2 (`.aioson/context/done/adjustable-selection/prd-adjustable-selection.md`, "Origem e promessas"). Não há briefing nem protótipo desta feature.

| Promessa | Decisão de produto | CAP / AC | Evidência ou justificativa |
|---|---|---|---|
| PROM-select-then-choose-01: "Ctrl+Space para selecionar" | required | CAP-select-then-choose-entry / AC-select-then-choose-01 | Um atalho abre a seleção sem modo definido. A tecla padrão é `Ctrl+Shift+Space` por D1: `Ctrl+Space` roubaria o autocomplete das IDEs e do PowerShell do próprio usuário-alvo |
| PROM-select-then-choose-02: "e depois escolher print, 30 s ou vídeo" | required | CAP-select-then-choose-chooser / AC-select-then-choose-02; CAP-select-then-choose-print / AC-select-then-choose-03; CAP-select-then-choose-start / AC-select-then-choose-04, AC-select-then-choose-05 | A escolha acontece com a região já marcada. O print se desdobra em Copiar e Salvar, como na barra entregue pela `adjustable-selection` |
| D1: atalho `Ctrl+Shift+Space` no lugar do launcher | required | CAP-select-then-choose-entry / AC-select-then-choose-01, AC-select-then-choose-10 | Decisão do dono. Nenhum atalho novo é criado |
| F2 (`adjustable-selection`): 30 s e Vídeo entram na mesma barra | required | CAP-select-then-choose-chooser / AC-select-then-choose-02 | Decisão do usuário na rodada 1 da `adjustable-selection`. Uma única superfície pós-seleção no app |
| D2: escolher 30 s ou Vídeo arma a região | required | CAP-select-then-choose-start / AC-select-then-choose-04, AC-select-then-choose-05 | Decisão do usuário em 2026-12-08. Devolve o tempo de preparar a tela (D4 de `video-recording`) |
| D3: só o atalho do fluxo mostra 30 s e Vídeo | required | CAP-select-then-choose-chooser / AC-select-then-choose-02, AC-select-then-choose-10 | Decisão do usuário em 2026-12-08. A barra de `Ctrl+Shift+4`, do launcher e da bandeja não muda |

## Feature Capability Map

| CAP | Resultado prometido | Ator / gatilho | Decisão de escopo | Justificativa |
|---|---|---|---|---|
| CAP-select-then-choose-entry | O atalho "Selecionar e escolher" abre direto a seleção sobre a imagem congelada, sem pedir modo, com a mesma troca de monitor do print | Operador, pelo atalho configurado (padrão `Ctrl+Shift+Space`), com o app ocioso ou com a revisão aberta | required | É a entrada do fluxo pedido. Reaproveitar o atalho existente evita um quinto atalho e o conflito de `Ctrl+Space` |
| CAP-select-then-choose-chooser | Ao soltar o mouse, a região fica marcada e ajustável como no print, e a barra oferece Copiar, Salvar, 30 s, Vídeo e Cancelar sobre ela | Operador, entre soltar o mouse e escolher | required | É a promessa central. Uma barra só para todas as escolhas (F2) |
| CAP-select-then-choose-print | Copiar e Salvar nesse fluxo entregam exatamente o que entregam na barra do `Ctrl+Shift+4` para a mesma região ajustada, no instante do atalho | Operador, na barra | required | O print precisa mostrar o que estava na tela ao apertar o atalho, inclusive menus e tooltips (RULE-adjustable-selection-02) |
| CAP-select-then-choose-start | Escolher 30 s ou Vídeo leva a região ajustada ao estado armado de hoje, com a tela livre e o painel com Iniciar. A partir do Iniciar o modo se comporta exatamente como hoje | Operador, na barra ou pelo atalho do modo | required | A escolha acontece sobre a imagem congelada. Armar devolve o tempo de preparar o conteúdo antes do primeiro quadro (D2) |
| CAP-select-then-choose-hotkeys | Com a região marcada nesse fluxo, os atalhos de 30 s e Vídeo escolhem o modo, e as configurações e os textos nomeiam a nova ação do atalho | Operador, com a região marcada ou nas configurações | required | "A mesma tecla seleciona, inicia e para" já vale para 30 s e Vídeo. Assim o fluxo inteiro pode ser feito pelo teclado |

## Current System Fit

| CAP | Existing behavior / evidence | Fit decision | Required product delta |
|---|---|---|---|
| CAP-select-then-choose-entry | `src-tauri/src/shell.rs:676`: o atalho `launcher` (padrão `Ctrl+Shift+Space` em `src-tauri/src/assets/mod.rs:96`) chama `show_launcher(app, "screenshot")`, e a janela do launcher (`src/quick-launcher.ts`) pede o modo antes da seleção. `shell.rs::begin_selection` congela a imagem do monitor sob o cursor, e `CaptureCoordinator::request_selection` (`shell.rs:179`) libera uma seleção nova só nas fases `Idle` e `Review` e traz a superfície ativa para a frente nas demais | extend | O atalho `launcher` passa a abrir a seleção sem modo. A imagem congelada e a troca de monitor ficam iguais às do print. A janela do launcher continua existindo para quem reabre o app (`shell.rs::focus_active_or_launcher`) |
| CAP-select-then-choose-chooser | `src/capture-overlay.ts:390`: a região ajustável só existe quando `context.mode === "screenshot"`. `src/region-adjust.ts::regionToolbarMarkup` desenha a barra Copiar / Salvar / Cancelar, e `regionToolbarView` desabilita as ações abaixo de 12 × 12 px. `CaptureMode` (`src/models.ts:2`) só conhece `screenshot`, `recording` e `video` | extend | Uma seleção sem modo usa a mesma região ajustável. Na barra dela entram 30 s e Vídeo entre Salvar e Cancelar, com as mesmas regras de mínimo, ocupado e erro. A barra de `Ctrl+Shift+4`, do launcher e da bandeja não muda (D3) |
| CAP-select-then-choose-print | `src/capture-overlay.ts::commitRegion` (linha 518) chama `copyRegionCapture` ou `completeRegionCapture` com a região final ajustada. O PNG sai da imagem congelada, e a área protegida, o toast "Copiado" (`src/copied-toast.ts`), o editor e o histórico são os da `adjustable-selection` | reuse | Copiar e Salvar no fluxo sem modo usam o mesmo caminho, sem diferença observável em relação ao `Ctrl+Shift+4` |
| CAP-select-then-choose-start | `src/capture-overlay.ts::armSelection` chama `bridge.armRecording`. `src-tauri/src/commands.rs:401` (`arm_recording`) recusa uma seleção aberta como screenshot ("A seleção atual foi iniciada para um screenshot."). `src/armed-overlay.ts` mostra a moldura verde e o painel "Sequência/Vídeo pronto para gravar", com o tamanho, Iniciar, Enter e o atalho do modo. Ao armar, o vídeo reduz um lado ímpar a par (`video::frame::even_region`) e a imagem congelada é descartada (`state.set_backdrop(None)`). A janela de 30 s conta a partir do início, e HUD, pausa, parar e resultado são os de `video-recording` | extend | Escolher 30 s ou Vídeo na barra arma a região ajustada naquele modo, no mesmo estado armado de hoje. Nada muda depois do armado |
| CAP-select-then-choose-hotkeys | `src-tauri/src/shell.rs::duration_hotkey_action` (linha 1166) faz a tecla de um modo iniciar a região armada daquele modo e, senão, abrir uma seleção. Com uma seleção ativa, ela só traz a superfície para a frente. O `global-hotkey` 0.8.0 registra os atalhos com `MOD_NOREPEAT` no Windows. Os textos que citam o launcher são `src/editor.ts:367` (campo "Launcher"), `src/editor.ts:290` e `src/editor.ts:1553` (estado vazio), `src-tauri/src/commands.rs:2251` (conflito de atalhos) e `src/app.ts:41` (faixa do preview do Play, que mostra os atalhos padrão em texto fixo). O cartão "Capturar região" (`src/quick-launcher.ts:19`) ainda diz "Arraste e siga direto para o editor." | extend | Com a região marcada sem modo, `Ctrl+Shift+5/6` escolhem 30 s ou Vídeo, e um novo toque no mesmo atalho inicia, como já acontece no armado. Os textos passam a nomear a ação "Selecionar e escolher". O valor personalizado já salvo continua valendo, e o cartão do print descreve o fluxo atual |

## Escopo do MVP

1. O atalho `launcher` (padrão `Ctrl+Shift+Space`) abre a seleção sem modo sobre a imagem congelada do monitor sob o cursor, com troca de monitor por Tab ou pelo cursor.
2. Soltar o mouse marca a região com as alças, a etiqueta em pixels físicos e os mesmos ajustes do print (mover, redimensionar, setas, Ctrl+setas, Tab descarta, clique fora ignorado, mínimo de 12 × 12 px).
3. A barra oferece Copiar, Salvar, 30 s, Vídeo e Cancelar. Cada ação mostra o nome e a tecla no tooltip e no nome acessível. Salvar continua sendo a ação primária do Enter.
4. Copiar e Salvar se comportam exatamente como na barra do `Ctrl+Shift+4`.
5. 30 s (clique ou `Ctrl+Shift+5`) e Vídeo (clique ou `Ctrl+Shift+6`) armam a região ajustada no estado armado de hoje. A gravação começa no Iniciar (botão, Enter ou um novo toque no atalho do modo).
6. Cancelar, Esc ou Alt+F4 na barra encerram sem arquivo nem item de histórico.
7. O campo do atalho nas configurações e os textos que citam o launcher passam a descrever "Selecionar e escolher". O cartão "Capturar região" do launcher passa a descrever a barra Copiar / Salvar.

## Fora de escopo

- `Ctrl+Space` como padrão. Decidido em D1; o operador pode configurá-lo por conta própria.
- 30 s e Vídeo na barra de `Ctrl+Shift+4`, do cartão "Capturar região" e da bandeja (D3).
- Mudar `Ctrl+Shift+5/6` a partir do app ocioso: eles continuam armando a região direto, sem a barra.
- Começar a gravar na hora da escolha (D2).
- Voltar à barra ou trocar de modo depois de armar. Para refazer, o operador cancela o armado e seleciona de novo.
- Teclas Alt+1/2/3 na barra. A barra usa as teclas que já tem (Enter, Ctrl+C, Ctrl+S, Esc) e os atalhos dos modos.
- Remover a janela do launcher ou mudar o menu da bandeja.
- Recuperação ou aviso de área protegida para 30 s e Vídeo. Essas regras valem só para Copiar e Salvar, como hoje.
- Lembrar o último modo escolhido ou usá-lo como padrão do Enter.
- Novas opções de configuração.

## Fluxos do usuário

### Selecionar e escolher

1. O operador aperta `Ctrl+Shift+Space` (ou o atalho configurado para a ação) com o foco em qualquer janela.
2. A seleção abre sobre a imagem congelada do monitor sob o cursor, igual ao print.
3. Ele arrasta e solta. A região fica marcada com alças, etiqueta e a barra Copiar · Salvar · 30 s · Vídeo · Cancelar. O status diz que nada foi gravado.
4. Ele corrige a borda pelas alças ou pelo teclado, como no print.
5. Ele escolhe:
   - **Copiar** (botão ou Ctrl+C): a imagem e o caminho vão para o clipboard, aparece "Copiado" e o item entra no histórico. **Sucesso:** o mesmo resultado do `Ctrl+Shift+4`.
   - **Salvar** (disquete, Enter, Ctrl+S ou duplo clique): o PNG da região abre no editor. **Sucesso:** o mesmo resultado do `Ctrl+Shift+4`.
   - **30 s** (botão ou `Ctrl+Shift+5`): a imagem congelada some, a moldura verde marca a região ajustada e o painel "Sequência pronta para gravar" mostra o tamanho, Iniciar e o atalho. A tela fica livre para o operador preparar o conteúdo. Iniciar (botão, Enter ou `Ctrl+Shift+5` de novo) começa a sequência. Daí em diante tudo funciona como em "Gravar 30 s".
   - **Vídeo** (botão ou `Ctrl+Shift+6`): igual ao 30 s, com o painel "Vídeo pronto para gravar", e a partir do Iniciar tudo funciona como em "Gravar vídeo".

### Falhas e interrupções visíveis

- **Região abaixo de 12 × 12 px:** as quatro ações ficam desabilitadas com a mensagem de mínimo, como no print.
- **Falha ao armar 30 s ou Vídeo:** a região continua marcada sobre a imagem congelada e a barra mostra o motivo em texto, sem anunciar sucesso.
- **Falha ao iniciar a partir do armado:** o painel armado mostra o motivo e a região continua armada, como hoje. Nenhum arquivo ou item de histórico fica para trás.
- **Falha ao copiar ou salvar:** é o comportamento do print. A barra mostra o motivo e a região continua marcada.
- **Imagem congelada indisponível:** a região ajustável funciona sobre a tela ao vivo, e o status avisa que o print sai no momento de Copiar ou Salvar, como no print. 30 s e Vídeo não mudam.
- **Cancelar, Esc ou Alt+F4 na barra:** fecham sem arquivo nem item. A janela principal volta se estava aberta.
- **Esc, Cancelar ou Alt+F4 no armado:** desarmam sem arquivo, como hoje, sem voltar à barra.
- **Outro atalho durante o fluxo:** com a seleção aberta ou a região marcada, o atalho do fluxo, `Ctrl+Shift+4`, o launcher e a bandeja trazem o overlay para a frente e mantêm a região. Com o armado ou uma gravação em curso, o atalho do fluxo traz a superfície ativa para a frente e não interrompe nada.

## Acceptance Criteria

| AC | CAP | Comportamento observável | Evidência |
|---|---|---|---|
| AC-select-then-choose-01 | CAP-select-then-choose-entry | Com o app ocioso ou com a revisão aberta no editor, o atalho `launcher` (padrão `Ctrl+Shift+Space`) abre direto a seleção, sem mostrar a janela do launcher. A seleção usa a imagem congelada do monitor sob o cursor e troca de monitor por Tab ou pelo cursor, como no print. Depois da troca de monitor, a seleção continua no fluxo de escolha, e a barra do outro monitor também traz 30 s e Vídeo. Os textos de instrução e status da seleção não prometem um modo só nem o editor. Um valor personalizado já salvo nesse campo aciona o mesmo fluxo | Teste focado do roteamento do atalho nas fases ociosa e de revisão e de que o fluxo sobrevive à troca de display + smoke no app real com 2 monitores, inclusive com um atalho personalizado |
| AC-select-then-choose-02 | CAP-select-then-choose-chooser | Soltar o mouse não cria arquivo, sessão nem item de histórico. A região fica marcada com as alças, a etiqueta em pixels físicos e os mesmos ajustes da barra do print. A barra mostra Copiar, Salvar, 30 s, Vídeo e Cancelar, nessa ordem. Cada ação tem nome acessível e tooltip com a tecla: Ctrl+C, Enter, o atalho configurado de 30 s, o de Vídeo e Esc. Salvar mantém o destaque de ação primária. 30 s e Vídeo têm o mesmo tamanho de controle, foco visível e movimento das ações existentes, com o movimento desligado sob `prefers-reduced-motion`. Com os cinco controles, a barra fica inteira dentro do display, inclusive com a região pequena ou encostada numa borda. O status diz em texto que nada foi gravado e que 30 s e Vídeo preparam a gravação sem começá-la. Abaixo de 12 × 12 px as quatro ações ficam desabilitadas com a mensagem de mínimo. Enquanto uma ação está em andamento, as outras ficam bloqueadas · prova RULE-select-then-choose-01, RULE-select-then-choose-04 | Teste focado da barra do fluxo sem modo (quatro ações, rótulos, mínimo e ocupado) + smoke: marcar, ajustar, esperar e conferir que nada foi gravado; leitor de tela na barra |
| AC-select-then-choose-03 | CAP-select-then-choose-print | Copiar (botão ou Ctrl+C) e Salvar (disquete, Enter, Ctrl+S ou duplo clique) nesse fluxo produzem o mesmo PNG que a barra do `Ctrl+Shift+4` produziria para a mesma região ajustada no instante do atalho do fluxo. Isso inclui menus e tooltips abertos nesse instante e a recuperação ou o aviso de área protegida. Copiar põe imagem e caminho no clipboard, mostra "Copiado" e cria o item. Salvar abre o editor e cria o item. Falhas mantêm a região marcada com o motivo · prova RULE-select-then-choose-02 | Teste focado de que o fluxo sem modo usa o mesmo caminho de Copiar e Salvar + smoke: abrir um menu, apertar o atalho do fluxo, ajustar, mudar a tela, Copiar e comparar com o `Ctrl+Shift+4` |
| AC-select-then-choose-04 | CAP-select-then-choose-start | Escolher 30 s (botão ou `Ctrl+Shift+5` com a região marcada) fecha a imagem congelada e arma a região ajustada: moldura verde na mesma área, tela livre e clicável, e o painel "Sequência pronta para gravar" com o tamanho, Iniciar e o atalho. Nada é gravado até o Iniciar (botão, Enter ou um novo toque em `Ctrl+Shift+5`). A janela de 30 s conta a partir do Iniciar, e o primeiro PNG é posterior a ele. Daí em diante HUD, parar pelo atalho e revisão são os de "Gravar 30 s" · prova RULE-select-then-choose-01 | Teste focado de que a escolha arma a região ajustada no modo da sequência + smoke: escolher 30 s, clicar em outra janela, esperar, Iniciar e conferir o horário do primeiro PNG |
| AC-select-then-choose-05 | CAP-select-then-choose-start | Escolher Vídeo (botão ou `Ctrl+Shift+6` com a região marcada) arma a região ajustada da mesma forma, com o painel "Vídeo pronto para gravar". Um lado ímpar perde 1 px ao armar, como hoje no vídeo (AC-video-recording-17), e o painel mostra o tamanho que o MP4 terá. Nada é gravado até o Iniciar. O primeiro quadro do MP4 é posterior ao Iniciar, e a duração do arquivo não inclui a espera na barra nem no armado. Daí em diante HUD, pausa, mudo, parar pelo atalho e "vídeo pronto" são os de "Gravar vídeo" · prova RULE-select-then-choose-01 | Teste focado de que a escolha arma a região ajustada no modo de vídeo + smoke: escolher Vídeo, esperar, Iniciar, gravar e comparar a duração do arquivo |
| AC-select-then-choose-06 | CAP-select-then-choose-hotkeys, CAP-select-then-choose-chooser | Com a região marcada nesse fluxo, `Ctrl+Shift+5` e `Ctrl+Shift+6` armam 30 s ou Vídeo sobre ela e nunca abrem outra seleção. `Ctrl+Shift+4` só traz o overlay para a frente e mantém a região. Com a seleção aberta e ainda sem região marcada, `Ctrl+Shift+4/5/6` só trazem o overlay para a frente. Duas escolhas quase simultâneas (atalho e clique, ou dois atalhos) produzem uma única ação. Segurar o atalho que armou não inicia a gravação: só um novo toque depois de o painel armado aparecer inicia · prova RULE-select-then-choose-01, RULE-select-then-choose-03 | Teste focado do roteamento dos atalhos no estado marcado sem modo e da corrida de duas escolhas + smoke: armar com o atalho segurado e conferir que nada começou |
| AC-select-then-choose-07 | CAP-select-then-choose-chooser | Cancelar, Esc ou Alt+F4 na barra encerram sem arquivo nem item de histórico. Nem o cancelamento nem a escolha de 30 s ou Vídeo gravam em disco a imagem congelada. A janela principal volta se estava aberta. No armado vindo da barra, Esc, Cancelar e Alt+F4 desarmam sem arquivo e não voltam à barra. Depois disso, o atalho do fluxo e os atalhos dos modos voltam a abrir uma seleção nova | Teste focado do cancelamento a partir da barra sem modo e do armado vindo dela + smoke dos três gestos |
| AC-select-then-choose-08 | CAP-select-then-choose-start, CAP-select-then-choose-print | Se a região não puder ser armada, ela continua marcada sobre a imagem congelada e a barra mostra o motivo em texto, sem anunciar sucesso e sem deixar arquivo ou item. Se o Iniciar falhar no armado, o painel mostra o motivo e a região continua armada, como hoje. Sem imagem congelada, a região ajustável funciona sobre a tela ao vivo e o status avisa que o print sai no momento de Copiar ou Salvar | Testes focados de cada falha + smoke de ao menos uma falha |
| AC-select-then-choose-09 | CAP-select-then-choose-hotkeys | Com a seleção aberta ou a região marcada, o atalho do fluxo, a janela do launcher (ao reabrir o app) e a bandeja trazem o overlay para a frente sem abrir outra seleção e mantêm a região. Com o armado ou uma gravação em curso, o atalho do fluxo traz a superfície ativa para a frente e não interrompe nada | Teste focado do roteamento por fase + smoke do atalho do fluxo durante um vídeo |
| AC-select-then-choose-10 | CAP-select-then-choose-entry, CAP-select-then-choose-hotkeys | `Ctrl+Shift+4`, o cartão "Capturar região" e a bandeja continuam com a barra Copiar / Salvar / Cancelar, sem 30 s nem Vídeo, e com essa barra aberta `Ctrl+Shift+5/6` só trazem o overlay para a frente, como hoje. Com o app ocioso, `Ctrl+Shift+5/6` continuam armando a região direto. Reabrir o app ocioso ainda mostra a janela do launcher com os três modos. Nas configurações, o campo do atalho do fluxo se chama "Selecionar e escolher", e a validação de atalhos repetidos continua valendo. Nenhum texto visível ao operador que descreve esse atalho o chama de "launcher": rótulo do campo, mensagem de conflito, estado vazio do editor e faixa de atalhos do preview do Play. A chave interna `launcher` da configuração não muda, para o valor salvo continuar valendo. O cartão "Capturar região" descreve a barra Copiar / Salvar em vez de "Arraste e siga direto para o editor.". No app nativo, todo texto que mostra uma tecla usa o valor configurado. A faixa do preview do Play continua mostrando os padrões · prova RULE-select-then-choose-04 | Testes focados de regressão dos atalhos e dos textos + smoke dos três atalhos dos modos, da tela de configurações e de um conflito de atalhos |

## Business Rules

| RULE | Enunciado | Tipo | Aplica-se a | Origem |
|---|---|---|---|---|
| RULE-select-then-choose-01 | Nenhuma captura, sequência ou vídeo acontece sem uma ação explícita. Marcar, ajustar e escolher 30 s ou Vídeo não criam arquivo nem item de histórico. Só Copiar ou Salvar concluídos e uma gravação começada pelo Iniciar criam. O Iniciar só conta como um toque novo depois de o painel armado aparecer | invariante | CAP-select-then-choose-chooser, CAP-select-then-choose-start | RULE-adjustable-selection-01, RULE-video-recording-15, D2 |
| RULE-select-then-choose-02 | Copiar e Salvar saem da imagem congelada no instante do atalho do fluxo, na região final ajustada. Só saem da tela ao vivo quando essa imagem não existe, com aviso em texto | invariante | CAP-select-then-choose-print | RULE-adjustable-selection-02 |
| RULE-select-then-choose-03 | Uma região marcada produz no máximo uma ação. Depois de armar não há troca de modo nem volta à barra | invariante | CAP-select-then-choose-chooser, CAP-select-then-choose-hotkeys | Evita PNG e gravação da mesma região por gestos concorrentes |
| RULE-select-then-choose-04 | 30 s e Vídeo aparecem na barra só na seleção aberta pelo atalho "Selecionar e escolher" | regra | CAP-select-then-choose-chooser | D3 |

## Decision Branches

| BR | Condição | Comportamento esperado | AC |
|---|---|---|---|
| BR-select-then-choose-01 | O atalho do fluxo é acionado com o app ocioso ou em revisão | Abre a seleção sem modo, sem a janela do launcher | AC-select-then-choose-01 |
| BR-select-then-choose-02 | A região marcada fica abaixo de 12 × 12 px | As quatro ações ficam desabilitadas com a mensagem de mínimo | AC-select-then-choose-02 |
| BR-select-then-choose-03 | `Ctrl+Shift+5` ou `Ctrl+Shift+6` é acionado com a região marcada sem modo | Arma aquele modo sobre a região ajustada | AC-select-then-choose-06 |
| BR-select-then-choose-04 | `Ctrl+Shift+4` é acionado com a região marcada sem modo | Traz o overlay para a frente e mantém a região, sem ação | AC-select-then-choose-06 |
| BR-select-then-choose-05 | A região não pode ser armada | A região continua marcada e a barra mostra o motivo | AC-select-then-choose-08 |
| BR-select-then-choose-06 | A imagem congelada não pôde ser obtida | A região ajustável usa a tela ao vivo, e o status avisa que o print sai no momento da ação | AC-select-then-choose-08 |
| BR-select-then-choose-07 | Esc, Cancelar ou Alt+F4 no armado vindo da barra | Desarma sem arquivo e não volta à barra | AC-select-then-choose-07 |
| BR-select-then-choose-08 | O atalho do fluxo é acionado com uma operação ativa | Traz a superfície ativa para a frente e não abre outra seleção | AC-select-then-choose-09 |
| BR-select-then-choose-09 | `Ctrl+Shift+5` ou `Ctrl+Shift+6` é acionado com a barra do print aberta (`Ctrl+Shift+4`, launcher ou bandeja) | Traz o overlay para a frente e mantém a região, sem armar | AC-select-then-choose-10 |
| BR-select-then-choose-10 | `Ctrl+Shift+4`, `Ctrl+Shift+5` ou `Ctrl+Shift+6` é acionado com a seleção do fluxo aberta e ainda sem região marcada | Traz o overlay para a frente, sem abrir outra seleção nem escolher | AC-select-then-choose-06 |

## Métricas de sucesso

- Um único atalho leva a qualquer um dos quatro resultados (copiar, salvar, sequência, vídeo) sem cancelar e selecionar de novo.
- Copiar e Salvar pelo fluxo dão o mesmo PNG da barra do `Ctrl+Shift+4` para a mesma região e o mesmo instante.
- Nenhuma sequência ou vídeo inclui a espera entre marcar, escolher e iniciar.
- `Ctrl+Shift+4/5/6` e o autocomplete das IDEs e do PowerShell continuam funcionando como antes.

## Prototype contract

- `status: none`
- `prototype: none`
- `manifest: none`
- `excluded historical references`:
  - `.aioson/briefings/aioson-capture/prototype.html` → dono `aioson-capture`, status `in_progress`;
  - `.aioson/context/done/adjustable-selection/briefings/prototype.html` → dono `adjustable-selection`, status `done`.
  Nenhum dos dois governa esta feature.
- Baseline visual: o comportamento atual do repositório. A barra da região ajustável (`src/region-adjust.ts::regionToolbarMarkup`, estilos em `src/styles/`) é a base da barra do fluxo. O painel armado (`src/armed-overlay.ts`) e a moldura nativa (`src-tauri/src/region_frame.rs`) não mudam. Os ícones e os rótulos de 30 s e Vídeo vêm do launcher (`src/quick-launcher.ts`).
- `identity: .aioson/context/identity.md` (`identity_status: project`).

## Identidade visual

A identidade do projeto governa esta feature com o pilar "invisível no fluxo, explícito no risco". A barra do fluxo é a barra da seleção ajustável com dois botões a mais. 30 s e Vídeo repetem os rótulos e os ícones do launcher para não haver um segundo vocabulário, e ficam depois de Salvar e antes do separador de Cancelar. Salvar continua sendo a ação primária da superfície ("uma ação primária inequívoca por superfície"), porque é a escolha sem custo e a mesma do Enter no print. O verde de acento marca a seleção, e o texto de status diz que nada começou. A paleta, a tipografia, as bordas, os controles de 32 px e o movimento seguem `identity.md`. Os antiobjetivos da identidade valem integralmente.

## Perguntas em aberto

Nenhuma bloqueante.

Uma dependência de entrega, não de especificação: o armado e a seleção congelada vêm de `video-recording` (D4/D5). Esse código já está commitado e é a base da `adjustable-selection`. O QA dele, porém, segue em FAIL só por falta de smoke de operador em 8 ACs, sem defeito reproduzido. O planejamento pode seguir. O QA desta feature registra se alguma dessas pendências afeta os ACs de 30 s e Vídeo.
