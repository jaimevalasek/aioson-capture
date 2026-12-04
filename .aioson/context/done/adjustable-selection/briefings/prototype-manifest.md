---
feature: adjustable-selection
status: approved
identity: .aioson/context/identity.md
references: declined
surface_mode: operate
design_skill: interface-design
approved_at: 2026-12-01T16:30:03.529Z
---

# Prototype manifest — Seleção ajustável antes de capturar

Mock only: refresh resets, no backend. O protótipo simula o monitor, a imagem congelada, o clipboard e o histórico em memória. Ele não prova a captura DXGI/GDI nem o clipboard real.

## Visual direction

- Register: Technical (Precision & Density, da identidade do projeto).
- Thesis: a seleção é o instrumento. Ela fica sobre a imagem congelada, ajustável ao pixel, e a decisão (Copiar ou Salvar) acontece colada nela, sem uma tela intermediária.
- Signature move: régua de pixels físicos. A etiqueta de tamanho mostra os pixels físicos do monitor (150 %) e acompanha cada arraste, alça e seta, com ticks no trilho da barra. É o mesmo "trilho de evidência" da identidade, aplicado à seleção.
- Composition signature: um monitor simulado domina a página; a seleção, as oito alças e a barra compacta ancorada nela são o único foco; o chrome do protótipo fica numa faixa fina fora do monitor.
- Anti-goals:
  - copiar o visual do Lightshot (só o mecanismo inspira, não a aparência);
  - dashboard com sidebar ou paredes de cards;
  - glows, gradientes e sombras decorativas (a identidade pede profundidade só por bordas);
  - uma barra de ferramentas de desenho no overlay (o editor já tem as ferramentas; decisão de corte do scout).
- Composition family: stage-dominant instrument (monitor simulado + overlay).
- Material family: bordas finas sobre grafite, sem sombras.
- Motion family: feedback de estado em 120 ms (opacity/transform), desligado com prefers-reduced-motion.

## Design system decision

- Choice: reuse.
- Authorizing words: a identidade do projeto já existe (`.aioson/context/identity.md`, gerada no refino da feature original); nenhuma identidade nova foi criada.
- Scope: projeto.
- Consolidation: não se aplica (reuso).

## Screen inventory

| Tela / estado | Rota | O que demonstra | Promessa |
|---|---|---|---|
| Desktop ocioso + histórico vazio | `#/` | Monitor simulado, atalho, histórico sem itens | PROM-01 |
| Seleção aberta (imagem congelada) | `#/selecionar` | Sombra, HUD, arraste para marcar | PROM-01 |
| Região marcada e ajustável | `#/ajustar` | 8 alças, mover, régua de pixels físicos, barra Copiar / Salvar / Cancelar | PROM-01, PROM-02, PROM-03, PROM-04, PROM-05 |
| Área protegida bloqueada | `#/protegida` | Janela protegida preta na imagem congelada e aviso na barra | PROM-06 |
| Região abaixo do mínimo | `#/erro` | Mensagem de 12 × 12 px, ações desabilitadas, região editável | PROM-02, PROM-03 |
| Clipboard recusou | `#/clipboard-erro` | Erro inline, região preservada, nenhum arquivo gravado | PROM-04 |
| Gravando PNG | `#/gravando` | Estado de carregamento do Salvar | PROM-05 |
| Copiado | `#/copiado` | Toast com o caminho, seleção fechada, item no histórico | PROM-04 |
| Salvo → editor | `#/salvo` | O editor de hoje abre com o recorte | PROM-05 |

Fora do protótipo: 30 s e Vídeo na barra (fase 2, F2), o editor em si (inalterado) e a captura real DXGI/GDI.

## Core interactions

`arrastar-para-marcar`
`soltar-nao-grava`
`mover-arrastando-interior`
`redimensionar-pelas-alcas`
`setas-movem-1px-shift-10px`
`ctrl-setas-redimensionam`
`enter-salva`
`duplo-clique-salva`
`ctrl-s-salva`
`ctrl-c-copia-imagem-e-caminho`
`copiar-fecha-e-cria-historico`
`salvar-abre-editor`
`esc-cancela-sem-arquivo`
`tab-troca-display-e-descarta`
`clique-fora-ignorado`
`regiao-minima-12px`
`aviso-area-protegida`
`erro-clipboard-preserva-regiao`

## Runtime matrix

- entry: #/
- primary: #/ajustar
- empty: #/
- loading: #/gravando
- error: #/erro
- success: #/copiado

Rotas extras para inspeção manual: `#/selecionar`, `#/protegida`, `#/clipboard-erro`, `#/salvo`. Permissão negada não se aplica: a captura é local e o fluxo não tem contas.

## Refinement budget

- Choice: default (o dono não pediu para parar o refino).
- Cycle: 1 de 1, consumido (inspeção → reparo → verificação final). Outro ciclo só com pedido explícito.

## Quality evidence

- verdict: pass
- evidence: .aioson/context/features/adjustable-selection/visual-evidence.json
- craft: 3/4
- runtime: measured
- routes: 6

Checks realmente executados:

- **Primeira medição** (`verify:artifact --kind=visual --runtime --screenshots`): precisão 57/100. Problemas encontrados:
  - texto oculto (`sr-only`) acusado como cortado;
  - contraste de 4,22:1 no contador do tour;
  - 24 espaçamentos fora da grade de 4 px;
  - Cascadia Mono não entregue;
  - alvos de toque menores que 44 px no celular.
- **Ciclo de reparo:**
  - o toggle do clipboard virou botão com `aria-pressed`, sem texto oculto;
  - contraste corrigido;
  - grade de 4 px aplicada;
  - Cascadia Mono entregue por `fonts.googleapis.com`, com a pilha de fallback mantida;
  - `@font-face` com `local()` para a Segoe UI Variable;
  - alvos de 44 px em `max-width: 560px` / `pointer: coarse`;
  - `color-mix()` para o hover e `text-wrap: balance`.
- **Medição final:** pass, precisão 93/100, craft 3/4 (operate), tells 0, `em_dash_prose` 0, contraste sem falhas, overflow 0.
- **Aviso residual justificado:** "management surface with no widget/KPI": a superfície é um instrumento de captura, não uma home de gestão, então a regra de widgets não se aplica.
- **Fonte:** a Segoe UI Variable é a face do Windows 11, que é o alvo do produto (identidade do projeto). Ela não existe como webfont. Fora do Windows vale a pilha `Segoe UI → system-ui`.
- **Walkthrough** (`aioson browser:run ... --prototype`, script em `.aioson/briefings/adjustable-selection/walkthrough.json`): PASS 36/36 nos passos que demonstram cada promessa.
  - PROM-01: tour, atalho, soltar sem gravar.
  - PROM-02: mover arrastando, setas.
  - PROM-03: alça SE, Ctrl+seta.
  - PROM-04: Ctrl+C, toast, histórico e fechamento.
  - PROM-05: Enter, editor e histórico.
  - PROM-06: aviso de área protegida.
  - Também verificados: arraste fora ignorado, Esc sem arquivo, Tab troca de display e descarta, região mínima com ações desabilitadas.
- **Tour de primeira abertura:** 5 passos ancorados em `data-aioson-tour`, cada um com a sua PROM, reabrível pelo botão `?`.
- **Marcador `data-aioson-primary`:** no monitor simulado, visível no primeiro viewport em desktop e mobile.
- **Microinteração da assinatura:** a régua de pixels físicos acompanha arraste, alças e setas, com um pulso de 120 ms ao soltar. A barra entra em 160 ms. As duas são desligadas por `prefers-reduced-motion`.
- **Inspeção visual:** capturas `primary-desktop` e `primary-mobile` abertas. No desktop a seleção, as alças, a régua e a barra aparecem como planejado. No mobile a barra de 44 px cobre parte do monitor reduzido. É uma limitação aceita: o produto é desktop e o mobile serve só para inspeção.
- **Walkthrough de primeiro contato** (subagente sem contexto, só pela árvore de acessibilidade): descreveu o produto como "marcar a região, ajustar e só depois decidir Copiar ou Salvar", o que confere com as promessas. Pontos levantados e corrigidos:
  - o estado vazio do histórico continuava visível com itens, um bug de `[hidden]` corrigido;
  - os controles de simulação se misturavam à interface (agora há a etiqueta "Simulação");
  - o aviso de área protegida não dizia o que fazer (agora diz);
  - a diferença entre Copiar e Salvar não estava clara (agora está na linha de status);
  - o termo "retenção" foi trocado por linguagem simples.
- **Limitações:**
  - mock only: o clipboard, a captura DXGI/GDI e o editor são simulados;
  - recarregar a página zera o estado;
  - o tour não aparece no snapshot inicial de acessibilidade porque abre depois de 200 ms; o walkthrough comprovou que ele abre.
