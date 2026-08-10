---
feature: aioson-capture
verdict: fail
verified_at: 2026-08-09T11:20:11Z
production_entry: "src-tauri/target/release/aioson-capture.exe -> processo residente/tray/atalhos; entry instalado via NSIS ainda sem smoke destrutivo"
---

# Relatório independente de QA — Aioson Capture

## Veredito e blocking findings

**FAIL formal para Gate D: 35/36 ACs PASS e 1/36 PARTIAL.** O correction packet eliminou os findings de código QA-002 a QA-008 e produziu o release/NSIS final. Não foi encontrado blocker ou major de implementação no snapshot atual. O único bloqueio restante é uma evidência externa obrigatória de lifecycle Windows.

### QA-GATE-001 — BLOCKING EXTERNAL EVIDENCE GAP — lifecycle instalado não executado

- AC afetada: `AC-AIOSON-CAPTURE-WINDOWS-01`.
- O instalador existe em `src-tauri/target/release/bundle/nsis/Aioson Capture_0.1.0_x64-setup.exe`, possui 2.462.050 bytes e SHA-256 `CC4573653A35361DF47BC60C4DDA55A4ACB6B8547F2F39099C4C2F666E3AE1E9`.
- A inspeção independente confirmou cabeçalho PE válido, subsystem GUI `2`, target NSIS, `installMode=currentUser` e ausência de updater.
- `scripts/verify-install-lifecycle.ps1:42-139` agora implementa clean install, primeira execução, upgrade, uninstall e sentinelas de preservação, com guard explícito para VM descartável.
- `.aioson/runtime/aioson-capture/installer-validation.json` registra `lifecycleExecuted: false`. A máquina atual reporta `HypervisorPresent=false`; executar install/uninstall destrutivo no host real foi corretamente recusado.
- Classificação: **PARTIAL**, não PASS e não defeito de código comprovado. O artefato/configuração estão verificados, mas o comportamento obrigatório de instalação/upgrade/desinstalação não foi observado.
- Gate para fechar: executar o script numa VM Windows 11 limpa com `-DisposableVmConfirmation DISPOSABLE-WINDOWS-VM`, idealmente fornecendo um instalador anterior e o atual para o upgrade, e preservar o JSON de resultado.

Pelo contrato QA, uma AC required parcial impede PASS global mesmo quando a restrição é externa. Gate D permanece bloqueado até essa execução.

## Status dos findings anteriores

| Finding anterior | Status | Evidência atual |
|---|---|---|
| QA-001 — NSIS ausente | PARCIALMENTE RESOLVIDO | Bundle final existe, hash/PE/config passam; somente lifecycle em VM permanece pendente como QA-GATE-001. |
| QA-002 — transação clipboard/TTL | RESOLVIDO | `catalog::persist_then_external` restaura snapshot em falha; copy path/image/selected/history usam staging, e Copy Image renova TTL (`catalog.rs:329-351`, `commands.rs:327-344`, `808-841`, `953-996`). O teste de rollback integrou os 48 testes Rust aprovados. |
| QA-003 — missing/corrupt silencioso | RESOLVIDO | Missing permanece catalogado (`lifecycle.rs:34-46`); corrupção total retorna erro tipado (`catalog.rs:277-303`, `settings.rs:71-97`); histórico mostra path ausente/retry (`history.ts:209-235`). |
| QA-004 — sequência >30 s/TargetLost | RESOLVIDO | Offsets 0..29 s e validação real do alvo (`commands.rs:414-476`, `sequence.rs:12-22`); release produziu 30 frames, offset máximo 29.000 ms e wall time 29.160,90 ms. |
| QA-005 — probes/performance | RESOLVIDO | Benchmark release 30 warm + 30 cold, sequência real, path matrix real e memória do bundle foram persistidos. Harness também passou no Windows PowerShell 5.1 após correção de compatibilidade. |
| QA-006 — preview inválido selecionável | RESOLVIDO | Falha remove a seleção, desabilita checkbox/Edit e oferece retry (`review.ts:229-247`, `283-309`, `375-387`). |
| QA-007 — histórico reabre só primeiro frame | RESOLVIDO | Sequência persiste metadata e é reconstruída integralmente para review (`catalog.rs:107-127`, `153-215`; `commands.rs:913-949`). |
| QA-008 — canvas sem teclado | RESOLVIDO | Setas/Shift+setas e Enter/Espaço aplicam todas as ferramentas; cursor/draft transitórios são excluídos do PNG salvo (`editor.ts:384-475`, `598-623`, `720-740`). |

## CAP/AC evidence table

| CAP | AC | Result | Evidence |
|---|---|---|---|
| CAP-AIOSON-CAPTURE-QUICK | AC-AIOSON-CAPTURE-QUICK-01 | PASS | QA acionou `Ctrl+Shift+Space` no release PID 17788 e observou launcher real 408x187; `src/quick-launcher.ts` e seus testes mantêm exatamente Capturar região/Gravar 30 s. |
| CAP-AIOSON-CAPTURE-QUICK | AC-AIOSON-CAPTURE-QUICK-02 | PASS | Hotkeys são persistidos e registrados como conjunto com rollback (`commands.rs:1123-1261`); contratos de defaults/conflito/persistência passaram no conjunto Rust 48/48. As 30 partidas cold confirmaram registro após relaunch. |
| CAP-AIOSON-CAPTURE-QUICK | AC-AIOSON-CAPTURE-QUICK-03 | PASS | `runtime-benchmark.json`: 30 warm + 30 cold, overlay warm p95 28,03 ms e mouse-up -> preview p95 123,31 ms, ambos abaixo de 150/500 ms; cold p95 950,17 ms preservado. QA recomputou os percentis dos arrays. |
| CAP-AIOSON-CAPTURE-QUICK | AC-AIOSON-CAPTURE-QUICK-04 | PASS | Esc fechou launcher/editor e o release permaneceu residente; benchmark cold provou liberação/re-registro do hotkey, e o smoke root de lifecycle confirmou único processo. |
| CAP-AIOSON-CAPTURE-QUICK | AC-AIOSON-CAPTURE-QUICK-05 | PASS | Segundo release encerrou com exit 0 enquanto um residente permaneceu; coordinator e locks de seleção/captura passaram nos testes `quick_access_contract`. |
| CAP-AIOSON-CAPTURE-SCREENSHOT | AC-AIOSON-CAPTURE-SCREENSHOT-01 | PASS | Drag real abriu overlay e capturou região; testes Rust/TS cobrem quatro direções, coordenadas negativas, DPI e rejeição cross-display; teclado/invalid/Esc estão no handler de produção. |
| CAP-AIOSON-CAPTURE-SCREENSHOT | AC-AIOSON-CAPTURE-SCREENSHOT-02 | PASS | Release gerou PNG visual/nonblack, excluiu chrome pelo fluxo real e abriu editor 1136x799; crop/pixel order/PNG atômico passaram nos contratos Rust. |
| CAP-AIOSON-CAPTURE-SCREENSHOT | AC-AIOSON-CAPTURE-SCREENSHOT-03 | PASS | Probe PS 5.1 confirmou PNG legível e clipboard exatamente com path absoluto entre aspas; Copy Image usa pixels salvos com limites de decode e TTL renovado (`commands.rs:826-841`). |
| CAP-AIOSON-CAPTURE-SCREENSHOT | AC-AIOSON-CAPTURE-SCREENSHOT-04 | PASS | Launcher e atalho direto foram acionados no release; handlers de tray/empty state convergem no mesmo command e cancelamento retorna coordinator ao idle sem materialização nos contratos aprovados. |
| CAP-AIOSON-CAPTURE-SCREENSHOT | AC-AIOSON-CAPTURE-SCREENSHOT-05 | PASS | Ações path/image/Keep/pasta e status TTL são controles do editor de produção; handlers Rust validam asset real antes de clipboard/marker/opener. Testes frontend/Rust passaram. |
| CAP-AIOSON-CAPTURE-SEQUENCE | AC-AIOSON-CAPTURE-SEQUENCE-01 | PASS | `runtime-powershell51-sequence.json`: seleção/gravação release pelo hotkey real, 30/30 PNGs visuais; capture/recording são ocultos durante cada frame (`commands.rs:444-467`). |
| CAP-AIOSON-CAPTURE-SEQUENCE | AC-AIOSON-CAPTURE-SEQUENCE-02 | PASS | Release: 30 frames, offsets 0..29.000 ms, wall 29.160,90 ms, duração persistida 29.098 ms, zero vídeo/áudio. |
| CAP-AIOSON-CAPTURE-SEQUENCE | AC-AIOSON-CAPTURE-SEQUENCE-03 | PASS | Stop/Cancel/limit/zero/partial são modelados e testados; target é revalidado por display/região a cada frame e produz `TargetLost` (`commands.rs:425-442`, `sequence_contract.rs`). |
| CAP-AIOSON-CAPTURE-REVIEW | AC-AIOSON-CAPTURE-REVIEW-01 | PASS | A sequência release materializou 30 frames cronológicos; production review ordena thumbnail/índice/timestamp e oferece seleção individual/all/none com controles nativos e atalhos. |
| CAP-AIOSON-CAPTURE-REVIEW | AC-AIOSON-CAPTURE-REVIEW-02 | PASS | Preview/edit/remove/undo e retry estão ligados ao bridge real; frame inválido é removido da seleção e fica não editável até retry (`review.ts:229-309`, `414-479`). |
| CAP-AIOSON-CAPTURE-REVIEW | AC-AIOSON-CAPTURE-REVIEW-03 | PASS | Lote valida todos os PNGs, ordena por índice, renova TTL e usa uma escrita; falha externa restaura catálogo anterior. `review_contract` + rollback lifecycle integraram o Rust 48/48. |
| CAP-AIOSON-CAPTURE-EDIT | AC-AIOSON-CAPTURE-EDIT-01 | PASS | Produção expõe exatamente Redact/seta/retângulo/texto/marcador/Undo; inventário e operações geométricas passaram nos 32 testes frontend, sem ferramenta deferred. |
| CAP-AIOSON-CAPTURE-EDIT | AC-AIOSON-CAPTURE-EDIT-02 | PASS | Cada commit/Undo marca revision dirty, mostra saving e agenda autosave; loop preserva revisão mais nova e expõe saved/error/retry (`editor.ts:575-590`, `692-740`). |
| CAP-AIOSON-CAPTURE-EDIT | AC-AIOSON-CAPTURE-EDIT-03 | PASS | Ctrl+C fora de campo textual força flush, Rust sanitiza/reencoda, faz replace atômico, transaciona catálogo/TTL e só então confirma clipboard; falha faz rollback. Probe release confirmou path final existente. |
| CAP-AIOSON-CAPTURE-EDIT | AC-AIOSON-CAPTURE-EDIT-04 | PASS | Copy Image chama flush e o backend copia exatamente o PNG salvo, retornando asset com TTL atualizado (`editor.ts:763-773`, `commands.rs:826-841`). |
| CAP-AIOSON-CAPTURE-EDIT | AC-AIOSON-CAPTURE-EDIT-05 | PASS | Screenshot/frame compartilham o mesmo save; catálogo marca `edited`; reencode RGBA remove chunks/camadas e teste `editor_contract` confirmou pixels-only/sem backup reversível. |
| CAP-AIOSON-CAPTURE-ASSETS | AC-AIOSON-CAPTURE-ASSETS-01 | PASS | Arquivos release são PNGs únicos sob app-data, com TTL; 279 PNGs reais estavam acessíveis no catálogo/captures. Offline gate passou e não há cliente HTTP/upload. |
| CAP-AIOSON-CAPTURE-ASSETS | AC-AIOSON-CAPTURE-ASSETS-02 | PASS | Catálogo real sobreviveu 30 relaunches cold; history oferece busca/filtros/reopen/copy/Keep/folder/trash e reconstrói sequência completa. Missing permanece visível com retry. |
| CAP-AIOSON-CAPTURE-ASSETS | AC-AIOSON-CAPTURE-ASSETS-03 | PASS | Todas as cópias renovam TTL, Keep remove expiração e locked delete permanece pending/retry; rollback/clock/relaunch passaram em `asset_lifecycle_contract`. |
| CAP-AIOSON-CAPTURE-ASSETS | AC-AIOSON-CAPTURE-ASSETS-04 | PASS | Cópia permanente usa arquivo novo atômico e remove cópias parciais em falha; trash/restore é metadata e permanentes são preservados. Contratos filesystem passaram. |
| CAP-AIOSON-CAPTURE-ASSETS | AC-AIOSON-CAPTURE-ASSETS-05 | PASS | Settings usam snapshots validados; teste confirmou novos defaults sem reescrever path/TTL dos existentes e corrupção total retorna erro, não defaults silenciosos. |
| CAP-AIOSON-CAPTURE-TRUST | AC-AIOSON-CAPTURE-TRUST-01 | PASS | `verify-offline.ps1` PASS; busca independente encontrou apenas copy “sem upload”, nenhum HTTP client/fetch/WebSocket. CSP permite somente self/blob/data/IPC e não há login. |
| CAP-AIOSON-CAPTURE-TRUST | AC-AIOSON-CAPTURE-TRUST-02 | PASS | Erros tipados e recuperáveis cobrem capture/target/hotkey/directory/path/lock/save; missing/corrupt aparece na UI sem produzir PNG de sucesso. Contratos de falha passaram. |
| CAP-AIOSON-CAPTURE-TRUST | AC-AIOSON-CAPTURE-TRUST-03 | PASS | Cancel remove frames gerados; partial preserva somente PNG completo; Redact é achatado/reencodado RGBA e replace não deixa backup/metadata reversível. |
| CAP-AIOSON-CAPTURE-TRUST | AC-AIOSON-CAPTURE-TRUST-04 | PASS | Controles nativos/focus-visible/aria-live e canvas teclado estão no código de produção; setas/Enter/Espaço, Undo, Copy e Esc têm handlers e testes aprovados. |
| CAP-AIOSON-CAPTURE-TRUST | AC-AIOSON-CAPTURE-TRUST-05 | PASS | CSS possui reduced-motion, assets/fontes locais e breakpoints 500/desktop sem retirar ações; frontend build e 32 testes passaram, mantendo superfícies prewarmed do release. |
| CAP-AIOSON-CAPTURE-TRUST | AC-AIOSON-CAPTURE-TRUST-06 | PASS | History/settings/review distinguem loading/empty/error/permission/content com busy/live/retry; load corrompido é erro tipado e arquivos/config anterior permanecem. |
| CAP-AIOSON-CAPTURE-WINDOWS | AC-AIOSON-CAPTURE-WINDOWS-01 | PARTIAL | NSIS final/hash/PE GUI/currentUser e lifecycle guard/script passam; clean install, upgrade e uninstall não foram executados porque não há VM descartável (`HypervisorPresent=false`). QA-GATE-001. |
| CAP-AIOSON-CAPTURE-WINDOWS | AC-AIOSON-CAPTURE-WINDOWS-02 | PASS | `path-matrix.json`: clipboard exato do app e leitura real `true` em PowerShell, CMD, Windows Terminal e Git Bash. Script agora falha, em vez de declarar parcial, se qualquer ambiente faltar. |
| CAP-AIOSON-CAPTURE-WINDOWS | AC-AIOSON-CAPTURE-WINDOWS-03 | PASS | UI explicita PowerShell/CMD/Windows Terminal/Git Bash locais e exclui WSL/remoto/macOS/Linux/AIOSON (`history.ts:239-250`). Manifest Play permanece non-API. |
| CAP-AIOSON-CAPTURE-WINDOWS | AC-AIOSON-CAPTURE-WINDOWS-04 | PASS | Geometry/sequence/review/editor/lifecycle são módulos compartilhados; apenas shell/capture/file replace usam adapters Windows. `windows_contract` passou. |

Resultado agregado: **35 PASS, 1 PARTIAL, 0 FAIL**. A PARTIAL required mantém `verdict: fail` até evidência de lifecycle instalado.

## Commands executed and results

### Executados por QA nesta rodada

- `Get-FileHash` no NSIS: PASS; hash `CC4573653A35361DF47BC60C4DDA55A4ACB6B8547F2F39099C4C2F666E3AE1E9`.
- Parse independente do PE + `tauri.conf.json`: PASS; MZ/PE válidos, subsystem 2, NSIS `currentUser`, sem updater.
- `Get-Process`/`Win32_Process`: PASS; PID final 17788 executa exatamente `src-tauri/target/release/aioson-capture.exe` e permaneceu residente após Esc.
- Recomputação dos arrays de `.aioson/runtime/aioson-capture/runtime-benchmark.json`: PASS; warm p95 28,03 ms, preview p95 123,31 ms, cold p95 950,17 ms, 30 amostras cada.
- Inspeção do catálogo/frames reais: PASS; item de sequência encontrado, 30/30 paths existentes com assinatura PNG, offsets 0..29.000 ms e nenhum resíduo de áudio/vídeo.
- `powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File .\scripts\verify-runtime.ps1 -Scenario screenshot -CapturePath <FinalCopiedPath>`: PASS após correção; PID release, clipboard exato, `CaptureVerified=True`, `VisualContentVerified=True`.
- Automação release `Ctrl+Shift+Space`: PASS; launcher 408x187 apareceu no PID 17788 e Esc preservou o residente.
- Automação release `Ctrl+Shift+4` + drag: PASS; overlay apareceu e editor real 1136x799 abriu.
- `Get-CimInstance Win32_ComputerSystem`: `HypervisorPresent=False`; confirma o bloqueio externo do smoke destrutivo.
- Inspeção estática dirigida dos 8 findings anteriores, PRD/plano, 49 testes Rust declarados (1 interactive ignored), frontend, scripts, CSP/capabilities e runtime JSONs: concluída.

O primeiro probe PS 5.1 detectou incompatibilidade do bloco C# do harness. DEV corrigiu auto-property initializer, declarations `out` modernas e título UTF-8; a repetição canônica e um benchmark warm/cold PS 5.1 passaram. O finding foi encerrado antes deste veredito.

### Evidência de gates executados serialmente por root e reinspecionada por QA

- Frontend: 8 arquivos / 32 testes PASS.
- TypeScript/Vite build: PASS.
- Rust: 48 testes PASS + 1 probe interativo ignored; clippy `-D warnings` PASS.
- Offline gate: PASS.
- Single-instance release: segundo PID saiu 0; um residente permaneceu.
- Screenshot release + Ctrl+C/path real: PASS.
- Path matrix 4/4: PASS.
- Sequência release literal `-Scenario sequence-30s` no Windows PowerShell 5.1: PASS; `.aioson/runtime/aioson-capture/runtime-powershell51-sequence.json`.
- Bundle NSIS final: PASS; `.aioson/runtime/aioson-capture/build-memory.json` registra exit 0, um Cargo/um rustc no máximo e RAM máxima 57,36%.

**Não executado por QA:** cargo, rustc, pnpm, npm, build, clippy ou bundle. A restrição de memória foi integralmente preservada.

## Production-path smoke

- Entry: release real `C:\dev\playapps\aioson-capture\src-tauri\target\release\aioson-capture.exe`, PID final 17788, subsystem GUI e processo residente único.
- Trigger: QA acionou `Ctrl+Shift+Space` e `Ctrl+Shift+4`; evidência persistida também aciona `Ctrl+Shift+5`, drag real, Ctrl+C e segunda inicialização.
- Real boundary: hotkey global/tray -> WebView Tauri -> command Rust -> validação de display -> DXGI -> PNG atômico/catalog snapshot -> clipboard Windows.
- State change: screenshots PNG reais e legíveis foram criados; clipboard recebeu path absoluto entre aspas; sequência criou item de catálogo com 30 PNGs cronológicos; TTL/catalog persistiram por relaunch cold.
- Visible result: launcher, overlay e editor reais foram observados; probes confirmaram captura visual/nonblack, preview dentro do orçamento e review ao fim da sequência. Esc ocultou as janelas sem encerrar o residente.

Esse smoke cobre o release direto, não o executável instalado pelo NSIS. A diferença é exatamente o blocker QA-GATE-001.

## Prototype fidelity and approved deviations

- O protótipo feature-owned e seu manifest não mudaram desde o `prototype:check --strict` PASS 40/40 da rodada anterior; hashes atuais permanecem `prototype.html` `713924EB...` e manifest `21AF04D2...`.
- Launcher de duas opções, drag livre, sequência curta, review cronológica, kit exato de editor, histórico/settings e estados de recuperação estão presentes no produto.
- Não foi identificado desvio funcional não aprovado após o correction packet.
- Avisos consultivos anteriores de tokens/spacing pertencem ao protótipo aprovado e não representam regressão de entrega.

## Prototype binding resolution

- Owner: feature `aioson-capture`.
- Path atual: `.aioson/briefings/aioson-capture/prototype.html`.
- Manifest: `.aioson/briefings/aioson-capture/prototype-manifest.md`, `status: approved`, identidade `.aioson/context/identity.md`.
- O CLI `aioson` não estava disponível neste shell para repetir o strict check; a evidência 40/40 anterior continua válida porque protótipo/manifest e seus hashes não mudaram.
- O refinement report round 2 continua stale por hash e corretamente nonbinding. F6/F7/F8 são autorizados pela cadeia briefing/PRD/Sheldon current, não pelo report stale.

## Engineering-control evidence and recovery

| Control | Result | Evidence / recovery |
|---|---|---|
| Input e IPC validation | PASS | Rust limita região/hotkey/retention/path/frame IDs/PNG, canonicaliza assets e rejeita payloads inválidos antes de estado externo; testes negativos passaram. |
| Atomic persistence and clipboard | PASS | Temp/sync/replace para PNG; catálogo staged com snapshot rollback após falha externa; Copy Image e todos os paths renovam TTL somente após operação completa observável. |
| Lifecycle/crash recovery | PASS | Snapshot anterior válido é usado; corrupção total retorna erro; missing permanece visível; locked delete fica pending e retry/relaunch foi testado. |
| Privacy/protected content | PASS | Sem rede/login/upload, CSP/capabilities mínimas, diagnostics sem mídia/path, protected-content explícito e Redact pixel-only. Offline/trust gates passaram. |
| Performance/bounded runtime | PASS | 30 warm/cold, p95 28,03/123,31 ms, peak 82,35 MB; sequência 29,16 s/30 frames; um buffer/worker serial no caminho inspecionado. |
| Dependency/build memory | PASS | Lockfiles/gates aprovados; `.cargo/config.toml` força jobs 1, Cargo usa codegen-units 2, Node/Vitest têm heap/worker limitados; bundle atingiu apenas 57,36% de RAM. |
| Installer lifecycle | PARTIAL | NSIS/config/PE/script/guard PASS; clean install/upgrade/uninstall ainda sem execução em VM. |
| Harness Windows | PASS | Comandos canônicos screenshot, benchmark warm/cold e alias `sequence-30s` passaram no Windows PowerShell 5.1. |

## Regression/security notes

- Não restou blocker/major de código na reinspeção das Phases 1–3.
- Filesystem: paths gerenciados são canonicalizados, assinatura/tamanho PNG são limitados e a UI nunca grava paths diretamente.
- Clipboard: o lote continua single-write e o catálogo volta ao snapshot anterior quando o boundary externo falha.
- Editor/Redact: cursor/draft acessível não entra no autosave; somente annotations confirmadas são achatadas; Rust reencoda RGBA e remove metadata/camadas.
- Rede: nenhuma chamada HTTP/WebSocket/upload encontrada; capability default cobre apenas as quatro janelas e `core:default`.
- Windows: executável release e instalador usam subsystem GUI, portanto não abrem console preto. Path matrix 4/4 usa o path real copiado pelo app.
- Memória: todos os gates pesados documentados foram serializados; QA não iniciou gerador de build.

## Próxima ação obrigatória

Executar apenas o lifecycle NSIS numa VM Windows 11 descartável e anexar o resultado. Se clean install, primeira execução, upgrade, uninstall e preservação passarem, `AC-WINDOWS-01` pode mudar de PARTIAL para PASS e o relatório pode ser promovido a `verdict: pass`; não há correction packet de produto pendente neste snapshot.
