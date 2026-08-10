---
feature: aioson-capture
status: approved
identity: .aioson/context/identity.md
design_skill: interface-design
prototype_mode: canonical-briefing
updated_at: 2026-08-09
approved_at: 2026-08-09T02:22:15.648Z
---

# Manifesto do protótipo — AIOSON Capture

> **Mock only — refresh resets, no backend.** Este protótipo demonstra o contrato visual, as interações e os estados do produto. Não executa captura nativa, não registra hotkeys globais, não cria ou remove arquivos reais e não comprova integração Rust.

## Visual direction

- **Tese:** uma bancada técnica de inspeção que aparece quando o desenvolvedor precisa transformar evidência visual em paths, com alta densidade e hierarquia inequívoca.
- **Direção:** Precision & Density.
- **Registro:** Technical.
- **Antiobjetivos:** dashboard SaaS genérico; sidebar com métricas; paredes de cards; gradientes roxos; glows; sombras; excesso de pills; aparência de editor de vídeo profissional.
- **Signature move:** o **trilho de evidência** conecta visualmente captura, ticks temporais, frames selecionados, retenção e a ação final de copiar paths.
- **Outras decisões reconhecíveis:** contact sheet cronológica; path mono como textura; marca em forma de viewfinder; tally vermelho funcional; janela principal sem sidebar persistente.

## Screen inventory

| Core object | Route / surface | Management surface | Reachable states |
|---|---|---|---|
| Screenshot | launcher, `#/capture`, editor imediato e `#/history` | desenhar região livre por clique e arraste, soltar para capturar, anotar com autosave, salvar/copiar path, copiar imagem, Keep, abrir pasta, excluir e restaurar | desenhando, salvando, salva, falha de save, editada, mantida, lixeira, erro, permissão negada e sucesso |
| Recording | launcher, seleção em `#/capture`, `#/recording` e `#/review` | desenhar livremente a região, soltar para iniciar, parar, cancelar, simular alvo perdido, revisar ou tentar novamente | selecionando região, gravando a área demarcada, limite temporal, parcial recuperável, cancelada, zero frames, erro e permissão negada |
| Frame | grade/timeline em `#/review`, preview e editor | ampliar, selecionar, selecionar todos, remover/desfazer, Redact/anotar, copiar paths e Keep | selecionado, desmarcado, removido, editado, parcial, vazio e erro |
| Temporary asset | linhas expansíveis em `#/history` e retenção em `#/settings` | renovar TTL na cópia, Keep sem expiração, lixeira/restauração, pasta e retry demonstrável | ativo, mantido, exclusão pendente, excluído, restaurado, path indisponível e sucesso |
| Capture settings | `#/settings` | editar/testar launcher global, atalhos diretos, retenção, diretório, cursor, toast e salvar | padrão, customizado, conflito entre três atalhos, diretório inacessível, permissão negada e salvo |
| Tray / application chrome | launcher por `Ctrl+Shift+Space` e menu acionável em todas as rotas de janela | escolher captura/gravação, usar atalhos diretos, copiar último path, abrir histórico/configurações e fechar janela mantendo background | launcher aberto/fechado, tray aberto/fechado, local ativo e confirmação por toast |

## Core interactions

- `launcher.open` — Ctrl+Shift+Space, CTA ou tray abrem somente Capturar região e Gravar 30 s, sem carregar outra superfície.
- `launcher.choose-mode` — cada opção entra no mesmo overlay de seleção com a intenção correspondente.
- `capture.region.open` — CTA, tray, launcher, atalho direto ou estado vazio abrem o overlay de screenshot.
- `capture.region.draw` — Pointer Events modelam mouse down, arraste livre, dimensão ao vivo e mouse up; setas e Enter permanecem como suporte de teclado.
- `capture.region.release-to-editor` — mouse up válido cria a captura e abre imediatamente o editor leve.
- `capture.region.cancel` — volta ao histórico sem criar item.
- `capture.editor.autosave` — adicionar ou desfazer uma anotação mostra saving e conclui o autosave simulado.
- `capture.editor.save-copy-path` — Ctrl+C ou o CTA forçam a revisão salva, renovam o TTL e copiam o path absoluto entre aspas.
- `capture.editor.save-failure` — falha de gravação desabilita o CTA e impede alteração do clipboard até recuperação.
- `capture.toast.copy-path` — copia path entre aspas e renova o TTL para 24 horas.
- `capture.toast.copy-image` — demonstra a cópia de PNG para o clipboard.
- `capture.toast.keep` — alterna retenção sem expiração.
- `capture.toast.open-folder` — demonstra abertura do diretório local.
- `recording.region.draw` — gravação reutiliza a seleção livre, em vez de iniciar sobre uma área implícita.
- `recording.release-start` — mouse up válido fixa a região, inicia o contador e coleta aproximadamente um frame por segundo.
- `recording.stop` — encerra a coleta e abre a revisão cronológica.
- `recording.cancel` — usa confirmação própria e descarta a tentativa sem item fantasma.
- `recording.partial-recovery` — preserva frames válidos quando o alvo é perdido.
- `recording.zero-frame-retry` — mostra estado vazio acionável e permite gravar novamente.
- `frame.toggle-selection` — seleciona ou desmarca individualmente por botão e trilho.
- `frame.bulk-selection` — seleciona ou desmarca todos os frames válidos.
- `frame.preview` — abre visualização ampliada com metadados e path.
- `frame.remove` — remove um frame da revisão sem apagar silenciosamente.
- `frame.undo-remove` — restaura os frames removidos durante a revisão.
- `frame.edit.redact` — posiciona redação destrutiva simulada.
- `frame.edit.annotate` — posiciona seta, retângulo, texto ou marcador numerado.
- `frame.edit.undo` — desfaz a última anotação da sessão.
- `frame.edit.save` — autosave marca a evidência como editada e explica o achatamento de Redact.
- `frame.copy-selected-paths` — copia paths absolutos entre aspas, separados por vírgula, e renova TTL.
- `frame.keep-selected` — remove a expiração dos frames selecionados.
- `history.filter-search` — filtra tipo, Keep, lixeira e busca título/path.
- `history.expand` — revela path completo e ações sem abrir outra tela.
- `history.copy-refresh-ttl` — renova o TTL de um asset para 24 horas.
- `history.delete-restore` — move para lixeira, desfaz por toast ou restaura no filtro dedicado.
- `settings.hotkey-conflict` — impede conflito entre launcher, screenshot direto e gravação direta, mostrando erro inline.
- `settings.retention-folder` — altera retenção e diretório por modal próprio.
- `settings.save` — persiste a configuração no estado simulado e confirma por toast.
- `tray.quick-actions` — todas as opções do menu possuem comportamento simulado, incluindo o launcher residente.
- `demo.state-toggle` — alterna loading, vazio, erro, permissão negada e conteúdo preenchido.
- `keyboard.navigation` — Ctrl+Shift+Space, Ctrl+Shift+4, Ctrl+Shift+5, Ctrl+C, **Alt+1**, **Alt+2**, **Alt+3**, **Esc**, **Enter** e setas demonstram o fluxo principal.

## State coverage

O seletor **Estado demonstrado** torna loading, vazio, erro, permissão negada e preenchido diretamente acessíveis. Sucessos usam `aria-live` e toasts próprios. Controles sem seleção ficam disabled. Hover, focus-visible e active/pressed são definidos no sistema de componentes. A gravação parcial, zero frames, conflito de hotkey, diretório inacessível, exclusão pendente e recuperação estão presentes no caminho correspondente. O editor alterna saving/saved e oferece uma falha de save demonstrável que bloqueia o clipboard.

## Responsive behavior

- **Desktop amplo (`>= 1040 px`):** histórico em linhas densas; revisão com contact sheet de quatro colunas e resumo lateral; settings em conteúdo + resumo.
- **Desktop estreito (`761–1039 px`):** resumo de revisão/settings desce para uma faixa horizontal e a grade usa três colunas.
- **Viewport estreito (`<= 760 px`):** chrome recomposto em duas linhas; ações do histórico em duas colunas; revisão com um frame por linha; resumos empilhados; editor transforma toolbar lateral em faixa horizontal.
- O launcher reduz cada opção para ícone + texto e oculta apenas o hint redundante do atalho; o editor empilha canvas, propriedades, status de autosave e ação final sem remover nenhuma ferramenta.
- Paths e metadados usam truncamento ou quebra controlada; nenhuma ação essencial depende de hover.

## Accessibility

- Landmarks semânticos, labels visíveis, `aria-label` em ações icon-only e `aria-live` para status.
- Ordem de tab acompanha a leitura; todos os controles são elementos nativos.
- Focus ring de 2 px usa `signal/select` e não depende apenas de cor.
- Estados combinam texto, ícone, borda e cor.
- Movimento usa apenas opacity/transform e possui `prefers-reduced-motion`.
- Fontes são stacks locais reais: Segoe UI Variable/Segoe UI e Cascadia Mono/Consolas.

## Quality evidence

- `prototype.html`: aproximadamente 116 KB, abaixo do limite de 2 MB.
- JavaScript inline validado com `node --check`.
- Rotas `history`, `review`, `settings`, `capture` e `recording` continuam renderizáveis em Chrome headless sem erro de runtime detectado.
- Um percurso real via Chrome DevTools Protocol validou: launcher por teclado → escolha de gravação → drag livre → gravação na região → stop → revisão → atalho direto de screenshot → drag livre → editor → anotação → Ctrl+C → falha de save bloqueando cópia.
- O teste observou uma região de gravação de 690 × 460, revisão com frame recuperado, editor imediato, toast “Edição salva · path copiado · TTL renovado” e erro “Não foi possível copiar”.
- 44 ações estáticas confrontadas com 52 branches de handler; nenhuma ação declarada ficou sem handler.
- Busca estática não encontrou rede, iframe, script/style externo, `fetch`, XHR, `alert`, `confirm` ou `prompt`.
- Inspeção visual desktop realizada em `1440×900` para launcher, seleção durante o drag e editor anotado.
- Inspeção visual estreita realizada em `500×860` para o editor com toolbar, canvas, propriedades, autosave e CTA preservados.
- O Chrome headless local impõe viewport CSS mínimo de 500 px; o CSS mantém breakpoint até 760 px, mas não foi alegada inspeção visual abaixo do mínimo real do navegador disponível.
- Swap, squint, signature, token, responsive, font-delivery e motion checks executados após a completude funcional.
- `verify:artifact --kind=visual` retornou **OK** com avisos consultivos: 41% de aderência detectada a tokens e 78 valores fora do grid. A inspeção confirmou que os principais literais restantes pertencem à geometria de evidência simulada — bordas de 1 px, trilhos/linhas de 2–3 px, ícones e coordenadas dos thumbnails — enquanto layout, espaçamento estrutural, superfícies, tipografia, raios e motion usam o sistema declarado.

## Limitations

- Clipboard, captura, filesystem, tray, hotkeys, permissões e temporizador são simulações no browser.
- O protótipo demonstra Pointer Events dentro da página; não captura nem seleciona pixels fora da janela do navegador.
- As metas iniciais de até 150 ms para overlay e 500 ms para preview ainda precisam de benchmark no processo residente e em hardware Windows 11 alvo; o HTML não comprova latência nativa.
- Refresh restaura os dados seed.
- O editor demonstra ferramentas e estados, não processamento real de pixels.
- A escolha da casca Rust e da API de captura permanece para o spike de engenharia.
- macOS, Linux, WSL, containers, SSH e agentes remotos não são prometidos pelo V1.
