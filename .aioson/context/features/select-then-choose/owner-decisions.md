# select-then-choose — pedido e decisões do dono

## Pedido original — SRC-owner-request (2026-09-26)

> "poderia analisar ideias novas (Ctrl+Space para selecionar e depois escolher print, 30 s ou vídeo"

## Decisões do dono (não reabrir)

| # | Decisão | Escolha | Por quê |
|---|---|---|---|
| D1 | Atalho do fluxo | **Ctrl+Shift+Space**: o atalho atual do launcher passa a abrir a seleção sem modo e a escolha vem depois. `Ctrl+Space` não é o padrão | Resposta do dono em 2026-09-26: "Ctrl+Shift+Space (Recomendado)". Como atalho global, `Ctrl+Space` seria consumido no Windows inteiro enquanto o app roda, e o app abre com o sistema. Isso tiraria do usuário o autocomplete do VS Code, Visual Studio e JetBrains, o MenuComplete do PowerShell (PSReadLine) e a troca de IME. O atalho continua configurável |

## Evidência de repositório levantada pelo @product

- `src-tauri/src/shell.rs:641`: o atalho `launcher` (padrão `Ctrl+Shift+Space`, `src-tauri/src/assets/mod.rs:96`) chama `show_launcher(app, "screenshot")`, que pede o modo **antes** da seleção (`src/quick-launcher.ts`, teclas Alt+1/2/3).
- `src-tauri/src/shell.rs::begin_selection` congela a imagem do monitor antes de qualquer troca de foco (D5 de `video-recording`). O screenshot sai dessa imagem (`src/capture-overlay.ts::finishSelection`).
- `src/armed-overlay.ts` + `commands.rs::arm_recording` já mantêm uma região marcada com a tela livre até um gesto de início (D4 de `video-recording`), mas só para um modo definido antes da seleção.
- `src-tauri/src/shell.rs::show_launcher` já traz a operação ativa para a frente quando há seleção, região armada ou gravação.

## Dependência

Esta feature se apoia no código de D4/D5 da `video-recording`, que está em QA (8 ACs aguardando smoke do operador) e ainda não foi commitado. A implementação entra depois do fechamento da `video-recording`.
