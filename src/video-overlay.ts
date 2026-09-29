import type { AudioSource, AudioSourceState, VideoPhase, VideoProgress, VideoSession } from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError } from "./native-bridge";

/**
 * HUD da gravação de vídeo.
 *
 * Difere do HUD de sequência em uma coisa que muda tudo: aqui não existe fim
 * previsto. Sem teto de duração, uma barra de progresso mentiria e um relógio
 * "00:12 / 05:00" prometeria um limite que não existe (RULE-video-recording-08).
 * O que substitui o teto é o custo visível: tempo corrido, bytes já no disco e
 * quais fontes de áudio estão de fato entrando no arquivo.
 */

/** Tempo corrido. Cresce sem denominador — não há "de quanto". */
export function videoClock(elapsedMs: number): string {
  const totalSeconds = Math.max(0, Math.floor(elapsedMs / 1_000));
  const hours = Math.floor(totalSeconds / 3_600);
  const minutes = Math.floor((totalSeconds % 3_600) / 60);
  const seconds = totalSeconds % 60;
  const body = `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
  return hours > 0 ? `${hours}:${body}` : body;
}

/** Tamanho já escrito em disco, na maior unidade que ainda mostra um dígito. */
export function videoDiskLabel(bytesWritten: number): string {
  const bytes = Math.max(0, bytesWritten);
  if (bytes < 1_024) return `${bytes} B`;
  const units = ["KB", "MB", "GB"] as const;
  let value = bytes / 1_024;
  let unit = 0;
  while (value >= 1_024 && unit < units.length - 1) {
    value /= 1_024;
    unit += 1;
  }
  return `${value.toFixed(value >= 100 ? 0 : 1)} ${units[unit]}`;
}

export function audioSourceLabel(source: AudioSource): string {
  return source === "system" ? "Sistema" : "Microfone";
}

export type AudioChipState = "active" | "muted" | "unavailable";

/**
 * Estado do chip de uma fonte. Indisponível vence mudo: uma fonte que não existe
 * não pode ser silenciada, e mostrar "mudo" ali esconderia o motivo real
 * (RULE-video-recording-03).
 */
export function audioChipState(state: AudioSourceState): AudioChipState {
  if (!state.available) return "unavailable";
  return state.muted ? "muted" : "active";
}

export function audioChipCopy(state: AudioSourceState): string {
  const label = audioSourceLabel(state.source);
  switch (audioChipState(state)) {
    case "unavailable":
      return `${label} indisponível`;
    case "muted":
      return `${label} mudo`;
    default:
      return label;
  }
}

/** O que o chip promete ao ser clicado. Uma fonte ausente não promete nada. */
export function audioChipHint(state: AudioSourceState): string {
  if (!state.available) {
    return state.detail ?? `${audioSourceLabel(state.source)} não está disponível nesta máquina.`;
  }
  return state.muted
    ? `Voltar a gravar o ${audioSourceLabel(state.source).toLocaleLowerCase("pt-BR")}`
    : `Silenciar o ${audioSourceLabel(state.source).toLocaleLowerCase("pt-BR")}`;
}

export type VideoClosing = "stop" | "cancel";

/**
 * Encerrar não é instantâneo: o encoder ainda fecha o fragmento em andamento e
 * escreve o índice final. A mensagem explica a espera em vez de deixar o HUD
 * parecendo travado (AC-video-recording-10).
 */
export function videoClosingCopy(closing: VideoClosing): string {
  return closing === "cancel"
    ? "Cancelando… descartando o arquivo desta gravação."
    : "Parando… fechando o arquivo de vídeo.";
}

export function videoPauseAction(phase: VideoPhase): string {
  if (phase === "paused" || phase === "resuming") return "Continuar";
  if (phase === "pausing") return "Pausando…";
  return "Pausar";
}

export function videoPauseStatus(phase: VideoPhase): string | null {
  if (phase === "pausing") return "Pausando…";
  if (phase === "resuming") return "Continuando…";
  if (phase === "paused") return "Pausado · tempo gravado congelado";
  if (phase === "closing") return "Encerrando a gravação…";
  return null;
}

/**
 * Aviso de disco. Aparece antes de o disco encher, porque a gravação encerra
 * sozinha no piso e o operador precisa da chance de agir antes disso
 * (BR-video-recording-05).
 */
/**
 * Marcação do HUD de vídeo.
 *
 * `data-tauri-drag-region` move a janela pelo gesto nativo do Tauri, sem
 * `pointermove` próprio. O Tauri só arrasta quando o **alvo** do evento carrega
 * o atributo, então botões, chips de áudio e qualquer descendente interativo
 * continuam clicáveis sem exceção codificada aqui — a regra é não marcá-los.
 * Como as quatro janelas são `set_content_protected`, o HUD não entra no vídeo
 * em posição nenhuma (RULE-video-recording-07).
 */
export function videoHudMarkup(): string {
  return `
    <section class="recording-hud recording-hud--video" aria-label="Gravação de vídeo em andamento" data-role="hud" data-state="recording" data-tauri-drag-region>
      <div class="recording-hud__main" data-tauri-drag-region>
        <i class="recording-dot" aria-hidden="true" data-tauri-drag-region></i>
        <span class="recording-time" data-role="clock" data-tauri-drag-region>00:00</span>
        <span class="recording-count" data-role="disk" data-tauri-drag-region>0 B</span>
        <div class="audio-chips" data-role="audio" aria-label="Fontes de áudio"></div>
      </div>
      <div class="recording-actions">
        <button class="button button--ghost" data-action="cancel" type="button">Cancelar</button>
        <button class="button button--ghost" data-action="pause" type="button">Pausar</button>
        <button class="button button--primary" data-action="stop" type="button">Parar</button>
      </div>
      <p data-role="status" aria-live="polite"></p>
    </section>
  `;
}

export function videoDiskWarningCopy(): string {
  return "Pouco espaço em disco. A gravação encerra sozinha antes de encher, preservando o arquivo.";
}

export function mountVideoHud(root: HTMLElement, bridge: NativeBridge): void {
  let session: VideoSession | null = null;
  let elapsedMs = 0;
  let bytesWritten = 0;
  let diskWarning = false;
  let sources: AudioSourceState[] = [];
  let stopHotkey: string | null = null;
  let closing: VideoClosing | null = null;
  let phase: VideoPhase = "recording";
  let failure: string | null = null;

  // Mesma disciplina do HUD de sequência: a estrutura é montada uma vez e o
  // tique só troca texto e atributo. Refazer o `innerHTML` a cada 250 ms
  // destruiria o botão entre o `mousedown` e o `mouseup`, e o clique sumiria.
  root.className = "surface surface--recording";
  root.innerHTML = videoHudMarkup();

  const hud = root.querySelector<HTMLElement>('[data-role="hud"]');
  const clockNode = root.querySelector<HTMLElement>('[data-role="clock"]');
  const diskNode = root.querySelector<HTMLElement>('[data-role="disk"]');
  const audioNode = root.querySelector<HTMLElement>('[data-role="audio"]');
  const statusNode = root.querySelector<HTMLElement>('[data-role="status"]');
  const stopButton = root.querySelector<HTMLButtonElement>('[data-action="stop"]');
  const cancelButton = root.querySelector<HTMLButtonElement>('[data-action="cancel"]');
  const pauseButton = root.querySelector<HTMLButtonElement>('[data-action="pause"]');

  const paintAudio = (): void => {
    if (audioNode === null) return;
    audioNode.replaceChildren();
    for (const state of sources) {
      // Nó, não HTML: `detail` vem do sistema operacional e não passa por
      // interpolação de marcação.
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "audio-chip";
      chip.dataset.source = state.source;
      chip.dataset.state = audioChipState(state);
      chip.disabled = !state.available || closing !== null;
      chip.textContent = audioChipCopy(state);
      chip.title = audioChipHint(state);
      chip.setAttribute("aria-pressed", String(state.muted));
      chip.addEventListener("click", () => {
        if (!state.available || closing !== null) return;
        // A gravação não é interrompida pelo mudo (BR-video-recording-04).
        void bridge
          .setVideoAudioMuted(state.source, !state.muted)
          .then((next) => {
            sources = next;
            paintAudio();
          })
          .catch(report);
      });
      audioNode.append(chip);
    }
  };

  const paintStatus = (): void => {
    if (statusNode === null) return;
    statusNode.replaceChildren();
    if (failure !== null) {
      statusNode.dataset.tone = "error";
      statusNode.textContent = failure;
      return;
    }
    if (closing !== null) {
      statusNode.dataset.tone = "neutral";
      statusNode.textContent = videoClosingCopy(closing);
      return;
    }
    const pauseStatus = videoPauseStatus(phase);
    if (pauseStatus !== null) {
      statusNode.dataset.tone = "neutral";
      statusNode.textContent = pauseStatus;
      return;
    }
    if (diskWarning) {
      statusNode.dataset.tone = "warning";
      statusNode.textContent = videoDiskWarningCopy();
      return;
    }
    statusNode.dataset.tone = "neutral";
    statusNode.append("Gravando sem limite de tempo");
    if (stopHotkey !== null) {
      const key = document.createElement("kbd");
      key.textContent = stopHotkey;
      statusNode.append(" · ", key, " também para");
    }
  };

  const paint = (): void => {
    if (hud !== null) {
      hud.dataset.state = closing === null ? phase : "closing";
      hud.setAttribute("aria-label", phase === "paused" ? "Gravação de vídeo pausada" : "Gravação de vídeo em andamento");
      hud.dataset.disk = diskWarning ? "warning" : "ok";
    }
    if (clockNode !== null) {
      clockNode.textContent = videoClock(elapsedMs);
    }
    if (diskNode !== null) {
      diskNode.textContent = videoDiskLabel(bytesWritten);
    }
    if (stopButton !== null) {
      stopButton.disabled = closing !== null || phase === "closing";
      stopButton.textContent = closing === null ? "Parar" : "Parando…";
    }
    if (cancelButton !== null) {
      cancelButton.disabled = closing !== null || phase === "closing";
    }
    if (pauseButton !== null) {
      pauseButton.disabled = closing !== null || phase === "pausing" || phase === "resuming" || phase === "closing";
      pauseButton.textContent = videoPauseAction(phase);
      pauseButton.setAttribute("aria-label", pauseButton.textContent);
    }
    paintAudio();
    paintStatus();
  };

  function report(error: unknown): void {
    failure = error instanceof NativeBridgeError
      ? error.message
      : "A gravação não concluiu a ação.";
    closing = null;
    paint();
  }

  stopButton?.addEventListener("click", () => {
    if (closing !== null) return;
    closing = "stop";
    failure = null;
    paint();
    void bridge.stopVideoRecording().catch(report);
  });
  cancelButton?.addEventListener("click", () => {
    if (closing !== null) return;
    closing = "cancel";
    failure = null;
    paint();
    void bridge.cancelVideoRecording().catch(report);
  });
  pauseButton?.addEventListener("click", () => {
    if (closing !== null || phase === "pausing" || phase === "resuming") return;
    const resume = phase === "paused";
    phase = resume ? "resuming" : "pausing";
    failure = null;
    paint();
    void (resume ? bridge.resumeVideoRecording() : bridge.pauseVideoRecording())
      .catch(async (error: unknown) => {
        try {
          phase = (await bridge.activeVideoSession())?.phase ?? "closing";
        } catch {
          phase = "closing";
        }
        report(error);
      });
  });

  void bridge.onVideoStarted((nextSession) => {
    session = nextSession;
    phase = nextSession.phase;
    elapsedMs = 0;
    bytesWritten = 0;
    diskWarning = false;
    closing = null;
    failure = null;
    paint();
  });

  // O tempo e o tamanho vêm do worker, não de um relógio local: é o mesmo número
  // que a duração do arquivo vai ter (AC-video-recording-15).
  void bridge.onVideoProgress((progress: VideoProgress) => {
    if (session !== null && session.id !== progress.sessionId) return;
    elapsedMs = progress.elapsedMs;
    bytesWritten = progress.bytesWritten;
    diskWarning = progress.diskWarning;
    sources = progress.audioSources;
    if (closing === null && !(phase === "pausing" && progress.phase === "recording")
      && !(phase === "resuming" && progress.phase === "paused")) {
      phase = progress.phase;
    }
    paint();
  });

  void bridge.onVideoFinished(() => {
    session = null;
    phase = "recording";
    elapsedMs = 0;
    bytesWritten = 0;
    diskWarning = false;
    closing = null;
    sources = [];
    paint();
  });

  const applyStopHotkey = (settings: { video: string }): void => {
    stopHotkey = settings.video;
    paint();
  };
  void bridge.onHotkeysUpdated(applyStopHotkey);
  void bridge.getHotkeySettings().then(applyStopHotkey).catch(() => undefined);

  void bridge
    .activeVideoSession()
    .then((activeSession) => {
      if (activeSession !== null && session === null) {
        session = activeSession;
        phase = activeSession.phase;
        paint();
      }
    })
    .catch(report);

  void bridge
    .videoAudioSources()
    .then((initial) => {
      if (sources.length === 0) {
        sources = initial;
        paint();
      }
    })
    .catch(() => undefined);

  paint();
}
