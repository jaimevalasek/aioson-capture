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

## Reabertura — 2026-12-08

Motivo: a `adjustable-selection` (fechada em 2026-12-02) entregou a região ajustável sobre a imagem congelada com a barra Copiar / Salvar / Cancelar. A decisão F2 daquela feature (`phased-screenshot-first`, aceita pelo dono) diz: "30 s e Vídeo continuam como hoje e entram na mesma barra numa fase 2, pela reabertura da `select-then-choose`". O painel "Região pronta" sobre a tela livre do PRD anterior foi substituído por essa barra.

| # | Decisão | Escolha | Por quê |
|---|---|---|---|
| D2 | O que acontece ao escolher 30 s ou Vídeo na barra | **Arma a região**: a imagem congelada some e entra o estado armado de hoje (tela livre, moldura verde, painel com Iniciar pelo botão, Enter ou o mesmo atalho) | Resposta do dono em 2026-12-08: "Arma a região (Recomendado)". A escolha agora acontece sobre a imagem congelada; armar devolve o tempo de preparar a tela antes do primeiro quadro (D4 de `video-recording`) e iguala `Ctrl+Shift+5/6`. Custo aceito: um gesto a mais antes de gravar |
| D3 | Quais seleções mostram 30 s e Vídeo na barra | **Só a aberta pelo atalho "Selecionar e escolher"** (`Ctrl+Shift+Space`). `Ctrl+Shift+4`, o cartão "Capturar região" do launcher e a bandeja continuam com Copiar e Salvar | Resposta do dono em 2026-12-08: "Só no Ctrl+Shift+Space (Recomendado)". Mantém a barra do print como foi aprovada e dá ao atalho do fluxo um papel próprio. Custo aceito: quem começou pelo `Ctrl+Shift+4` e mudou de ideia cancela e refaz |
