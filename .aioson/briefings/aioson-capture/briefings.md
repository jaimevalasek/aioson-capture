---
slug: "aioson-capture"
created_at: "2026-08-08T20:06:30.1373764-03:00"
updated_at: "2026-08-08T20:06:30.1373764-03:00"
source_plans:
  - "plans/plano.md"
methodology: "jtbd + cagan-discovery + operational-surface-scout"
---

# Briefing — AIOSON Capture

## Context

Desenvolvedores que trabalham com agentes multimodais frequentemente percebem um bug ou comportamento visual, interrompem o raciocínio para capturar a tela, procuram o arquivo salvo e só então conseguem fornecer contexto ao terminal. Quando o problema acontece ao longo de alguns segundos, um screenshot isolado é insuficiente e uma gravação convencional produz um vídeo que o terminal não consome diretamente.

O AIOSON Capture nasce como um aplicativo desktop standalone, local-first e Windows 11 first. Seu papel é transformar o que o usuário está vendo — ou acabou de ver — em poucos arquivos visuais locais, ordenados e prontos para colar como referências em Codex CLI, Claude Code e outros processos que tenham acesso ao mesmo filesystem.

**JTBD:** Quando observo um problema visual enquanto desenvolvo, quero capturar o estado ou a sequência relevante e disponibilizá-la imediatamente ao meu agente, para continuar depurando sem perder fluxo nem organizar arquivos manualmente.

Princípios confirmados:

- Rust no núcleo do produto.
- Operação independente do AIOSON Play/Cockpit, com integração futura opcional.
- Nenhum upload necessário para as funções centrais.
- Completo no essencial, clean e invisível durante a maior parte do tempo.
- “Capturar → selecionar → copiar referências → colar” é o caminho crítico.

## Problem

O problema não é a ausência de mais uma ferramenta de screenshot. É a fricção entre uma evidência visual transitória e o formato de contexto que um agente local consegue consumir.

Hoje, o usuário precisa combinar ferramentas separadas para capturar, salvar, localizar, filtrar e referenciar imagens. Em uma sequência temporal, ele ainda precisa decidir manualmente quais momentos representam o comportamento sem enviar dezenas ou centenas de frames redundantes. Essa fragmentação aumenta o tempo até a IA enxergar o problema, favorece perda de contexto e cria riscos de privacidade e retenção imprevisível.

O resultado desejado é:

1. Um screenshot útil chega ao clipboard como imagem ou caminho sem navegação por pastas.
2. Uma interação de até 30 segundos vira no máximo 30 frames revisáveis em ordem cronológica.
3. Uma única ação copia referências seguras e prontas para colar.
4. Arquivos permanecem locais, visíveis e sob uma política previsível de retenção.
5. O aplicativo não força criação de projeto, sessão, conta ou upload para o fluxo comum.

Ainda não existe baseline de tempo capture-to-paste, consumo de recursos ou taxa de frames úteis. Esses números precisam ser medidos; não devem ser inventados no PRD.

O framing perde força se, nos terminais priorizados, o path copiado não puder ser lido pelo agente ou se o fluxo não for materialmente mais rápido que a ferramenta nativa do Windows seguida de busca manual. Esses dois pontos são hipóteses falsificáveis e devem ser testados antes de ampliar o editor.

## Proposed solution

### Forma recomendada para o primeiro release

Um utilitário residente em tray, acionado por atalhos configuráveis, com quatro superfícies enxutas:

1. **Overlay de captura:** seleção de região e feedback claro de cancelamento/falha.
2. **Toast pós-screenshot:** Copy Image, Copy Path, Keep e Open Folder, sem abrir a janela principal por padrão.
3. **Overlay de gravação visual:** indicador discreto, contador até 30 segundos, Stop e Cancel.
4. **Revisão temporal:** grade/timeline cronológica com thumbnails, seleção, ampliação, remoção e Copy Selected Paths.

No primeiro release, “gravação” significa uma sessão limitada de coleta de frames, não criação de um vídeo editável. A decisão confirmada é amostrar aproximadamente um frame por segundo, limitar a saída a 30 e deixar o usuário selecionar os frames representativos em ordem cronológica. Ranking automático, deduplicação e detecção de mudança permanecem V2; sequências reais devem medir o risco de perder eventos transitórios.

### Núcleo recomendado do MVP

- Aplicativo instalável Windows 11, executado em background e acessível pelo tray.
- Screenshot de região; janela e monitor entram no MVP somente se o spike técnico confirmar baixo risco.
- PNG temporário com nome único e caminho absoluto.
- Copy Image e Copy Path com caminho entre aspas.
- Compatibilidade garantida no V1 para processos locais no Windows, incluindo PowerShell, CMD, Windows Terminal e Git Bash; WSL, containers, SSH e agentes remotos ficam fora da promessa inicial.
- Gravação visual de até 30 segundos e até 30 frames.
- Revisão cronológica, Select All, Deselect All, seleção individual, ampliação, remoção e desfazer remoção enquanto o modal estiver aberto.
- Copy Selected Paths no formato `"path1", "path2"`.
- Histórico recente mínimo, Keep, exclusão e Show in Folder.
- Limpeza automática com padrão inicial de 24 horas e falhas visíveis; Copy Path e Copy Selected Paths reiniciam o TTL para 24 horas a partir da cópia, enquanto Keep remove a expiração até exclusão explícita.
- Redact irreversível para remover informação sensível antes do compartilhamento.
- Após screenshot, gravação, revisão e cópia estarem estáveis, kit essencial de anotação no mesmo primeiro release: seta, retângulo, texto e marcador numerado, com uma experiência mínima de desfazer.
- Atalhos configuráveis com detecção de conflito.

### Interação rápida confirmada na rodada 2

- O utilitário permanece residente no tray e mantém o overlay preparado; a janela principal não participa do caminho acionado por atalho.
- Um atalho global abre um launcher mínimo com somente **Capturar região** e **Gravar 30 s**. Atalhos diretos configuráveis para os dois modos continuam disponíveis.
- Nos dois modos, mouse down ancora a primeira ponta, o arraste desenha livremente o retângulo e mouse up confirma uma área válida; uma seleção mínima inválida permanece no overlay com orientação acionável.
- No screenshot, mouse up captura a região e abre imediatamente o editor leve. Na gravação, mouse up fixa a mesma região, inicia a coleta de aproximadamente 1 fps e mantém Stop/Cancel até a revisão cronológica.
- Setas e Enter preservam um caminho de teclado para ajustar e confirmar a área; Esc cancela sem criar item.

### Contrato de autosave e Ctrl+C

- Cada alteração ou undo no editor dispara autosave da revisão compartilhável. O estado saving/saved/error é visível, sem exigir um Save manual no caminho comum.
- Dentro do editor, **Ctrl+C** significa **Salvar e copiar path**: força o flush da revisão atual, achata as anotações e o Redact no PNG, grava de modo atômico, renova o TTL para 24 horas e somente então copia o path absoluto entre aspas.
- Se a gravação falhar, o clipboard não muda e a interface mostra recuperação acionável. Copy Image permanece uma ação explícita separada.

### Sequência de entrega aprovada

1. **Fatia A — screenshot até path:** overlay de região, PNG local, Copy Image, Copy Path, tray e atalho.
2. **Fatia B — sequência até paths:** coleta temporal limitada, revisão cronológica e Copy Selected Paths.
3. **Fatia C — confiança e acabamento:** histórico, Keep, retenção, Redact, kit essencial de anotação e instalador Windows.

Cada fatia deve percorrer o caminho real de ponta a ponta e manter todos os itens aprovados no horizonte do V1.

### Baseline de falha e recuperação

- Cancelar screenshot ou gravação não cria item fantasma no histórico.
- Uma gravação parcialmente válida abre a revisão com os frames recuperados e um aviso; zero frames oferece retry acionável.
- Permissão negada, alvo perdido, atalho em conflito e arquivo bloqueado são estados visíveis, não falhas silenciosas.
- Um path recém-copiado não pode desaparecer por limpeza automática durante uma janela de retenção documentada.
- O histórico vazio explica o primeiro atalho e o diretório temporário sem exigir onboarding longo.

### Optional V1, somente após o escopo aprovado estar estável

- Captura de janela, monitor e área anterior.
- Copy Last Capture Path.
- Cursor on/off e countdown.
- Blur, crop e desenho livre se não comprometerem o desempenho nem o prazo do núcleo.

### V2 / Later

- Sessions persistentes, notas por frame e Copy Current Session Paths.
- Copy as Prompt, JSON, Markdown e geração de `context.md`.
- Smart Frames, detecção de mudança, deduplicação e Mark Frame.
- Exportação ZIP/folder e AI Context Package.
- Drag & Drop, renomeação avançada e integração direta com AIOSON.
- macOS e Linux por adaptadores de plataforma. O V1 deve impedir que APIs Windows escapem da fronteira nativa de captura, hotkeys, tray, clipboard e paths, preservando domínio e fluxos compartilhados. Isso reduz retrabalho futuro, mas cada port ainda exigirá implementação, permissões, empacotamento e testes próprios; será viável, não automático nem necessariamente fácil.

### Alternatives considered

- **Gravar vídeo completo e extrair frames:** preserva maior fidelidade, mas adiciona codec, I/O e estados de falha que não entregam valor direto ao terminal; não recomendado inicialmente.
- **Selecionar frames automaticamente desde o MVP:** reduz trabalho manual, mas exige heurística e testes de qualidade ainda inexistentes; deferido.
- **Enviar direto para uma plataforma de IA:** encurta um fluxo específico, mas viola a independência e aumenta integrações; deferido.

## Themes

### 1. Captura até o terminal sem fricção

O caminho comum deve exigir poucas ações, retornar o foco ao terminal e produzir referências compatíveis com paths contendo espaços e caracteres especiais. O valor depende menos da quantidade de modos e mais da previsibilidade do caminho Capture → Copy Path → Paste.

### 2. Contexto temporal limitado e compreensível

A gravação visual precisa tornar uma sequência curta legível, preservar ordem e impedir explosão de arquivos. O usuário mantém autoridade final sobre os frames; automação entra apenas quando sua qualidade puder ser comprovada.

### 3. Privacidade e ciclo de vida local

Capturas podem conter código, credenciais e dados de clientes. O produto precisa indicar onde salva, quando remove, o que está protegido por Keep e como reage quando um arquivo está em uso ou não pode ser excluído.

### 4. Ferramenta invisível, estados visíveis

Tray e atalhos reduzem interrupção, mas gravação, permissões, conflito de hotkey, falha do alvo e limpeza precisam de feedback acionável. “Clean” não pode significar esconder estados críticos.

## Risks

| Categoria | Risco específico | Tratamento no fluxo seguinte |
|---|---|---|
| Value | Paths locais só funcionam quando o agente compartilha acesso ao filesystem; “qualquer terminal” pode falhar em WSL, container, SSH ou agente remoto. | Fronteira confirmada no V1: processos locais no Windows. Testar PowerShell, CMD, Windows Terminal e Git Bash; comunicar WSL, containers e remoto como fora de escopo. |
| Value | Um editor amplo pode consumir esforço sem reduzir o principal tempo capture-to-paste. | Entregar somente Redact, seta, retângulo, texto e marcador numerado após estabilizar o pipeline; medir uso antes de expandir. |
| Usability | Amostragem de 1 fps pode perder um erro transitório; 30 thumbnails também podem exigir revisão demais. | Testar sequências reais e oferecer feedback de duração/quantidade sem antecipar Smart Frames. |
| Usability | Muitos modos, formatos de cópia e ações pós-captura podem transformar uma ferramenta rápida em painel de opções. | Uma ação primária por superfície; opções secundárias em menu progressivo. |
| Feasibility | Captura de região, janela, HDR, DPI misto, monitores rotacionados e cursor têm comportamentos diferentes no Windows. | Spike comparando Windows.Graphics.Capture e Desktop Duplication antes do plano final. |
| Feasibility | A janela/overlay do próprio Capture pode aparecer no frame ou interferir no alvo. | Provar ocultação/exclusão e transições de foco no caminho real do aplicativo. |
| Feasibility | Limpeza pode disputar com preview, clipboard ou um agente ainda lendo o arquivo. | Reiniciar o TTL de 24 horas a cada cópia, preservar Keep sem expiração e modelar retry/exclusão pendente para arquivos bloqueados. |
| Viability / trust | Capturar credenciais sem um Redact confiável ou manter arquivos além do esperado prejudica a confiança. | Local-first, telemetria sem mídia, redação destrutiva e retenção explícita. |
| Viability | Installer, assinatura e atualização do Windows podem se tornar trabalho de produto, não apenas build. | Planejar distribuição e assinatura separadamente do motor de captura. |
| Feasibility | Rust compartilhado não torna captura, permissões, hotkeys, tray e empacotamento automaticamente portáveis para macOS/Linux. | Isolar integrações nativas atrás de adaptadores desde o V1 e manter domínio, retenção e revisão independentes do SO; estimar e testar cada port separadamente. |
| Usability / performance | Cold start, abertura da janela principal ou trabalho síncrono de PNG/I/O pode tornar o atalho perceptivelmente lento e destruir o principal ganho de fluxo. | Manter processo residente e overlay pré-aquecido; separar UI de encoding/I/O; validar como metas iniciais p95 de até 150 ms para mostrar o overlay e até 500 ms entre mouse up e preview em hardware Windows 11 alvo. As metas são orçamento falsificável, não desempenho já comprovado. |
| Correctness / trust | Ctrl+C pode copiar um path antes que a revisão atual tenha sido persistida, entregando pixels antigos ou um arquivo incompleto ao agente. | Autosave visível e escrita atômica; Ctrl+C força o flush, só altera o clipboard após sucesso e mantém erro acionável quando o PNG não pode ser gravado. |
| Risk of inaction | O usuário continua improvisando com ferramentas genéricas, perde fluxo e fornece contexto visual incompleto às LLMs. | Validar cedo o caminho capture-to-paste antes de investir nas expansões. |

Fontes oficiais confirmam que o Windows fornece APIs para frames de janela/tela e que Tauri é uma casca viável para tray, atalhos e clipboard; elas não eliminam o spike do motor de captura. Ver `researchs/aioson-capture-desktop-feasibility/summary.md`.

## Identified gaps

| Gap | Estado atual | Estado desejado | Evidência necessária |
|---|---|---|---|
| Motor de captura | nenhum código ou dependência validada | adapter Rust funcional no Windows 11 | spike com região, janela, monitor, cursor, DPI/HDR e cancelamento |
| “Melhores frames” | decisão confirmada: amostragem temporal previsível + seleção humana | validar se aproximadamente 1 fps e até 30 frames preservam evidência útil | teste com fluxos reais, incluindo erros transitórios |
| Compatibilidade de terminal | fronteira confirmada: processos locais no Windows; WSL, containers e remoto fora do V1 | matriz validada para PowerShell, CMD, Windows Terminal e Git Bash | ensaio de paste e acesso real ao arquivo em cada ambiente suportado |
| Seleção livre de região | decisão confirmada: screenshot e gravação usam mouse down + arraste + mouse up | overlay nativo preciso em DPI misto e multi-monitor, com cancelamento e seleção mínima segura | teste de coordenadas, foco, Pointer Events equivalentes e APIs nativas no hardware-alvo |
| Save-before-copy | decisão confirmada: autosave e Ctrl+C atômico no editor | nenhum path aponta para revisão antiga ou PNG parcial; falha não altera clipboard | testes de dirty state, escrita atômica, Redact achatado, lock, falta de espaço e retry |
| Desempenho | sem baseline nativo; metas iniciais confirmadas de p95 até 150 ms para overlay e 500 ms para preview | orçamento validado de CPU, memória, I/O e latência no processo residente | benchmark cold/warm em hardware-alvo, incluindo screenshot 4K e sessão de 30 segundos |
| Retenção | decisão confirmada: cada cópia reinicia TTL de 24 horas; Keep não expira | retry, exclusão pendente e recuperação de crash coerentes com a regra | testes de relógio, lock e crash |
| Casca desktop | Rust confirmado; framework não escolhido | escolha baseada em UI, integração nativa, instalador e testes | comparação curta Tauri 2 versus alternativa Rust |
| Editor | corte confirmado: Redact, seta, retângulo, texto e marcador numerado após o pipeline estável | kit essencial utilizável sem virar editor pesado | protótipo + teste de tarefa, teclado e desfazer |
| Linguagem visual | `interface-design` e direção clean confirmadas, sem identidade ou protótipo | protótipo próprio aprovado para toast, review, history e settings | Briefing Refiner deve criar e submeter o protótipo ao owner |
| Distribuição | standalone confirmado, manifest Play legado presente | fronteira persistente e instalador Windows coerentes | decisão técnica documentada antes da implementação |

## Sources

### Source Inventory

| Source | Path | Fingerprint | Type | Role | Usage | Purpose |
|---|---|---|---|---|---|---|
| SRC-001 | `plans/plano.md` | `sha256:4A448FB5FEA07D5CA14D5C67789B2EEEFD0ADE1B8E10A3405F25B78DBA805D7E` | documentation | primary_product_brief | consulted | Visão, fluxos, limites, MVP sugerido, evoluções, riscos e plataforma inicial. |

### Conversational and research evidence

- **CONV-001 — owner, 2026-08-08:** Rust, capturas e frames para contexto em terminais, com equilíbrio entre qualidade, efetividade e simplicidade clean.
- **CONV-002 — owner, 2026-08-08:** confirmou seleção livre por clique e arraste para screenshot e sequência, screenshot direto ao editor, autosave com Ctrl+C para salvar/copiar path, launcher residente e velocidade como requisito central.
- **RES-001:** `researchs/aioson-capture-desktop-feasibility/summary.md`, fontes primárias Microsoft e Tauri consultadas em 2026-08-08.

### Source Promise Map

| Promise | Source | Approved intent | State |
|---|---|---|---|
| PROM-001 | SRC-001, CONV-001 | Transformar evidência visual em contexto utilizável por agentes locais. | required |
| PROM-002 | SRC-001 | Operar local-first, sem upload ou conta para funções centrais. | required |
| PROM-003 | SRC-001, CONV-002 | Capturar região por arraste livre, abrir o editor ao soltar e oferecer Copy Image, save-before-copy do path, Keep e Open Folder. | required |
| PROM-004 | SRC-001 | Considerar janela, monitor, todos os monitores e área anterior após viabilidade comprovada. | deferred |
| PROM-005 | SRC-001, CONV-001, CONV-002 | Selecionar livremente a região e coletar nela uma sequência visual limitada a 30 segundos e no máximo 30 frames. | required |
| PROM-006 | SRC-001 | Revisão cronológica com timeline, thumbnails, seleção, ampliação e remoção. | required |
| PROM-007 | SRC-001 | Copiar paths absolutos selecionados, entre aspas e separados por vírgula. | required |
| PROM-008 | SRC-001 | Copy Lines, JSON, Markdown e Prompt. | deferred |
| PROM-009 | SRC-001 | Disponibilizar Redact seguro no núcleo para remover informação sensível. | required |
| PROM-010 | SRC-001 | Editor completo, notas por frame e conjunto amplo de ferramentas. | deferred |
| PROM-011 | SRC-001 | Marcador numerado como anotação de alto valor para debugging. | required |
| PROM-012 | SRC-001 | Sessions e Quick Session persistentes. | deferred |
| PROM-013 | SRC-001 | Histórico recente com reabertura, cópia, Keep e exclusão. | required |
| PROM-014 | SRC-001 | Arquivos temporários com limpeza previsível, padrão sugerido de 24 horas, Pin/Keep e save permanente. | required |
| PROM-015 | SRC-001 | Privacidade local, sem telemetria de imagens, com Blur/Redact acessíveis. | required |
| PROM-016 | SRC-001, CONV-002 | Utilitário residente, launcher global de duas opções, atalhos diretos configuráveis, system tray e feedback discreto. | required |
| PROM-017 | SRC-001 | Overlay discreto com estado, tempo, Stop e Cancel durante a gravação. | required |
| PROM-017-MULTI | SRC-001 | Captura multi-monitor, região atravessando telas, cursor avançado e countdown. | deferred |
| PROM-018 | SRC-001 | Smart Frames, change detection e Mark Frame. | deferred |
| PROM-019 | SRC-001 | Copy Last Capture Path para retorno imediato ao terminal. | deferred |
| PROM-020 | SRC-001 | Drag & Drop, rename e Copy Current Session Paths. | deferred |
| PROM-021 | SRC-001 | Export, `context.md` e AI Context Package. | deferred |
| PROM-022 | SRC-001 | Funcionar standalone e manter integração direta com AIOSON como evolução opcional. | required |
| PROM-023 | SRC-001, CONV-001, CONV-002 | UX veloz, simples e precisa, com overlay pré-aquecido e metas iniciais de latência validadas por benchmark. | required |
| PROM-024 | SRC-001, CONV-002 | Tratar desempenho, seleção livre, DPI, resoluções, save-before-copy atômico, caminhos, locks, crash, permissões e conflitos de atalho. | required |
| PROM-025 | SRC-001 | Entregar excelente experiência no Windows 11 sem bloquear macOS/Linux por acoplamento desnecessário. | required |
| PROM-026 | SRC-001, CONV-001 | Evitar funcionalidades apenas interessantes e manter o escopo incremental. | required |

## Additional files

- `.aioson/briefings/aioson-capture/expansion-scout.md` — mapa exploratório de superfície e cortes.
- `researchs/aioson-capture-desktop-feasibility/summary.md` — viabilidade técnica com fontes primárias.

## Open questions

### Decisões confirmadas na rodada 1

1. **Frames do primeiro release:** amostragem temporal previsível de aproximadamente 1 fps, até 30 frames, seguida de curadoria humana. Smart Frames, ranking e deduplicação permanecem V2.
2. **Compatibilidade inicial:** processos locais no Windows — PowerShell, CMD, Windows Terminal e Git Bash. WSL, containers, SSH e agentes remotos não fazem parte da promessa do V1.
3. **Editor do primeiro release:** Redact, seta, retângulo, texto e marcador numerado, entregues após a estabilidade do pipeline capture-to-paste.
4. **Retenção após cópia:** Copy Path e Copy Selected Paths reiniciam o TTL para 24 horas; Keep mantém o arquivo sem expiração até exclusão explícita.
5. **Estratégia de entrega:** três fatias verticais — screenshot até path; sequência até paths selecionados; confiança e acabamento.
6. **Portabilidade futura:** macOS e Linux permanecem posteriores. O V1 deve isolar integrações nativas por adaptadores para reduzir retrabalho, sem prometer que novos ports serão automáticos ou triviais.

### Decisões confirmadas na rodada 2

1. **Seleção livre:** screenshot e gravação usam mouse down, arraste livre e mouse up. Screenshot segue diretamente ao editor; gravação começa na região escolhida e termina na revisão.
2. **Editor e clipboard:** alterações usam autosave; Ctrl+C força save/achatamento atômico, renova TTL e copia o path entre aspas somente após sucesso. Copy Image permanece separado.
3. **Ativação e velocidade:** processo residente com overlay preparado, launcher global de duas opções e atalhos diretos. Metas iniciais: p95 até 150 ms para exibir o overlay e até 500 ms de mouse up ao preview, sujeitas a benchmark real.

### Questões ainda abertas

1. **[research-able]** Qual casca desktop Rust e qual API de captura oferecem melhor combinação de overlay, tray, instalador, multi-monitor e testabilidade?
   - Owner: engineering/Planner. Path: spike curto Tauri 2 + Windows.Graphics.Capture versus alternativa selecionada.
2. **[testable]** As metas iniciais de p95 até 150 ms para overlay e 500 ms para preview são sustentáveis no hardware Windows 11 alvo, e qual número de frames mantém a revisão leve?
   - Owner: Product + engineering. Path: benchmark warm/cold e cinco tarefas representativas; qualquer relaxamento material volta ao owner com evidência.
3. **[testable]** Quais limites de CPU, memória, I/O e tamanho de arquivo mantêm uma sessão de 30 segundos invisível ao fluxo de desenvolvimento?
   - Owner: engineering. Path: benchmark em hardware Windows 11 alvo.
4. **[testable]** O protótipo com launcher, arraste livre, editor imediato, autosave, Ctrl+C e revisão mantém teclado, foco, escala e recuperação claros sem parecer um editor pesado?
   - Owner: Briefing Refiner + owner. Path: revisar o protótipo `interface-design` atualizado em navegador real antes da aprovação.
5. **[out-of-scope]** Quais APIs e permissões serão usadas em macOS e Linux?
   - Owner: futuro ciclo de produto. Não bloqueia Windows 11; a arquitetura do V1 apenas preserva uma fronteira de adaptação.
6. **[research-able]** Qual estratégia de assinatura, instalador e atualização é adequada para a primeira distribuição Windows?
   - Owner: Planner. Path: pesquisa de distribuição depois que a casca desktop for escolhida.
