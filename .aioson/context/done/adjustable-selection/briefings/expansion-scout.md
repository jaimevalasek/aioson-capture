---
slug: adjustable-selection
created_at: "2026-12-01"
agent: briefing
---

# Expansion Scout - Seleção ajustável antes de capturar

> Exploratório. Nada aqui é escopo aprovado. As promessas do dono estão no `## Source Promise Map` de `briefings.md`; tudo o que não estiver lá é proposta.

## Why Scout

- Trigger: superfície experiencial interativa (overlay de seleção com manipulação direta, teclado e barra de ações), com um pedido explícito de "se inspirar" no Lightshot.
- Prior expansion artifacts found: nenhum para `adjustable-selection`. Não existem `scope-expansion.md` nem `expansion-audit.md`. O `expansion-scout.md` de `aioson-capture` é da feature original e não foi carregado.
- Evidência de repositório que muda a leitura do pedido: o editor já tem as ferramentas de desenho do Lightshot (`src/editor-tools.ts:4`: `arrow`, `line`, `rectangle`, `ellipse`, `pen`, `highlight`, `text`, `marker`), além de `redact` e `crop`. O que falta em relação ao Lightshot não são as ferramentas. É **ajustar e agir na própria seleção**, sem passar obrigatoriamente pelo editor.

## Possibility Map

| Candidate | User moment and mechanism | Before → after value | Evidence or hypothesis | Cost / downside | Bucket / disposition | Observable check |
|---|---|---|---|---|---|---|
| Ajuste por manipulação direta | Depois de soltar o mouse: arrastar o interior move, e 8 alças (cantos e bordas) redimensionam | Antes: arraste errado vira PNG e retrabalho. Depois: corrige em 1 gesto, antes de existir arquivo | Promessa (PROM-02, PROM-03); padrão do Lightshot (`researchs/lightshot-capture-ux/summary.md`) | Novo estado no overlay; precisa de área de toque nas alças e cursores corretos | Core | Selecionar torto, corrigir com alças, Salvar; o PNG bate com a região final em pixels físicos |
| Copiar e Salvar na barra | Com a seleção ajustada: disquete salva (fluxo atual → editor) e Copiar põe imagem + caminho no clipboard sem abrir o editor | Antes: todo print abre o editor. Depois: quem só quer colar resolve na seleção | Promessa (PROM-04, PROM-05; D2) | Clipboard com dois formatos depende do destino (Q5) | Core | Copiar → colar no PowerShell (caminho) e num chat web (imagem) |
| Enter / duplo clique = Salvar | Quem já acertou a seleção confirma sem mirar o disquete | Preserva a velocidade de hoje (soltar → editor) com um toque a mais | Hipótese: protege o hábito atual (Risco #1); o Enter já confirma no overlay de hoje (`src/capture-overlay.ts`) | Um gesto a mais que hoje; precisa decidir se o Enter salva ou copia | Recommended MVP — decisão do dono (Q1) | Cronometrar print com Enter × fluxo atual: diferença ≤ 1 gesto |
| Atalhos Ctrl+C / Ctrl+S na seleção | Teclado sem mouse: Ctrl+C copia, Ctrl+S salva, Esc cancela | Fluxo só de teclado, coerente com o Ctrl+C = copiar caminho do editor | Indício do Lightshot (Ctrl+C; trecho de busca) e convenção do app (`src/editor.ts:269`) | O Ctrl+S do Lightshot não foi confirmado; risco baixo | Recommended MVP | Copiar e salvar sem tocar no mouse |
| Ajuste fino pelo teclado | Setas movem 1 px (Shift: 10 px); um modificador redimensiona pela borda | Precisão de pixel para alinhar com bordas de UI | Tutorial oficial "ajustar as bordas com o teclado" (título lido) e as setas que já movem hoje | Precisa escolher o modificador de redimensionar sem conflitar | Recommended MVP — teclas para o Product | Ajustar 1 px por tecla; o tamanho mostrado muda 1 px |
| Feedback "Copiado" | Depois de Copiar: confirmação curta, perto da seleção ou como toast | Sem feedback, o operador não sabe se o clipboard aceitou | Hipótese; o editor já reporta o sucesso da cópia | Mínimo | Recommended MVP | Copiar mostra a confirmação; uma falha mostra o motivo e mantém a seleção |
| Redesenhar arrastando fora | Clique e arraste fora da seleção atual começa uma seleção nova | Refazer sem Esc + atalho | Hipótese de comportamento do Lightshot, não verificada | Conflita com "clique fora = cancelar" se essa for a regra | Optional V1 — decisão do dono (Q8) | Arrastar fora troca a seleção sem fechar o overlay |
| Encaixe em janela / elemento | Passar o mouse antes de arrastar destaca a janela sob o cursor; um clique seleciona a janela | Seleção exata de janelas sem ajuste manual | Hipótese; o Lightshot não faz isso (ShareX e Snipping Tool fazem); não pedido | Precisa enumerar janelas e lidar com DPI e sombras | V2 / Later | — |
| Ferramentas de desenho na própria seleção | Caneta, seta e texto direto no overlay, como no Lightshot | Anotar sem abrir o editor | O editor já tem essas ferramentas; duplicá-las criaria dois editores | Custo alto, com duas superfícies de anotação para manter | Cut List — Salvar já leva ao editor completo | — |
| Enviar, compartilhar, buscar semelhante, imprimir | Ações da barra inferior do Lightshot | Fora da missão (contexto local para LLM) | `project.context.md`: sem serviços externos | Exige serviço externo ou não tem valor para o usuário-alvo | Cut List (Q9 out-of-scope) | — |
| Aviso de conteúdo protegido | Quando a região contém uma área que o Windows bloqueou: a seleção avisa antes de Copiar ou Salvar | Hoje o PNG sai com uma mancha preta sem explicação | Hipótese de diagnóstico (Risco #5) | Detectar a proteção pode não ser confiável | Recommended MVP se a captura em si não for viável (Q3, Q4) | Abrir um conteúdo protegido; o app avisa em texto em vez de entregar preto em silêncio |
| Fallback de captura por região protegida | Se o DXGI devolver uma mancha preta onde o GDI entrega pixels, usar o GDI para aquela região | Captura o que o Lightshot captura | Hipótese: `windows_dxgi.rs:53` só cai para o GDI com o quadro inteiro preto | Não sabemos se o GDI vence o tipo de proteção do caso real | Core da PROM-06 se o teste Q3 confirmar; senão Cut List | Com o caso real, comparar DXGI × GDI × Lightshot |

## Experience Map

| User moment / goal | Action or choice | System response / feedback | Success, failure and recovery | Evidence or hypothesis | Bucket / decision | Observable check |
|---|---|---|---|---|---|---|
| Entrada: capturar algo na tela | Atalho de screenshot (`Ctrl+Shift+4`) | Overlay sobre a imagem congelada, igual ao de hoje | Sem imagem congelada: seleção sobre a tela ao vivo (BR-video-recording-22) e aviso | Código atual (`shell.rs::begin_selection`) | Core (inalterado) | — |
| Primeira ação: marcar a região | Arrastar e soltar | A seleção **fica**, com alças, tamanho em px e barra ancorada | Região < 12 px: mensagem de mínimo, a seleção continua editável | `MIN_SELECTION_EDGE` | Core | Soltar não grava arquivo nem cria item de histórico |
| Corrigir | Mover, redimensionar, setas | Moldura, alças e tamanho acompanham em tempo real; a barra se reposiciona sem cobrir a região nem sair do display | Encostar na borda do display: a seleção para no limite; Tab durante o ajuste segue uma regra a definir | Risco #7 | Core | Mover até a borda: nada cortado errado; o PNG bate |
| Decidir: Copiar | Clique, Ctrl+C | PNG gravado; imagem + caminho no clipboard; confirmação | Clipboard recusado: motivo em texto, seleção preservada, arquivo mantido ou removido (regra a definir) | D2; Q5, Q6 | Core | Colar nos destinos de Q5 |
| Decidir: Salvar | Disquete, Ctrl+S, Enter (Q1) | Fluxo atual: PNG → editor → histórico | Falha ao gravar: motivo, seleção preservada, nenhum arquivo parcial | `commands.rs::complete_region_capture` | Core | Igual ao fluxo atual |
| Desistir | Esc, Cancelar | Overlay fecha sem arquivo | — | Comportamento atual | Core | Nenhum item de histórico |
| Uso repetido | Dezenas de prints por dia | A barra aparece sempre no mesmo lugar relativo; os atalhos não mudam | Se a barra cobrir o conteúdo, o operador move a seleção ou usa o teclado | Hipótese | Recommended MVP | Barra legível em seleções pequenas (≈ 40 px) e na borda do display |
| Conteúdo protegido | Selecionar uma área bloqueada | Captura real (se o fallback funcionar) ou aviso claro | Nunca um PNG preto silencioso | Q3, Q4 | Depende do teste | Ver Possibility Map |

## Operational Surface Map

Não se aplica: a feature não cria objetos que o usuário gerencia. O PNG resultante entra no histórico existente, com a retenção e a limpeza atuais (`src/history.ts`, `assets/lifecycle.rs`). Nenhuma tela de gestão nova.

## Missing Management Surfaces

- Nenhuma. A única "gestão" é a dos PNGs gerados pelo Copiar, que já entram no histórico. Fica em aberto se o Copiar deve criar item de histórico (Q6).

## Likely MVP Shape

- Core: seleção que permanece depois de soltar; mover e redimensionar; barra com Copiar (imagem + caminho), Salvar (disquete → editor) e Cancelar; Esc; mínimo de 12 px; fidelidade de pixel físico (DPI).
- Recommended MVP: Enter = Salvar (Q1); Ctrl+C / Ctrl+S; ajuste fino pelo teclado; confirmação do Copiar; aviso de conteúdo protegido quando a captura real não for possível.
- Not enough evidence yet: fallback GDI para regiões protegidas (Q3); comportamento do clipboard duplo por destino (Q5); redesenhar arrastando fora (Q8).

## Discussion Questions

- [decision-required] Enter salva direto (preserva a velocidade de hoje) ou todo print passa pela barra? (Q1)
- [decision-required] Copiar fecha a seleção e cria item de histórico? (Q6)
- [decision-required] Arrastar fora da seleção redesenha ou é ignorado? (Q8)
- [testable] Qual app ou site foi bloqueado, e o GDI captura o que o DXGI não captura? (Q3)
- [testable] O que cada destino cola com imagem + caminho no clipboard? (Q5)
- [research-able] Até onde é legítimo contornar uma proteção de tela do Windows? (Q4)

## Do Not Pull Into MVP Yet

- Ferramentas de desenho no overlay: o editor já tem essas ferramentas, e o Salvar leva até ele.
- Encaixe automático em janelas ou elementos.
- Upload, compartilhamento, busca de imagem semelhante e impressão.
- 30 s e Vídeo na barra: dependem da reabertura da `select-then-choose` (D1, Q2).

## Recommendation

Proceed to product definition? **Only after questions.** Q1 e Q6 definem o contrato da barra. Q3 decide se a PROM-06 vira captura real ou aviso. As demais podem ir como decisões do Product.

## Required Trace

- Prior expansion artifacts: nenhum para este slug.
- Buckets: atribuídos a cada candidato no Possibility Map.
- Momentos mapeados: entrada, marcar, corrigir, Copiar, Salvar, desistir, uso repetido, conteúdo protegido.
- Interações necessárias para a promessa: manipulação direta, barra com 3 ações, teclado, feedback de cópia.
- Precisam de aprovação do dono: Enter = Salvar, regra do Copiar, redesenhar fora, critério da área protegida.
- Adiados de propósito: encaixe em janela, desenho no overlay, ações online, 30 s e Vídeo na barra.
- Efeito na classificação: continua SMALL se ficar só no screenshot. A convergência com a `select-then-choose` e o fallback de captura elevam o risco de entrega e podem levar a MEDIUM.
