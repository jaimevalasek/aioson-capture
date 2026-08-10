import type {
  CaptureTarget,
  PhysicalRect,
  SequenceProgress,
  SequenceSession,
} from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError } from "./native-bridge";

/** Teto de segurança da gravação; o limite prático é o de frames ou o Parar do usuário. */
const MAX_RECORDING_SECONDS = 300;
const MAX_RECORDING_FRAMES = 30;

export function recordingElapsedSeconds(startedAtMs: number, nowMs = Date.now()): number {
  const elapsed = Math.max(0, Math.floor((nowMs - startedAtMs) / 1_000));
  return Math.min(MAX_RECORDING_SECONDS, elapsed);
}

export function recordingClock(elapsedSeconds: number): string {
  const bounded = Math.max(0, Math.min(MAX_RECORDING_SECONDS, Math.floor(elapsedSeconds)));
  const minutes = Math.floor(bounded / 60);
  const seconds = bounded % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

/** O progresso segue os frames capturados: com gravação por mudança, o relógio não diz quanto falta. */
export function recordingFrameProgressPercent(frameCount: number): number {
  return Math.max(0, Math.min(100, (frameCount / MAX_RECORDING_FRAMES) * 100));
}

export type RecordingClosing = "stop" | "cancel";

/**
 * O worker termina a sondagem em andamento antes de encerrar: quando ela pegou uma
 * mudança, ainda há um PNG para codificar e gravar. A mensagem explica a espera em vez
 * de deixar o HUD parecendo travado.
 */
export function recordingClosingCopy(closing: RecordingClosing): string {
  return closing === "cancel"
    ? "Cancelando… descartando os PNGs desta gravação."
    : "Parando… salvando o frame em andamento.";
}

export function recordingRegionFromPhysical(
  region: PhysicalRect,
  target: CaptureTarget,
): PhysicalRect {
  return {
    x: Math.round((region.x - target.originX) / target.scaleFactor),
    y: Math.round((region.y - target.originY) / target.scaleFactor),
    width: Math.round(region.width / target.scaleFactor),
    height: Math.round(region.height / target.scaleFactor),
  };
}

export function mountRecordingHud(root: HTMLElement, bridge: NativeBridge): void {
  let session: SequenceSession | null = null;
  let frameCount = 0;
  let timer: number | null = null;
  let stopHotkey: string | null = null;
  let closing: RecordingClosing | null = null;

  const render = (): void => {
    const elapsed = session === null ? 0 : recordingElapsedSeconds(session.startedAtMs);
    const progress = recordingFrameProgressPercent(frameCount);
    root.className = "surface surface--recording";
    root.innerHTML = `
      <section class="recording-hud" aria-label="Gravação em andamento" data-state="${closing === null ? "recording" : "closing"}">
        <div class="recording-hud__main">
          <i class="recording-dot" aria-hidden="true"></i>
          <span class="recording-time">${recordingClock(elapsed)} / 05:00</span>
          <div class="recording-progress" aria-hidden="true">
            <span style="width: ${progress}%"></span>
          </div>
          <span class="recording-count">${frameCount}/${MAX_RECORDING_FRAMES} frame${frameCount === 1 ? "" : "s"}</span>
        </div>
        <div class="recording-actions">
          <button class="button button--ghost" data-action="cancel" type="button" ${closing === null ? "" : "disabled"}>Cancelar</button>
          <button class="button button--primary" data-action="stop" type="button" ${closing === null ? "" : "disabled"}>${closing === null ? "Parar" : "Parando…"}</button>
        </div>
        <p data-role="status" aria-live="polite">${closing === null
          ? `Captura quando a tela muda · máximo 30 PNGs${stopHotkey === null ? "" : ` · <kbd>${stopHotkey}</kbd> também para`}`
          : recordingClosingCopy(closing)}</p>
      </section>
    `;
    bindActions();
  };

  const report = (error: unknown): void => {
    const status = root.querySelector<HTMLElement>('[data-role="status"]');
    if (status !== null) {
      status.textContent =
        error instanceof NativeBridgeError ? error.message : "A gravação não concluiu a ação.";
      status.dataset.tone = "error";
    }
  };

  const bindActions = (): void => {
    root.querySelector('[data-action="stop"]')?.addEventListener("click", () => {
      // Pinta o estado antes da IPC: o worker ainda termina a sondagem em voo.
      closing = "stop";
      render();
      void bridge.stopSequenceRecording().catch(report);
    });
    root.querySelector('[data-action="cancel"]')?.addEventListener("click", () => {
      closing = "cancel";
      render();
      void bridge.cancelSequenceRecording().catch(report);
    });
  };

  const updateProgress = (progress: SequenceProgress): void => {
    if (session?.id !== progress.sessionId) {
      return;
    }
    frameCount = progress.frameCount;
    render();
  };

  void bridge.onSequenceStarted((nextSession) => {
    session = nextSession;
    frameCount = 0;
    closing = null;
    if (timer !== null) {
      window.clearInterval(timer);
    }
    timer = window.setInterval(render, 250);
    render();
  });
  void bridge.onSequenceProgress(updateProgress);
  void bridge.onSequenceFinished(() => {
    if (timer !== null) {
      window.clearInterval(timer);
      timer = null;
    }
    session = null;
    frameCount = 0;
    closing = null;
  });

  // O mesmo atalho que inicia a gravação também para: mostra qual é, porque o HUD
  // pode acabar atrás de outra janela.
  const applyStopHotkey = (settings: { recording: string }): void => {
    stopHotkey = settings.recording;
    render();
  };
  void bridge.onHotkeysUpdated(applyStopHotkey);
  void bridge.getHotkeySettings().then(applyStopHotkey).catch(() => undefined);

  void bridge.activeSequenceSession().then((activeSession) => {
    if (activeSession !== null && session === null) {
      session = activeSession;
      timer = window.setInterval(render, 250);
      render();
    }
  }).catch(report);

  render();
}
