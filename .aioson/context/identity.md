---
scope: brand
kind: identity
product: aioson-capture
status: draft
source: intent-first
design_skill: interface-design
generated_by: briefing-refiner
updated_at: 2026-08-09
---

# Identidade de interface — AIOSON Capture

## Contexto do produto e intenção de UI

O AIOSON Capture é um instrumento desktop local para desenvolvedores transformarem evidência visual em contexto imediatamente utilizável por agentes no terminal. A interface deve desaparecer durante o trabalho comum e aparecer com precisão quando houver captura, revisão, privacidade ou recuperação a resolver.

### Checkpoint de intenção

- **Pessoa:** desenvolvedor no Windows, alternando entre IDE, browser e terminal durante uma depuração, com baixa tolerância a interrupções.
- **Tarefa:** capturar um estado ou uma sequência curta, selecionar a evidência, ocultar informação sensível e copiar paths legíveis pelo agente local.
- **Sensação:** uma bancada de inspeção compacta — tão direta quanto uma ferramenta nativa, com a legibilidade de uma contact sheet e a precisão de um terminal.

## Conceitos do domínio

1. Mira e área de seleção.
2. Contact sheet de frames em ordem temporal.
3. Cursor e path de terminal.
4. Tally vermelho de gravação.
5. Evidência fixada por Keep.
6. Relógio de expiração e limpeza.
7. Redação irreversível de conteúdo sensível.

## Mundo de cor

- Grafite de monitor desligado: base silenciosa e pouco reflexiva.
- Ardósia de ferramentas nativas: superfícies e separadores.
- Verde-sinal de cursor/seleção: ação primária e evidência escolhida.
- Vermelho de tally: gravação, Redact e perigo.
- Âmbar de retenção: expiração, conflito e recuperação.
- Ciano de informação: paths, estados informativos e foco secundário.

## Design pillars

1. **Evidência antes de chrome:** previews, timestamps e paths carregam a hierarquia.
2. **Invisível no fluxo, explícito no risco:** o app some no trabalho comum e mostra retenção, privacidade e falhas quando importam.
3. **Densidade com leitura:** controles compactos, porém com uma ação primária inequívoca por superfície.
4. **Local é um estado visível:** filesystem, TTL e ausência de upload nunca ficam implícitos.

## Direção visual

- **Direção:** Precision & Density.
- **Registro estético:** Technical.
- **Tese:** alta densidade com hierarquia inequívoca; os dados visuais, timestamps e paths constituem a textura da interface.
- **Signature move — trilho de evidência:** uma linha funcional com ticks temporais liga o estado de captura, a posição dos frames, a seleção atual e a ação final de copiar paths. Ela aparece no overlay de gravação, na revisão e no detalhe do histórico.
- **Antiobjetivos:** dashboard genérico com sidebar e métricas; paredes de cards; gradientes roxos; glows decorativos; excesso de pills; sombras; grandes áreas vazias sem função; aparência de editor de vídeo profissional.

## Signature moves

- **Trilho de evidência:** conecta captura, tempo, seleção, retenção e cópia por uma linha funcional com ticks.
- **Contact sheet cronológica:** a própria sequência de screenshots é a superfície principal de decisão.
- **Path como textura:** strings mono, TTL e timestamps tornam o filesystem visível sem criar decoração.
- **Viewfinder e tally:** a marca deriva da seleção de região; vermelho aparece somente quando há gravação ou perigo.

## Tokens

### Checkpoint de decisão

> Depth: somente bordas • Surfaces: base / surface / elevated / sunken • Borders: rgba(231,240,248,0.09), forte rgba(166,239,112,0.62) • Spacing: base 4 px • Radius: 4 / 8 / 12 px • Controls: 32 px, ação dominante 36 px • Type: Segoe UI Variable + Cascadia Mono, 11 / 12 / 14 / 18 / 24 px • Motion: 120 ms ease-out, apenas opacity/transform

## Palette

- `background/base`: `#090d11`
- `background/surface`: `#0f151c`
- `background/elevated`: `#151e27`
- `background/sunken`: `#070a0e`
- `foreground/primary`: `#eef4f8`
- `foreground/secondary`: `#aab7c3`
- `foreground/muted`: `#74818d`
- `border/default`: `rgba(231, 240, 248, 0.09)`
- `border/strong`: `rgba(166, 239, 112, 0.62)`
- `signal/select`: `#a6ef70` — seleção, CTA e trilho de evidência
- `signal/select-ink`: `#11180d` — conteúdo sobre seleção
- `path/info`: `#69c7dd` — paths e informação de filesystem
- `keep/green`: `#72d6a0` — retenção sem expiração e disponibilidade local
- `expiry/amber`: `#f0bd62` — TTL, conflito e recuperação
- `tally/record`: `#f06f78` — gravação ativa
- `semantic/danger`: `#f06f78` — exclusão e Redact

## Typography

- UI: `"Segoe UI Variable", "Segoe UI", system-ui, sans-serif`.
- Dados e paths: `"Cascadia Mono", "SFMono-Regular", Consolas, monospace`.
- Título de página: 24 px / 650; título de seção: 14 px / 600; corpo: 12 px / 400; meta: 11 px / 400; dados: 11 px / 500.
- Usar números tabulares para duração, índice e tamanho.

## Spacing

- Escala: 4, 8, 12, 16, 24 e 32 px.

## Radius

- Raios: 4 px para tags/controles pequenos, 8 px para controles e painéis, 12 px para modais.

## Depth

- Profundidade somente por mudança de superfície e bordas; nenhum box-shadow.

## Motion

- Feedback de controles e toasts: 120 ms ease-out.
- Entrada de modal/overlay: 160 ms ease-out por opacity e translate.
- Sem animação de layout; `prefers-reduced-motion` desabilita transições.

## Component structure notes

- **Chrome:** barra superior compacta com marca, estado local, navegação curta e ações de captura; sem sidebar persistente.
- **Launcher rápido:** modal mínimo de duas linhas — Capturar região e Gravar 30 s — com descrição curta e atalhos diretos; nenhuma navegação, histórico ou configuração compete com a escolha.
- **Trilho de evidência:** linha horizontal com ticks, timestamps e estados por texto/ícone, nunca apenas por cor.
- **Frame:** thumbnail 16:9 com índice e tempo no topo; seleção por borda forte + check; ações aparecem no foco/hover e permanecem acessíveis por teclado.
- **Linha de histórico:** preview, tipo, horário, retenção, path truncado e ações em uma linha; detalhe expande abaixo, sem card aninhado.
- **Toast de captura:** uma ação primária, ações secundárias compactas e TTL visível.
- **Modal de anotação:** canvas dominante, toolbar essencial de cinco ferramentas, Undo, autosave visível e uma ação final Salvar e copiar path; nada de timeline ou propriedades avançadas.
- **Settings:** grupos por divisores, labels externos, controles de 32 px e erro inline.
- **Estados:** loading, vazio, erro, permissão negada e sucesso têm ação de recuperação explícita.

## Restrições e continuidade

- A aplicação alvo é Windows 11 first, mas a composição não deve depender de padrões impossíveis de reproduzir em macOS/Linux.
- O protótipo é responsivo para inspeção em viewport estreito, embora o produto seja desktop.
- Nenhuma mídia, fonte ou biblioteca externa é necessária para reproduzir a identidade.
- A casca desktop ainda será decidida; a identidade descreve comportamento e aparência, não escolhe framework.
