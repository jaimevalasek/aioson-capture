---
feature: subscriber-gate-autostart
classification: MEDIUM
feature_completeness: required
product_scope: approved
prd_ready: approved
sheldon_review: approved
prototype: null
prototype_status: none
prototype_feature: null
identity: .aioson/context/identity.md
identity_status: project
---

# PRD — Residência no Windows e acesso por assinatura

## Vision

O Aioson Capture deixa de ser um utilitário standalone anônimo e passa a ser **uma ferramenta do pacote de assinatura AIOSON que vive no tray do Windows**. Depois de instalado, ele sobe junto com o Windows, fica silenciosamente residente no tray e responde a atalho — sem que o usuário precise abrir nada. E o direito de capturar passa a ser derivado de uma assinatura de plataforma ativa no aioson.com, verificada continuamente contra a mesma autoridade que já governa Play e Cockpit.

Duas garantias delimitam o desenho: o gate nunca sequestra o boot do Windows (o app aparece no tray, não em cima da tela do usuário) e nunca sequestra o trabalho já feito (capturas antigas, histórico, editor e cópia de paths continuam do usuário mesmo com assinatura vencida).

## Problem and users

### Problema

**Residência.** Hoje o app já inicia sem janela e já cria o tray (`src-tauri/src/shell.rs:581`), mas depende de o usuário lembrar de abrir o executável a cada sessão do Windows. Um utilitário acionado por atalho global que só existe depois de um lançamento manual quebra exatamente na hora em que é necessário: no meio do debugging. Falta o passo de residência real — subir no login — e falta o sinal de que ele está rodando, já que hoje abrir o app não mostra absolutamente nada além de um ícone no tray.

**Direito de uso.** O produto foi especificado como ferramenta sem conta (`.aioson/context/prd-aioson-capture.md`, "Boundaries de produto": *nenhuma dependência de rede participa do caminho central*). O owner decidiu mudar essa fronteira: o Capture passa a ser benefício de assinante. Sem um gate, qualquer instalador distribuído libera a ferramenta para não-assinantes; com um gate mal desenhado, um assinante legítimo fica sem sua própria ferramenta por queda de rede ou por um campo de banco desatualizado.

### Usuário primário

- Desenvolvedor Windows 11 que já é assinante de plataforma AIOSON (`dev`, `pro` ou `business`) e usa o Capture como ferramenta adicional do pacote.
- Instala o app na própria máquina, no contexto do seu usuário do sistema operacional (`installMode: currentUser`).
- Já possui conta no aioson.com com email e senha.

### Usuário secundário

- Desenvolvedor sem assinatura ativa (nunca assinou, cancelou ou está em `free`): instala, entra com a conta e precisa entender **em uma tela** por que não pode capturar e para onde ir.

### Hipóteses falsificáveis

- O autostart no login não é percebido como intrusivo: sem janela, sem foco roubado, sem atraso perceptível no login.
- Um usuário que instala e reinicia consegue capturar por atalho sem nunca ter aberto a janela principal.
- A verificação de assinatura não introduz latência perceptível no caminho `atalho → overlay`, porque a decisão vigente é local e a revalidação é de fundo.
- Manter histórico/editor acessíveis a um assinante vencido reduz reclamação de perda de dados sem enfraquecer materialmente o gate comercial.

## Product authority

- Fonte primária: solicitação direta do owner nesta sessão (CONV-SGA-001), registrada integralmente em Source Coverage. Não há briefing aprovado nem protótipo feature-owned para este slug.
- PRD base preservado: `.aioson/context/prd-aioson-capture.md` permanece autoridade do produto de captura. Este PRD **altera explicitamente** dois limites dele — "sem conta" e "nenhuma dependência de rede no caminho central" — e preserva todo o resto.
- Autoridade de entitlement no servidor: `c:/dev/aioson-com/lib/product-entitlements.ts` e `c:/dev/aioson-com/app/api/product-entitlements/{play,cockpit}/route.ts`.
- Decisão do owner nesta sessão (CONV-SGA-002): sem assinatura ativa, **bloqueia captura e gravação**; histórico, editor, cópia de paths e arquivos já capturados continuam acessíveis; offline funciona dentro da janela de evidência assinada e depois cai no mesmo bloqueio.

### Correções de premissa aplicadas (evidência do repositório)

Três pontos da proposta original não sobrevivem à inspeção do `c:/dev/aioson-com` e foram substituídos pelo mecanismo que o próprio site já opera:

1. **`plan` notnull não identifica assinante.** `c:/dev/aioson-com/lib/plan-utils.ts:10` normaliza `null` para `"free"`, e `"free"` é um plano válido persistido. Pior: `VALID_PLANS` (`lib/plan-utils.ts:3`) inclui `whatsapp_smart_service` e `atendimento`, que **não** são planos de plataforma — uma conta com `plan` preenchido e não nulo pode não ser assinante do pacote. Uma conta gratuita pode ter `plan` preenchido; uma conta paga pode ter `plan` nulo por falha de sincronização. O critério real de assinante é `plan ∈ {dev, pro, business}` (`PLATFORM_PLANS`, `lib/product-entitlements.ts:102`) **corroborado** pelo estado das assinaturas.
2. **`user.plan` sozinho não prova acesso.** `c:/dev/aioson-com/lib/product-entitlements.ts:178-197` documenta o caso real: o webhook da Stripe desiste antes de atualizar `user.plan` quando o `priceId` não está mapeado, então um cancelamento pode deixar o plano congelado em `business`. O site já resolve isso cruzando `Subscription` com `user.plan` e dando precedência à linha de assinatura. O Capture deve consumir essa decisão, não recalculá-la.
3. **O `id` da tabela `User` não é credencial.** É identificador público (`cuid`), aparece em respostas de API e não é secreto — quem souber o id de outra conta usaria a assinatura dela. O aioson.com já emite credencial real: `POST /api/auth/token` (`c:/dev/aioson-com/app/api/auth/token/route.ts`) troca email+senha por um `ApiToken` persistente armazenado como hash (`prisma/schema.prisma:957`), aceito por `getBearerUser` (`lib/auth.ts:193`). O `user_id` continua sendo a identidade exibida; o token é o que autoriza.

## Feature Capability Map

| CAP | Promised outcome | Actor / trigger | Scope decision | Rationale |
|---|---|---|---|---|
| CAP-SUBSCRIBER-GATE-AUTOSTART-BOOT | Depois de instalado, o app passa a subir sozinho no login do Windows, direto no tray, sem janela, sem foco roubado e sem etapa manual — e distingue essa subida automática da abertura manual, que mostra a janela principal | usuário faz login no Windows; usuário abre o app manualmente | required | É a promessa central de residência: a ferramenta precisa existir antes de ser necessária, e hoje nenhuma das duas formas de subir mostra qualquer janela |
| CAP-SUBSCRIBER-GATE-AUTOSTART-CONTROL | O usuário liga e desliga "iniciar com o Windows" numa configuração visível, e a escolha vale a partir do próximo login | usuário abre configurações | required | Autostart silencioso e irreversível é comportamento hostil no Windows; a escolha tem que ser do usuário |
| CAP-SUBSCRIBER-GATE-AUTOSTART-TRAY | O tray comunica em qual estado o app está (pronto, sem sessão, assinatura inativa) e oferece as ações compatíveis com esse estado, inclusive abrir a janela por clique direto no ícone | usuário observa ou aciona o ícone do tray | required | Hoje o app roda invisível: sem sinal de estado, autostart vira processo fantasma |
| CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN | O usuário entra com email e senha da conta aioson.com dentro do app, vê qual conta está conectada e pode sair; a sessão sobrevive a reinícios do app e do Windows | usuário aciona entrar/sair | required | Sem sessão persistente, o gate exigiria login a cada boot e destruiria a residência |
| CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT | O app pergunta ao aioson.com se a conta conectada tem direito ao Capture e trata essa resposta assinada como autoridade única de acesso, revalidando periodicamente enquanto roda | app inicia, retoma do sono ou atinge o intervalo de revalidação | required | Reusar a autoridade existente é o que impede o gate de divergir do que o site cobra |
| CAP-SUBSCRIBER-GATE-AUTOSTART-SERVICE | O aioson.com reconhece o Capture como produto de assinatura e responde por ele com o mesmo contrato já usado por Play e Cockpit | Capture consulta o entitlement | required | Sem o produto declarado no servidor, não existe resposta a consumir; é dependência externa explícita deste PRD |
| CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK | Sem direito ativo, capturar região e gravar sequência ficam indisponíveis com uma explicação única que leva à assinatura DEV no aioson.com | usuário aciona captura por atalho, launcher ou tray sem direito ativo | required | É o gate comercial pedido pelo owner (CONV-SGA-002) |
| CAP-SUBSCRIBER-GATE-AUTOSTART-KEEP | Mesmo sem direito ativo, o usuário continua acessando histórico, editor, preview, Show in Folder e cópia de paths das capturas que já são dele | usuário abre a janela principal sem direito ativo | required | Arquivos locais já capturados são do usuário; retê-los seria dano, não gate |
| CAP-SUBSCRIBER-GATE-AUTOSTART-OFFLINE | Sem rede, o app continua liberando captura enquanto a última decisão assinada estiver dentro da validade, informa que está operando com verificação antiga e só bloqueia quando a validade expira | app roda sem conectividade com o aioson.com | required | Um utilitário local que morre com o Wi-Fi perde a razão de existir; a janela de validade limita o abuso |

## Source Coverage

Não existe briefing aprovado com `PROM-*` para este slug. A tabela abaixo preserva integralmente as promessas da fonte de autoridade direta (CONV-SGA-001/002) com o mesmo rigor de cobertura.

| Promessa (fonte) | Product decision | CAP / AC | Evidence / rationale |
|---|---|---|---|
| CONV-SGA-001-A "depois de instalado ele adicione no tray do windows como executando e fique ali executando" | already_satisfied + required | CAP-SUBSCRIBER-GATE-AUTOSTART-TRAY; AC-SUBSCRIBER-GATE-AUTOSTART-TRAY-01 | O tray residente já existe (`src-tauri/src/shell.rs:581`) e fechar janela apenas esconde (`shell.rs:472-490`); falta o estado legível e o clique direto |
| CONV-SGA-001-B "quando o windows inicie ele já venha carregado" | required | CAP-SUBSCRIBER-GATE-AUTOSTART-BOOT; AC-SUBSCRIBER-GATE-AUTOSTART-BOOT-01 | Nenhum registro de autostart existe hoje em `src-tauri/` |
| CONV-SGA-001-C "exclusivo para assinantes do aioson como ferramenta adicional" | required | CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT, CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK; AC-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT-01, AC-SUBSCRIBER-GATE-AUTOSTART-BLOCK-01 | Traduzido para direito de plataforma ativo, não para presença de campo |
| CONV-SGA-001-D "lá já tem um sistema de login que gera token daria para usar para logar aqui" | required | CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN; AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-01 | Confirmado: `POST /api/auth/token` devolve `ApiToken` aceito por `getBearerUser` (`c:/dev/aioson-com/lib/auth.ts:193`) |
| CONV-SGA-001-E "o usuário ter o token identidade pensei em ser o próprio id da tabela" | rejected | — | O `id` é `cuid` público e não secreto; usá-lo como credencial permitiria assumir a assinatura de terceiros conhecendo o id. Substituído pelo `ApiToken` já existente; o `user_id` permanece como identidade exibida |
| CONV-SGA-001-F "ficar sempre verificando se o campo plan é notnull" | replaced | CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT; AC-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT-01 | `plan` nulo vira `"free"` (`lib/plan-utils.ts:10`) e pode congelar em `business` após cancelamento (`lib/product-entitlements.ts:178-197`). A intenção — verificação contínua de assinante — é preservada pela revalidação periódica do entitlement |
| CONV-SGA-001-G "se for null é porque deixou de ser assinante daí mostra modal para ir para a tela de assinatura DEV que inclui todas as ferramentas" | required | CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK; AC-SUBSCRIBER-GATE-AUTOSTART-BLOCK-02 | Destino confirmado: `https://aioson.com/pricing`, que expõe o plano DEV com checkout para logado e `/register?plan=dev` para anônimo (`c:/dev/aioson-com/app/pricing/pricing-client.tsx:38`) |
| CONV-SGA-002 "bloqueia captura, libera o que já é seu" | required | CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK, CAP-SUBSCRIBER-GATE-AUTOSTART-KEEP, CAP-SUBSCRIBER-GATE-AUTOSTART-OFFLINE; AC-SUBSCRIBER-GATE-AUTOSTART-KEEP-01, AC-SUBSCRIBER-GATE-AUTOSTART-OFFLINE-01 | Decisão explícita do owner nesta sessão |

## Current System Fit

| CAP | Existing behavior / evidence | Fit decision | Required product delta |
|---|---|---|---|
| CAP-SUBSCRIBER-GATE-AUTOSTART-BOOT | Nenhum mecanismo de autostart existe: `src-tauri/Cargo.toml` não declara plugin de autostart e `src-tauri/tauri.conf.json` só define bundle NSIS `installMode: currentUser`. O app é headless em **qualquer** lançamento, não só no boot: `create_prewarmed_windows` cria as quatro janelas com `visible(false)` e o `setup` não mostra nenhuma (`src-tauri/src/shell.rs:464-471`, `495-557`); um segundo lançamento cai no `single_instance`, que chama `focus_active_or_launcher` e traz o **launcher** de captura, não a janela principal (`shell.rs:415-417`) | new | Registrar o app para iniciar no login do usuário atual preservando o boot silencioso, e separar esse caminho da abertura manual, que passa a apresentar a janela principal |
| CAP-SUBSCRIBER-GATE-AUTOSTART-CONTROL | `src-tauri/src/settings.rs` persiste `StorageSettings` versionado por snapshots atômicos e `src/settings.ts` já é a superfície de configuração enxuta (armazenamento e atalhos), montada dentro da janela `editor` pelo `EditorWorkspace` (`src/app.ts:80`) | extend | Acrescentar a preferência de autostart ao mesmo modelo versionado e à mesma tela, mantendo o comportamento existente intacto |
| CAP-SUBSCRIBER-GATE-AUTOSTART-TRAY | `create_tray` (`src-tauri/src/shell.rs:581-608`) publica um ícone único embutido (`include_bytes!("../icons/tray-icon.png")` — `src-tauri/icons/` contém apenas `tray-icon.png` e `icon.ico`), tooltip fixo `"Aioson Capture"` e quatro itens sempre habilitados; não há `on_tray_icon_event`, logo clique no ícone não faz nada. "Abrir Aioson Capture" chama `show_editor` (`shell.rs:600`), ou seja, a janela principal é a janela `editor` | extend | Refletir o estado de acesso no tooltip e no menu e abrir a janela `editor` por clique direto, sem alterar as ações existentes e sem depender de arte de ícone nova |
| CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN | Não existe autenticação, credencial ou cliente HTTP no app: `src-tauri/Cargo.toml` não tem dependência de rede, `src-tauri/capabilities/default.json` concede apenas `core:default`, e a CSP de `src-tauri/tauri.conf.json` restringe `connect-src` a `ipc:`/`http://ipc.localhost`. No servidor, `c:/dev/aioson-com/app/api/auth/token/route.ts` já troca email+senha por `ApiToken` (rotulado: `label` é obrigatório em `prisma/schema.prisma:960`) e `app/api/app-auth/me/route.ts` já devolve `user_id`, `email` e `plan` para Bearer. O `ApiToken` **não tem prazo de validade** — só `revokedAt` (`schema.prisma:957-967`) — e não existe endpoint de revogação: a revogação só acontece pelo painel do site (`app/dashboard/actions.ts`) | new | Entregar login e sessão persistente no app (nada disso existe hoje) consumindo os endpoints que o servidor já expõe, com token rotulado de forma identificável para revogação pelo site; a chamada sai pelo processo nativo, nunca pelo webview |
| CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT | `c:/dev/aioson-com/lib/product-entitlements.ts` já decide acesso por produto cruzando `Subscription` e `user.plan`, com estados `subscribed / trial_active / trial_available / expired / ineligible` e evidência assinada Ed25519 com `access_until`. A verificação é `verifyProductEntitlementEvidence(evidence, publicKey)` (`:424`): **quem verifica precisa já possuir a chave pública** — não existe endpoint de distribuição de chave em todo o `aioson-com` | reuse | Consumir a decisão assinada como autoridade única, sem replicar a regra de planos dentro do app; a verificação da assinatura é nova no app e usa a chave pública embutida no build, indexada por `kid` |
| CAP-SUBSCRIBER-GATE-AUTOSTART-SERVICE | O enum `DesktopProduct` tem apenas `PLAY` e `COCKPIT` (`c:/dev/aioson-com/prisma/schema.prisma:143`) e as rotas existem só para esses dois (`app/api/product-entitlements/play/route.ts`, `.../cockpit/route.ts`), ambas simétricas sobre `resolveProductEntitlement` | extend | Reconhecer `CAPTURE` como terceiro produto e responder por ele no mesmo contrato; trabalho executado no repositório `c:/dev/aioson-com` |
| CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK | Todos os caminhos de captura convergem para um único ponto de estrangulamento: `shell::begin_selection` (`src-tauri/src/shell.rs:634`). Chegam nele o atalho global (`shell.rs:401`, `:408`), o menu do tray (`shell.rs:596`, `:598`) e os comandos do webview `begin_region_capture` e `begin_recording` (`src-tauri/src/commands.rs:110`, `:115`), que o launcher aciona. `start_sequence_recording` (`commands.rs:210`) só roda depois de uma seleção já iniciada. Nenhum deles tem verificação prévia | extend | Submeter esse ponto único à decisão de acesso e mostrar uma explicação única, preservando o comportamento atual quando há direito |
| CAP-SUBSCRIBER-GATE-AUTOSTART-KEEP | Histórico, editor, preview, pastas e cópia de paths são comandos independentes da captura (`src-tauri/src/commands.rs`, handlers `list_history`, `read_history_item_preview`, `copy_history_item_paths`, `save_edited_asset`, `open_asset_folder`) | reuse | Manter esses caminhos fora do gate, sem alteração de comportamento |
| CAP-SUBSCRIBER-GATE-AUTOSTART-OFFLINE | O app hoje é 100% offline por contrato (`.aioson/context/prd-aioson-capture.md:274`, AC-AIOSON-CAPTURE-ASSETS-01). A evidência de entitlement já carrega `server_now` e `access_until`; para assinatura vigente `access_until` é o fim do período pago (`currentPeriodEnd`) e, quando ele não existe, `now + PERPETUAL_ACCESS_HORIZON_MS` = 30 dias (`c:/dev/aioson-com/lib/product-entitlements.ts:29`, `:152`, `:195`) | extend | Persistir a última decisão assinada e honrá-la offline exatamente até `access_until`, tornando o estado visível — sem inventar uma janela local própria |

## MVP scope

### Superfícies e objetos operacionais

| Object | Included lifecycle and actions | Management surface |
|---|---|---|
| Sessão AIOSON | entrar, conectada, revogada (credencial recusada pelo servidor), sair; email e plano visíveis. Não há expiração por tempo: o `ApiToken` só termina por logout local ou revogação no aioson.com | tela de entrada e configurações |
| Direito de acesso | verificando, ativo, ativo-offline, inativo, indeterminado; revalidação automática e manual | configurações, tray e modal de bloqueio |
| Preferência de inicialização | ligada, desligada, falha ao registrar | configurações |
| Estado do tray | pronto, sem sessão, assinatura inativa | tooltip e menu do tray (a arte do ícone não muda — ver deferral registrado) |

### Incluído no primeiro release

- Registro de inicialização automática no login do usuário atual do Windows, aplicado na instalação e desligável.
- Boot silencioso preservado: autostart não abre janela, não rouba foco e não exibe modal por conta própria.
- Abertura manual do app apresenta a janela principal (janela `editor`) — hoje nenhum lançamento mostra janela alguma. Relançar o executável com o app já residente traz a janela principal quando não há sessão ou direito ativo, em vez do launcher de captura.
- Toggle "Iniciar com o Windows" nas configurações, com estado real (se o registro falhar, o toggle não mente).
- Tray com estado legível: tooltip e menu refletem pronto / sem sessão / assinatura inativa; itens de captura ficam desabilitados quando não há direito. A arte do ícone permanece a única existente (`src-tauri/icons/tray-icon.png`).
- Clique direto no ícone do tray abre a janela principal.
- Entrada com email e senha da conta aioson.com dentro do app, com erro acionável para credencial inválida, conta inativa e servidor indisponível.
- Token criado com rótulo identificável no aioson.com (o `label` de `POST /api/auth/token`), para que o usuário consiga reconhecê-lo e revogá-lo no painel do site.
- Sessão persistente entre reinícios do app e do Windows; credencial gravada de forma protegida no perfil do usuário, nunca legível em texto puro.
- Sair do app: credencial local removida e estado volta a "sem sessão".
- Verificação de direito ao abrir, ao retomar do sono e em intervalo periódico enquanto o app roda, sempre pelo processo nativo.
- Decisão assinada persistida localmente com sua validade, verificada contra a chave pública Ed25519 embutida no build e honrada offline até `access_until`.
- Bloqueio da captura no ponto único `shell::begin_selection` — cobrindo atalho global, menu do tray e os comandos `begin_region_capture` / `begin_recording` — com modal único explicando o motivo e abrindo `https://aioson.com/pricing` no navegador.
- Histórico, editor, preview, Show in Folder, Keep, salvar permanentemente e cópia de paths permanecem disponíveis sem direito ativo.
- Estados visíveis de verificando, offline com verificação antiga, sem sessão, assinatura inativa e servidor indisponível.

### Boundaries de produto

- Ownership: a conta AIOSON conectada é do usuário local do Windows; não há multiusuário, tenant nem administração remota do app.
- Autoridade: a decisão de acesso é do aioson.com. O app não deriva direito de `plan` cru, de contagem de dias local nem de relógio manipulável sozinho.
- Dados que saem da máquina: email, senha (apenas no ato de entrar) e o token nas verificações. **Nenhuma captura, frame, path ou metadado de mídia sai** — o boundary de privacidade do PRD base continua íntegro.
- Credencial: fica no perfil do usuário do Windows, protegida, e some no logout.
- Rede: participa apenas do direito de uso. O caminho `atalho → overlay → PNG → path` continua local e não espera rede para executar.
- Alteração explícita do PRD base — registros nominais, para que QA não valide o Capture contra um contrato revogado. Em `.aioson/context/prd-aioson-capture.md` este PRD emenda exatamente três registros e **nada mais**:
  - linha 21 (visão, "sem conta, upload ou navegação manual por pastas") e linha 144 (boundary, "Rede: nenhuma dependência de rede participa do caminho central");
  - `PROM-002` (linha 71, "Funções centrais são locais, offline e sem conta/upload");
  - `AC-AIOSON-CAPTURE-ASSETS-01` (linha 274, "nenhuma função central depende de banco, conta, rede ou upload").
  A emenda é de escopo estreito: **executar** uma captura continua sem banco, sem rede e sem upload; o que passa a depender de conta e de verificação periódica é o **direito de iniciar** uma captura. Os orçamentos de latência do PRD base (`:199`, `AC-AIOSON-CAPTURE-QUICK-03`) permanecem íntegros e são medidos com o gate ativo.

## Out of scope

- Trial de 30 dias para não-assinantes. A infraestrutura existe (`ProductEntitlementTrial`, `activateProductTrial`, `POST /api/product-entitlements/{produto}/trial`), mas o owner definiu o Capture como exclusivo de assinante; fica deferido, sem custo de reabrir depois.
- Login por navegador (grant PKCE) no padrão `POST /api/auth/cli/exchange` e `/api/auth/cockpit/exchange`. É o caminho mais elegante, mas exige página de autorização própria no site; o login direto por email+senha já está pronto e fecha o escopo.
- Login social (Google) dentro do app.
- Licença por dispositivo, limite de seats e ativação por chave (`app/api/licenses/*`): pertencem a apps distribuídos pelo Play, não a produto desktop de assinatura.
- Registro de instalação do Capture no aioson.com no padrão `AiosonPlayInstallation` / `AiosonCockpitInstallation`, com vínculo por instalação e evidência v2.
- Atualização automática do app, telemetria de uso e notificação de renovação/cobrança.
- Recuperação de senha, cadastro de conta e checkout dentro do app: sempre delegados ao navegador em `aioson.com`.
- Autostart e gate em macOS ou Linux.
- Bloqueio de leitura das capturas já existentes, marca d'água em capturas de não-assinante ou expiração de arquivos locais por fim de assinatura.

## User flows

### 1. Instalar, reiniciar e capturar

1. O usuário instala o app; a inicialização automática fica ligada por padrão e é declarada na conclusão da instalação.
2. Na primeira execução — e em qualquer abertura manual posterior — o app mostra a janela principal; sem sessão, ela abre na tela de entrada. Subir pelo autostart nunca apresenta janela.
3. O usuário entra com email e senha; o app confirma a conta conectada e o direito ativo.
4. O usuário reinicia o Windows. No login, o app sobe no tray sem janela, sem foco e sem modal; a verificação de direito acontece em segundo plano.
5. O atalho global abre o overlay normalmente.
- **Sucesso:** ícone presente no tray com tooltip "Aioson Capture — pronto"; atalho responde.
- **Falha ao registrar autostart:** o toggle permanece desligado, com aviso explicando que o registro foi negado e como tentar de novo. O app continua funcionando manualmente.
- **Falha de rede no boot:** o app sobe pronto usando a última decisão válida; o tooltip indica verificação offline.

### 2. Entrar na conta

1. O usuário abre entrar pela janela principal, pelo tray ou pelo modal de bloqueio.
2. Informa email e senha e confirma.
3. O app troca as credenciais por um token no aioson.com, guarda o token protegido e descarta a senha da memória.
4. A tela passa a mostrar a conta conectada, o plano e o estado do direito.
- **Credencial inválida:** mensagem única "Email ou senha inválidos", sem revelar se o email existe; a senha é limpa e o campo mantém o foco.
- **Conta inativa:** explica que a conta não está ativa e oferece abrir o aioson.com.
- **Servidor indisponível ou sem rede:** informa indisponibilidade temporária e oferece tentar de novo; nenhuma sessão parcial é gravada.

### 3. Capturar sem direito ativo

1. O usuário aciona captura por atalho, launcher ou tray.
2. O app consulta a decisão vigente e não encontra direito ativo.
3. Nenhum overlay abre. Um modal único explica o estado — sem sessão, assinatura inativa ou verificação vencida — e oferece a ação correspondente: entrar, ver planos ou verificar novamente.
4. "Ver planos" abre `https://aioson.com/pricing` no navegador padrão; o app permanece residente.
- **Sucesso após assinar:** "Verificar novamente" revalida e libera a captura sem reinstalar nem reiniciar.
- **Acionamento repetido:** o modal não empilha; o segundo acionamento apenas foca o que já está aberto.
- **Verificação em andamento:** o acionamento aguarda a verificação concluir e então segue ou bloqueia, sem falhar silenciosamente.

### 4. Continuar usando o que já é seu

1. Sem direito ativo, o usuário abre a janela principal.
2. Histórico, preview, editor, Show in Folder, Keep, salvar permanentemente e cópia de paths funcionam normalmente.
3. Apenas os pontos de entrada de captura aparecem indisponíveis, com o mesmo motivo do modal.
- **Sucesso:** nenhum arquivo é apagado, escondido ou degradado por fim de assinatura; a retenção continua sendo a do PRD base.
- **Edição sem direito:** salvar a edição de um ativo existente continua permitido; criar ativo novo não.

### 5. Perder o direito enquanto o app está aberto

1. O usuário cancela a assinatura no site enquanto o app roda.
2. Na revalidação seguinte, o app recebe decisão sem acesso.
3. Uma captura já em andamento termina e é salva; a próxima é bloqueada.
- **Sucesso:** transição sem perda de trabalho em curso e sem modal aparecendo em cima de uma seleção ativa.
- **Reativação:** ao reassinar, a revalidação seguinte libera sem intervenção manual.

## Success metrics

- Após instalar e reiniciar o Windows, o app está presente no tray e responde ao atalho sem lançamento manual em 100% dos smokes de aceitação.
- O autostart não acrescenta janela, foco ou diálogo no login em nenhuma execução de aceitação.
- Latência do caminho `atalho → overlay` permanece dentro do orçamento aprovado no PRD base (p95 ≤ 150 ms warm), medida com verificação de direito ativa.
- Assinante com rede oscilante não é bloqueado enquanto a decisão assinada estiver válida: zero bloqueios indevidos nos cenários de offline testados.
- Conta sem assinatura ativa nunca abre overlay de captura em nenhum dos três pontos de entrada.
- Nenhuma requisição parte do webview para `aioson.com`; todo tráfego externo sai do processo nativo — verificável por inspeção de tráfego.
- Nenhum arquivo local do app contém token em texto puro — verificável por inspeção do perfil do usuário.

## Prototype contract

- `status: none`
- `prototype: none`
- `manifest: none`
- `excluded historical references`: `.aioson/briefings/aioson-capture/prototype.html` → owner `aioson-capture`, status `in_progress`. Continua sendo autoridade visual **daquela** feature e não governa este slug.
- Baseline de implementação: o comportamento atual do repositório — tray em `src-tauri/src/shell.rs:581`, superfícies em `src/settings.ts`, `src/history.ts`, `src/editor.ts` e o sistema visual de `src/styles/tokens.css`.
- As superfícies novas (tela de entrada, modal de bloqueio, toggle de inicialização, estados do tray) herdam o sistema visual já implementado. Nenhuma delas introduz nova linguagem visual.
- `identity: .aioson/context/identity.md` (`identity_status: project`).

## Visual identity

O registro de marca compartilhado `.aioson/context/identity.md` é a autoridade visual. Ele restringe paleta, tipografia, tom e densidade das quatro superfícies novas. O que ele **não** decide — e continua pertencendo ao design engine e ao código existente — é composição, layout e escolha de componentes.

Duas restrições de produto sobre a superfície visual:

- O modal de bloqueio é uma explicação com saída, não um anúncio: um motivo, uma ação primária, uma alternativa. Sem contagem regressiva, sem repetição a cada acionamento, sem obstrução do que ainda é permitido.
- Estados de verificação e offline são informativos e discretos: nunca interrompem uma captura em andamento.

## Open questions

Nenhuma bloqueante. As quatro perguntas abertas na redação original foram fechadas por evidência durante a revisão; os registros ficam abaixo com a resolução aplicada.

| # | Pergunta | Estado | Efeito se revisitada depois |
|---|---|---|---|
| 1 | Qual é a janela de validade offline? | **resolvida por evidência — não é 72 h.** A validade é a que a evidência assinada carrega em `access_until`: para assinatura vigente, o fim do período pago (`currentPeriodEnd`); na ausência dele, 30 dias (`PERPETUAL_ACCESS_HORIZON_MS`, `lib/product-entitlements.ts:29`, `:152`, `:195`). Uma janela local fixa contradiria o próprio boundary deste PRD ("o app não deriva direito de contagem de dias local") | Encurtar a janela exigiria decisão comercial do owner e uma regra nova no servidor, não no app |
| 2 | O intervalo de revalidação periódica é de 4 horas? | não bloqueante — assumido sim. Folgado sob os limites reais do servidor: 120 req/5 min por IP e 60 req/5 min por usuário (`app/api/product-entitlements/play/route.ts:15`, `:30`, `:47`) | Ajuste de constante; não muda superfície nem fluxo |
| 3 | O logout deve revogar o `ApiToken` no servidor? | **não é possível no MVP** — não existe endpoint de revogação em `aioson-com`; a revogação só ocorre pelo painel (`app/dashboard/actions.ts`). Como o `ApiToken` também não expira (`prisma/schema.prisma:957-967`), o token do Capture sobrevive ao logout local. Mitigação aplicada: token criado com rótulo identificável para revogação pelo site | Um `DELETE /api/auth/token` no aioson.com tornaria o logout completo; é trabalho do outro repositório |
| 4 | O produto `CAPTURE` deve aceitar vínculo por instalação (evidência v2)? | não bloqueante — assumido não. O app aceita apenas `v: 1` (`PRODUCT_ENTITLEMENT_EVIDENCE_VERSION`) e rejeita v2 | Escopo do servidor; exigiria reabrir a verificação no app |
| 5 | O plano mínimo é `dev` ou algum tier específico? | não bloqueante — assumido todos os planos de plataforma (`dev`, `pro`, `business`), conforme `PLATFORM_PLANS` em `lib/product-entitlements.ts:102` | Regra fica no servidor; o app não muda |

### Deferrals registrados

- **Arte de ícone por estado no tray:** existe um único asset (`src-tauri/icons/tray-icon.png`). O estado é comunicado por tooltip e menu; nenhuma variação de ícone é entregue neste release. Reabrir exige assets novos, não código novo.
- **Sequenciamento entre repositórios:** enquanto `GET /api/product-entitlements/capture` não existir em `c:/dev/aioson-com`, o app nunca terá uma decisão assinada válida e, por falhar fechado, bloqueará toda captura. `CAP-SUBSCRIBER-GATE-AUTOSTART-SERVICE` precede a verificação ponta a ponta das demais capacidades; o planejamento deve prever um duplo de teste assinado com a mesma chave para validar o app antes de o servidor existir.

## Dependência externa declarada

`CAP-SUBSCRIBER-GATE-AUTOSTART-SERVICE` é executado no repositório `c:/dev/aioson-com`, não neste. Contrato mínimo que este PRD exige de lá:

- `CAPTURE` reconhecido como `DesktopProduct` (`prisma/schema.prisma:143`, hoje só `PLAY` e `COCKPIT`) com a migração correspondente.
- `GET /api/product-entitlements/capture` autenticado por Bearer `ApiToken`, respondendo no mesmo formato de `play`/`cockpit`: `ok`, `product`, `state`, `reason`, `access_allowed`, `trial_eligible`, `server_now`, `access_until` e `evidence` assinada. A rota `play` rejeita qualquer query string com `400 invalid_request` (`route.ts:33`); a de `capture` mantém a mesma regra e o app a chama sem parâmetros.
- **Distribuição da chave pública.** `verifyProductEntitlementEvidence(evidence, publicKey)` (`lib/product-entitlements.ts:424`) exige que quem verifica já tenha a chave, e não existe endpoint que a publique. Resolução adotada: a chave pública Ed25519 é **embutida no build do Capture**, indexada por `kid`, e o servidor mantém `PRODUCT_ENTITLEMENT_SIGNING_KID` estável (`lib/product-entitlements.ts:345`). Buscar a chave no mesmo servidor que assina não acrescentaria confiança — um servidor comprometido entregaria a chave dele junto com a evidência dele. Rotação de chave passa a ser uma release do app, e o app precisa aceitar mais de um `kid` durante a transição.
- Erros preservados: `400 invalid_request`, `401 authentication_required`, `403 account_inactive`, `429 rate_limited`, `503 temporarily_unavailable`.

Enquanto essa rota não existir, o app trata a resposta como servidor indisponível e opera pela janela offline — nunca como acesso liberado. Como não haverá decisão assinada anterior, na prática a captura fica bloqueada: o gate falha fechado por desenho.

## Acceptance Criteria

| AC | CAP | Observable behavior | Evidence |
|---|---|---|---|
| AC-SUBSCRIBER-GATE-AUTOSTART-BOOT-01 | CAP-SUBSCRIBER-GATE-AUTOSTART-BOOT | Após instalar e reiniciar o Windows, o app está em execução no tray no login, sem abrir janela, sem roubar foco e sem exibir modal; o atalho global responde | smoke real de instalação + reboot com inspeção de processo e tray |
| AC-SUBSCRIBER-GATE-AUTOSTART-BOOT-02 | CAP-SUBSCRIBER-GATE-AUTOSTART-BOOT | O autostart é registrado para o usuário atual e removido ao desinstalar; não sobra entrada órfã apontando para caminho inexistente | teste de instalação/desinstalação + inspeção do registro de inicialização |
| AC-SUBSCRIBER-GATE-AUTOSTART-BOOT-03 | CAP-SUBSCRIBER-GATE-AUTOSTART-BOOT | Iniciar pelo autostart não duplica processo, tray, atalhos nem limpeza quando o app já está rodando: a instância existente é reutilizada | teste de instância única + smoke com app já aberto |
| AC-SUBSCRIBER-GATE-AUTOSTART-BOOT-04 | CAP-SUBSCRIBER-GATE-AUTOSTART-BOOT | Abrir o app manualmente apresenta a janela principal (`editor`); subir pelo autostart não apresenta janela nenhuma. Com o app já residente, relançar o executável sem sessão ou sem direito ativo traz a janela principal — não o launcher de captura | teste dos dois caminhos de lançamento + smoke de relançamento com app residente |
| AC-SUBSCRIBER-GATE-AUTOSTART-CONTROL-01 | CAP-SUBSCRIBER-GATE-AUTOSTART-CONTROL | O toggle "Iniciar com o Windows" reflete o estado real do registro; ligar/desligar persiste após relaunch e vale no login seguinte | teste de persistência + reboot real |
| AC-SUBSCRIBER-GATE-AUTOSTART-CONTROL-02 | CAP-SUBSCRIBER-GATE-AUTOSTART-CONTROL | Se o registro for negado pelo sistema, o toggle não fica ligado: mostra erro acionável inline e preserva o estado anterior | teste de permissão negada + inspeção do registro |
| AC-SUBSCRIBER-GATE-AUTOSTART-TRAY-01 | CAP-SUBSCRIBER-GATE-AUTOSTART-TRAY | Tooltip e menu do tray distinguem pronto, sem sessão e assinatura inativa usando a arte de ícone única já existente; com direito ativo o menu permanece idêntico ao comportamento atual | teste de estados + smoke visual do tray |
| AC-SUBSCRIBER-GATE-AUTOSTART-TRAY-02 | CAP-SUBSCRIBER-GATE-AUTOSTART-TRAY | Sem direito ativo, "Capturar região" e "Gravar 30 s" no tray ficam indisponíveis e acioná-los abre a mesma explicação do modal, nunca um overlay | teste de menu + smoke sem direito |
| AC-SUBSCRIBER-GATE-AUTOSTART-TRAY-03 | CAP-SUBSCRIBER-GATE-AUTOSTART-TRAY | Clique direto no ícone do tray abre a janela principal; "Sair" continua encerrando e desregistrando atalhos sem processo órfão | smoke de clique + inspeção de processo |
| AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-01 | CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN | Email e senha válidos conectam a conta, exibem email e plano e a sessão sobrevive a fechar o app, reiniciar o app e reiniciar o Windows | teste de sessão + reboot real |
| AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-02 | CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN | Credencial inválida, conta inativa e servidor indisponível produzem mensagens distintas e acionáveis; nenhuma delas grava sessão parcial e a mensagem de credencial não revela se o email existe | testes dos três caminhos de erro + inspeção do armazenamento |
| AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-03 | CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN | A credencial persistida não é legível em texto puro em nenhum arquivo do perfil do usuário, e sair remove a credencial e retorna o app a "sem sessão" | inspeção de arquivos do perfil + teste de logout |
| AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-04 | CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN | Toda comunicação com o aioson.com parte do processo nativo sobre HTTPS; o webview não emite requisição externa e a CSP permanece sem host remoto em `connect-src` | inspeção de tráfego + revisão da CSP efetiva |
| AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-05 | CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN | O token criado pelo app aparece no painel do aioson.com com rótulo que identifica o Capture e a máquina, e revogá-lo lá derruba o acesso do app na revalidação seguinte | teste de criação com rótulo + smoke de revogação pelo painel |
| AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-06 | CAP-SUBSCRIBER-GATE-AUTOSTART-SIGNIN | O caminho de execução da captura não realiza nenhuma requisição de rede: com o gate liberado e a rede desligada, `atalho → overlay → PNG → path` completa sem erro e sem tentativa de conexão | inspeção de tráfego durante captura + teste offline do caminho central |
| AC-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT-01 | CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT | O acesso é concedido somente quando `access_allowed` da evidência assinada é verdadeiro; `plan`, `state`, `reason` e `trial_eligible` são informativos e nunca liberam acesso por si. O app não concede acesso a partir de contagem local de dias nem de resposta não verificada | teste de decisão com respostas controladas (inclusive `state` favorável com `access_allowed` falso) + revisão do caminho de decisão |
| AC-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT-02 | CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT | Evidência com assinatura inválida, produto divergente, conta divergente ou validade vencida é rejeitada e nunca libera captura | testes de adulteração (assinatura, produto, `sub`, validade) |
| AC-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT-03 | CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT | A revalidação ocorre ao abrir, ao retomar do sono e no intervalo periódico, sem bloquear a UI e sem atrasar o caminho `atalho → overlay` além do orçamento do PRD base | teste de agendamento + benchmark de latência com verificação ativa |
| AC-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT-04 | CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT | Resposta `400`, `429` ou `503` não altera a decisão vigente: o app mantém o estado anterior dentro da validade e reagenda; não trata indisponibilidade como perda de direito | testes de requisição inválida, rate limit e indisponibilidade |
| AC-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT-05 | CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT | Resposta `401` na revalidação encerra a sessão, remove a credencial local e leva o app a "sem sessão" com pedido de nova entrada; a decisão assinada guardada **não** é reaproveitada como janela offline, porque credencial recusada não é servidor inacessível. `403` mantém a sessão e mostra "conta inativa" | teste de token revogado no painel + teste de conta inativa + inspeção do armazenamento |
| AC-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT-06 | CAP-SUBSCRIBER-GATE-AUTOSTART-ENTITLEMENT | A verificação usa chave pública Ed25519 embutida no build e indexada por `kid`: evidência com `kid` desconhecido é rejeitada, e apenas `v: 1` é aceita (`v: 2`, de vínculo por instalação, é rejeitada) | teste com `kid` desconhecido, `kid` conhecido e payload `v: 2` |
| AC-SUBSCRIBER-GATE-AUTOSTART-SERVICE-01 | CAP-SUBSCRIBER-GATE-AUTOSTART-SERVICE | `GET /api/product-entitlements/capture` responde para Bearer válido no mesmo formato de `play`/`cockpit`, com evidência assinada verificável e `access_until` presente | teste de contrato no repositório `aioson-com` + verificação de assinatura pelo app |
| AC-SUBSCRIBER-GATE-AUTOSTART-SERVICE-02 | CAP-SUBSCRIBER-GATE-AUTOSTART-SERVICE | Assinante de plataforma ativo recebe acesso permitido; conta `free`, cancelada ou com plano congelado sem assinatura vigente recebe acesso negado | testes de matriz de conta contra a decisão do servidor |
| AC-SUBSCRIBER-GATE-AUTOSTART-BLOCK-01 | CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK | Sem direito ativo, nenhum dos três pontos de entrada (atalho global, launcher, tray) abre overlay de captura ou inicia gravação; nenhum arquivo ou item de histórico é criado | teste dos três pontos de entrada + inspeção do diretório de capturas |
| AC-SUBSCRIBER-GATE-AUTOSTART-BLOCK-05 | CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK | Acionar a captura por atalho global com nenhuma janela do app visível produz uma explicação visível e focada na tela; o bloqueio nunca é silencioso | smoke com todas as janelas ocultas + verificação de foco da janela exibida |
| AC-SUBSCRIBER-GATE-AUTOSTART-BLOCK-02 | CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK | O modal distingue sem sessão, assinatura inativa e verificação vencida, oferece a ação correspondente e abre `https://aioson.com/pricing` no navegador padrão sem encerrar o app | teste dos três estados + smoke de abertura do navegador |
| AC-SUBSCRIBER-GATE-AUTOSTART-BLOCK-03 | CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK | Acionamentos repetidos não empilham modais e "Verificar novamente" libera a captura assim que o servidor confirmar o direito, sem reiniciar o app | teste de reentrância + smoke de reativação |
| AC-SUBSCRIBER-GATE-AUTOSTART-BLOCK-04 | CAP-SUBSCRIBER-GATE-AUTOSTART-BLOCK | A perda de direito durante o uso não interrompe captura ou gravação em andamento: a operação conclui e é salva; o bloqueio vale para a próxima | teste de revogação durante sessão ativa |
| AC-SUBSCRIBER-GATE-AUTOSTART-KEEP-01 | CAP-SUBSCRIBER-GATE-AUTOSTART-KEEP | Sem direito ativo, histórico, busca/filtros, preview, editor, salvar edição, Keep, salvar permanentemente, Show in Folder e cópia de paths continuam funcionando sobre ativos existentes | teste de cada ação sem direito + smoke real |
| AC-SUBSCRIBER-GATE-AUTOSTART-KEEP-02 | CAP-SUBSCRIBER-GATE-AUTOSTART-KEEP | Nenhum ativo local é apagado, ocultado, degradado ou marcado por fim de assinatura; a retenção segue exclusivamente a política do PRD base | inspeção de armazenamento antes/depois da revogação |
| AC-SUBSCRIBER-GATE-AUTOSTART-OFFLINE-01 | CAP-SUBSCRIBER-GATE-AUTOSTART-OFFLINE | Sem rede e com decisão assinada cujo `access_until` ainda não passou, capturar e gravar continuam funcionando e a interface indica verificação offline com a data até quando ela vale | teste offline + smoke real com rede desligada |
| AC-SUBSCRIBER-GATE-AUTOSTART-OFFLINE-02 | CAP-SUBSCRIBER-GATE-AUTOSTART-OFFLINE | Passado o `access_until` sem conseguir revalidar, a captura é bloqueada com o motivo "verificação vencida" e a reconexão bem-sucedida restaura o acesso sem reinstalar | teste de expiração + teste de reconexão |
| AC-SUBSCRIBER-GATE-AUTOSTART-OFFLINE-03 | CAP-SUBSCRIBER-GATE-AUTOSTART-OFFLINE | Atrasar o relógio do sistema não estende a validade: o app ancora a decisão no `server_now` assinado somado ao tempo decorrido medido de forma monotônica, e nunca aceita um instante local anterior ao último `server_now` observado | teste de manipulação de relógio (recuo de horas e de dias) |
