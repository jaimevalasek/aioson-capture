---
feature: aioson-capture
status: incorporated
owner: sheldon
updated_at: 2026-08-09
canonical: false
---

# Expansion Audit — AIOSON Capture

## Inputs

- PRD: `.aioson/context/prd-aioson-capture.md`
- Prior expansion artifacts found: `.aioson/briefings/aioson-capture/expansion-scout.md` e `.aioson/context/features/aioson-capture/scope-expansion.md`
- Audit mode: prior-artifact

## Findings

| Severity | Finding | Evidence | Recommendation |
|---|---|---|---|
| required correction | Seleção em configuração multi-monitor/DPI misto não delimitava o comportamento required quando a região cruza displays | PROM-024; briefing `Identified gaps`; `Out of scope` do PRD | Garantir região contida em um display e rejeitar/limitar cruzamento sem gerar pixels incorretos |
| required correction | A gravação não dizia explicitamente que o chrome/HUD do Capture fica fora dos PNGs | risco de ocultação/exclusão no briefing; protótipo aprovado | Tornar a exclusão observável no AC de gravação |
| required correction | Copy Selected Paths não fechava a falha de uma revisão pendente dentro do lote | F7/CONV-002; contrato save-before-copy | Preservar o clipboard inteiro e apontar o frame com falha |
| required correction | Mudanças de diretório/retenção poderiam mover, expirar ou perder ativos existentes por interpretação | superfície Settings do protótipo; lifecycle aprovado de Temporary asset | Aplicar novos defaults a capturas futuras e manter ativos anteriores gerenciáveis |
| required correction | Loading/empty/error/permission e instância residente única estavam implícitos, não completos em AC | manifest do protótipo; PROM-016/PROM-024 | Fechar os estados e impedir tray/hotkeys duplicados |

## Too Thin Check

- Missing Core/Recommended MVP items: nenhum.
- Missing user states/actions: somente os limites observáveis acima; corrigidos no mesmo PRD.
- Missing acceptance criteria: multi-DPI sem cross-display, exclusão do overlay, lote atômico, defaults de storage, instância única e estados de leitura.

## Operational Surface Audit

| Object | Expected surface | Missing action/state | Severity | Required PRD patch |
|---|---|---|---|---|
| Screenshot / Recording | overlay | região em um display sob DPI misto; chrome ausente do resultado | required correction | ACs de screenshot e sequence |
| Frame | revisão/editor | falha durante flush de seleção múltipla | required correction | AC de Copy Selected Paths |
| Temporary asset | histórico/settings | alteração de defaults sem órfãos | required correction | AC de assets |
| Tray / launcher | processo residente | segunda inicialização | required correction | AC de quick access |
| Histórico / revisão / settings | superfícies principais | loading/empty/error com recuperação | required correction | AC de trust |

## Too Large Check

- V2 items pulled into MVP: nenhum.
- Optional items without approval: nenhum; Blur, captura de janela/monitor, Copy Last Path, Sessions, Smart Frames, formatos estruturados, exportação e integrações permanecem deferred.
- Classification/timeline risk: MEDIUM permanece proporcional às oito capacidades e às fronteiras nativas; as correções não adicionam uma capacidade.

## PRD Patch Recommendations

- Add: limites observáveis listados nos findings.
- Move to V2: nenhum item adicional.
- Ask user: nenhuma decisão de produto bloqueante.

## Sheldon Decision

Enriquecer o PRD em lugar e prosseguir para aprovação hash-bound; rejeitar expansão funcional além do briefing/protótipo aprovados.
