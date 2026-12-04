# Refinement Report — adjustable-selection

- Source briefing: .aioson/briefings/adjustable-selection/briefings.md
- Feedback: .aioson/briefings/adjustable-selection/refinement-feedback.applied-round1.json
- Source hash: 918abcf87de3013f8f4489a65da6c795efc3d5eaf290b1a60881463c72e7c1ea
- Applied hash: dd56ebc840816233966d08fc0893fd6f83807cbd1aedabab81d53db98444a09e
- Status: applied
- Round: 1
- Confirmation: saved page, clean round
- Next action: build_prototype
- Approved review authority: binding

## Approved Review Decisions

- F1 [structured_selection] proposed-solution: enter-saves — Enter salva (abre o editor)
- F2 [structured_selection] proposed-solution: phased-screenshot-first — Fase 1: só print; depois convergir
- F3 [structured_selection] proposed-solution: copy-closes-history — Fecha e entra no histórico
- F4 [structured_selection] risks: fallback-then-warn — Tentar GDI na região; senão, avisar
- F5 [structured_selection] proposed-solution: ignore-outside — Não, ignora o clique fora
- F6 [structured_selection] proposed-solution: tab-resets — Troca de display e descarta a região
- F7 [legacy_recommendation] risks: legacy-recommendation — O Product registra um critério de aceite por destino-alvo (PowerShell, Windows Terminal, Claude Code CLI, chat web, Slack) com o resultado esperado. O dev faz um teste curto antes de fechar o formato. Se um destino importante colar o formato errado, o Copiar mantém imagem + caminho e o editor continua oferecendo 'Copiar caminho' e 'Copiar imagem' separados.
- F8 [legacy_recommendation] themes: legacy-recommendation — O Product transforma cada item do tema 8 num critério de aceite observável, por exemplo: 'a barra fica inteira visível com uma seleção de 40 × 40 px no canto inferior direito do display' e 'o PNG tem exatamente o tamanho físico mostrado na etiqueta em monitor de 150%'.
- F9 [legacy_recommendation] open-questions: legacy-recommendation — Manter a PROM-07 como deferred e fechar a Q7 com 'nenhuma outra neste ciclo', a menos que o dono nomeie uma falta específica nas notas desta revisão.

## Approved Source References

- src/capture-overlay.ts
- .aioson/briefings/adjustable-selection/expansion-scout.md
- .aioson/context/workflow.state.json
- .aioson/context/prd-select-then-choose.md
- .aioson/briefings/adjustable-selection/solution-options.md
- src-tauri/src/clipboard.rs
- src-tauri/src/assets/lifecycle.rs
- src-tauri/src/capture/windows_dxgi.rs
- src-tauri/src/shell.rs
- src-tauri/src/capture/windows_gdi.rs
- src/editor.ts
- .aioson/briefings/adjustable-selection/briefings.md
- src/editor-tools.ts

## Findings

- F1 [pending-decision/high/blocking] (accepted) proposed-solution: Hoje soltar o mouse já grava o PNG e abre o editor (src/capture-overlay.ts::finishSelection → completeRegionCapture). Com a seleção ajustável (PROM-01), todo print ganha pelo menos um gesto a mais. O Enter já confirma a seleção no overlay atual. Sem definir o atalho de um gesto só, o Product não consegue escrever o critério de aceite do Salvar (PROM-05) nem medir a regressão de velocidade (Risco #1).
- F2 [pending-decision/high/blocking] (accepted) proposed-solution: A select-then-choose tem PRD aprovado e o @planner como próximo passo (.aioson/context/workflow.state.json). Esse PRD exclui 'Mover ou redimensionar a região marcada' e define um painel 'Região pronta' com a tela livre. Pela D1 (PROM-08), a seleção ajustável é a base comum. Sem decidir a ordem, o planner da select-then-choose pode construir uma segunda superfície pós-seleção, que seria retrabalhada depois.
- F3 [pending-decision/medium/blocking] (accepted) proposed-solution: O Copiar põe o caminho absoluto no clipboard (D2), então o PNG precisa continuar existindo depois da ação. O briefing não define se o Copiar fecha a seleção nem se o arquivo entra no histórico com a retenção atual (src-tauri/src/assets/lifecycle.rs). Sem isso, não há critério de aceite para o arquivo nem para o estado depois da cópia (PROM-04).
- F4 [risk/high] (accepted) risks: A PROM-06 (capturar a área que o Windows bloqueou) depende de uma hipótese: src-tauri/src/capture/windows_dxgi.rs:53 só cai para o GDI quando o quadro DXGI inteiro é preto (frame_contains_desktop_pixels), então uma janela protegida dentro de uma tela normal vira uma mancha preta sem fallback (OBS-6bda20). Algumas proteções (WDA_EXCLUDEFROMCAPTURE, DRM de hardware) também bloqueiam o GDI. Sem o app ou site real que falhou, ninguém consegue reproduzir o caso.
- F5 [scope-suggestion/low] (accepted) proposed-solution: No Lightshot, arrastar fora da seleção atual parece começar uma seleção nova (hipótese não verificada; researchs/lightshot-capture-ux/summary.md). Nenhuma promessa pede isso. Hoje, fora do ajuste, o Esc cancela e o atalho abre uma seleção nova.
- F6 [gap/medium] (accepted) proposed-solution: Hoje o Tab troca de display no overlay e é ignorado durante um arraste (src/capture-overlay.ts, keydown Tab). As setas já movem a seleção antes de confirmar. Com a seleção ajustável, o briefing não define o que o Tab faz com uma região já marcada, nem qual modificador das setas redimensiona (Risco #7).
- F7 [risk/medium] (accepted) risks: A D2 põe imagem e caminho juntos no clipboard. Cada destino escolhe um formato: o PowerShell e o Windows Terminal colam o texto, o Claude Code CLI no Windows lê a imagem pelo próprio atalho, e alguns chats web e o Slack podem preferir o texto e colar só o caminho. src-tauri/src/clipboard.rs hoje grava só texto (copy_path) ou só imagem (copy_asset_image), cada um numa ação.
- F8 [gap/low] (accepted) themes: O tema 8 lista os contratos de interação da superfície (DPI, área de toque das alças, teclado com foco visível, barra em seleções pequenas e na borda, prefers-reduced-motion, tooltips), mas eles estão só em prosa. Pela regra de qualidade de spec, uma restrição que só vive num parágrafo não chega até o QA.
- F9 [ambiguity/low] (accepted) open-questions: A Q7 pergunta que outras coisas do Lightshot fazem falta. O editor já tem as ferramentas de desenho (src/editor-tools.ts:4), o histórico já existe e envio, busca e impressão ficam fora da missão local. A PROM-07 está como deferred.

## Applied Changes

- proposed-solution: text changed
- themes: text changed
- risks: text changed
- open-questions: text changed

## Skipped Changes

- None

## Unresolved Comments

- None

## Blocking Items

- None
