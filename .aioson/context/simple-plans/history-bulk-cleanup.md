---
slug: history-bulk-cleanup
status: in_progress
lane: micro
owner: dev
created_at: 2026-08-10
supersedes_lane: simple-plan
reason_for_micro: "Exclusão destrutiva de arquivos locais exige decisão de produto explícita; a Simple Plan lane exclui deleção destrutiva."
---

# MICRO — Limpeza em lote do histórico

## Objetivo

Permitir esvaziar o histórico sem clicar item por item: mover os itens listados para a
lixeira e apagar definitivamente o que está na lixeira.

## Estado anterior (evidência do repositório)

- `set_history_item_trashed` só marca `trashed_at_ms`; nenhum PNG sai do disco.
- Arquivos só somem em `lifecycle::cleanup_expired`, quando o TTL expira e o ativo não
  está `kept`. Item com Keep na lixeira nunca expirava.
- Não existia nenhum caminho de exclusão definitiva sob controle do usuário.

## Decisões do dono do produto (2026-08-10)

| # | Decisão | Escolha |
|---|---|---|
| D1 | O que "Esvaziar a lixeira" apaga | PNG temporário + entrada do catálogo; cópias permanentes intactas |
| D2 | Itens com Keep na lixeira | Apagados junto: Keep protege contra expiração automática, não contra exclusão manual |
| D3 | Alcance de "Mover tudo para a lixeira" | Somente os itens listados (respeita busca e filtro ativos) |
| D4 | Confirmação da exclusão definitiva | Diálogo com contagem, sem desfazer |

## Implementation intelligence

- **Padrão a seguir:** `lifecycle::cleanup_expired_with` — `retain_mut` sobre os frames,
  falha de remoção vira `pending_delete`, item sem frames sai do catálogo. A purga da
  lixeira é a mesma mecânica com outro critério de seleção.
- **Segurança:** deletar só depois de `assets::validate_catalogued_capture_png`, que exige
  path absoluto, extensão `.png` e nome gerenciado `capture-<uuid>`. Catálogo corrompido
  nunca vira `remove_file` em path arbitrário.
- **Alavancagem:** `mutate_catalog` já carrega/persiste; `atomic_file::set_marker` já
  limpa o sidecar `.keep`.
- **Fronteira:** Rust decide o que pode ser apagado e reporta contagens; o frontend só
  confirma, exibe e reconcilia a lista.

## Escopo

- `src-tauri/src/assets/lifecycle.rs` — `purge_trashed{,_with}` + `PurgeReport` (behavior)
- `src-tauri/src/commands.rs` — `set_history_items_trashed`, `empty_history_trash` (behavior)
- `src-tauri/src/shell.rs` — registro (support)
- `src/models.ts`, `src/native-bridge.ts` — contrato (behavior)
- `src/history.ts` — ações em lote, diálogo de confirmação (behavior)
- `src/styles/workspace.css` — `.library-cleanup`, `.confirm-dialog` (behavior visual)
- `src/history.test.ts`, `src-tauri/tests/asset_lifecycle_contract.rs` — testes (support)

## Useful options considered

- **Include now:** confirmação com contagem para as duas ações; relatório de PNGs
  apagados/ausentes/em uso; arquivo em uso vira `pending_delete` e continua visível.
- **Defer:** "Restaurar tudo" a partir da lixeira; expurgo automático por idade da lixeira.
- **Escalate:** enviar para a Lixeira do Windows em vez de excluir direto (nova
  integração nativa) — @architect.

## Done criteria

1. Com filtro/busca ativos, "Mover listados para a lixeira" move exatamente os itens
   visíveis e nada além disso.
2. "Esvaziar lixeira" apaga os PNGs temporários dos itens na lixeira, inclusive com Keep,
   remove as entradas e preserva cópias permanentes.
3. Arquivo bloqueado por outro processo não some do catálogo: vira `pendingDelete` e é
   reportado na barra de status.
4. Ambas as ações pedem confirmação com a contagem; `Esc` fecha o diálogo sem executar
   e sem sair da tela.

## Verificação

```bash
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

## Achado do smoke do operador (2026-08-10)

Relato: "a limpeza da lixeira funcionou, mas não limpou a última gravação".

Evidência coletada direto do disco (`%LOCALAPPDATA%/com.aioson.capture`):

- entradas do catálogo apontando para arquivo inexistente: **0** — o catálogo salvo está
  consistente, nenhum item ficou sem imagem no estado persistido;
- **7 diretórios `sequence-*` vazios** — resto real da purga: os PNGs saíam, a pasta não;
- 32 PNGs órfãos (arquivo sem entrada), todos de 2026-08-09, anteriores a este recurso.

Correção: `remove_empty_sequence_dir` em `lifecycle.rs`, aplicada tanto em
`purge_trashed_with` quanto em `cleanup_expired_with` — a expiração por TTL deixava o
mesmo resto diariamente. Usa `fs::remove_dir` (só apaga diretório vazio) e exige o
prefixo `sequence-`, então o diretório de capturas e qualquer pasta do usuário ficam fora
de alcance. Coberto por `purging_a_sequence_also_removes_its_now_empty_folder`.

Pendente de nova evidência: não consegui reproduzir "item sem as imagens" no catálogo
atual. Se reaparecer, o dado que resolve é o snapshot do catálogo no momento.

## Verificação executada (2026-08-10)

- `npm test` → 42 passando (4 novos em `bulk cleanup`).
- `npm run build` → `tsc --noEmit` + bundle sem erro.
- `cargo test` → 50 passando, 1 ignorado, 0 falhas; novos:
  `emptying_the_trash_deletes_only_trashed_pngs_including_kept_ones` (apaga PNG de item
  na lixeira inclusive com Keep, limpa o sidecar `.keep`, preserva o item ativo) e
  `a_locked_png_stays_in_the_trash_as_pending_instead_of_vanishing`.
- `cargo clippy --all-targets -- -D warnings` → limpo; `cargo fmt --check` sem diferença
  nos arquivos tocados.
- App recompilado e rodando por `src-tauri/target/debug/aioson-capture.exe` com Vite na
  1420; smoke visual das duas ações fica com o operador.
