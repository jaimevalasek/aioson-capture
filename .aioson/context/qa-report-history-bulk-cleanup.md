---
feature: history-bulk-cleanup
verdict: fail
verified_at: 2026-08-10T03:55:00Z
production_entry: "src-tauri/target/debug/aioson-capture.exe (Vite 127.0.0.1:1420) → janela Editor → Histórico"
---

# QA — Limpeza em lote do histórico + preview no hover

## Verdito e achados bloqueantes

**FAIL — bloqueio único: o smoke de produção ainda não foi observado.**

Toda a evidência automatizável está verde e a fronteira real de arquivos/catálogo foi
exercitada de forma independente. O que falta não é código: é a observação do
comportamento na janela real, que exige um operador humano (o app é desktop nativo, sem
rota HTTP; `has_api: false` e a IPC do Tauri só é alcançável pelo webview).

O verdito vira PASS assim que o roteiro em "Smoke pendente" for confirmado, sem
mudança de código.

### Achados desta revisão (ambos corrigidos e reverificados)

| # | Severidade | Achado | Estado |
|---|---|---|---|
| Q1 | Medium | Com o cursor parado sobre uma linha, recarregar o histórico (`Verificar novamente`/`Tentar novamente`) descartava o cache de previews mas preservava `#hoveredId`. O painel repintava em "Carregando preview…" e nunca resolvia, porque só o timer de hover disparava a busca. Estado enganoso. | Corrigido em `src/history.ts:#paintPreview` — retoma a busca quando o painel entra em estado de carregamento sem load em voo. Reverificado: `npm test` verde, sem recursão (guardas `#previewLoading`, `#previewFailed` e `#hoverTimer`). |
| Q2 | Medium (cobertura) | D1 ("cópias permanentes intactas") não tinha nenhuma prova; a preservação era correta por construção (`purge_trashed` só percorre `frames`) mas sem regressão guardada. | Coberto em `src-tauri/tests/asset_lifecycle_contract.rs` — cópia permanente real em outro diretório sobrevive à purga. |

### Aceito sem ação

- Purgar um item aberto no editor deixa `current_asset` apontando para arquivo
  removido; a próxima ação do editor falha com "A captura não existe mais no local
  registrado". Degradação idêntica à da expiração por TTL, anterior a esta entrega.

## Tabela de critérios e evidência

Limitação de ferramenta registrada: `aioson ac:test-audit --strict` retornou
`BLOCKED — no acceptance criteria declared`, correto para lane Simple Plan/MICRO sem PRD.
As linhas abaixo usam as decisões D1–D4 e os done criteria dos planos em
`.aioson/context/simple-plans/`, e a verificação foi feita direto nos testes stack-native.

| CAP | AC | Result | Evidence |
|---|---|---|---|
| Esvaziar lixeira | D1 — apaga PNG temporário + entrada, preserva cópia permanente | PASS | `cargo test --test asset_lifecycle_contract`: `emptying_the_trash_deletes_only_trashed_pngs_including_kept_ones` remove os 2 PNGs na lixeira, mantém o item ativo em disco e a cópia permanente em outro diretório intacta |
| Esvaziar lixeira | D2 — item com Keep é apagado junto e o sidecar `.keep` some | PASS | mesmo teste: `atomic_file::marker_exists(kept_capture, "keep") == false` após a purga |
| Esvaziar lixeira | Arquivo bloqueado não some do catálogo | PASS | `a_locked_png_stays_in_the_trash_as_pending_instead_of_vanishing`: `pending_files == 1`, `deleted_items == 0`, item permanece com `pending_delete` e o PNG segue em disco |
| Esvaziar lixeira | Path não gerenciado nunca vira `remove_file` | PASS | `purge_trashed_with` só remove após `assets::validate_catalogued_capture_png` (path absoluto + `.png` + nome `capture-<uuid>`); leitura de `src-tauri/src/assets/lifecycle.rs:100-122` |
| Mover listados | D3 — alcance limitado ao filtro/busca ativos | PASS | `npm test` → `bulk cleanup > sends to the trash only what the active filter lists`; `#trashListed` usa `filterHistoryItems(#items, #query, #filter)` (`src/history.ts`) |
| Mover listados | Id expirado entre render e clique não aborta o lote | PASS | `set_history_items_trashed` ignora id ausente em vez de propagar erro (`src-tauri/src/commands.rs`) |
| Confirmação | D4 — modal com contagem, tom `danger` e aviso de irreversibilidade | PASS | `npm test` → `warns that emptying the trash is irreversible and spares permanent copies` (tom, contagem, menções a Keep/permanentes/desfazer) e `presents the trash move as reversible and singular-aware` |
| Confirmação | `Esc` fecha sem executar e sem sair da tela | PARCIAL | Ramo de `Escape` para `#confirm` precede o de voltar (`src/history.ts` keydown); comportamento em runtime pendente do smoke |
| Preview no hover | Painel abre no hover/foco, ancorado e dentro da janela | PARCIAL | `npm test` → 3 casos de `historyPreviewPosition` (âncora à direita, flip para a esquerda, clamp em primeira/última linha); renderização real pendente do smoke |
| Preview no hover | Item sem PNG informa indisponibilidade em vez de dimensão falsa | PASS | `npm test` → `reports a missing PNG instead of fake dimensions`; `historyPreviewFrame` espelha `CatalogItem::primary_asset` |
| Preview no hover | Preview de item do histórico não depende do ativo aberto | PASS | `read_history_item_preview` resolve pelo catálogo (`catalog::load` + `find`), não por `require_current_asset`; registro conferido em `src-tauri/src/shell.rs:415` |
| Relato ao usuário | Status reflete apagados/ausentes/em uso | PASS | `npm test` → `summarizes what the purge deleted, skipped and could not remove`: `2 itens apagados · 3 PNGs removidos · 1 arquivo já ausente.` |

## Comandos executados e resultados

- `npm test`: PASS — 42 testes, 8 arquivos, exit 0
- `npm run build` (`tsc --noEmit` + Vite): PASS — exit 0
- `cargo test --manifest-path src-tauri/Cargo.toml`: PASS — 50 testes, 0 falhas, 1 ignorado
- `cargo test --test asset_lifecycle_contract`: PASS — 9 testes (3 tocam a purga)
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: PASS após corrigir `redundant_locals` introduzido pelo teste desta revisão
- `cargo fmt --check`: sem diferença nos arquivos da entrega (`shell.rs:812` já divergia antes desta feature)
- Conferência de fiação IPC: os 40 nomes de comando de `src/native-bridge.ts` têm registro
  em `invoke_handler`, incluindo `set_history_items_trashed`, `empty_history_trash` e
  `read_history_item_preview` (`src-tauri/src/shell.rs:413-415`). Nenhum órfão nos dois sentidos.

## Smoke de produção

- **Entry:** `src-tauri/target/debug/aioson-capture.exe` rodando (PID 45028) com Vite em `http://127.0.0.1:1420` (HTTP 200); janela Editor → botão **Histórico**
- **Trigger:** pendente de operador (hover em linha; `Mover listados`; `Esvaziar lixeira` → confirmar)
- **Real boundary:** pendente — IPC `read_history_item_preview` / `set_history_items_trashed` / `empty_history_trash`
- **State change:** pendente — PNG removido do diretório temporário e entrada fora de `catalog-*.json`
- **Visible result:** pendente — painel de preview, linhas saindo da lista, mensagem de status com contagens

### Smoke pendente (roteiro exato)

1. Histórico → passar o mouse sobre uma linha → painel com a imagem aparece ao lado.
2. Mover o cursor para outra linha → o preview troca; sair da lista → some.
3. Filtrar por `Screenshots` → `Mover listados (N)` → modal com a contagem → confirmar →
   apenas os itens daquele filtro saem da lista.
4. Filtro `Lixeira` → `Esvaziar lixeira (N)` → modal em tom vermelho → confirmar →
   itens somem e a barra de status mostra as contagens; conferir no Explorer que os PNGs
   saíram do diretório temporário e que uma cópia permanente, se houver, continua lá.
5. Reabrir o modal e apertar `Esc` → fecha sem executar e permanece no Histórico.

## Vinculação de protótipo

`prototype_status: none` para estas lanes — nenhuma feature de protótipo owned cobre a
lista de histórico. Nenhuma referência histórica foi usada como autoridade; a verificação
comparou o código de produção atual, os planos em `.aioson/context/simple-plans/` e as
decisões D1–D4 registradas com o dono do produto em 2026-08-10.

## Controles de engenharia e recuperação

- **Exclusão destrutiva:** validação de path gerenciado antes de qualquer `remove_file`;
  falha de remoção é recuperável (item permanece, `pending_delete`, nova tentativa possível).
- **Recuperação exercitada:** `a_locked_png_stays_in_the_trash_as_pending_instead_of_vanishing`
  prova que uma falha de I/O não perde o registro do arquivo.
- **Confirmação obrigatória** antes das duas ações em lote; a destrutiva declara que não há desfazer.

## Regressão

Suíte completa dos dois lados executada (42 frontend + 50 Rust), incluindo os contratos de
catálogo, editor, sequência, clipboard, trust e Windows. Nenhuma regressão.
