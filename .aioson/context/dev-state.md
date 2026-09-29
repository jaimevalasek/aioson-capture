---
last_updated: 2026-09-26
active_feature: video-recording
next_step: "@qa verifica video-recording (fases 1 e 2 do plano D4/D5); smoke de operador pendente: atalho global com foco em outro app, cor da moldura, leitor de tela, monitor com tela preta, 4K"
status: completed
---

# Dev State

**Feature:** video-recording
**Status:** completed
**Next step:** @qa verifica as fases 1 e 2 do plano D4/D5 contra o PRD e o release. O NSIS novo está em `src-tauri/target/release/bundle/nsis/Aioson Capture_0.3.0_x64-setup.exe`. Só o operador observa: atalho global com foco em outro app, moldura verde→vermelha na tela, leitor de tela no painel, monitor/driver onde a tela preta aparecia, latência em 4K, WhatsApp/Telegram e 10 min sob carga. O app instalado foi restaurado após o smoke.

## Context package

1. project.context.md
2. prd-video-recording.md
3. implementation-plan-video-recording.md
4. simple-plans/video-size-tuning.md
5. simple-plans/recording-hud-drag.md

## History

- 2026-08-12: phase ? — Smoke do operador com 2+ displays; depois iniciar editor-annotation-toolset (slice 1: editor-tools.ts)
- 2026-08-12: phase ? — Smoke do operador: multi-monitor (2+ displays) e editor (ferramentas novas, cor/traço, Ctrl+Z/Y, crop)
- 2026-09-02: phase ? — Smoke do operador: rolar a folha de contato ate o fim e marcar frames
- 2026-09-02: video-recording fase 1 — gravar do launcher e ter o .mp4 que reproduz. Probe do contêiner aprovado (parcial sem `Finalize` continua estruturalmente válido, 1,31 MB/min). Sessão real de desktop gravada pelo mesmo `video::session::run` do comando: 139 quadros em 4,7 s, MP4 fragmentado com 16 fragmentos.
- 2026-09-03: fases 2, 3 e 4 — biblioteca, áudio real e HUD; 19/19 ACs com teste.
- 2026-09-03: simple-plan `video-size-tuning` — `ENCODER_QUALITY` 72→62, `AUDIO_BYTES_PER_SECOND` 16 000→12 000 e divisor de `target_bitrate` /25→/40. Medido no mesmo probe: 5,03 → **2,78 MB/min** (−45%), com `Sistema: ativo · Microfone: ativo` em todos os tiques e o `.mp4` com `trak: 2`, `avc1`+`mp4a`, `fully parsed: true`.
- 2026-09-03: simple-plan `recording-hud-drag` — `data-tauri-drag-region` nos elementos não interativos dos **dois** HUDs, `cursor: grab`/`grabbing`. Marcação extraída como função pura (`videoHudMarkup`, `recordingHudMarkup`) para testar em `node` sem DOM. DOM real conferido por CDP: 11 regiões de arraste, 0 em `button`, 0 em `.audio-chips`.
- 2026-09-23: correção da interface e cadência — barra principal com Gravar vídeo, MP4 a 20 fps, probe nativo 30 s/601 quadros/991 828 B, 146 testes frontend e 29 contratos de vídeo verdes; release e NSIS gerados. Evidências completas no dossier.
- 2026-09-23: fase 1 Pausar/Continuar — HUD real e IPC Tauri; worker fecha quadro/áudio na pausa, exclui tempo pausado do PTS e reabre WASAPI preservando mudo. `npm run test` 147/147, `cargo test` e auditoria AC 23/23 passaram. Probe nativo: 5 s + 10 s pausados + 8 s = relatório 13 087 ms, MP4 13 056 ms, 20 fps, bytes estáveis durante a pausa. Smoke pelo executável release: botão Gravar vídeo → início → Pausar (relógio congelado) → Continuar → Parar; resultado/histórico 3 184 ms, arquivo 3 157 ms. Parar pausado entregou MP4 pronto; Cancelar pausado removeu o arquivo. NSIS release gerado; artefatos de teste movidos à lixeira do app e instância instalada anterior restaurada. Evidência detalhada no dossier.

- 2026-09-26: pedido do dono (D4/D5 em `features/video-recording/owner-decisions.md`).
  **D4 — início armado:** soltar o mouse em Gravar vídeo e Gravar 30 s arma a região
  (`CoordinatorPhase::Armed`); a gravação começa pelo atalho global do modo, pelo Enter
  ou pelo botão Iniciar do painel (`src/armed-overlay.ts`); o mesmo atalho depois para.
  **D5 — seleção sem tela preta:** o overlay pinta a imagem congelada do display
  (`read_capture_backdrop`) como fundo opaco e o screenshot sai dessa imagem; região
  armada/gravando usa moldura nativa Win32 (`src-tauri/src/region_frame.rs`, excluída da
  captura, deixa o clique passar) e o overlay webview nunca mais alterna `WS_EX_LAYERED`.
  **Bug achado no smoke:** com a sombra de janela sem decoração, a área cliente do overlay
  ficava em (8, 1) — invadia 8 px do monitor vizinho e deslocava a região selecionada;
  corrigido com `shadow(false)` + compensação medida em `place_capture_window`.
  Verificação: `npm run test` 158/158; `cargo test` 82 unitários + contratos PASS; `npm run
  tauri -- build` + NSIS PASS; `git diff --check` PASS. Smoke no executável release por CDP,
  dois monitores (1920×1080 + 2560×1080): janela = área cliente = display nos dois; fundo
  congelado pintado; armado sem sessão por 1,5 s; Iniciar → MP4 pronto (4,3 s e 2,0 s, um em
  cada monitor); sequência armada → revisão; Esc no painel cancela; Tab repinta o fundo;
  screenshot 641×361 recortado do fundo. Itens do smoke movidos à lixeira do app; instância
  instalada restaurada. **Não verificável aqui:** atalho global (antivírus bloqueia input
  sintético) e a aparência na tela (as janelas são excluídas de qualquer captura).

- 2026-09-26: plano D4/D5 aprovado (Product → Sheldon → Planner), fases 1 e 2 fechadas.
  Lacunas cobertas por teste: fundo congelado sem imagem, troca de display e resposta
  atrasada (`createBackdropPainter`); recorte local com origem negativa e escala 1,25
  (`SelectionBackdrop::local_region`); roteamento dos atalhos, Alt+F4 e reentrada com
  região armada (`duration_hotkey_action`, `recording_close_action`, `active_surface`);
  corrida de dois inícios; estados do painel (`armedPanelView`). Correções achadas:
  `start_sequence` podia deixar sessão sem worker; `start_video` deixava item de catálogo
  no erro de join; `?` em eventos podia perder a região armada. Verificação: `npm run test`
  170/170, `cargo test` completo, AC audit 28/28, release + NSIS; smoke no release por CDP
  `Input.dispatch*` (entrada do renderer, passa pelo overlay e painel reais) 54/54 nos dois
  monitores; probe nativo 13 089 ms com 10 s de pausa excluídos. Detalhes no dossier.

## Notas de ambiente (custaram tempo; ficam registradas)

- O binário **debug** carrega de `http://127.0.0.1:1420` (`devUrl`). Sem o Vite no
  ar, as quatro janelas viram `chrome-error://chromewebdata/` e o app parece
  quebrado sem estar. Rodar `npm run dev` antes de qualquer smoke em debug, ou
  usar o build de release, que embute o `dist`.
- As quatro janelas levam `set_content_protected(true)` (`shell.rs:708-711`),
  então **nenhuma** aparece em captura de tela nem em `PrintWindow`. Verificação
  visual do app por screenshot não funciona; use CDP
  (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`).
- O Kaspersky desta máquina bloqueia injeção de input sintético: `SendInput`
  retorna sucesso e o app não recebe nada. Gestos de mouse/teclado no app real
  são smoke de operador, não automatizáveis aqui.
- Dentro das webviews, `Input.dispatchMouseEvent`/`Input.dispatchKeyEvent` do CDP
  funcionam (não passam pelo `SendInput`): arrastar no overlay, Enter/Esc/Tab e
  cliques no painel exercitam o código real. Atalho global continua fora de alcance.
- Títulos com acento ("Gravando região") chegam do PowerShell em outra codificação;
  compare pelo prefixo sem acento.
