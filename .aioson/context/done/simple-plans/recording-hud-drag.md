---
slug: recording-hud-drag
status: done
lane: simple-plan
owner: dev
created_at: 2026-09-03
requested_by: owner
reason_for_simple_plan: "Afordância pequena sobre um componente existente (alça de arraste no HUD já entregue). Nenhuma capacidade, regra de negócio ou integração nova; nenhuma decisão de produto pendente além da que o dono já tomou."
---

# Simple Plan — Arrastar o HUD flutuante de gravação

## Objetivo

O operador arrasta a telinha flutuante de gravação para onde ela não atrapalha, e
os botões `Parar` e `Cancelar` continuam clicáveis.

## Pedido do dono (2026-09-03)

> "Esta telinha flutuante poderia ser possível poder arrastar ela para colocar em
> lugares mais estratégicos?"

## Intelligence de implementação (leia antes de codar)

- **A janela já está configurada para isso.** `shell.rs:693-706` cria a janela
  `recording` com `decorations(false)`, `always_on_top(true)`, `transparent(true)`
  e `resizable(false)` — exatamente o caso em que o Tauri espera arraste por
  região. **Alavanca do framework antes de código próprio:** usar
  `data-tauri-drag-region`; não escrever arraste com `pointermove` + `setPosition`.
- **A alça precisa ser um elemento próprio.** `video-overlay.ts:114-125` tem
  `.recording-hud__main` (relógio, disco, chips de áudio) e `.recording-actions`
  (`Cancelar`, `Parar`). Marcar a `<section>` inteira faz o `pointerdown` nos
  botões e nos chips de mudo virar arraste. A marcação vai num elemento dedicado,
  ou em `.recording-hud__main` **desde que os chips de áudio sejam excluídos** —
  eles são clicáveis (mudo por fonte, AC-video-recording-05).
- **Arrastar para dentro da região gravada é seguro.** `shell.rs:708-711` aplica
  `set_content_protected(true)` nas quatro janelas, e `commands.rs:528` ainda
  soma `exclude_chrome_from_capture`. O HUD não entra no vídeo em lugar nenhum da
  tela, então RULE-video-recording-07 continua valendo de graça e não é preciso
  restringir para onde o operador arrasta.
- **A posição inicial continua sendo automática.** `position_recording_hud`
  (`shell.rs:1387`) recentraliza o HUD sobre a região a cada gravação. Sem
  persistência, cada gravação nova volta ao lugar calculado — é o comportamento
  aceito nesta lane (ver *Defer*).
- **Os dois HUDs vivem na mesma janela.** `app.ts:68-94` (`mountRecordingSurface`)
  monta `mountRecordingHud` e `mountVideoHud` em containers irmãos e só troca a
  visibilidade. Uma alça no wrapper compartilhado serve os dois de uma vez e é
  menos código que duas alças; a de sequência ganha o mesmo benefício sem custo.
- **Detalhe emprestado (não governante):** `.aioson/rules/status-flow-drag-and-drop.md`
  trata de fluxo de status em quadro, não de janela, então não se aplica. Vale só
  o princípio de tornar a interação visível: alça com afordância aparente e
  `cursor: grab` / `grabbing`.

## Context selected

- `.aioson/rules/simple-plan-lane.md` — orçamento da lane
- `.aioson/rules/output-brevity.md`, `.aioson/rules/disk-first-artifacts.md`
- `.aioson/context/project.context.md` — comentários pt-BR, identificadores em inglês técnico
- `.aioson/context/prd-video-recording.md` — RULE-video-recording-07 e
  RULE-video-recording-08 (o HUD não ganha ornamento nem promete teto)
- `.aioson/context/identity.md` — instrumento de bancada: a alça é discreta, não
  um cabeçalho de janela

## Escopo

| Path | Tipo |
|---|---|
| `src/app.ts` **ou** `src/video-overlay.ts` | behavior |
| `src/styles/capture.css` | support |
| `src/video-overlay.test.ts` | support |

1 arquivo de comportamento, 3 no total — dentro do orçamento da lane.

## Useful options considered

- **Include now:** alça de arraste no wrapper compartilhado dos dois HUDs, com
  `data-tauri-drag-region`, afordância visível e cursor `grab`/`grabbing`.
- **Include now:** garantir por teste que nenhum elemento clicável (`[data-action]`
  e os chips de áudio) fica dentro da região de arraste.
- **Defer — lembrar a posição entre gravações:** exige entrada em settings e fazer
  `position_recording_hud` respeitar um deslocamento salvo em vez de sempre
  recentralizar. Passa a tocar `shell.rs`, `assets/mod.rs` e o contrato de
  settings — outra lane, com decisão do dono sobre "lembrar por monitor ou
  global".
- **Defer — reposicionar por teclado:** o equivalente acessível ao arraste. Não
  foi pedido e o HUD já é alcançável pelo atalho de vídeo, que é o gesto de parar
  mais confiável que existe (`shell.rs:504-512`).
- **Escalate:** nenhum.

## Done criteria

1. Arrastar pela alça move a janela do HUD, e ela fica onde foi solta até o fim
   da gravação.
2. `Parar` e `Cancelar` continuam respondendo ao clique depois de um arraste.
3. Os chips de áudio continuam alternando mudo por fonte (AC-video-recording-05
   intacto).
4. O HUD arrastado para cima da região gravada **não** aparece no `.mp4`
   (RULE-video-recording-07).
5. O HUD de sequência (`Gravar 30 s`) não regride: continua mostrando relógio,
   progresso e os dois gestos.
6. A gravação seguinte reposiciona o HUD pelo cálculo automático — comportamento
   documentado, não bug.

## Verificação

```bash
npm run test
npm run build
```

Smoke do operador: iniciar uma gravação de vídeo, arrastar o HUD para dentro da
região, clicar `Parar` pela alça nova, e conferir na reprodução que o HUD não
aparece no arquivo.

> Máquina com pouca memória: nunca `npm` e `cargo` ao mesmo tempo.

## Verificação executada (2026-09-03)

**Desvio do plano, deliberado.** O plano previa uma alça como elemento visível
próprio. A implementação usa `data-tauri-drag-region` nos elementos **não
interativos que já existem** (a `<section>`, o `__main`, o ponto, o relógio, o
contador/disco e a barra de progresso), com `cursor: grab`/`grabbing` como
afordância. Motivo: uma alça nova exigiria uma quinta coluna no grid de
`.recording-hud__main` numa janela fixa de 620×92, e um cabeçalho de janela é
exatamente o ornamento que RULE-video-recording-08 e a identidade do projeto
("instrumento de bancada") recusam. A superfície de arraste ficou **maior** que a
de uma alça, não menor.

**O invariante ficou coberto por teste, não por atenção.** O Tauri arrasta quando
o *alvo* do evento carrega o atributo, então nunca marcar um elemento clicável é
a regra inteira — e é o que quebraria em silêncio. `never turns a clickable
element into a drag handle` percorre as duas marcações e reprova qualquer tag de
arraste que contenha `data-action=`, `audio-chips` ou seja um `<button>`.

Para testar sem DOM (o projeto roda vitest em `environment: "node"`), a marcação
virou função pura exportada — `videoHudMarkup()` e `recordingHudMarkup()` —
seguindo o mesmo padrão de `selectionSummary`/`stepViewer`: regra pura testada
isolada, cola de DOM na tela que a usa.

**Os dois HUDs**, como a intelligence antecipou: eles dividem a janela
`recording` e o operador não sabe que são dois componentes.

- `npm run test` → 14 arquivos, **146 testes** (era 143). Três novos.
- `npm run build` → `tsc --noEmit` limpo e bundle gerado.
- **Smoke no DOM real do app rodando** (via CDP no WebView2, superfície
  `recording`): `data-tauri-drag-region` em **11 elementos**, **0** em `button`,
  **0** em `.audio-chips`, e `cursor: grab` computado no HUD. Prova que a
  marcação chega renderizada, não só na string.

**Pendente do dono:** o gesto de arrastar em si. A injeção de input sintético
está bloqueada nesta máquina pelo Kaspersky, então mover a janela de verdade,
clicar `Parar` depois do arraste e confirmar que o HUD arrastado não aparece no
`.mp4` são as três conferências que precisam de mãos.
