---
feature: aioson-capture
status: incorporated
owner: product
updated_at: 2026-08-09
---

# Scope Expansion — AIOSON Capture

## Inputs

- PRD/briefing source: `.aioson/briefings/aioson-capture/briefings.md` aprovado.
- Prior expansion artifacts: `.aioson/briefings/aioson-capture/expansion-scout.md`.
- User approval mode: recommended; o owner aprovou briefing e protótipo em 2026-08-09.

## Scope Buckets

| Bucket | Items | Why | Approval needed |
|---|---|---|---|
| Core | Captura de região por arraste; editor imediato; PNG local; Copy Image; save-before-copy do path; gravação visual de até 30 s/30 frames; revisão cronológica; seleção e Copy Selected Paths | Forma o caminho captura → evidência local → terminal | no |
| Recommended MVP | Processo residente, launcher/tray, atalhos configuráveis, histórico recente, TTL de 24 h renovado na cópia, Keep, salvar permanentemente, Show in Folder, exclusão/restauração, Redact, seta, retângulo, texto, marcador numerado e Undo | Torna o núcleo confiável e repetível sem virar editor amplo | no; já aprovado no briefing |
| Optional V1 | Captura de janela/monitor/área anterior, Copy Last Capture Path, cursor on/off, countdown, Blur, crop e desenho livre | Acrescenta conveniência somente se o núcleo e o spike mantiverem risco baixo | yes; não entra no escopo required atual |
| Delight | Pequenos presets de captura e feedback adicional de produtividade | Pode melhorar repetição, mas não muda o valor central | yes |
| V2 / Later | Sessions, notas, formatos JSON/Markdown/Prompt, Smart Frames, change detection, Mark Frame, export/context.md, AI Context Package, integração AIOSON e ports macOS/Linux | Depende de evidência de uso e amplia domínio ou integrações | yes, future |
| Cut List | Vídeo completo/codec, áudio, editor de vídeo, editor de imagem amplo, upload obrigatório, conta, nuvem, WSL/container/SSH/remoto no V1 | Aumenta custo e interrompe o caminho local rápido sem fechar o resultado aprovado | no |

## Operational Surface Map

| Object | Parent / owner | Lifecycle states | Required actions | Management surface | Empty / error states | PRD destination |
|---|---|---|---|---|---|---|
| Screenshot | usuário local | selecionando, salvando, pronto, editado, mantido, permanente, lixeira, excluído, falhou | criar por arraste, anotar/Redact, desfazer, copiar imagem, salvar/copiar path, Keep, salvar permanentemente, abrir pasta, excluir e restaurar | overlay, editor, toast e histórico | seleção mínima inválida, cancelada, permissão negada, save falhou, path ausente | CAP-CAPTURE; CAP-EDIT; CAP-ASSET |
| Recording | usuário local | selecionando, gravando, parcial, revisando, concluída, cancelada, falhou | criar região, iniciar ao soltar, parar, cancelar, recuperar frames válidos, revisar ou tentar novamente | overlay de seleção/gravação e revisão | permissão negada, alvo perdido, zero frames, encerramento inesperado | CAP-SEQUENCE; CAP-REVIEW |
| Frame | Recording | gerado, selecionado, desmarcado, editado, removido, restaurado, mantido, excluído | ampliar, selecionar, selecionar todos, remover/desfazer, anotar/Redact, copiar paths, Keep e excluir | contact sheet/timeline, preview/editor e histórico | frame inválido, parcial, nenhum selecionado, save falhou | CAP-REVIEW; CAP-EDIT; CAP-ASSET |
| Temporary asset | Screenshot ou Frame | ativo, TTL renovado, mantido, permanente, exclusão pendente, lixeira, excluído | localizar, renovar TTL, Keep, salvar permanentemente, abrir pasta, excluir, restaurar e repetir limpeza | histórico e configurações de retenção | arquivo bloqueado, caminho ausente, falta de espaço, limpeza incompleta | CAP-ASSET; CAP-PRIVACY |
| Capture settings | usuário local | padrão, customizado, inválido, salvo | configurar launcher/atalhos, retenção, diretório e preferências aprovadas | settings enxuto | conflito de atalho, diretório inacessível, valor inválido | CAP-QUICK; CAP-ASSET |
| Tray / launcher | usuário local | residente, launcher aberto/fechado, gravando, indisponível | abrir Capturar região ou Gravar 30 s, acessar histórico/settings e sair | tray + launcher mínimo | atalho em conflito, captura indisponível, processo não residente | CAP-QUICK |

## Core Capability Closure

- Complete: criação, visualização, edição essencial, cópia, retenção, exclusão/restauração e recuperação estão atribuídas a superfícies próprias.
- Missing / needs decision: nenhum item de produto bloqueante; casca Rust, API de captura, assinatura e limites reais de desempenho pertencem ao spike/planejamento e aos critérios de aceite.
- Explicitly deferred: interval selection, redo, capture de janela/monitor, Copy Last Path, cursor/countdown, Blur/crop/freehand, Sessions, formatos estruturados, Smart Frames, integrações e outros sistemas operacionais.

## Recommended Product Shape

- Include in PRD: Core + Recommended MVP já aprovados, organizados pelo caminho screenshot, sequência, revisão/edição, ativos locais e acesso rápido.
- Keep as optional: somente os itens Optional V1, sempre depois de o núcleo atender desempenho e confiabilidade.
- Explicitly defer: tudo que cria vídeo, colaboração, nuvem, automação inteligente ou transporte de arquivos para ambientes sem acesso ao filesystem Windows local.

## Risks And Classification

- Scope risk: editor e modos adicionais podem esconder o diferencial capture-to-paste; o corte essencial e as listas de deferimento evitam isso.
- Delivery risk: captura nativa, DPI/multi-monitor, clipboard, escrita atômica, retenção e latência precisam de provas no caminho Windows real.
- Classification impact: MEDIUM pelo piso determinístico de oito capacidades, 30 critérios de aceite e quatro fronteiras de runtime. Isso aumenta profundidade de planejamento/QA, sem adicionar escopo, agentes canônicos ou funcionalidades ao V1.

## Cheap / Native Implementation Ideas

- Persistir apenas arquivos e preferências locais no V1; nenhum banco, conta ou serviço externo é necessário ao resultado aprovado.
- Gerar PNGs e frames limitados diretamente, sem codec ou arquivo de vídeo intermediário.
- Reutilizar um único contrato de seleção livre para screenshot e gravação e um único lifecycle para Screenshot/Frame como ativo local.
- Manter ações secundárias no histórico/settings e o caminho frequente no launcher, overlay, editor e revisão.
