---
last_updated: 2026-08-10
active_feature: subscriber-gate-autostart
next_step: "Smoke de produção das Fases 1 e 3; depois Fase 2, que depende de GET /api/product-entitlements/capture em c:/dev/aioson-com"
status: in_progress
---

# Dev State

**Feature:** subscriber-gate-autostart
**Status:** in_progress (Fases 1 e 3 implementadas; Fase 2 bloqueada por dependência externa; smoke interativo pendente)
**Next step:** Smoke de produção das Fases 1 e 3; depois Fase 2, que depende de `GET /api/product-entitlements/capture` em `c:/dev/aioson-com`

## Context package

1. project.context.md
2. prd-subscriber-gate-autostart.md
3. implementation-plan-subscriber-gate-autostart.md

## Fase 1 — CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN

**Criados**

- `src-tauri/src/account/mod.rs` — estado da sessão (sem sessão / conectada / revogada), fachada dos comandos, evento `account-changed`
- `src-tauri/src/account/api.rs` — cliente HTTPS (`POST /api/auth/token`, `GET /api/app-auth/me`), mapeamento de erro, allowlist de URL externa
- `src-tauri/src/account/store.rs` — credencial protegida por DPAPI, escrita atômica, leitura tolerante
- `src/account.ts`, `src/account.test.ts`, `src/styles/account.css`

**Modificados**

- `src-tauri/Cargo.toml` (reqwest 0.13 `rustls-no-provider` + rustls/ring + base64 + `Win32_Security_Cryptography`)
- `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/shell.rs`
- `src-tauri/tests/trust_contract.rs` (boundary de rede emendado pelo PRD; ver desvio abaixo)
- `src/models.ts`, `src/native-bridge.ts`, `src/main.ts`, `src/workspace.ts`, `src/editor.ts`, `src/history.ts`, `src/review.ts`, `src/editor.test.ts`

**Verificação**

- `cargo test --manifest-path src-tauri/Cargo.toml` — 70 testes verdes em 9 de 10 alvos
- `corepack pnpm test` — 51 testes, 9 arquivos
- `corepack pnpm build` — tsc `--noEmit` + vite sem erro
- `cargo build --manifest-path src-tauri/Cargo.toml` — binário de produção linka

**Bloqueios / desvios registrados**

- `--test editor_contract` não executa nesta máquina: o Kaspersky bloqueia o binário recém-linkado (os error 5/32), reproduzido também em `--target-dir` limpo. Nenhum caminho que ele cobre (`editor::*`, `atomic_file::write_new_png`) foi tocado nesta fase. Resolver com exclusão do diretório `target/` no antivírus.
- `trust_contract::direct_dependencies_do_not_include_a_network_or_telemetry_client` proibia qualquer cliente de rede. O PRD emenda esse boundary em escopo estreito, então o teste foi reescrito (não removido) para o contrato novo: um único cliente HTTP, declarado só em `src/account`, sem telemetria, sem segundo stack e sem OpenSSL/native-tls. Acrescentado um teste de CSP para AC-SIGNIN-04.
- Provedor criptográfico: `reqwest` com `rustls-no-provider` + `ring` em vez do padrão `aws-lc-rs`, que exige CMake e NASM instalados. Decisão registrada em comentário no `Cargo.toml`.
- `open_aioson_url` foi antecipado para a Fase 1 (o plano o previa na Fase 2) porque AC-SIGNIN-02 exige oferecer a abertura do aioson.com no erro de conta inativa. A allowlist de origem já cobre o `/pricing` da Fase 2.

## Fase 3 — CAP-BOOT, CAP-CONTROL, CAP-TRAY

**Criados**

- `src-tauri/src/autostart.rs` — argumento `--autostart`, estado lido do registro, registro na primeira execução, normalização do comando gravado
- `src-tauri/nsis/hooks.nsh` — `NSIS_HOOK_PREUNINSTALL` apaga o valor `Aioson Capture` em `Run` e em `StartupApproved\Run`

**Modificados**

- `src-tauri/Cargo.toml` (`tauri-plugin-autostart` 2.5.1 + feature `Win32_System_Registry`)
- `src-tauri/src/lib.rs`, `src-tauri/src/settings.rs` (marcador de primeira execução, sem tocar em `SETTINGS_VERSION`)
- `src-tauri/src/shell.rs` (plugin, tray por estado, `on_tray_icon_event`, janela suprimida no autostart)
- `src-tauri/src/commands.rs`, `src-tauri/tauri.conf.json`
- `src/models.ts`, `src/native-bridge.ts`, `src/history.ts`, `src/history.test.ts`, `src/styles/workspace.css`

**Verificação**

- `cargo test --manifest-path src-tauri/Cargo.toml` — 82 testes verdes, 10 de 10 alvos (o `editor_contract` voltou a rodar: era falso positivo por reputação de arquivo do Kaspersky, o binário relinkado passou)
- `corepack pnpm test` — 54 testes
- `corepack pnpm build` e `cargo build` limpos, sem avisos

**Bloqueios / desvios registrados**

- `AC-TRAY-02` (itens de captura indisponíveis sem direito) fica para a Fase 2: desabilitar o menu enquanto `begin_selection` ainda não tem gate deixaria o atalho global capturando — um meio-gate que mente. `AC-TRAY-01` (tooltip por estado) e `AC-TRAY-03` (clique abre a janela) estão entregues.
- Registro automático de autostart só em build de release. Em debug o `current_exe()` aponta para `target/debug` e usaria o mesmo nome de valor do app instalado, sobrescrevendo a entrada real; apagar `target/` deixaria a entrada órfã que AC-BOOT-02 proíbe. O toggle continua funcionando em debug.
- `auto-launch` grava o comando sem aspas. Com o caminho padrão do instalador (`...\Aioson Capture\...`) o Windows testa cada prefixo separado por espaço antes de acertar o executável, o que é uma superfície de sequestro em diretório gravável. Depois de cada `enable()` o app reescreve o valor com o executável entre aspas (`autostart::quoted_run_command`).
- `src-tauri/src/autostart.rs` é um módulo novo que o plano não listava (ele previa os comandos em `commands.rs` e o marcador em `settings.rs`, ambos mantidos). O mecanismo ficou fora de `shell.rs`, que já passa de mil linhas.

## Ajustes pedidos no smoke do operador (fora do plano da feature)

Feedback direto do dono após validar Fases 1 e 3 em `tauri dev`. Escopo de UI,
não vinculado ao gate de assinatura.

**Criados**

- `src/chrome.ts`, `src/chrome.test.ts`, `src/styles/chrome.css` — barra de título do app
- `src/viewer.ts`, `src/viewer.test.ts`, `src/styles/viewer.css` — visualizador do histórico

**Modificados**

- `src-tauri/src/shell.rs` (`decorations(false)` na janela editor, 6 comandos novos registrados)
- `src-tauri/src/commands.rs` (`window_minimize`/`toggle_maximize`/`is_maximized`/`close`/`start_drag`, `read_history_frame_image`, `viewer_preview_bounds` + 3 testes)
- `src/editor.ts`, `src/review.ts`, `src/history.ts`, `src/account.ts` (barra nas 4 telas)
- `src/native-bridge.ts`, `src/main.ts`, `src/account.test.ts`
- `src/styles/shell.css`, `workspace.css`, `account.css`, `editor.css`

**Decisões**

- Barra de título própria escolhida pelo dono ciente do custo: o **Snap Layouts do Windows 11** vive no botão maximizar nativo e não sobrevive a `decorations(false)`. Arrastar e o Aero Snap continuam, porque `window_start_drag` devolve o arrasto ao Windows.
- Controles de janela por comandos próprios em vez de `@tauri-apps/api/window`: mantém o padrão do projeto (tudo via `commands.rs` + `native-bridge.ts`) e não exige mexer em `capabilities/default.json`.
- "Nova captura" e "Gravar 30 s" saíram da topbar do editor para a barra. Além de nunca mais sumirem, isso remove a regra de `shell.css` que os escondia abaixo de 560 px.
- `read_history_frame_image` reduz a caixa ao tamanho gravado no catálogo: `make_preview_png` amplia para caber, e um recorte pequeno viraria um PNG borrado e mais pesado que o original.
- Carrossel navega o baralho da **lista filtrada**, um slide por frame utilizável, sem volta circular.

**Defeito encontrado e corrigido (ferramenta de texto)**

`.tool-options label { display: grid }` é regra de autor e vence `[hidden]` da folha do
navegador, então o campo "Texto da anotação" ficava visível em **todas** as ferramentas,
já preenchido com "Observação". Digitar nele e clicar na imagem com Redact ativo (o padrão)
desenhava uma tarja e descartava o texto. O projeto já usa a regra companheira em
`.editor-canvas[hidden]`, `.editor-stage__empty[hidden]`, `.history-preview[hidden]` e
`.button[hidden]` — faltava só nesta. Corrigido com `.tool-options label[hidden]`, mais
`placeholder` no lugar do valor fixo e foco automático ao escolher a ferramenta Texto.

**Verificação**

- `cargo test` — 85 testes, todos os alvos verdes (1 sonda dxgi ignorada, como antes)
- `corepack pnpm test` — 71 testes, 11 arquivos
- `corepack pnpm build` e `cargo check --all-targets` limpos, zero avisos

**Segunda rodada de smoke — dois defeitos**

1. *Botão Parar piscando e engolindo o clique.* `recording-overlay.ts` refazia
   `root.innerHTML` inteiro a cada tique de 250 ms do relógio. O botão era destruído e
   recriado quatro vezes por segundo: além do piscar, um repaint entre o `mousedown` e o
   `mouseup` apaga o nó que o usuário apertou e o `click` nunca chega a ser disparado —
   clique perdido, gravação não para. Reescrito para montar a estrutura uma vez e o tique
   só trocar texto e atributo; listeners ligados uma única vez. De quebra, o erro vindo de
   `stop`/`cancel` agora vive no estado em vez de ser escrito direto no nó, senão o tique
   seguinte o apagava em menos de 250 ms.
2. *Sem carrossel na tela pós-gravação.* O `<dialog>` de preview da revisão mostrava um
   frame só, sem avançar. Ganhou ‹ ›, setas do teclado, posição na legenda e reuso de
   `stepViewer`. O `#render()` recria o `<dialog>` e fechava o preview sozinho enquanto os
   previews ainda carregavam; agora `#syncPreviewDialog()` reabre a partir do estado.

Classe `.viewer-step` compartilhada entre o visualizador do histórico e o da revisão.

**Duplo clique abre no editor** (destino definido pelo dono)

Duplo clique na linha do histórico faz o mesmo que "Abrir no editor" (`#openInEditor`):
screenshot volta ao editor, sequência abre a revisão de frames — que é onde se escolhe
quais prints copiar. O carrossel continua no botão "Visualizar". Ambos os botões e o
gesto compartilham a guarda `itemIsUsable` (item fora da lixeira com ao menos um frame
desenhável), porque o duplo clique alcança linhas que os botões mostram desabilitadas.
De passagem isso corrigiu os dois botões, que ficavam habilitados para um item cujos
frames estavam todos `removed`.

*Terceira ocorrência do mesmo defeito de render.* O duplo clique não disparava:
`select-history-item` chamava `#render()`, que refaz o `innerHTML` inteiro e destrói a
linha entre o primeiro e o segundo clique. Sem um ancestral comum vivo entre os dois
alvos, o navegador não entrega o `dblclick` à linha. Selecionar agora troca `aria-pressed`
nas linhas e repinta só `.library-detail` (`#selectItem`), o que também preserva a rolagem
da lista. Vale registrar o padrão: **repintar `innerHTML` por cima de um alvo de interação
quebra clique, duplo clique e foco** — já mordeu no HUD de gravação, no `<dialog>` da
revisão e aqui; `#handleInput` da busca convive com ele reaplicando foco e cursor à mão
(`history.ts:817`), que é o próximo candidato a limpeza.

**Escopo do carrossel do histórico (decisão do dono)**

O baralho é de **um item**: `buildViewerDeck(item)` percorre os frames da captura aberta e
para nela, sem atravessar para outras capturas da lista. `slideIndexForItem` foi removida
junto — com baralho de um item o índice inicial é sempre zero. O botão "Visualizar" e o
duplo clique fazem a mesma coisa.

**Volta do editor para a lista de frames**

Editar um frame levava ao editor sem caminho de volta visível. O `back-review` existia,
mas só como card `.evidence-rail__future` no trilho esquerdo, rotulado "SEQUÊNCIA" —
não lia como botão de voltar. Pior: `shell.css` esconde `.evidence-rail` inteiro abaixo
de 560 px, então em janela estreita não havia volta nenhuma. Agora existe um
"← Voltar aos frames" na topbar do editor, renderizado só quando há sequência para
onde voltar (`options.onReviewRequested`). A ligação passou a `querySelectorAll`: com dois
elementos `[data-action="back-review"]`, o `querySelector` antigo deixaria o segundo morto.
A marca do editor cede espaço abaixo de 560 px, como já cedia na biblioteca e na conta.

**Texto anotado virou objeto editável**

O texto era carimbado e imutável. Agora `Annotation` do tipo `text` carrega `style`
(`color`, `background` que aceita `null`, `scale`), e a ferramenta Texto permite:
selecionar clicando num texto já posto, reescrever pelo campo do inspetor, trocar cor e
fundo por swatches, ajustar o tamanho em passos de 25 % entre 50 % e 400 %, arrastar para
mover e apagar com Delete. Esc solta a seleção antes de fechar a janela.

Isso só é possível porque `#renderCanvas` sempre redesenha de `#baseImage` + `#annotations`
e o save achata para o disco sem tocar no modelo em memória. **Limite honesto:** ao sair da
captura, `setAsset` zera `#annotations` e o PNG achatado vira a nova base — o texto deixa de
ser editável. Editabilidade entre sessões exigiria persistir o modelo de anotações ao lado
do PNG, que é outra feature.

Geometria isolada em funções puras (`textFontSize`, `textAnnotationBounds`,
`boundsContainPoint`, `clampTextScale`) com `measureWidth` injetado, para o acerto do
clique e o arrasto ficarem testáveis sem canvas — 7 testes novos.

O contorno da seleção é desenhado só sob `includeTransient`, que a exportação passa como
falso: ele nunca entra no PNG salvo.

**Armadilha do `[hidden]` fechada globalmente**

Quarta ocorrência do mesmo defeito (campo de texto, painel de estilo novo, e antes disso
o preview do histórico e o canvas): `display` de autor vence `[hidden]` da folha do
navegador. `base.css` agora tem `[hidden] { display: none !important }` para o app inteiro,
o idioma padrão de reset. As regras companheiras por seletor viraram redundantes e ficaram
como documentação local.

**Pendente de smoke interativo**

Arrastar, duplo clique, maximizar/restaurar, encaixe nas bordas e a janela maximizada
não cobrindo a barra de tarefas — nada disso é verificável sem uma janela real.

## History

- 2026-08-10: fase 1 — Entrar na conta AIOSON pela janela principal (CAP-SIGNIN)
- 2026-08-10: fase 3 — Residência no Windows (CAP-BOOT, CAP-CONTROL, CAP-TRAY parcial)
- 2026-08-10: ajustes de UI do smoke — barra de título própria, contagem pós-login, carrossel do histórico, correção da ferramenta de texto
