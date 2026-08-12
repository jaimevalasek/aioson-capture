---
slug: editor-annotation-toolset
status: in_progress
owner: dev
created_at: 2026-08-12
updated_at: 2026-08-12
classification: MICRO
risk: low
source: direct-user-request
---

# Simple Plan — Editor de frames completo no essencial

## Problema

O editor tem 5 ferramentas (`EDITOR_TOOLS`, `editor.ts:15`: redact, arrow, rectangle,
text, marker), cor fixa `#ff655f` para todas as formas (`editor.ts:141`), traço único,
undo sem redo (`editor.ts:922-939`) e nenhum recorte. Para "colar como contexto de LLM",
faltam as anotações essenciais de qualquer editor de screenshot.

## Scope

Expandir o editor mantendo o fluxo atual (anotações normalizadas em memória → render no
canvas → flatten PNG → `save_edited_asset`): elipse, linha, caneta livre, marca-texto,
cor e espessura configuráveis para formas, redo, e recorte (crop).

Princípio do produto: completo no essencial, sem complexidade ornamental
(`project.context.md`).

## Context selected

- `context:select` executado (2026-08-12); relevantes: `output-brevity`,
  `simple-plan-lane`, `design-docs/file-size.md`, `status-change-confirmation`
  (nenhum `confirm`/`prompt` nativo — qualquer confirmação usa o design system).
- Padrões existentes a seguir:
  - União `Annotation` com coords normalizadas 0..1 (`editor.ts:36-43`) — novas
    ferramentas entram como novos membros da união.
  - Swatches de cor e stepper de tamanho já prontos no inspetor
    (`TEXT_COLORS`/`editor.ts:45`, stepper `editor.ts:363-370`) — reutilizar para cor
    e espessura das formas.
  - Autosave com debounce 280 ms + `EditRevisionState` (`editor.ts:140,231`).
  - Contrato de persistência: PNG binário com header `x-aioson-asset-id`
    (`native-bridge.ts:227`), dims obrigatoriamente iguais ao asset
    (`commands.rs:743-773`, `editor.rs:65`).
- Governança de tamanho: `editor.ts` já tem 1347 linhas (> 500). Código novo vai para
  módulo novo `src/editor-tools.ts` (modelo + geometria + render das anotações);
  `editor.ts` mantém orquestração/DOM. Sem refactor amplo do existente.

## Implementation intelligence

- **Novas ferramentas (frontend puro, mesmo pipeline):**
  - `ellipse` — contorno oval (stroke), mesma math do rectangle com `ctx.ellipse`.
  - `line` — linha reta (arrow sem ponta).
  - `pen` — traço livre; lista de pontos normalizados, simplificação leve
    (distância mínima entre pontos) para não inflar a revisão.
  - `highlight` — retângulo translúcido multiply (marca-texto); não cobre o texto.
- **Cor e espessura:** `style: { color, strokeWidth }` nas anotações de forma
  (arrow/rectangle/ellipse/line/pen); swatches (mesma paleta de `TEXT_COLORS`) e
  stepper fino/médio/grosso no inspetor, visíveis quando a ferramenta ativa é forma.
  Redact continua preto sólido fixo (semântica de privacidade) e marker mantém numeração.
- **Redo:** pilha dupla — `#undo()` atual (`editor.ts:922`) passa a empilhar em redo;
  Ctrl+Y / Ctrl+Shift+Z reaplica; qualquer anotação nova limpa o redo. Botão ao lado
  do Undo na toolstrip (`editor.ts:328-332`).
- **Crop (último slice, único que toca Rust):**
  - Ferramenta `crop`: arraste define a região; aplicar comita — flatten do estado
    atual + recorte viram a nova base em memória; entrada composta na pilha de undo
    (bitmap pré-crop + anotações) permite desfazer.
  - Backend: `save_edited_asset` aceita headers `x-aioson-edit-width`/`-height`
    validados (`0 < novo ≤ original`), persiste com as novas dims e atualiza o asset
    via `state.update_current_asset` (width/height novos). Preview/histórico já leem
    do PNG salvo.
- **Fora do canvas nada muda:** copiar caminho/imagem, keep, retenção e histórico
  continuam operando sobre o PNG achatado.

## Done criteria

1. Elipse, linha, caneta e marca-texto desenham no arraste, participam de undo/redo e
   sobrevivem ao autosave (PNG salvo idêntico ao canvas).
2. Cor e espessura escolhidas valem para a próxima forma; swatch ativo visível.
3. Ctrl+Z / Ctrl+Y funcionam em qualquer sequência de anotações.
4. Crop reduz o PNG salvo e o asset reporta as novas dimensões; undo restaura a imagem
   pré-crop; revisão com dims inválidas é rejeitada pelo backend.
5. Ferramentas atuais (redact/arrow/rectangle/text/marker) permanecem intactas.

## Useful options considered

- **Include now:** ellipse, line, pen, highlight, cor+espessura de formas, redo, crop.
- **Defer:** zoom/pan do canvas; paleta livre (color picker); exportar outros formatos;
  stickers/emoji (ornamental).
- **Escalate:** blur/pixelate estético — o redact sólido é a única máscara garantida
  hoje (`editor.ts:348`: "O PNG salvo não mantém os pixels ocultos"); oferecer blur
  recuperável é decisão de produto/privacidade → @product se o usuário pedir.

## Out of scope

- Edição de vídeo/sequência (o produto extrai frames, não edita vídeo —
  `project.context.md`).
- Zoom, camadas, seleção/movimentação de anotações já desenhadas (hoje só texto
  selecionado tem ajuste; manter).

## Expected files

- `src/editor-tools.ts` — behavior (novo: modelo, geometria e render das anotações)
- `src/editor.ts` — behavior (toolstrip, inspetor, redo, crop, integração)
- `src/native-bridge.ts` — behavior (headers de dims no save)
- `src-tauri/src/commands.rs` — behavior (dims do crop em `save_edited_asset`)
- `src-tauri/src/editor.rs` — behavior (persist com novas dims)
- `src/editor.test.ts`, `src/styles/editor.css` — support
- Testes inline Rust nos próprios arquivos — support

Orçamento: 5 behavior / 7 paths — no teto do lane. O crop é o último slice; se algo
estourar, pausa e aprovação antes de ampliar.

## Verification

```bash
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

Smoke: capturar → usar cada ferramenta nova → Ctrl+Z/Ctrl+Y → crop → copiar imagem e
caminho → conferir PNG salvo (dims e pixels) e histórico.

## Ajustes pedidos pelo operador após o primeiro smoke (2026-08-12)

| # | Pedido | Solução |
|---|---|---|
| A1 | "ao invés de colocar o nome poderia colocar ícone com o nome dele como tooltip" | Toolbar iconográfica: SVGs inline por ferramenta, nome vira `title` + `aria-label`; o painel lateral continua mostrando o nome da ferramenta ativa. |
| A2 | "ter a opção de mover o objeto tipo texto ou objetos … uma seta para clicar e mover" | Ferramenta **Mover** (primeira da toolbar): hit-test por tipo (caixa, borda de retângulo/elipse, distância a segmento para seta/linha/caneta, raio do marcador, caixa do texto) e arrasto reposiciona o objeto inteiro, com clamp na imagem. Teclado: Enter pega o objeto sob o cursor acessível, setas movem, Enter solta. |
| A3 | "ao clicar Ctrl+C … a imagem ser salva antes de ser copiada" | Já era o comportamento: `#copyPath`/`#copyImage` fazem `flushPendingEdits()` antes de copiar; nenhuma mudança necessária. |
| A4 | "a tecla de atalho ali [launcher] está fixa no código … pode dar problema no usuário final" | `src/hotkeys.ts` novo com `formatHotkey` ("Ctrl+Shift+4" → "Ctrl Shift 4"). Launcher relê as configurações a cada abertura (blindagem contra evento perdido) e formata o acelerador salvo; a tela vazia do editor e a dica de primeiro uso do histórico passam a mostrar o atalho configurado (fallback neutro "o atalho de captura" antes da carga, nunca uma tecla fixa errada). A tela de preview do Play (`app.ts`, não nativa) mantém as teclas de fábrica: lá não existem atalhos globais. |

Movimentos são edição em-lugar (como mover texto já era): salvam via autosave e não
entram no undo — consistente com o comportamento anterior.

## Session state

Next step: smoke do operador nos ajustes A1/A2 (ícones + tooltip; mover cada tipo de
objeto). Slices 1-3 + A1/A2 implementados com verificação automatizada.

## Verificação executada (2026-08-12)

Após A1/A2 (2026-08-12): `npm test` → 102 passando (novos: hit-test da seta por
proximidade do traço; retângulo pega pela borda e não pelo interior; redact pelo
interior preenchido; objeto mais recente vence na sobreposição; translação prende o
delta na borda para linha e caneta); `npm run build` limpo. Sem mudanças Rust em
A1/A2 — cargo não foi re-executado.

Verificação dos slices 1-3:

- `npm test` → 97 passando (novos: construção de arraste com estilo por ferramenta;
  redact sem estilo; ferramentas de clique/caneta/recorte sem anotação de arraste;
  limiar de clique acidental em todas as formas; passo mínimo e clamp da caneta;
  conversão do marquee de recorte para pixels contidos no canvas; recusa de área
  mínima; estilo padrão preserva a cor histórica).
- `npm run build` (tsc strict + vite) → limpo.
- `cargo test` → todas as suítes passando (novos: header de dimensão ausente cai nas
  dims do asset; dimensão declarada precisa ser inteiro positivo).
- `cargo clippy --all-targets -- -D warnings` → limpo.
- Smoke visual pendente do operador.

## Notes

- **Governança de tamanho:** modelo + geometria + desenho migraram para
  `src/editor-tools.ts` (429 linhas); `editor.ts` re-exporta o contrato antigo
  (testes e superfícies continuam importando de `./editor`). `editor.ts` ficou com
  1483 linhas (+136 líquido — a fiação de UI das 5 ferramentas novas, undo/redo por
  operações e crop mora na classe; extrair mais quebraria os campos privados).
- **Undo/redo por operações** (`EditOp`): `add`/`delete` carregam a anotação;
  `crop` guarda o estado inteiro do lado oposto (base + anotações + dims), então
  desfazer um recorte devolve a captura original com anotações ainda editáveis.
  Corrigido de quebra o bug antigo: deletar um texto e dar Ctrl+Z antes removia
  outra anotação (o undo só sabia estourar a última).
- **Crop comita**: base + anotações achatadas viram a nova base em memória; edições
  em-lugar de texto (mover/estilo) continuam fora do undo, como antes.
- **Contrato de dims:** `save_edited_asset` aceita `x-aioson-edit-width/height`
  opcionais (ausentes = dims do asset; editor antigo continua válido); o
  `sanitize_flattened_png` já garante PNG == dims declaradas e limites de memória.
  As dims são lidas no instante do `toBlob` para nunca divergirem do PNG enviado.
- **Marca-texto** usa `multiply` + alpha 0.38: escurece como caneta marca-texto
  real sem perder legibilidade. **Redact segue fixo preto-opaco** (privacidade);
  blur/pixelate continua escalado para @product.
- Painel COR/TRAÇO reutiliza os padrões visuais `swatches`/`stepper` existentes;
  nenhum CSS novo foi necessário.
