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

/**
 * Marcação do HUD de sequência.
 *
 * Mesma disciplina de arraste do HUD de vídeo: `data-tauri-drag-region` só nos
 * elementos não interativos. Os dois HUDs vivem na mesma janela `recording`
 * (`mountRecordingSurface`), então arrastar precisa funcionar igual nos dois —
 * o operador não sabe que são dois componentes.
 */
export function recordingHudMarkup(): string {
  return `
    <section class="recording-hud" aria-label="Gravação em andamento" data-role="hud" data-state="recording" data-tauri-drag-region>
      <div class="recording-hud__main" data-tauri-drag-region>
        <i class="recording-dot" aria-hidden="true" data-tauri-drag-region></i>
        <span class="recording-time" data-role="clock" data-tauri-drag-region>00:00 / 05:00</span>
        <div class="recording-progress" aria-hidden="true" data-tauri-drag-region>
          <span data-role="progress" style="width: 0%"></span>
        </div>
        <span class="recording-count" data-role="count" data-tauri-drag-region>0/${MAX_RECORDING_FRAMES} frames</span>
      </div>
      <div class="recording-actions">
        <button class="button button--ghost" data-action="cancel" type="button">Cancelar</button>
        <button class="button button--primary" data-action="stop" type="button">Parar</button>
      </div>
      <p data-role="status" aria-live="polite"></p>
    </section>
  `;
}

export function mountRecordingHud(root: HTMLElement, bridge: NativeBridge): void {
  let session: SequenceSession | null = null;
  let frameCount = 0;
  let timer: number | null = null;
  let stopHotkey: string | null = null;
  let closing: RecordingClosing | null = null;
  let failure: string | null = null;

  // A estrutura é montada uma única vez. O relógio bate a cada 250 ms e, se cada
  // tique refizesse o `innerHTML`, o botão Parar seria destruído e recriado no
  // meio do clique: caindo entre o `mousedown` e o `mouseup`, o nó que o usuário
  // apertou deixa de existir e o `click` nunca chega a ser disparado — o clique
  // some. Daqui em diante o tique só troca texto e atributo.
  root.className = "surface surface--recording";
  root.innerHTML = recordingHudMarkup();

  const hud = root.querySelector<HTMLElement>('[data-role="hud"]');
  const clockNode = root.querySelector<HTMLElement>('[data-role="clock"]');
  const progressNode = root.querySelector<HTMLElement>('[data-role="progress"]');
  const countNode = root.querySelector<HTMLElement>('[data-role="count"]');
  const statusNode = root.querySelector<HTMLElement>('[data-role="status"]');
  const stopButton = root.querySelector<HTMLButtonElement>('[data-action="stop"]');
  const cancelButton = root.querySelector<HTMLButtonElement>('[data-action="cancel"]');

  const paintStatus = (): void => {
    if (statusNode === null) return;
    statusNode.replaceChildren();
    if (failure !== null) {
      statusNode.dataset.tone = "error";
      statusNode.textContent = failure;
      return;
    }
    statusNode.dataset.tone = "neutral";
    if (closing !== null) {
      statusNode.textContent = recordingClosingCopy(closing);
      return;
    }
    statusNode.append(`Captura quando a tela muda · máximo ${MAX_RECORDING_FRAMES} PNGs`);
    if (stopHotkey !== null) {
      // Montado como nó, não como HTML: o atalho vem das configurações e não
      // precisa passar por interpolação de marcação.
      const key = document.createElement("kbd");
      key.textContent = stopHotkey;
      statusNode.append(" · ", key, " também para");
    }
  };

  const paint = (): void => {
    const elapsed = session === null ? 0 : recordingElapsedSeconds(session.startedAtMs);
    if (hud !== null) {
      hud.dataset.state = closing === null ? "recording" : "closing";
    }
    if (clockNode !== null) {
      clockNode.textContent = `${recordingClock(elapsed)} / 05:00`;
    }
    if (progressNode !== null) {
      progressNode.style.width = `${recordingFrameProgressPercent(frameCount)}%`;
    }
    if (countNode !== null) {
      countNode.textContent = `${frameCount}/${MAX_RECORDING_FRAMES} frame${frameCount === 1 ? "" : "s"}`;
    }
    if (stopButton !== null) {
      stopButton.disabled = closing !== null;
      stopButton.textContent = closing === null ? "Parar" : "Parando…";
    }
    if (cancelButton !== null) {
      cancelButton.disabled = closing !== null;
    }
    paintStatus();
  };

  const report = (error: unknown): void => {
    // Guardado no estado, não escrito direto no nó: o tique seguinte repintaria
    // por cima e a mensagem sumiria em menos de 250 ms.
    failure = error instanceof NativeBridgeError
      ? error.message
      : "A gravação não concluiu a ação.";
    closing = null;
    paint();
  };

  const startTicking = (): void => {
    if (timer !== null) {
      window.clearInterval(timer);
    }
    timer = window.setInterval(paint, 250);
  };

  stopButton?.addEventListener("click", () => {
    if (closing !== null) return;
    // Pinta o estado antes da IPC: o worker ainda termina a sondagem em voo.
    closing = "stop";
    failure = null;
    paint();
    void bridge.stopSequenceRecording().catch(report);
  });
  cancelButton?.addEventListener("click", () => {
    if (closing !== null) return;
    closing = "cancel";
    failure = null;
    paint();
    void bridge.cancelSequenceRecording().catch(report);
  });

  const updateProgress = (progress: SequenceProgress): void => {
    if (session?.id !== progress.sessionId) {
      return;
    }
    frameCount = progress.frameCount;
    paint();
  };

  void bridge.onSequenceStarted((nextSession) => {
    session = nextSession;
    frameCount = 0;
    closing = null;
    failure = null;
    startTicking();
    paint();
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
    paint();
  });

  // O mesmo atalho que inicia a gravação também para: mostra qual é, porque o HUD
  // pode acabar atrás de outra janela.
  const applyStopHotkey = (settings: { recording: string }): void => {
    stopHotkey = settings.recording;
    paint();
  };
  void bridge.onHotkeysUpdated(applyStopHotkey);
  void bridge.getHotkeySettings().then(applyStopHotkey).catch(() => undefined);

  void bridge.activeSequenceSession().then((activeSession) => {
    if (activeSession !== null && session === null) {
      session = activeSession;
      startTicking();
      paint();
    }
  }).catch(report);

  paint();
}
