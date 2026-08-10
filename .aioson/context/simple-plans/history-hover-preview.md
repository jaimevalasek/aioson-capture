---
slug: history-hover-preview
status: in_progress
lane: simple-plan
owner: dev
created_at: 2026-08-10
---

# Simple Plan — Preview no hover da lista de histórico

## Objetivo

Mostrar o preview da imagem ao passar o mouse (ou focar pelo teclado) sobre uma linha
do histórico, grande o suficiente para identificar o print sem precisar selecionar o
item e clicar em "Reabrir".

## Context selected

- `.aioson/rules/disk-first-artifacts.md`, `.aioson/rules/output-brevity.md` (must load)
- `.aioson/context/project.context.md`, `.aioson/context/project-pulse.md` (must load)
- Padrão existente no repositório: `src/review.ts` (`readSequenceFramePreview` → Blob →
  `URL.createObjectURL`, cache de URLs revogado no `unmount`) e
  `src-tauri/src/commands.rs::read_sequence_frame_preview`
  (`assets::validate_exact_png` → `editor::make_preview_png`).

## Implementation intelligence

- **Padrão do projeto a seguir:** preview binário via comando Tauri que devolve
  `tauri::ipc::Response` com PNG já reduzido por `editor::make_preview_png`; frontend
  converte em blob URL e revoga ao desmontar.
- **Alavancagem antes de código novo:** `editor::make_preview_png` já existe (crate
  `image` com feature `png`); `CatalogItem::primary_asset()` já escolhe o primeiro frame
  disponível; `assets::validate_exact_png` já garante que o path pertence ao ativo.
- **Por que um comando novo:** `read_asset_preview` exige `require_current_asset`, ou
  seja, só serve para a captura aberta no editor. O histórico precisa de leitura por
  `item_id` do catálogo.
- **Fronteira de dados:** o Rust continua dono da validação de path e do downscale
  (720×480); o frontend só faz cache/posicionamento.
- **Estrutura:** o overlay é atualizado por DOM direto (sem `#render()`) para não
  destruir o elemento sob o cursor; posição vem de uma função pura testável.

## Escopo

Paths esperados:

- `src-tauri/src/commands.rs` — `read_history_item_preview` (behavior)
- `src-tauri/src/shell.rs` — registro do comando (support)
- `src/native-bridge.ts` — `readHistoryItemPreview` (behavior)
- `src/history.ts` — hover/foco, cache, overlay, posicionamento (behavior)
- `src/styles/workspace.css` — `.history-preview` (behavior visual)
- `src/history.test.ts` — testes das funções puras (support)

## Useful options considered

- **Include now:** hover + foco por teclado; atraso curto antes de buscar o preview;
  cache LRU de blob URLs; fallback textual quando o PNG está ausente; legenda com
  título, tipo, dimensões e data.
- **Defer:** thumbnails persistidos em disco no catálogo; preview em grade
  (modo galeria) da lista.
- **Escalate:** qualquer mudança no ciclo de vida/retensão dos PNGs ou nova política de
  cache em disco (@architect).

## Done criteria

1. Passar o mouse sobre uma linha do histórico abre um painel flutuante com a imagem
   (≥ 360 px de largura útil) sem alterar a seleção nem reabrir o editor.
2. Focar a linha pelo teclado mostra o mesmo painel; sair/`Esc`/scroll o esconde.
3. Item sem PNG disponível mostra "Preview indisponível" no painel, sem erro global.
4. Blob URLs são revogadas ao desmontar a view e ao recarregar o histórico.

## Verificação

```bash
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

Smoke pela produção: abrir o app → Histórico → passar o mouse sobre uma linha →
preview aparece; mover para outra linha → preview troca; sair da lista → some.

## Verificação executada (2026-08-10)

- `npm test` → 38 testes, 8 arquivos, todos passando (4 novos em `src/history.test.ts`).
- `npm run build` → `tsc --noEmit` + bundle Vite sem erro.
- `cargo clippy --all-targets -- -D warnings` → limpo.
- `cargo fmt --check` → sem diferença nos arquivos tocados (`shell.rs:810` já divergia antes).
- `cargo test` → 48 testes passando, 1 ignorado, 0 falhas.
- App nativo subiu por `npm run tauri dev`; o smoke visual do hover fica com o operador.

## Nota de ambiente

`npm run tauri dev` entra em loop de rebuild porque o runtime do AIOSON grava em
`src-tauri/.aioson/runtime/**` e o watcher do Tauri observa `src-tauri/`. Não é efeito
desta mudança; um `.taurignore` com `.aioson/` resolveria, mas é decisão de build fora
deste plano.
