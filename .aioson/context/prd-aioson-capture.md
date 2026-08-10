---
feature: aioson-capture
classification: MEDIUM
feature_completeness: required
product_scope: approved
prd_ready: approved
sheldon_review: approved
prototype: .aioson/briefings/aioson-capture/prototype.html
prototype_status: current
prototype_feature: aioson-capture
identity: .aioson/context/identity.md
identity_status: project
source_briefing: .aioson/briefings/aioson-capture/briefings.md
source_briefing_status: approved
---

# PRD — AIOSON Capture

## Vision

O AIOSON Capture é um aplicativo desktop local para Windows 11 que transforma o estado atual da tela ou uma sequência visual curta em imagens ordenadas e imediatamente referenciáveis por agentes executados no mesmo filesystem. Seu caminho central é **capturar → selecionar/anotar → copiar referências → colar no terminal**, sem conta, upload ou navegação manual por pastas.

O primeiro release deve parecer uma ferramenta nativa e discreta: permanece residente, aparece rapidamente por atalho, torna retenção e privacidade explícitas e oferece apenas o editor necessário para explicar um problema visual.

## Problem and users

### Problema

Durante debugging, o desenvolvedor perde fluxo ao combinar captura, salvamento, busca de arquivo, seleção de evidência e montagem de paths para uma LLM. Um screenshot isolado não explica comportamentos de poucos segundos; um vídeo tradicional gera um formato que terminais e agentes locais não consomem diretamente. A solução só terá valor se reduzir essa distância sem produzir excesso de frames, ocultar riscos de privacidade ou apagar arquivos ainda referenciados.

### Usuário primário

- Desenvolvedor em Windows 11 alternando entre IDE, browser e PowerShell, CMD, Windows Terminal ou Git Bash.
- Trabalha sozinho no contexto do usuário local do sistema operacional; não há contas, colaboração, RBAC ou administração remota no V1.
- Precisa compartilhar evidência visual com Codex CLI, Claude Code ou outro processo local capaz de ler paths absolutos do Windows.

### Hipóteses falsificáveis

- Os paths copiados são realmente legíveis pelos quatro ambientes Windows prometidos.
- O caminho capture-to-paste é perceptivelmente mais rápido que capturar com a ferramenta do Windows e localizar o arquivo manualmente.
- Aproximadamente 1 fps e no máximo 30 frames preservam evidência suficiente em sequências representativas.
- O processo residente atende aos orçamentos iniciais de latência e recursos no hardware-alvo.

## Product authority

- Fonte primária: `plans/plano.md`, SHA-256 `4a448fb5fea07d5ca14d5c67789b2eeefd0ade1b8e10a3405f25b78dba805d7e`.
- Briefing aprovado: `.aioson/briefings/aioson-capture/briefings.md`, SHA-256 `f01c915e080e1d1f1c254701caba3fc967d1609d276d36825209db47db1136fe`. Depois da aprovação, somente quatro rótulos de colunas de lineage foram normalizados para o schema 1.47; linhas, decisões e disposições permaneceram idênticas.
- Proveniência do refinamento: `.aioson/briefings/aioson-capture/refinement-report.md` e `.aioson/briefings/aioson-capture/refinement-feedback.applied-round2.json`. O applied hash anterior permanece histórico e, por fail-closed, não é usado como autoridade binding depois da normalização estrutural.
- Autoridade atual: briefing/protótipo aprovados e confirmações diretas do owner preservadas como CONV-002. F6 `free-drag-direct-flow`, F7 `atomic-save-copy-path` e F8 `resident-prewarmed-budgeted` permanecem IDs de rastreio, não uma promoção implícita do report histórico.
- Verificação Sheldon: o archive exato é da rodada 2 e contém F6/F7/F8 como `accepted`, cada qual com três opções, seleção `single` e exatamente um ID escolhido. Seu `source_hash` coincide com o report, mas o `applied_hash` `467ee7…` não coincide com o briefing atual `f01c915…`; por isso o report inteiro permanece não binding, enquanto as mesmas decisões continuam autorizadas pela confirmação direta CONV-002 e pelas fontes atuais aprovadas.
- Protótipo aprovado e feature-owned: `.aioson/briefings/aioson-capture/prototype.html`.

## Feature Capability Map

| CAP | Promised outcome | Actor / trigger | Scope decision | Rationale |
|---|---|---|---|---|
| CAP-AIOSON-CAPTURE-QUICK | O desenvolvedor abre captura de região ou gravação em um launcher mínimo e rápido, sem carregar a janela principal | usuário aciona atalho global, atalho direto ou tray | required | Velocidade e baixa interrupção são parte do valor, não acabamento |
| CAP-AIOSON-CAPTURE-SCREENSHOT | O desenvolvedor desenha livremente uma região e recebe um PNG local fiel, pronto para editar, copiar como imagem ou referenciar por path | mouse down → arraste → mouse up, ou equivalente por teclado | required | Fecha o menor caminho entre evidência estática e terminal |
| CAP-AIOSON-CAPTURE-SEQUENCE | O desenvolvedor grava visualmente uma região por até 30 segundos e obtém no máximo 30 frames sem criar um projeto de vídeo | seleção livre seguida de mouse up, Stop ou limite temporal | required | Preserva comportamento temporal em formato consumível por agentes locais |
| CAP-AIOSON-CAPTURE-REVIEW | O desenvolvedor revisa frames em ordem cronológica, escolhe os relevantes e copia seus paths na mesma ordem | gravação termina ou é interrompida com frames válidos | required | Mantém o usuário como autoridade sobre a evidência e evita ruído visual |
| CAP-AIOSON-CAPTURE-EDIT | O desenvolvedor Redacta ou anota a evidência com um kit essencial e copia apenas a revisão efetivamente persistida | edição de screenshot/frame e Ctrl+C | required | Explica o problema e protege dados sem virar editor amplo |
| CAP-AIOSON-CAPTURE-ASSETS | O desenvolvedor localiza, reabre, mantém, salva permanentemente e remove ativos com retenção previsível | captura criada, path copiado, histórico ou limpeza | required | Paths só são confiáveis quando lifecycle e recuperação são visíveis |
| CAP-AIOSON-CAPTURE-TRUST | O aplicativo mantém mídia local, expõe falhas acionáveis e não vaza pixels ocultos ou altera o clipboard após falha | captura, edição, persistência, limpeza, permissão ou erro | required | Código, credenciais e dados de clientes são parte normal da evidência |
| CAP-AIOSON-CAPTURE-WINDOWS | O usuário instala e usa o produto standalone no Windows 11, com paths compatíveis com os terminais locais prometidos | instalação, inicialização e paste de referências | required | Windows 11 é a plataforma inicial; Play, WSL e remoto não podem ampliar silenciosamente a promessa |

## Source Coverage

| Promise | Product decision | CAP / AC | Rationale |
|---|---|---|---|
| PROM-001 | required | CAP-AIOSON-CAPTURE-SCREENSHOT / AC-AIOSON-CAPTURE-SCREENSHOT-03; CAP-AIOSON-CAPTURE-REVIEW / AC-AIOSON-CAPTURE-REVIEW-03 | Preserva a ponte entre evidência visual e agentes locais |
| PROM-002 | required | CAP-AIOSON-CAPTURE-TRUST / AC-AIOSON-CAPTURE-TRUST-01; CAP-AIOSON-CAPTURE-ASSETS / AC-AIOSON-CAPTURE-ASSETS-01 | Funções centrais são locais, offline e sem conta/upload |
| PROM-003 | required | CAP-AIOSON-CAPTURE-SCREENSHOT / AC-AIOSON-CAPTURE-SCREENSHOT-01, AC-AIOSON-CAPTURE-SCREENSHOT-02, AC-AIOSON-CAPTURE-SCREENSHOT-03; CAP-AIOSON-CAPTURE-ASSETS / AC-AIOSON-CAPTURE-ASSETS-02 | Mantém arraste livre, editor imediato e ações pós-captura |
| PROM-004 | deferred | — | Janela, monitor, todos os monitores e área anterior são Optional V1 somente após spike de baixo risco |
| PROM-005 | required | CAP-AIOSON-CAPTURE-SEQUENCE / AC-AIOSON-CAPTURE-SEQUENCE-01, AC-AIOSON-CAPTURE-SEQUENCE-02 | Região livre, até 30 segundos e no máximo 30 frames |
| PROM-006 | required | CAP-AIOSON-CAPTURE-REVIEW / AC-AIOSON-CAPTURE-REVIEW-01, AC-AIOSON-CAPTURE-REVIEW-02 | Preserva timeline/contact sheet, seleção, ampliação e remoção |
| PROM-007 | required | CAP-AIOSON-CAPTURE-REVIEW / AC-AIOSON-CAPTURE-REVIEW-03 | Paths absolutos, entre aspas, separados por vírgula e em ordem cronológica |
| PROM-008 | deferred | — | Lines, JSON, Markdown e Prompt entram apenas após validar o formato simples no uso real |
| PROM-009 | required | CAP-AIOSON-CAPTURE-EDIT / AC-AIOSON-CAPTURE-EDIT-01, AC-AIOSON-CAPTURE-EDIT-03 | Redact irreversível faz parte do núcleo de confiança |
| PROM-010 | deferred | — | Editor amplo, notas e ferramentas adicionais contradizem o corte essencial do V1 |
| PROM-011 | required | CAP-AIOSON-CAPTURE-EDIT / AC-AIOSON-CAPTURE-EDIT-01 | Marcador numerado permanece no kit essencial |
| PROM-012 | deferred | — | Sessions e Quick Session persistentes ampliam domínio e lifecycle sem necessidade para o caminho capture-to-paste |
| PROM-013 | required | CAP-AIOSON-CAPTURE-ASSETS / AC-AIOSON-CAPTURE-ASSETS-02, AC-AIOSON-CAPTURE-ASSETS-04 | Histórico recente cobre reabertura, cópia, Keep, exclusão e restauração |
| PROM-014 | required | CAP-AIOSON-CAPTURE-ASSETS / AC-AIOSON-CAPTURE-ASSETS-01, AC-AIOSON-CAPTURE-ASSETS-03, AC-AIOSON-CAPTURE-ASSETS-04, AC-AIOSON-CAPTURE-ASSETS-05 | TTL padrão, Keep, defaults de armazenamento e salvamento permanente permanecem explícitos |
| PROM-015 | required | CAP-AIOSON-CAPTURE-TRUST / AC-AIOSON-CAPTURE-TRUST-01, AC-AIOSON-CAPTURE-TRUST-03; CAP-AIOSON-CAPTURE-EDIT / AC-AIOSON-CAPTURE-EDIT-03 | Privacidade é required por operação local, telemetria sem mídia e Redact destrutivo; Blur permanece deferred porque não garante remoção irreversível e o briefing/protótipo aprovados o colocam no Optional V1 |
| PROM-016 | required | CAP-AIOSON-CAPTURE-QUICK / AC-AIOSON-CAPTURE-QUICK-01, AC-AIOSON-CAPTURE-QUICK-02, AC-AIOSON-CAPTURE-QUICK-04, AC-AIOSON-CAPTURE-QUICK-05 | Processo residente único, launcher, atalhos configuráveis, tray e feedback discreto |
| PROM-017 | required | CAP-AIOSON-CAPTURE-SEQUENCE / AC-AIOSON-CAPTURE-SEQUENCE-01, AC-AIOSON-CAPTURE-SEQUENCE-03 | Overlay mostra estado, tempo, Stop e Cancel |
| PROM-017-MULTI | deferred | — | Região cruzando monitores, cursor avançado e countdown dependem do spike e não são required no V1 |
| PROM-018 | deferred | — | Smart Frames, change detection, deduplicação e Mark Frame ficam em V2 até haver dados de qualidade |
| PROM-019 | deferred | — | Copy Last Capture Path aparece no protótipo, mas continua Optional V1 e não é critério de release |
| PROM-020 | deferred | — | Drag & Drop, rename e Copy Current Session Paths dependem de sessions ou integrações adicionais |
| PROM-021 | deferred | — | Export, context.md e AI Context Package ficam em V2/Later |
| PROM-022 | required | CAP-AIOSON-CAPTURE-WINDOWS / AC-AIOSON-CAPTURE-WINDOWS-01, AC-AIOSON-CAPTURE-WINDOWS-03; CAP-AIOSON-CAPTURE-TRUST / AC-AIOSON-CAPTURE-TRUST-01 | O V1 é standalone; integração AIOSON é futura e opcional |
| PROM-023 | required | CAP-AIOSON-CAPTURE-QUICK / AC-AIOSON-CAPTURE-QUICK-01, AC-AIOSON-CAPTURE-QUICK-03 | A rapidez possui fluxo e orçamentos observáveis |
| PROM-024 | required | CAP-AIOSON-CAPTURE-SCREENSHOT / AC-AIOSON-CAPTURE-SCREENSHOT-01, AC-AIOSON-CAPTURE-SCREENSHOT-02; CAP-AIOSON-CAPTURE-EDIT / AC-AIOSON-CAPTURE-EDIT-03; CAP-AIOSON-CAPTURE-ASSETS / AC-AIOSON-CAPTURE-ASSETS-03; CAP-AIOSON-CAPTURE-TRUST / AC-AIOSON-CAPTURE-TRUST-02, AC-AIOSON-CAPTURE-TRUST-03 | Transforma DPI, paths, locks, crash, permissões e atalhos em comportamento verificável |
| PROM-025 | required | CAP-AIOSON-CAPTURE-WINDOWS / AC-AIOSON-CAPTURE-WINDOWS-01, AC-AIOSON-CAPTURE-WINDOWS-04 | Windows 11 é excelente primeiro alvo sem declarar ports automáticos |
| PROM-026 | required | CAP-AIOSON-CAPTURE-QUICK / AC-AIOSON-CAPTURE-QUICK-01; CAP-AIOSON-CAPTURE-EDIT / AC-AIOSON-CAPTURE-EDIT-01; CAP-AIOSON-CAPTURE-WINDOWS / AC-AIOSON-CAPTURE-WINDOWS-03 | Launcher de duas opções, editor essencial e exclusões impedem expansão ornamental |

## Current System Fit

| CAP | Existing behavior / evidence | Fit decision | Required product delta |
|---|---|---|---|
| CAP-AIOSON-CAPTURE-QUICK | `manifest.json` contém apenas nome, slug e versão, sem packages/systems/runtime; `.aioson/briefings/aioson-capture/prototype.html` simula tray, launcher e hotkeys sem registrar atalhos globais reais | new | Entregar acesso residente real com os estados e orçamentos aprovados |
| CAP-AIOSON-CAPTURE-SCREENSHOT | Não há `Cargo.toml`, código-fonte ou motor de captura; o protótipo limita Pointer Events à página e declara que não captura pixels externos | new | Entregar seleção e captura reais pelo entry point normal do aplicativo |
| CAP-AIOSON-CAPTURE-SEQUENCE | Não há gravação, temporizador ou geração de frames em produção; o protótipo apenas simula contador e frames | new | Entregar coleta limitada real sem depender de vídeo editável |
| CAP-AIOSON-CAPTURE-REVIEW | A review existe somente no HTML aprovado e reinicia no refresh; nenhum frame real é carregado ou persistido | new | Entregar revisão sobre frames realmente gerados, mantendo ordem e ações aprovadas |
| CAP-AIOSON-CAPTURE-EDIT | O editor do protótipo demonstra ferramentas e falha de save, mas não processa pixels, filesystem ou clipboard | new | Entregar edição essencial, Redact destrutivo e save-before-copy reais |
| CAP-AIOSON-CAPTURE-ASSETS | Não existe armazenamento, histórico ou limpeza; `manifest.json` não declara packages e `.aioson/context/project.context.md` confirma ausência de banco/estrutura do app | new | Entregar lifecycle local previsível sem exigir banco ou serviço externo |
| CAP-AIOSON-CAPTURE-TRUST | A CSP do protótipo bloqueia rede, porém não há runtime capaz de provar privacidade, permissões, crash recovery ou ausência de mídia em telemetria | new | Entregar as garantias no caminho nativo real e torná-las observáveis |
| CAP-AIOSON-CAPTURE-WINDOWS | `manifest.json` é metadata legado e não configura um aplicativo instalável; a inspeção encontrou `rustc 1.95.0`/`cargo 1.95.0`, mas nenhum `Cargo.toml`, `package.json`, `src/` ou framework instalado; `.aioson/context/project.context.md` mantém a distribuição standalone pendente | new | Entregar um aplicativo Windows 11 instalável e independente, preservando a fronteira explícita com Play e ambientes remotos |

## MVP scope

### Superfícies e objetos operacionais

| Object | Included lifecycle and actions | Management surface |
|---|---|---|
| Screenshot | selecionar, cancelar, capturar, editar, autosalvar, copiar imagem/path, Keep, salvar permanentemente, abrir pasta, excluir e restaurar | overlay, editor, toast e histórico |
| Recording | selecionar região, iniciar, acompanhar, parar, cancelar, recuperar parcial, tentar novamente e concluir em frames; nenhum arquivo de vídeo é produto do V1 | overlay de seleção/gravação e revisão |
| Frame | visualizar, selecionar/desmarcar, ampliar, remover/desfazer, editar, copiar path, Keep, excluir e restaurar | contact sheet/timeline, preview/editor e histórico |
| Temporary asset | ativo, TTL renovado, mantido, salvo permanentemente, exclusão pendente, lixeira, restaurado ou removido | histórico e configurações |
| Capture settings | launcher/atalhos, retenção, diretório e feedback; conflitos e diretório inválido bloqueiam salvamento | settings enxuto |

### Incluído no primeiro release

- Aplicativo standalone instalável no Windows 11, residente em background e acessível pelo tray.
- Launcher global com Capturar região e Gravar 30 s, mais atalhos diretos configuráveis.
- Screenshot e gravação com a mesma seleção livre por arraste e suporte essencial de teclado.
- Editor imediato com Redact, seta, retângulo, texto, marcador numerado e Undo.
- Autosave visível e Ctrl+C especializado em save-before-copy do path.
- Coleta de aproximadamente 1 fps, até 30 segundos e no máximo 30 frames.
- Revisão cronológica com seleção individual e em massa, preview, remoção/desfazer e cópia dos paths selecionados.
- Histórico recente local com busca/filtros simples, reabertura, Keep, salvar permanentemente, Show in Folder, exclusão e restauração.
- Retenção padrão de 24 horas; toda cópia renova TTL e Keep impede expiração.
- Estados de loading, vazio, sucesso, permissão negada, parcial, arquivo bloqueado, path ausente e falha de persistência.
- Operação offline e sem conta, upload ou mídia em telemetria.

### Boundaries de produto

- Ownership: um único usuário local; autenticação, tenant, colaboração e permissões por papel não se aplicam ao V1.
- Dados: PNGs, frames e preferências permanecem no dispositivo; o diretório e o TTL são visíveis.
- Entrada: hotkeys, região, diretório, seleção de frames e texto de anotação recebem validação e erro acionável.
- Histórico: é recente e local; busca/filtro são required, paginação e views salvas não se aplicam ao V1.
- Defaults de armazenamento: alterar diretório temporário ou retenção afeta novas capturas; ativos existentes continuam no path original e sob o lifecycle já visível, sem migração, expiração ou perda silenciosa.
- Rede: nenhuma dependência de rede participa do caminho central.

## Out of scope

- Captura de janela, monitor, todos os monitores, área anterior e regiões cruzando displays como garantia do primeiro release; podem entrar como Optional V1 após spike.
- Cursor avançado, countdown, Blur, crop e desenho livre como critérios required.
- Range selection, reordenação de frames e Redo.
- Arquivo de vídeo, áudio, codec, timeline de edição de vídeo ou exportação de vídeo.
- Sessions persistentes, Quick Session, notas por frame e Copy Current Session Paths.
- Copy Lines, JSON, Markdown, Prompt e Copy Last Capture Path como critérios de release.
- Smart Frames, deduplicação, change detection e Mark Frame.
- Drag & Drop, rename, ZIP/folder export, context.md e AI Context Package.
- Upload, sync, conta, integração direta com AIOSON/Play/Cockpit ou envio a um agente.
- Suporte prometido a WSL, containers, SSH, agentes remotos, macOS ou Linux.
- Atualização automática como requisito do núcleo; assinatura e estratégia de update são decisões de distribuição downstream.

## User flows

### 1. Screenshot anotado até o terminal

1. O usuário abre o launcher ou usa o atalho direto de screenshot.
2. Pressiona, arrasta livremente e solta sobre uma região válida.
3. O editor abre com o PNG; o usuário pode aplicar uma anotação ou Redact.
4. Autosave informa saving/saved. Ctrl+C força o save atômico e só então copia o path absoluto entre aspas.
5. O usuário cola o path em um terminal local suportado.

Falhas: seleção mínima permanece no overlay com orientação; Esc cancela sem histórico; permissão negada oferece recuperação; falha do PNG preserva o clipboard anterior e mantém retry no editor. O Ctrl+C especializado vale com foco no canvas/controles não textuais; campos de texto preservam a cópia convencional.

### 2. Sequência curta até paths selecionados

1. O usuário escolhe Gravar 30 s e desenha livremente a região.
2. Mouse up inicia a coleta; o overlay mostra REC, duração, Stop e Cancel.
3. Stop ou 30 segundos abre a revisão com frames em ordem cronológica.
4. O usuário amplia, seleciona, remove/desfaz e opcionalmente edita frames.
5. Copy Selected Paths salva revisões pendentes, renova TTL e copia paths entre aspas, separados por vírgula, na ordem temporal.

Falhas: Cancel não cria item; alvo perdido abre revisão parcial com aviso; zero frames mostra retry; frame inválido não pode ser selecionado/copied silenciosamente. Se qualquer revisão selecionada falhar ao persistir, o lote não altera o clipboard e identifica o frame que precisa de retry.

### 3. Reuso e lifecycle local

1. O histórico mostra screenshots e grupos de frames recentes, seus paths e retenção.
2. O usuário busca/filtra, reabre, copia, usa Keep, salva permanentemente, abre a pasta ou envia à lixeira.
3. A cópia renova o TTL em 24 horas; Keep remove expiração.
4. Arquivo bloqueado ou limpeza incompleta vira exclusão pendente com retry, nunca sucesso silencioso.

### 4. Primeiro uso e configuração

1. O estado vazio explica os atalhos e o diretório temporário.
2. Settings permite testar/configurar launcher e atalhos diretos, retenção e diretório.
3. Conflito de hotkey, diretório sem acesso ou valor inválido aparece inline e impede salvar a configuração inválida.

## Success metrics

| Metric | Release target | Measurement |
|---|---|---|
| Ativação warm do overlay | p95 ≤ 150 ms | benchmark no entry point normal em hardware Windows 11 alvo |
| Mouse up até preview de screenshot | p95 ≤ 500 ms | benchmark com regiões comuns e screenshot 4K |
| Limite de sequência | 0 sessões acima de 30 s ou 30 frames | testes de relógio + smoke real |
| Compatibilidade de path | 100% dos casos representativos coláveis e legíveis em PowerShell, CMD, Windows Terminal e Git Bash | matriz de paste/acesso com espaços e caracteres especiais |
| Coerência save-before-copy | 0 paths apontando para revisão antiga/PNG parcial; 0 alterações de clipboard após save falhar | testes de dirty state, lock, falta de espaço e smoke real |
| Retenção após cópia | 0 arquivos copiados removidos antes do novo TTL de 24 h; Keep não expira | testes de relógio, lock e reinício |
| Privacidade local | 0 uploads automáticos e 0 eventos de telemetria contendo mídia; Redact compartilhado não preserva pixels ocultos | inspeção de tráfego/logs + teste de pixel |
| Utilidade da amostragem | baseline documentada em cinco sequências representativas, incluindo eventos transitórios | teste de tarefa; Smart Frames só é reconsiderado com os resultados |

Qualquer relaxamento material dos dois orçamentos de latência volta ao owner com benchmark; eles não são alegações de desempenho já comprovado.

## Prototype contract

- status: current
- feature: aioson-capture
- prototype: .aioson/briefings/aioson-capture/prototype.html
- manifest: .aioson/briefings/aioson-capture/prototype-manifest.md
- identity: .aioson/context/identity.md
- binding screens/surfaces: launcher rápido, overlay de seleção, overlay de gravação, editor imediato, revisão temporal, histórico, settings, tray e toasts.
- binding interactions: `launcher.open`, `launcher.choose-mode`, `capture.region.draw`, `capture.region.release-to-editor`, `capture.editor.autosave`, `capture.editor.save-copy-path`, `capture.editor.save-failure`, `recording.region.draw`, `recording.release-start`, `recording.stop`, `recording.cancel`, `recording.partial-recovery`, `recording.zero-frame-retry`, `frame.toggle-selection`, `frame.bulk-selection`, `frame.preview`, `frame.remove`, `frame.undo-remove`, `frame.edit.redact`, `frame.edit.annotate`, `frame.edit.undo`, `frame.copy-selected-paths`, `frame.keep-selected`, `history.filter-search`, `history.expand`, `history.copy-refresh-ttl`, `history.delete-restore`, `settings.hotkey-conflict`, `settings.retention-folder`, `settings.save`, `tray.quick-actions`, `keyboard.navigation`.
- excluded historical references: none.

### Approved source-driven deviations

1. **Salvar permanentemente é required:** o protótipo não materializa essa ação. A implementação deve adicioná-la como ação secundária no detalhe/histórico; ela cria uma cópia durável, mostra o novo path e não invalida o arquivo temporário já copiado antes de seu TTL.
2. **Copy Last Capture Path permanece deferred:** embora demonstrado no tray do protótipo, não é critério de release e pode ficar oculto até Optional V1.
3. **Cursor permanece condicional/deferred:** a preferência demonstrada em settings pode ficar indisponível ou oculta enquanto o motor aprovado não comprovar suporte; countdown e cursor avançado continuam fora do required.
4. **Mock não é evidência de runtime:** layout, estados e interações são binding; captura, hotkeys, clipboard, filesystem e latência exigem o aplicativo real.
5. **`demo.state-toggle` é controle exclusivo do protótipo:** ele existe para inspecionar loading, vazio, erro e permissão negada, mas é explicitamente deferred como UI do produto. Os estados continuam required e devem surgir por condições reais/testes, sem um seletor de demonstração no release.

## Visual identity

- identity: `.aioson/context/identity.md`
- identity_status: project
- design skill: `interface-design`
- Direção binding: Precision & Density, registro Technical, trilho de evidência, contact sheet cronológica, path mono e tally vermelho funcional.
- Restrições: evidência antes do chrome; uma ação primária por superfície; local/TTL visíveis; profundidade por superfícies e bordas; sem dashboard SaaS, gradientes roxos, glow, paredes de cards ou aparência de editor de vídeo.
- Acessibilidade visual: foco perceptível, estados com texto/ícone/borda além de cor, layout utilizável em janela estreita e movimento reduzido.

## Open questions

| Question | Blocking | Owner / resolution path |
|---|---|---|
| Qual casca Rust e qual API nativa de captura vencem o spike de overlay, DPI, multi-monitor, exclusão do próprio app e testabilidade? | no para o PRD; bloqueia o plano final da fronteira nativa | Planner/engineering, comparando as alternativas já registradas em `researchs/aioson-capture-desktop-feasibility/summary.md` |
| Qual hardware Windows 11 define o benchmark de release e os limites aceitáveis de CPU, memória, I/O e disco? | no para o PRD; deve ser fixado antes da implementação do benchmark | Planner + owner; qualquer relaxamento material das metas volta ao owner |
| Qual combinação de instalador, assinatura e atualização será usada na primeira distribuição? | no para escopo; bloqueia publicação, não as fatias internas | Planner, preservando o contrato standalone e o manifest existente quando tocado |
| Captura de janela/monitor/área anterior entra no mesmo V1? | no; default é deferred | Só promover após spike provar baixo risco sem atrasar o núcleo |

Não há questão de produto blocking aberta para Sheldon.

## Acceptance Criteria

| AC | CAP | Observable behavior | Evidence |
|---|---|---|---|
| AC-AIOSON-CAPTURE-QUICK-01 | CAP-AIOSON-CAPTURE-QUICK | Com o processo residente, o launcher global aparece com somente Capturar região e Gravar 30 s, sem abrir/carregar a janela principal | teste de hotkey + smoke do aplicativo real |
| AC-AIOSON-CAPTURE-QUICK-02 | CAP-AIOSON-CAPTURE-QUICK | Launcher, screenshot direto e gravação direta são configuráveis e persistem após relaunch; conflito ou registro negado mostra erro inline, não salva a combinação inválida e preserva a última configuração válida | testes de conflito/permissão/relaunch + smoke real |
| AC-AIOSON-CAPTURE-QUICK-03 | CAP-AIOSON-CAPTURE-QUICK | Em hardware-alvo, ativação warm do overlay atende p95 ≤ 150 ms e mouse up até preview atende p95 ≤ 500 ms; benchmark preserva resultados warm/cold | benchmark reproduzível no caminho normal |
| AC-AIOSON-CAPTURE-QUICK-04 | CAP-AIOSON-CAPTURE-QUICK | Fechar a janela mantém o utilitário disponível no tray/atalhos; Exit encerra e desregistra atalhos sem processo órfão | teste de lifecycle + inspeção de processo |
| AC-AIOSON-CAPTURE-QUICK-05 | CAP-AIOSON-CAPTURE-QUICK | Há no máximo uma instância e uma operação de captura ativa por usuário: segunda inicialização reutiliza a residente, e novo trigger durante seleção/gravação focaliza ou informa o fluxo atual sem duplicar tray, hotkeys, captura ou limpeza | testes de instância/concurrency + inspeção de processo/tray |
| AC-AIOSON-CAPTURE-SCREENSHOT-01 | CAP-AIOSON-CAPTURE-SCREENSHOT | Mouse down ancora, arraste em qualquer direção mostra retângulo/dimensões e mouse up confirma; região mínima inválida permanece com orientação; Esc cancela sem item. Em arranjos com DPI misto e coordenadas virtuais negativas, uma região contida em um display produz coordenadas/pixels corretos; cruzar displays é rejeitado ou limitado antes da captura com explicação visível, pois não é garantia do V1 | testes de coordenadas/DPI + smoke em monitores alvo |
| AC-AIOSON-CAPTURE-SCREENSHOT-02 | CAP-AIOSON-CAPTURE-SCREENSHOT | Soltar uma região válida produz PNG único apenas da área escolhida, exclui chrome do Capture e abre imediatamente o editor; setas/Enter permitem confirmar por teclado | comparação de pixels + smoke real de teclado/foco |
| AC-AIOSON-CAPTURE-SCREENSHOT-03 | CAP-AIOSON-CAPTURE-SCREENSHOT | Copy Image coloca o PNG atual no clipboard; Salvar/copiar path coloca path absoluto entre aspas somente quando o arquivo existe e é legível | teste de clipboard/filesystem + paste real |
| AC-AIOSON-CAPTURE-SCREENSHOT-04 | CAP-AIOSON-CAPTURE-SCREENSHOT | `capture.region.open` é alcançável pelo launcher, tray, atalho direto e estado vazio; `capture.region.cancel` retorna sem criar arquivo ou histórico | teste de cada entrada + smoke de cancelamento |
| AC-AIOSON-CAPTURE-SCREENSHOT-05 | CAP-AIOSON-CAPTURE-SCREENSHOT | A confirmação compacta cobre `capture.toast.copy-path`, `capture.toast.copy-image`, `capture.toast.keep` e `capture.toast.open-folder`, com TTL/status visível e sem abrir obrigatoriamente a janela principal | teste de ações do toast + smoke real |
| AC-AIOSON-CAPTURE-SEQUENCE-01 | CAP-AIOSON-CAPTURE-SEQUENCE | A mesma seleção livre inicia a gravação no mouse up e mostra região, REC, tempo, Stop e Cancel sem cobrir materialmente o alvo; os PNGs gerados excluem shade, handles, chrome e HUD do Capture | smoke real + comparação de pixels |
| AC-AIOSON-CAPTURE-SEQUENCE-02 | CAP-AIOSON-CAPTURE-SEQUENCE | A coleta termina até 30 s, amostra aproximadamente 1 frame/s, nunca excede 30 PNGs e não cria vídeo/áudio como produto do V1 | testes de relógio/contagem + sessão real de 30 s |
| AC-AIOSON-CAPTURE-SEQUENCE-03 | CAP-AIOSON-CAPTURE-SEQUENCE | Stop/limite abre revisão; Cancel não cria histórico; perda do alvo ou interrupção inesperada preserva PNGs completos como recuperação parcial identificada; zero frames oferece retry e resíduos inválidos são limpos sem item fantasma | testes de stop/cancel/perda/crash/zero + smoke real |
| AC-AIOSON-CAPTURE-REVIEW-01 | CAP-AIOSON-CAPTURE-REVIEW | A revisão mostra thumbnail, índice e timestamp em ordem cronológica e permite selecionar/desmarcar individualmente, Select All e Deselect All por mouse e teclado | teste de ordenação/seleção + smoke acessível |
| AC-AIOSON-CAPTURE-REVIEW-02 | CAP-AIOSON-CAPTURE-REVIEW | O usuário amplia, edita, remove e desfaz remoção enquanto a revisão está aberta; frame inválido/ausente é identificado e não selecionado silenciosamente | testes de lifecycle de frame + smoke real |
| AC-AIOSON-CAPTURE-REVIEW-03 | CAP-AIOSON-CAPTURE-REVIEW | Copy Selected Paths fica indisponível sem seleção e, com seleção, salva todas as revisões pendentes antes de copiar paths absolutos entre aspas, separados por vírgula e ordenados no tempo, renovando cada TTL; se qualquer revisão falhar, o clipboard inteiro permanece anterior e a UI identifica o frame com retry | testes de lote/clipboard/ordem/TTL + paste real |
| AC-AIOSON-CAPTURE-EDIT-01 | CAP-AIOSON-CAPTURE-EDIT | Screenshot e frame oferecem exatamente Redact, seta, retângulo, texto, marcador numerado e Undo como kit required; ferramentas deferred não aparecem como completas | teste de inventário + smoke de cada ferramenta |
| AC-AIOSON-CAPTURE-EDIT-02 | CAP-AIOSON-CAPTURE-EDIT | Toda alteração/Undo inicia autosave e mostra saving, saved ou error sem exigir Save manual no caminho comum | teste de transição de estado + smoke visual |
| AC-AIOSON-CAPTURE-EDIT-03 | CAP-AIOSON-CAPTURE-EDIT | Com foco no canvas ou em controle não textual do editor, Ctrl+C força flush, achata anotações/Redact, grava PNG atomicamente, renova TTL e só então copia o path; campos de texto preservam a cópia convencional; lock, falta de espaço ou falha mantêm clipboard anterior e oferecem retry | testes de foco/dirty state/atomicidade/falhas + inspeção de pixels |
| AC-AIOSON-CAPTURE-EDIT-04 | CAP-AIOSON-CAPTURE-EDIT | Copy Image continua ação separada e sempre usa os pixels da revisão salva atual | teste de clipboard + comparação de imagem |
| AC-AIOSON-CAPTURE-EDIT-05 | CAP-AIOSON-CAPTURE-EDIT | `frame.edit.save` usa o mesmo autosave e contrato de persistência do screenshot, marca o frame como editado e nunca expõe Redact reversível no PNG compartilhável | testes de edição de frame + inspeção de pixels |
| AC-AIOSON-CAPTURE-ASSETS-01 | CAP-AIOSON-CAPTURE-ASSETS | Cada ativo temporário possui nome/path único, diretório local visível e TTL; nenhuma função central depende de banco, conta, rede ou upload | teste offline + inspeção de armazenamento/tráfego |
| AC-AIOSON-CAPTURE-ASSETS-02 | CAP-AIOSON-CAPTURE-ASSETS | Histórico recente sobrevive ao relaunch e permite buscar por título/path, filtrar Tudo, Screenshots, Sequências, Keep e Lixeira, expandir, reabrir, copiar, usar Keep, abrir pasta e restaurar; sem resultados permite limpar filtros e o primeiro uso vazio explica atalho e diretório | testes de histórico/filtros/relaunch + smoke de primeiro uso |
| AC-AIOSON-CAPTURE-ASSETS-03 | CAP-AIOSON-CAPTURE-ASSETS | TTL padrão é 24 h; toda cópia reinicia 24 h; Keep não expira; arquivo bloqueado vira exclusão pendente com retry e recuperação após reinício | testes de relógio/lock/crash + smoke de limpeza |
| AC-AIOSON-CAPTURE-ASSETS-04 | CAP-AIOSON-CAPTURE-ASSETS | Salvar permanentemente cria cópia durável em destino escolhido, mostra o novo path e preserva o temporário até seu TTL; excluir/restaurar funciona para ativos gerenciados sem apagar silenciosamente cópias permanentes | testes de save/delete/restore + inspeção de filesystem |
| AC-AIOSON-CAPTURE-ASSETS-05 | CAP-AIOSON-CAPTURE-ASSETS | Alterar diretório temporário ou retenção persiste após relaunch e só define novas capturas; itens existentes continuam apontando para o path original e mantêm TTL/Keep até seu próprio lifecycle, sem migração, expiração ou sumiço silencioso | testes de mudança de defaults/relaunch + inspeção de histórico/filesystem |
| AC-AIOSON-CAPTURE-TRUST-01 | CAP-AIOSON-CAPTURE-TRUST | O aplicativo funciona offline, não exige login e não envia mídia nem paths a rede/telemetria; qualquer integração futura permanece opt-in e fora do V1 | inspeção de rede/logs + execução offline |
| AC-AIOSON-CAPTURE-TRUST-02 | CAP-AIOSON-CAPTURE-TRUST | Permissão negada, conteúdo protegido/captura indisponível, alvo perdido, atalho em conflito, diretório inacessível, path ausente, arquivo bloqueado e falha de save são estados visíveis com ação de recuperação; nenhum deles apresenta PNG vazio/corrompido como sucesso | testes de injeção de falha + smoke visual |
| AC-AIOSON-CAPTURE-TRUST-03 | CAP-AIOSON-CAPTURE-TRUST | Cancelamento/crash não cria item fantasma; recuperação parcial é identificada; PNG compartilhável após Redact não contém pixels originais, camada reversível ou metadata capaz de recuperar a região ocultada | testes de crash/cancelamento + análise de pixels/metadata |
| AC-AIOSON-CAPTURE-TRUST-04 | CAP-AIOSON-CAPTURE-TRUST | Fluxos principais operam por teclado, foco permanece visível, estados não dependem só de cor e status relevantes são anunciados | auditoria de teclado/foco/semântica + smoke acessível |
| AC-AIOSON-CAPTURE-TRUST-05 | CAP-AIOSON-CAPTURE-TRUST | Reduced motion elimina movimento não essencial; em 1440×900 e em janela estreita de 500×860, ferramentas, status e ações finais permanecem utilizáveis sem overflow bloqueante; nenhuma fonte/asset externo é obrigatório | teste de preferência/resize nas dimensões binding + execução offline |
| AC-AIOSON-CAPTURE-TRUST-06 | CAP-AIOSON-CAPTURE-TRUST | Histórico, revisão e configurações distinguem loading, vazio, erro, permissão negada e conteúdo disponível; loading anuncia estado ocupado, erros preservam arquivos/configuração anterior e oferecem retry ou abertura do diretório sem exigir o seletor `demo.state-toggle` | testes de estado/falha + smoke visual pelo caminho real |
| AC-AIOSON-CAPTURE-WINDOWS-01 | CAP-AIOSON-CAPTURE-WINDOWS | Um instalador Windows 11 instala, inicia, atualiza e remove o app; primeira execução torna tray/atalhos disponíveis, upgrade preserva preferências e ativos gerenciados, e desinstalação não remove arquivos permanentes do usuário sem consentimento | instalação limpa/upgrade/uninstall em Windows 11 |
| AC-AIOSON-CAPTURE-WINDOWS-02 | CAP-AIOSON-CAPTURE-WINDOWS | Paths com espaços e caracteres especiais copiados pelo app são colados e lidos pelo agente/processo local em PowerShell, CMD, Windows Terminal e Git Bash | matriz de compatibilidade end-to-end |
| AC-AIOSON-CAPTURE-WINDOWS-03 | CAP-AIOSON-CAPTURE-WINDOWS | UI/documentação comunicam que WSL, containers, SSH, agentes remotos, macOS/Linux e integração AIOSON não fazem parte da promessa do V1 | inspeção de UI/help + testes negativos de escopo |
| AC-AIOSON-CAPTURE-WINDOWS-04 | CAP-AIOSON-CAPTURE-WINDOWS | Comportamentos compartilhados de captura, revisão, retenção e edição não exigem conceitos exclusivos do Windows; integrações específicas ficam substituíveis sem alegar ports automáticos | revisão de fronteira + testes dos comportamentos compartilhados |
