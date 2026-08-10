---
slug: "aioson-capture"
created_at: "2026-08-08T20:06:30.1373764-03:00"
status: "exploratory"
---

# Expansion Scout - AIOSON Capture

## Why Scout
- Trigger: superfície rica de captura, mídia, revisão, privacidade e uso operacional repetido.
- Prior expansion artifacts found: nenhum.
- Limite do owner: completo no essencial, clean e sem exageros.

## Possibility Map

| Lens | Useful possibilities | Why it matters | Risk |
|---|---|---|---|
| Captura imediata | região, janela e monitor com retorno rápido ao terminal | reduz a distância entre ver e compartilhar | múltiplos modos podem atrasar o caminho principal |
| Contexto temporal | coleta limitada, revisão cronológica e seleção manual | mostra comportamento sem centenas de imagens | amostragem previsível pode perder eventos transitórios |
| Confiança local | armazenamento temporário, retenção clara, Keep e Redact | protege código e credenciais | limpeza prematura invalida caminhos já copiados |
| Operação invisível | tray, atalhos configuráveis, overlay mínimo e histórico recente | preserva o fluxo de desenvolvimento | conflitos de atalho e processos presos degradam confiança |
| Evolução inteligente | deduplicação, detecção de mudança e pacote de contexto | reduz ruído visual no futuro | antecipa processamento e UX ainda não validados |

## Operational Surface Map

| Object | Parent / owner | Lifecycle states | Required actions | Management surface | Empty / error states | Bucket |
|---|---|---|---|---|---|---|
| Screenshot | usuário local | capturando, pronto, editado, mantido, expirado, excluído, falhou | capturar, visualizar, copiar imagem/caminho, redigir, manter, excluir, abrir pasta | toast compacto + histórico | captura cancelada, alvo indisponível, gravação de arquivo falhou | Core |
| Recording | usuário local | idle, countdown, gravando, revisando, concluída, cancelada, falhou | iniciar, parar, cancelar, revisar, descartar | overlay discreto + modal de revisão | permissão negada, alvo perdido, limite alcançado, encerramento inesperado | Core |
| Frame | Recording | gerado, selecionado, desmarcado, removido, editado | ampliar, selecionar, remover/desfazer remoção, redigir, copiar referência | grade cronológica + timeline | frame corrompido, geração parcial, nenhum frame útil | Core |
| Temporary asset | Screenshot ou Frame | ativo, mantido, movido, expirado, exclusão pendente, exclusão falhou | manter, salvar, abrir pasta, excluir, repetir limpeza | histórico + configurações de retenção | arquivo em uso, caminho ausente, limpeza incompleta | Core |
| Capture settings | usuário local | padrão, customizado, inválido | configurar atalhos, retenção, cursor, destino e comportamento pós-captura | settings enxuto | conflito de atalho, diretório sem acesso, valor inválido | Recommended MVP |

## Missing Management Surfaces
- Estado inicial sem capturas e explicação do diretório temporário.
- Fluxo de permissão ou ausência de suporte para captura.
- Recuperação após crash durante uma gravação e limpeza de arquivos parciais.
- Feedback acionável para conflito de atalho global.
- Garantia de que um caminho copiado não expire enquanto estiver em uso esperado.
- Limites claros para terminais locais, WSL, containers e sessões remotas.

## Likely MVP Shape
- Core: captura de região, gravação visual limitada a 30 segundos/30 frames, revisão cronológica, seleção e cópia de caminhos, arquivos temporários locais e limpeza previsível.
- Recommended MVP: tray, atalhos configuráveis, histórico recente mínimo, Keep, Open Folder e uma ferramenta de redação segura.
- Optional V1: janela/monitor, Copy Last Capture, editor com seta/retângulo/texto/marcador e countdown.
- Not enough evidence yet: casca desktop, API de captura, orçamento de CPU/memória/disco, semântica de WSL e conjunto mínimo do editor.

## Discussion Questions
- [decision-required] “Melhores frames” no MVP significa amostragem temporal + seleção humana, deixando ranking automático para depois?
- [decision-required] O V1 promete caminhos apenas para processos locais do Windows ou também conversão para WSL/containers?
- [research-able] Qual combinação de casca Rust e API nativa oferece o menor risco para overlay, multi-monitor e instalador?
- [testable] Qual tempo capture-to-paste e qual consumo de recursos são percebidos como invisíveis por desenvolvedores?

## Do Not Pull Into MVP Yet
- Editor de imagem amplo.
- Sessions persistentes, notas e exportações estruturadas.
- Copy JSON, Markdown, Prompt e AI Context Package.
- Smart Frames, detecção de mudança e Mark Frame.
- Upload, sincronização ou envio direto ao AIOSON.
- Paridade macOS/Linux.
- Exportação ou edição de vídeo.

## Recommendation
Proceed to product definition? **Sim, desde que o PRD mantenha o pipeline de captura como núcleo e trate os itens acima como cortes explícitos, não como backlog implícito.** O corte recomendado permanece `SMALL`; incorporar editor amplo, Sessions e Smart Frames elevaria o risco e provavelmente a classificação.
