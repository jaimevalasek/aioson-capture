---
slug: adjustable-selection
created_at: "2026-12-01"
updated_at: "2026-12-01"
source_plans: ["conversational"]
---

# Briefing — Seleção ajustável antes de capturar

## Context

O dono usou o Lightshot por muito tempo e sente falta de partes dele no AIOSON Capture. Hoje o screenshot sai no instante em que o mouse é solto (`src/capture-overlay.ts::finishSelection` → `completeRegionCapture`). O PNG é cortado da imagem congelada do display (`src-tauri/src/commands.rs::materialize_region_capture`) e o editor abre em seguida. Se a seleção ficou torta, o operador precisa ajustar no editor ou refazer a captura.

Antes de soltar o mouse, o overlay atual só aceita o arraste e as setas, que movem a seleção, mais Enter para confirmar. Não há alças de redimensionamento, não há como mover a seleção com o mouse e não há ações diferentes de "salvar e abrir o editor". O editor já oferece "Copiar caminho" (Ctrl+C) e "Copiar imagem" (`src/editor.ts:269`, `src/editor.ts:356`). Ele também já tem as ferramentas de desenho do Lightshot: caneta, linha, seta, retângulo, elipse, marcador, destaque e texto, além de ocultar (`redact`) e recortar (`crop`) (`src/editor-tools.ts:4`). Em relação ao Lightshot, o que falta não são as ferramentas. É ajustar a seleção e agir sobre ela sem passar obrigatoriamente pelo editor.

A feature `select-then-choose` tem PRD aprovado (`.aioson/context/prd-select-then-choose.md`) e ainda não foi planejada nem implementada. No `workflow.state.json` o próximo passo dela é o `@planner`. Ela deixou fora de escopo "Mover ou redimensionar a região marcada". Pela decisão D1 desta sessão, esta feature é a base comum de seleção, e a `select-then-choose` será reaberta depois para usar a mesma barra.

O dono também relatou que uma área que o Windows bloqueou "para proteger a área da tela" foi capturada pelo Lightshot e não pelo AIOSON Capture.

## Problem

Quem captura uma região para colar numa LLM ou num chat raramente acerta a borda no primeiro arraste. Hoje um arraste impreciso vira, na hora, um PNG no histórico e no editor. Para corrigir, o operador recorta no editor ou cancela e seleciona de novo. Cada captura imprecisa custa um ciclo extra, e o histórico ganha PNGs descartáveis.

O fluxo também obriga a passar pelo editor. Quem só quer copiar a região para colar em outro lugar abre o editor e clica em copiar, quando poderia fazer tudo na própria seleção.

Há ainda uma lacuna de confiabilidade: em certas áreas que o Windows protege, o AIOSON Capture não entrega o conteúdo e o Lightshot entrega. O dono volta à ferramenta antiga justamente nesses casos.

## Proposed solution

Depois que o mouse é solto, a seleção não captura. Ela fica **ajustável** sobre a imagem congelada, ao estilo Lightshot, e uma **barra de ações** ancorada a ela decide o que acontece:

1. **Ajustar:** arrastar o interior move a seleção. Alças nos cantos e nas bordas redimensionam. O tamanho em pixels acompanha o ajuste. O teclado também move e redimensiona (as teclas exatas ficam para o Product).
2. **Copiar:** grava o PNG e põe no clipboard, ao mesmo tempo, a imagem e o caminho absoluto (decisão D2). O terminal da LLM cola o caminho e o navegador ou chat cola a imagem. Não abre o editor.
3. **Salvar (ícone de disquete):** faz o que o fluxo atual faz ao soltar o mouse. Grava o PNG e abre o editor, com histórico e retenção iguais aos de hoje.
4. **Cancelar / Esc:** fecha sem arquivo.
5. **Captura de áreas protegidas:** investigar por que o conteúdo protegido sai preto ou bloqueado e se um caminho de captura alternativo o entrega. A hipótese inicial está em `## Risks`.

Pela D1, a seleção ajustável é a base comum. A `select-then-choose` será reaberta depois para que a mesma barra ofereça 30 s e Vídeo ao lado de Copiar e Salvar. O formato dessa convergência está em `solution-options.md` (opções A–C). Nada ali está aprovado.

**Candidatos do scout (`expansion-scout.md`), ainda não aprovados:**

- *Recommended MVP:* Enter salva direto, preservando a velocidade de hoje (Q1). Ctrl+C copia e Ctrl+S salva. Ajuste fino pelo teclado (setas movem; um modificador redimensiona). Uma confirmação curta de "Copiado". Aviso em texto quando a região tiver conteúdo protegido que não puder ser capturado, em vez de um PNG preto silencioso.
- *Optional V1:* arrastar fora da seleção começa uma seleção nova (Q8).
- *V2:* encaixe automático em janelas ao passar o mouse.
- *Cut List:* ferramentas de desenho no overlay (o editor já tem; Salvar leva até ele), upload, compartilhamento, busca de imagem semelhante e impressão.

Decisões da revisão, rodada 1, aceitas pelo dono:
- F1: Enter e duplo clique dentro da seleção salvam (gravam o PNG e abrem o editor). Ctrl+C copia e Ctrl+S salva.
- F2: entrega em fases. Esta feature cobre o atalho de print com Copiar e Salvar. A select-then-choose fica pausada antes do planner e é reaberta depois para acrescentar 30 s e Vídeo à mesma barra.
- F3: Copiar grava o PNG, põe imagem e caminho no clipboard, cria o item no histórico com a retenção atual, mostra a confirmação Copiado e fecha a seleção.
- F5: clique ou arraste fora da seleção marcada não faz nada. Para refazer, Esc e o atalho de novo.
- F6: com a região marcada, o Tab troca de display e descarta a região. Setas movem 1 px, Shift+setas movem 10 px e um modificador redimensiona pela borda direita e inferior; a tecla final fica com o Product.

## Themes

1. **Seleção ajustável.** Mover e redimensionar a seleção sobre a imagem congelada, com alças, cursor coerente, tamanho em pixels, limite do display e o mínimo de 12 × 12 px (`MIN_SELECTION_EDGE`). Teclado para ajuste fino.
2. **Barra de ações na seleção.** Copiar, Salvar (disquete), Cancelar, com tooltip, tecla e posição que não cubra a região nem saia do display. Os atalhos estilo Lightshot (Ctrl+C, Ctrl+S, Enter, Esc) são candidatos.
3. **Copiar imagem + caminho.** Clipboard com mais de um formato (bitmap/PNG + texto) numa só ação, sem abrir o editor. O PNG vai para o histórico, com a retenção atual.
4. **Salvar = comportamento atual.** O fluxo `completeRegionCapture` → editor continua, agora disparado pelo disquete, e não mais pelo `pointerup`.
5. **Convergência com `select-then-choose`.** Uma superfície só para escolher a ação depois de marcar a região: Copiar, Salvar e depois 30 s e Vídeo.
6. **Captura de conteúdo protegido.** Diagnóstico e possível rota alternativa para áreas que o Windows bloqueia.
7. **Outras faltas do Lightshot.** O dono citou "algumas coisas" além destas. O editor já cobre as ferramentas de desenho, e o histórico já existe. Envio, busca e impressão ficam fora da missão local. O que sobra precisa ser nomeado pelo dono (Q7).
8. **Contratos de interação da superfície.** Os itens abaixo devem virar critérios de aceite observáveis, e não ficar só em prosa:
   - fidelidade de pixel físico em monitores com DPI diferente;
   - área de toque das alças;
   - fluxo completo só pelo teclado, com foco visível;
   - barra legível em seleções pequenas e encostadas na borda do display;
   - `prefers-reduced-motion`, já respeitado em `src/styles/capture.css:228`;
   - tooltips com o nome e o atalho de cada ação.

Decisão F8: o Product transforma cada contrato do tema 8 num critério de aceite observável.

## Risks

1. **Mudança de hábito.** Hoje soltar o mouse já entrega o PNG. Com a seleção ajustável, todo print exige um gesto a mais (Enter, disquete ou Ctrl+C). Quem quer velocidade pode sentir isso como regressão. Mitigação candidata: Enter ou duplo clique salva direto. A decisão é do Product.
2. **Conflito com o PRD aprovado de `select-then-choose`.** Aquele PRD exclui mover e redimensionar e define o painel "Região pronta" com a **tela livre**. A seleção ajustável acontece sobre a **tela congelada**. Se as duas forem implementadas sem convergir, o app terá duas superfícies pós-seleção diferentes. O planner da `select-then-choose` não deve avançar sem saber disso.
3. **Clipboard com imagem e texto juntos.** Alguns destinos preferem o texto quando os dois formatos estão presentes, e o chat colaria só o caminho. Outros preferem a imagem. O resultado depende do destino (terminal, Claude Code CLI, navegador, Slack, Word) e precisa de teste real.
4. **Conteúdo protegido talvez não seja contornável.** Janelas com `SetWindowDisplayAffinity` (`WDA_MONITOR` / `WDA_EXCLUDEFROMCAPTURE`) e vídeo com DRM de hardware costumam sair pretos em qualquer API. Contornar uma proteção intencional também pode não ser desejável. O que o Lightshot captura pode ser outro tipo de bloqueio.
5. **Fallback GDI parcial.** Evidência de código: `src-tauri/src/capture/windows_dxgi.rs::capture_region` só cai para o GDI (`BitBlt` + `CAPTUREBLT`) quando o quadro DXGI inteiro é preto (`frame_contains_desktop_pixels`). Uma janela protegida dentro de uma tela normal vira uma mancha preta que não dispara o fallback. A imagem congelada (`shell.rs::capture_backdrop`) usa o mesmo caminho. Hipótese: o Lightshot usa GDI e por isso entrega o conteúdo. Não verificada.
6. **Imagem congelada ausente.** Sem imagem congelada (BR-video-recording-22), a seleção é feita sobre a tela ao vivo. Ajustar a seleção leva mais tempo, e o conteúdo pode mudar entre selecionar e salvar.
7. **DPI e multi-monitor.** O ajuste precisa manter o mapeamento CSS → pixel físico (`cssToPhysicalScale`). Trocar de display com Tab durante o ajuste precisa de uma regra definida.

Decisão F4: tentar o GDI só na área preta da região. Se nenhum caminho entregar pixels, avisar em texto que o conteúdo é protegido pelo Windows, nunca entregar um PNG preto silencioso. Reproduzir com o caso real antes de fechar o critério.
Decisão F7: o Product registra o resultado esperado por destino (PowerShell, Windows Terminal, Claude Code CLI, chat web, Slack). O editor mantém Copiar caminho e Copiar imagem separados como alternativa.

## Identified gaps

- **Autoridade visual:** existe uma identidade de projeto em rascunho (`.aioson/context/identity.md`, `source: intent-first`), mas não há protótipo para a seleção ajustável e a sua barra. O `@refiner` é dono do protótipo antes do Product. Rota: protótipo derivado da identidade existente, com a mira, a seleção e a barra compacta como conceitos do domínio.

- As teclas de ajuste fino (mover × redimensionar) e se as setas atuais mudam de significado.
- Se Enter salva (abre o editor) ou copia, e se existe um atalho de "um gesto só" para manter a velocidade de hoje.
- Se Copiar fecha a seleção ou a mantém aberta para outra ação.
- Se Copiar também mostra uma confirmação (toast) e onde.
- Posição e orientação da barra quando a seleção encosta nas bordas do display.
- Se a seleção pode ser redesenhada clicando fora dela, como no Lightshot, ou se o clique fora é ignorado.
- O app ou site exato em que a captura protegida falhou e o que apareceu: preto, mensagem do Windows ou nada.
- Quais outras "coisas que sinto falta" do Lightshot o dono quer neste ciclo.

## Sources

### Source Inventory

| Source | Path | Type | Role | Fingerprint | Usage | Purpose |
|---|---|---|---|---|---|---|
| SRC-research-lightshot | researchs/lightshot-capture-ux/summary.md | research | supporting | sha256:6a63d152eb66fb10ef008ec7fc3f32ea00b9f259b3f9ec3aff98e5b0858ed956 | consulted | O que o Lightshot oferece após a seleção (páginas e trechos consultados) |

A fonte primária é conversacional: o pedido do dono e as respostas D1–D3 de 2026-12-01, citados abaixo como `conversational:owner-request-2026-12-01`. Nenhum pacote em `plans/` foi usado. `aioson briefing:sources` só listou `plans/plano.md`, a fonte da feature original, que não foi carregado.

### Evidência do repositório (consultada, fora do inventário de fontes)

- `.aioson/context/prd-select-then-choose.md`: a feature vizinha aprovada e o seu fora de escopo ("Mover ou redimensionar a região marcada").
- `src/capture-overlay.ts`: a seleção atual, a captura no `pointerup`, as setas e o Enter.
- `src-tauri/src/commands.rs` (`complete_region_capture`, `materialize_region_capture`): o PNG cortado da imagem congelada e a abertura do editor.
- `src-tauri/src/capture/windows_dxgi.rs` e `src-tauri/src/shell.rs::capture_backdrop`: o caminho DXGI → GDI e a hipótese da área protegida.
- `src/editor.ts` (linhas 269 e 356): Copiar caminho e Copiar imagem, que já existem.
- `src/editor-tools.ts:4`: as ferramentas de anotação que o editor já tem.
- `.aioson/context/identity.md`: a identidade visual do projeto, em rascunho.

### Source Promise Map

| PROM | Source | Locator | Approved intent | State |
|---|---|---|---|---|
| PROM-adjustable-selection-01 | conversational:owner-request-2026-12-01 | pedido, "não tirasse o print de imediato" | Soltar o mouse não captura; a seleção continua aberta esperando a ação | required |
| PROM-adjustable-selection-02 | conversational:owner-request-2026-12-01 | pedido, "desse para mover a seleção" | Mover a seleção depois de marcada | required |
| PROM-adjustable-selection-03 | conversational:owner-request-2026-12-01 | pedido, "alterar o tamanho também" | Redimensionar a seleção depois de marcada | required |
| PROM-adjustable-selection-04 | conversational:owner-request-2026-12-01 | pedido, "ter a opção copiar"; resposta D2 | Ação Copiar na seleção; põe imagem + caminho no clipboard | required |
| PROM-adjustable-selection-05 | conversational:owner-request-2026-12-01 | pedido, "ícone disquete salvar ... tirar o shot como é hoje" | Ação Salvar (disquete) reproduz o fluxo atual: PNG → editor | required |
| PROM-adjustable-selection-06 | conversational:owner-request-2026-12-01 | pedido, "parte que o windows não deixou capturar ele conseguiu"; resposta D3 | Capturar áreas que hoje saem bloqueadas pelo Windows, se for viável e legítimo; a viabilidade depende de Q3 e Q4 | required |
| PROM-adjustable-selection-07 | conversational:owner-request-2026-12-01; SRC-research-lightshot | pedido, "se inspirar nele", "sinto falta de algumas coisas" | Outras funções do Lightshot (anotação na seleção, histórico, envio); o dono ainda precisa dizer quais (Q7) | deferred |
| PROM-adjustable-selection-08 | conversational:owner-request-2026-12-01 | resposta D1 | A seleção ajustável é a base comum; a `select-then-choose` é reaberta para usar a mesma barra | required |

### Decisões do dono (2026-12-01)

| # | Decisão | Escolha |
|---|---|---|
| D1 | Relação com `select-then-choose` | Feature nova, com a seleção ajustável como base comum. A `select-then-choose` será reaberta depois para usar a mesma barra (Copiar, Salvar, 30 s, Vídeo) |
| D2 | O que Copiar põe no clipboard | Imagem e caminho juntos |
| D3 | Tipo de falha relatada | "O windows bloqueou o print para proteger a área da tela" |

## Open questions

1. **[decision-required]** Enter (ou duplo clique na seleção) deve salvar direto, para preservar a velocidade de hoje? Ou todo print passa obrigatoriamente pela barra?
2. **[decision-required]** Como a convergência com a `select-then-choose` acontece: a barra mostra 30 s e Vídeo desde já, ou só depois de reabrir aquele PRD? Veja as opções A–C em `solution-options.md`. O `@planner` da `select-then-choose` deve esperar esta feature?
3. **[testable]** Qual app ou site foi bloqueado, e o que apareceu (área preta, aviso do Windows, nada)? Com esse caso, comparar a captura DXGI, a GDI (`BitBlt` + `CAPTUREBLT`) e o Lightshot no mesmo conteúdo.
4. **[research-able]** Quais proteções do Windows podem ser legitimamente contornadas por um app de captura (affinity × DRM × secure desktop)? Onde o produto deve parar e só avisar "conteúdo protegido"?
5. **[testable]** Com imagem e caminho juntos no clipboard, o que cada destino-alvo cola: PowerShell / Windows Terminal, Claude Code CLI, navegador (chat web), Slack, editor de texto?
6. **[decision-required]** Copiar encerra a seleção (como o Lightshot) ou a mantém aberta para uma segunda ação?
7. **[decision-required]** Que outras coisas do Lightshot fazem falta neste ciclo, além de ajustar + Copiar + Salvar? O editor já tem as ferramentas de desenho do Lightshot, e o scout propõe não duplicá-las no overlay. Se havia outra falta específica, ela precisa ser nomeada. Padrão sugerido: nenhuma outra neste ciclo.
8. **[decision-required]** Clicar e arrastar fora da seleção atual desenha uma seleção nova, como no Lightshot, ou é ignorado?
9. **[out-of-scope]** Upload para servidor e link público, como o prnt.sc. O produto é local e sem serviços externos (`project.context.md`).

Resolvidas na rodada 1: Q1 (Enter salva), Q2 (entrega em fases), Q6 (Copiar fecha e entra no histórico) e Q8 (clique fora é ignorado). Q7 fechada: nenhuma outra função do Lightshot neste ciclo.
Seguem abertas: Q3 (o app ou site bloqueado ainda não foi informado), Q4 e Q5.

## Additional files

- `.aioson/briefings/adjustable-selection/solution-options.md`: formatos da superfície pós-seleção e da convergência com a `select-then-choose`.
- `.aioson/briefings/adjustable-selection/expansion-scout.md`: mapa de possibilidades e de experiência, com os buckets (Core, MVP recomendado, V2, Cut List).
