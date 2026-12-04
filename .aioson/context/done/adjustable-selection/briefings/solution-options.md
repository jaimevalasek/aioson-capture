---
slug: adjustable-selection
created_at: "2026-12-01"
recommended: option-b
---

# Solution options — Seleção ajustável antes de capturar

> Exploratório. Nenhuma opção está aprovada aqui; quem escolhe é o @product.

O mapa de experiência comum às três opções (entrada, marcar, corrigir, Copiar, Salvar, desistir, uso repetido e conteúdo protegido) está em `expansion-scout.md`.

O ponto em aberto é **onde vive a superfície pós-seleção** e como ela se junta à `select-then-choose`. Ajustar a seleção e usar Copiar e Salvar valem nas três opções.

## Option A — Barra só no screenshot (congelado)

- Formato: só o atalho de screenshot (`Ctrl+Shift+4`) ganha a seleção ajustável e a barra Copiar / Salvar / Cancelar sobre a imagem congelada. 30 s e Vídeo seguem armando a região com a tela livre, como hoje. A `select-then-choose` segue com o PRD atual.
- Superfície operacional:

| Object | Parent / owner | Required actions | Management surface | Empty / error states |
|---|---|---|---|---|
| Seleção ajustável | Overlay de captura (`capture`) | mover, redimensionar, copiar, salvar, cancelar | barra ancorada à seleção | região < 12 px; falha ao gravar o PNG; clipboard recusado; imagem congelada ausente |

- Valor médio, risco baixo, esforço baixo. A completude é parcial: deixa duas superfícies pós-seleção diferentes no app e contraria a D1.

## Option B — Seleção ajustável congelada como base comum (recomendada)

- Formato: todo atalho de seleção (screenshot, 30 s, vídeo e o "Selecionar e escolher" da `select-then-choose`) para numa seleção ajustável sobre a imagem congelada. A barra mostra as ações válidas para a entrada: Copiar e Salvar sempre, e 30 s e Vídeo quando a entrada permitir. Escolher 30 s ou Vídeo passa para o estado armado atual, com a tela livre, moldura e painel com Iniciar ou início direto. A `select-then-choose` é reaberta para trocar o seu painel "Região pronta" por esta barra.
- Superfície operacional:

| Object | Parent / owner | Required actions | Management surface | Empty / error states |
|---|---|---|---|---|
| Seleção ajustável | Overlay de captura | mover, redimensionar, trocar display (regra a definir) | alças e teclado | região mínima; display trocado durante o ajuste |
| Barra de ações | Seleção ajustável | Copiar, Salvar, [30 s, Vídeo], Cancelar | botões, teclas e tooltips | falha de gravação ou do clipboard com motivo em texto e a seleção preservada |
| Região armada | Estado armado existente (`armed-overlay`) | iniciar, cancelar | painel atual | falha ao iniciar volta para a barra |

- Valor alto, risco médio (o PRD aprovado da `select-then-choose` precisa ser reaberto), esforço médio. Completude alta e coerente com a D1.

## Option C — Ajuste na moldura ao vivo (tela livre)

- Formato: soltar o mouse já libera a tela, como o estado armado de hoje. A moldura na tela ao vivo ganha alças para mover e redimensionar e um painel com Copiar, Salvar, 30 s e Vídeo. O print sai da tela ao vivo no momento da ação, e não da imagem congelada.
- Superfície operacional:

| Object | Parent / owner | Required actions | Management surface | Empty / error states |
|---|---|---|---|---|
| Moldura ajustável | `region_frame.rs` (janela nativa fora da captura) | mover, redimensionar, agir | alças na moldura nativa e painel | conteúdo mudou antes da ação; moldura fora da captura |

- Valor médio, risco alto: perde o "o que viu é o que salvou" (RULE-video-recording-17) para menus e tooltips, e as alças viram uma janela nativa nova. Esforço alto. Completude média.

## Comparison

| Option | Value | Risk | Effort | Completeness | Recommended |
|---|---|---|---|---|---|
| A — só screenshot | médio | baixo | baixo | parcial | não |
| B — base comum congelada | alto | médio | médio | alta | **sim** |
| C — moldura ao vivo | médio | alto | alto | média | não |

## Recommendation

A **Option B** cumpre a D1 com uma única superfície pós-seleção. Ela mantém a imagem congelada que garante a fidelidade do print e reaproveita o estado armado existente para 30 s e Vídeo. O custo é reabrir o PRD aprovado da `select-then-choose`. Uma entrega em fases é viável: primeiro o screenshot com Copiar e Salvar, depois a convergência. O Product pode começar pela Option A como fase 1, desde que a Option B esteja registrada como destino.
