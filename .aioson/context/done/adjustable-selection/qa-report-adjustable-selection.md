---
feature: adjustable-selection
verdict: pass
verified_at: 2026-12-02T01:09:26.8012787-03:00
production_entry: "src-tauri/target/release/aioson-capture.exe · Selecionar região · 0.4.0"
---

# QA da seleção ajustável no Aioson Capture 0.4.0

## Veredito

**PASS.** A verificação do release confirmou as cinco capacidades do PRD. A correção do AC-16 levou a nota de recuperação até a barra e preservou os pixels recuperados no PNG. A verificação também encontrou e corrigiu a perda do evento de duplo clique no AC-07. O smoke final confirmou ambos os caminhos de Salvar por Enter e por duplo clique.

## CAP/AC evidence table

| CAP | AC | Result | Evidence |
| --- | --- | --- | --- |
| CAP-adjustable-selection-hold | AC-adjustable-selection-01 | PASS | RG-smoke no release pelo atalho configurado Ctrl+Space. A região manteve Copiar, Salvar e Cancelar habilitados e o PNG e o histórico ficaram intactos ao soltar. No WebView, o overlay tinha oito alças e a régua, com status de região marcada. |
| CAP-adjustable-selection-hold | AC-adjustable-selection-02 | PASS | Launcher Ctrl+Shift+1 → Capturar região → régua de 160 × 110 sem PNG ou item novo. Menu nativo da bandeja → Capturar região → overlay com oito alças e régua de 180 × 130, sem captura antes da ação. |
| CAP-adjustable-selection-adjust | AC-adjustable-selection-03 | PASS | Arraste interno manteve a régua de 160 × 100 e deslocou a alça para a posição esperada. `region-adjust.test.ts` confirma o limite em cada borda física. |
| CAP-adjustable-selection-adjust | AC-adjustable-selection-04 | PASS | A alça inferior direita mudou a régua de 160 × 100 para 190 × 120 na janela real. `region-adjust.test.ts` confirma as oito alças e a inversão sem dimensões negativas. |
| CAP-adjustable-selection-adjust | AC-adjustable-selection-05 | PASS | Ctrl+Direita mudou a régua nativa de 190 × 120 para 191 × 120. Os testes de arquivo `region-adjust.test.ts` confirmam seta de 1 px, Shift+seta de 10 px e expansão pelo lado apropriado. |
| CAP-adjustable-selection-adjust | AC-adjustable-selection-06 | PASS | Em 100%, a régua 178 × 138 coincidiu com o PNG 178 × 138. Em escala real de 150% no Windows, WebView DPR 1,5, régua 180 × 140 e PNG 180 × 140, região de 120 px CSS de largura. Escala original restaurada. |
| CAP-adjustable-selection-save | AC-adjustable-selection-07 | PASS | RG-smoke gravou PNG de conteúdo válido e um item por ação para Enter e duplo clique no centro da região. Na rodada anterior do mesmo release, cliques no botão Salvar e Ctrl+S geraram PNG e item e trouxeram editor. `region-adjust.test.ts` confirma nota de gravação com ações desabilitadas. |
| CAP-adjustable-selection-copy | AC-adjustable-selection-08 | PASS | Ctrl+C e o botão Copiar no release fecharam o overlay, gravaram PNG e item e produziram o caminho entre aspas e CF_DIB. Com AIOSON Play em primeiro plano, o botão exibiu o toast Copiado com o nome do PNG. O teste do overlay confirma que Copiar não chama o fluxo do editor. |
| CAP-adjustable-selection-copy | AC-adjustable-selection-09 | PASS | Após Copiar pelo release, Ctrl+V no PowerShell e no Windows Terminal produziu o texto absoluto entre aspas nos buffers reais. Ctrl+V e Ctrl+S no Paint preservaram 9 de 9 pixels amostrados do PNG. |
| CAP-adjustable-selection-hold | AC-adjustable-selection-10 | PASS | O overlay ignorou clique fora. Esc, Cancelar e Alt+F4 fecharam sem PNG nem entrada nova de histórico nos probes Main, Keyboard e no RG-smoke. |
| CAP-adjustable-selection-adjust | AC-adjustable-selection-11 | PASS | Tab na seleção real mudou para o segundo display em x=1920 e descartou a barra da região anterior. O teste `a_single_display_has_nowhere_to_go` verifica o caso unitário. |
| CAP-adjustable-selection-hold | AC-adjustable-selection-12 | PASS | No release, quatro seleções de 40 × 40 nas extremidades do display tiveram régua e barra integralmente dentro da área visível. |
| CAP-adjustable-selection-adjust | AC-adjustable-selection-13 | PASS | Uma região de 10 × 10 mostrou mensagem de mínimo e desabilitou Copiar e Salvar. Ctrl+Setas aumentaram para 14 × 14 e reabilitaram ambas as ações. |
| CAP-adjustable-selection-copy | AC-adjustable-selection-14 | PASS | Com clipboard bloqueado via Win32, o Ctrl+C real mostrou que o clipboard recusou a cópia e preservou região de 180 × 140, sem PNG nem item novo. O teste Rust de rollback confirma a remoção após recusa. |
| CAP-adjustable-selection-save | AC-adjustable-selection-15 | PASS | O executável tentou Salvar com uma pasta temporária de QA substituída por um arquivo. A barra mostrou que o arquivo local não pôde ser acessado, preservou 180 × 140 e não deixou PNG ou item novo. As preferências originais de armazenamento foram restauradas. |
| CAP-adjustable-selection-protected | AC-adjustable-selection-16 | PASS | Na produção, uma área de 24 × 24 alternou preto e RGB (200,10,90) diante das capturas nativas. O overlay exibiu o aviso GDI e Copiar gerou PNG de 24 × 24 com RGB (200,10,90) no centro. O teste de contrato comprova a versão mínima de 12 × 12 com cruzamento de blocos e preserva preto idêntico. No caso original, AIOSON Play em primeiro plano, o botão Copiar também gerou PNG com conteúdo e toast com o caminho correspondente. |
| CAP-adjustable-selection-protected | AC-adjustable-selection-17 | PASS | Janelas em primeiro plano com afinidade 1 (WDA_MONITOR) e 17 (WDA_EXCLUDEFROMCAPTURE) mostraram o aviso antes da ação e mantiveram Copiar/Salvar habilitados. A confirmação usou fixture próprio e o Windows informou a afinidade real de ambas. Os testes de contrato e UI não geram aviso para preto sem janela protegida. |
| CAP-adjustable-selection-hold | AC-adjustable-selection-18 | PASS | Na suíte `capture-overlay` a ausência ou falha de leitura de backdrop preserva a tela ao vivo; `region-adjust.test.ts` verifica o status que informa a captura no momento de Copiar/Salvar. O comando Rust recua para a tela ao vivo sem imagem válida. |
| CAP-adjustable-selection-hold | AC-adjustable-selection-19 | PASS | Uma seta na janela real marcou 320 × 180 e expôs oito alças; os três botões tinham rótulo acessível e tooltip com o atalho. Ctrl+Setas, Ctrl+C, Enter e Esc foram usados nos cenários nativos. A regra de `:focus-visible` dos botões é entregue no CSS. |
| CAP-adjustable-selection-hold | AC-adjustable-selection-20 | PASS | Na WebView do executável, `prefers-reduced-motion` mudou `animation-name` da barra de `capture-actions-in` para `none` e zerou a transição. `capture-overlay.test.ts` verifica a mesma regra CSS para a barra e para o pulso da régua. |
| CAP-adjustable-selection-hold | AC-adjustable-selection-21 | PASS | Atalhos configurados Ctrl+Shift+3 e Ctrl+Shift+6 armaram os painéis Sequência pronta para gravar e Vídeo pronto para gravar, ambos com 190 × 160 e sem a barra de print. |
| CAP-adjustable-selection-hold | AC-adjustable-selection-22 | PASS | Repetir o atalho de print ou a ação Capturar região da bandeja conservou a mesma janela, régua e seleção. O coordenador e `show_launcher` encaminham o launcher aberto durante a fase Selecting à mesma janela ativa. |

## Commands executed and results

- `corepack pnpm test -- capture-overlay region-adjust`: PASS (exit code 0), com 88 testes após a correção do duplo clique.
- `node --max-old-space-size=768 ./node_modules/typescript/bin/tsc --noEmit`: PASS (exit code 0).
- `powershell -NoProfile -ExecutionPolicy Bypass -File .aioson/runtime/qa-paste-destinations.ps1`: PASS (exit code 0).
- `aioson workflow:next . --expect-feature=adjustable-selection --complete=dev --tool=codex --timeout=600000 --json` executou C1, C2, RG-build, RG-boot e RG-smoke com cinco aprovações. C1 teve 245 testes Vitest aprovados. C2 executou a suíte Rust. RG-migrate ficou registrado como não aplicável.
- O RG-smoke executou `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/verify-runtime.ps1 -Scenario adjustable -StartBinary src-tauri/target/release/aioson-capture.exe` e retornou `ReleaseKeepsRegion=True`, `EscapeLeavesNoFile=True`, `CopyVerified=True`, `SaveVerified=True`, `DoubleClickVerified=True`. O artefato deste run está em `.aioson/plans/adjustable-selection/last-check-output.json`.
- Probes independentes no executável 0.4.0 com APIs nativas, UI Automation e inspeção do WebView incorporado. Comandos `powershell -NoProfile -ExecutionPolicy Bypass -File .aioson/runtime/qa-adjustable-native.ps1 -Probe <cenário>` com `Main`, `Corners`, `Keyboard`, `Launcher`, `Tray`, `ClipboardBusy`, `SaveError`, `Physical`, `Recording`, `Fallback`, `Protected`, `CopyOnly`. A inspeção local do WebView mediu dimensões e CSS depois de entradas reais. Os probes de fallback e proteção usaram janelas próprias com cores e afinidades conhecidas.
- `powershell -NoProfile -ExecutionPolicy Bypass -File .aioson/runtime/qa-paste-destinations.ps1` aprovou os três destinos de colagem reais.
- `aioson ac:test-audit . --feature=adjustable-selection --strict` confirmou vínculos para 22 de 22 critérios. `aioson rules:check . --changed` retornou `RULES=OK` e `aioson prototype:check . --feature=adjustable-selection --strict` aprovou as 18 interações vinculantes.

## Production-path smoke

- Entry: `src-tauri/target/release/aioson-capture.exe` versão 0.4.0, instância única e janela nativa `Selecionar região`.
- Trigger: Ctrl+Space configurado, arrastar e soltar, ajustar, Esc, Ctrl+C, Enter e duplo clique na seleção. Launcher e bandeja também acionaram a região ajustável.
- Real boundary: eventos reais do Windows e do WebView2 acionaram os comandos Tauri de cópia e gravação, o backend DXGI/GDI, a gravação do PNG, o clipboard Win32 e o catálogo de capturas.
- State change: marcar e cancelar deixaram o armazenamento intacto. Copiar gravou PNG de 640 × 360, adicionou item e disponibilizou texto e imagem. Enter e duplo clique gravaram seus PNGs e itens distintos. O teste de fallback gravou 24 × 24 com o RGB esperado.
- Visible result: régua, alças e barra permaneceram após soltar. Copiar mostrou toast com o caminho do PNG e Salvar exibiu o editor. A recuperação GDI e as duas formas de ocultação de janela protegida exibiram suas notas na barra.

## Prototype fidelity and approved deviations

O vínculo estrito confirmou o protótipo `current` de `adjustable-selection` e as 18 interações do manifesto. A validação usou a interface nativa para medir a barra, as alças, a régua, os focos de interação, o ajuste nos cantos e o movimento reduzido. Os controles de simulação do protótipo foram substituídos pelas superfícies reais, conforme o PRD. A medição histórica do protótipo tem aviso de data e a comparação automatizada anterior observou diferenças de tipografia e precisão visual. O comportamento nativo foi medido diretamente.

## Prototype binding resolution

Proprietário `adjustable-selection`, protótipo `.aioson/briefings/adjustable-selection/prototype.html`, manifesto aprovado `.aioson/briefings/adjustable-selection/prototype-manifest.md`. Referências históricas ao Lightshot e a `select-then-choose` ficaram fora da autoridade de entrega.

## Controles, regressão e notas

- O relatório de refinamento e seu feedback aplicado foram conferidos pelos hashes do briefing. A decisão F4 ganhou prova direta no release. As escolhas de Enter para salvar, print primeiro, histórico ao copiar, clique fora e troca de display estão representadas na evidência acima.
- A captura e a região ativa permaneceram consistentes ao repetir ações e alternar displays. A recusa do clipboard e a falha de gravação preservaram a seleção, sem itens ou arquivos novos. O teste de falha de pasta restaurou as preferências gravadas e a análise de DPI restaurou a escala 100%.
- O teste Rust de contrato confirmou que a proteção e o fallback do Windows mantêm preto idêntico. A medição comparativa de latência registrada na fase 3 permanece no dossiê. A verificação deste release comprovou o resultado funcional com os dois caminhos nativos.
- Os cenários 30 s e Vídeo armaram a região sem a barra de print. A cópia simultânea de imagem e caminho foi verificada nos três destinos previstos.
- Rótulo residual de launcher registrado em OBS-094b05. O cartão de captura ainda menciona seguir direto ao editor, enquanto a ação nativa validada oferece escolha após marcar.
- Instalador NSIS x64 da versão 0.4.0 gerado pelo mesmo build e conferido estruturalmente pelo script de instalação. Instalação, atualização e desinstalação limpas são verificações separadas em VM descartável.

