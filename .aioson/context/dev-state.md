---
last_updated: 2026-09-03
active_feature: video-recording
next_step: "Smoke do operador no instalador novo: legibilidade do texto em ENCODER_QUALITY 62, arrastar o HUD e clicar Parar depois do arraste, gravar 10 min com som e narracao, enviar por WhatsApp e Telegram, e matar o processo no meio"
status: in_progress
---

# Dev State

**Feature:** video-recording
**Status:** in_progress
**Next step:** Smoke do operador no instalador novo: legibilidade do texto em `ENCODER_QUALITY` 62, arrastar o HUD e clicar `Parar` depois do arraste, gravar 10 min com som e narração, enviar por WhatsApp e Telegram, e matar o processo no meio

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
