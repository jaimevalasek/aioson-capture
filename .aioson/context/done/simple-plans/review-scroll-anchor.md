---
slug: review-scroll-anchor
status: done
lane: simple-plan
owner: dev
created_at: 2026-09-02
reason_for_simple_plan: "Correção de comportamento de repaint numa tela existente; nenhuma decisão de produto, contrato ou integração nova."
---

# Simple Plan — A revisão não volta ao topo ao marcar um frame

## Objetivo

Marcar (ou desmarcar) um frame na folha de contato mantém a rolagem e o foco onde
estavam.

## Problema observado pelo operador

Gravação de ~30 s gera a folha de contato; o operador rola até o fim, clica no
checkbox e a lista salta para o topo. Repetir isso frame a frame é o custo real.

## Causa

`SequenceReviewView.#render()` (`src/review.ts`) reescreve `this.#root.innerHTML`
inteiro a cada mudança de estado. O container rolável é
`.contact-sheet` (`src/styles/workspace.css:99` — `overflow: auto`): trocado o
nó, o `scrollTop` volta a `0` e o `document.activeElement` (o próprio checkbox)
deixa de existir. O `#handleChange` do checkbox chamava `#render()`, então cada
clique pagava o repaint completo.

O mesmo salto acontecia durante o carregamento dos previews: `#loadPreviews()`
repinta a tela a cada frame decodificado (até 30 repaints seguidos).

## Context selected

- `.aioson/rules/disk-first-artifacts.md`, `.aioson/rules/output-brevity.md`
  (must_load do `context:brief`)
- `.aioson/context/project.context.md` — comentários em pt-BR, identificadores em
  inglês técnico
- `.aioson/rules/simple-plan-lane.md` — orçamento da lane
- Padrão existente no projeto: funções puras exportadas + testes em ambiente
  `node` (`vite.config.ts` → `test.environment: "node"`); nenhum teste toca DOM

## Implementation intelligence

- **Padrão a seguir:** `src/viewer.ts` (`stepViewer`) — regra pura exportada,
  testada isoladamente, com a cola de DOM na tela que a usa. Reaproveitado aqui.
- **Alavanca do framework antes de código próprio:** nenhum framework de UI no
  projeto (DOM direto + template string). A alavanca disponível é o próprio DOM:
  `focus({ preventScroll: true })` e o clamp automático de `scrollTop`.
- **Duas frentes, não uma:**
  1. O caminho quente (marcar frame, selecionar tudo, limpar seleção) deixa de
     repintar: `#syncSelection()` reescreve só o que depende da seleção.
     Zero repaint = zero salto, e o foco nunca chega a ser perdido.
  2. Os repaints que continuam existindo (preview carregado, remover/restaurar,
     copiar, erro) passam a reancorar: `#captureAnchor()` antes do `innerHTML`,
     `#applyAnchor()` depois.
- **Fronteira de dados:** `selectionSummary()` vira a fonte única dos textos e
  estados derivados da seleção. O render inicial e a atualização pontual leem do
  mesmo lugar, então não existe caminho em que os dois divirjam.
- **Chave de rolagem:** `data-scroll-key` no elemento rolável em vez de seletor
  de classe — a âncora não fica presa ao nome da classe do CSS.
- **Chave de foco:** `data-action` + `data-frame-id` com separador `\0`, para
  que `toggle` + `frame-7` não colida com `toggle-frame` + `7`.
- **Ordem no render:** reancorar **antes** de `#syncPreviewDialog()`, para que o
  `showModal()` continue sendo quem toma o foco quando o visualizador está aberto.

## Escopo

| Path | Tipo |
|---|---|
| `src/repaint.ts` | behavior (novo) |
| `src/review.ts` | behavior |
| `src/repaint.test.ts` | support (novo) |
| `src/review.test.ts` | support |

2 arquivos de comportamento, 4 no total — dentro do orçamento da lane.

## Useful options considered

- **Include now:** âncora de rolagem + foco nos repaints restantes; atualização
  pontual da seleção; `selectionSummary` como fonte única.
- **Defer:** aplicar a mesma âncora ao histórico (`src/history.ts:394` repinta
  igual e tem lista rolável). Não foi relatado e o painel de preview de lá tem
  ciclo próprio; entra quando alguém sentir o salto.
- **Defer:** reancorar pelo card visível (âncora semântica) em vez de `scrollTop`
  numérico. Sem ganho aqui: `.frame-card__preview` tem `aspect-ratio: 16 / 9`
  fixo, então a altura do card não muda quando o preview chega e o offset
  numérico é exato.
- **Escalate:** nenhum.

## Done criteria

1. Marcar/desmarcar um frame no fim da lista não move a rolagem.
2. O checkbox marcado continua com o foco (Espaço marca o seguinte sem perder o
   lugar).
3. "Selecionar tudo" e "Limpar seleção" atualizam contadores, botões e prévia de
   paths sem repintar.
4. Repaints restantes (preview carregado, remover/restaurar, copiar) voltam para
   a mesma posição de rolagem.
5. Contadores, rótulo do botão copiar, título da saída e prévia de paths
   continuam idênticos ao que a tela mostrava antes.

## Verificação

```bash
npm test
npm run build
```

## Verificação executada (2026-09-02)

- `npm test` → 12 arquivos, 114 testes passando. Novos: 7 em `src/repaint.test.ts`
  (colisão de chave, ação ausente, clamp da rolagem) e 3 em `src/review.test.ts`
  (`selectionSummary` vazio/singular/plural, com os mesmos textos de antes).
- `npm run build` → `tsc --noEmit` limpo e bundle gerado.
- Smoke do operador na app real: pendente.
