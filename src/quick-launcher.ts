import type { CaptureMode, HotkeySettings } from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError } from "./native-bridge";
import { formatHotkey } from "./hotkeys";

export interface LauncherOption {
  mode: CaptureMode;
  label: string;
  /** Acelerador padrão de fábrica; a tela substitui pelo configurado ao montar. */
  shortcut: string;
  description: string;
}

export const LAUNCHER_OPTIONS: readonly LauncherOption[] = [
  {
    mode: "screenshot",
    label: "Capturar região",
    shortcut: "Ctrl+Shift+4",
    description: "Marque a região e escolha Copiar ou Salvar.",
  },
  {
    mode: "recording",
    label: "Gravar 30 s",
    shortcut: "Ctrl+Shift+5",
    description: "Selecione livremente a área da sequência.",
  },
  {
    mode: "video",
    label: "Gravar vídeo",
    shortcut: "Ctrl+Shift+6",
    description: "Vídeo MP4 sem limite de tempo, com ponteiro.",
  },
] as const;

export function optionForMode(mode: CaptureMode): LauncherOption {
  return LAUNCHER_OPTIONS.find((option) => option.mode === mode) ?? LAUNCHER_OPTIONS[0]!;
}

export type LauncherCaptureBridge = Pick<
  NativeBridge,
  "beginRegionCapture" | "beginRecording" | "beginVideoRecording"
>;

/**
 * Abre a seleção do modo escolhido. O print usa o mesmo comando do atalho e da
 * bandeja (`begin_region_capture` → `begin_selection(Screenshot)`), então a
 * região ajustável é a mesma nas três entradas (AC-adjustable-selection-02).
 */
export async function beginLauncherMode(
  bridge: LauncherCaptureBridge,
  mode: CaptureMode,
): Promise<void> {
  if (mode === "screenshot") {
    await bridge.beginRegionCapture();
  } else if (mode === "recording") {
    await bridge.beginRecording();
  } else {
    await bridge.beginVideoRecording();
  }
}

function cameraIcon(): string {
  return '<svg aria-hidden="true" viewBox="0 0 24 24"><path d="M4 7.5h3l1.3-2h7.4l1.3 2h3v11H4z"/><circle cx="12" cy="13" r="3.2"/></svg>';
}

function recordingIcon(): string {
  return '<svg aria-hidden="true" viewBox="0 0 24 24"><rect x="4" y="6" width="12" height="12" rx="2"/><path d="m16 10 4-2v8l-4-2z"/></svg>';
}

function videoIcon(): string {
  return '<svg aria-hidden="true" viewBox="0 0 24 24"><rect x="3" y="6" width="13" height="12" rx="2"/><path d="m16 10 5-3v10l-5-3z"/><circle cx="7.5" cy="12" r="1.6"/></svg>';
}

export function iconForMode(mode: CaptureMode): string {
  if (mode === "screenshot") return cameraIcon();
  return mode === "recording" ? recordingIcon() : videoIcon();
}

function hotkeyForMode(mode: CaptureMode, settings: HotkeySettings): string {
  if (mode === "screenshot") return settings.screenshot;
  return mode === "recording" ? settings.recording : settings.video;
}

function isCaptureMode(value: string | undefined): value is CaptureMode {
  return value === "screenshot" || value === "recording" || value === "video";
}

export function mountQuickLauncher(root: HTMLElement, bridge: NativeBridge): void {
  root.className = "surface surface--launcher";
  root.innerHTML = `
    <section class="launcher" aria-labelledby="launcher-title">
      <header class="launcher__header">
        <div>
          <p class="eyebrow">AIOSON CAPTURE</p>
          <h1 id="launcher-title">Criar evidência</h1>
        </div>
        <button class="icon-button" data-action="close" aria-label="Fechar launcher">
          <svg aria-hidden="true" viewBox="0 0 24 24"><path d="m7 7 10 10M17 7 7 17"/></svg>
        </button>
      </header>
      <div class="launcher__options" role="group" aria-label="Modo de captura">
        ${LAUNCHER_OPTIONS.map(
          (option) => `
            <button class="launcher-option" data-mode="${option.mode}" type="button">
              <span class="launcher-option__icon">${iconForMode(option.mode)}</span>
              <span class="launcher-option__copy">
                <strong>${option.label}</strong>
                <span>${option.description}</span>
              </span>
              <kbd>${formatHotkey(option.shortcut)}</kbd>
            </button>
          `,
        ).join("")}
      </div>
      <p class="launcher__status" data-role="status" aria-live="polite">Escolha um modo.</p>
    </section>
  `;

  const status = root.querySelector<HTMLElement>('[data-role="status"]');
  const buttons = root.querySelectorAll<HTMLButtonElement>("[data-mode]");

  const setPreferredMode = (mode: CaptureMode): void => {
    for (const button of buttons) {
      const preferred = button.dataset.mode === mode;
      button.classList.toggle("is-preferred", preferred);
      if (preferred) {
        button.focus({ preventScroll: true });
      }
    }
  };

  const renderHotkeys = (settings: HotkeySettings): void => {
    for (const button of buttons) {
      const hint = button.querySelector<HTMLElement>("kbd");
      if (hint !== null && isCaptureMode(button.dataset.mode)) {
        hint.textContent = formatHotkey(hotkeyForMode(button.dataset.mode, settings));
      }
    }
  };

  const setStatus = (message: string, isError = false): void => {
    if (status !== null) {
      status.textContent = message;
      status.dataset.tone = isError ? "error" : "neutral";
    }
  };

  const chooseMode = async (mode: CaptureMode): Promise<void> => {
    setStatus(mode === "screenshot" ? "Abrindo seleção…" : "Preparando gravação…");
    try {
      await beginLauncherMode(bridge, mode);
    } catch (error: unknown) {
      const message =
        error instanceof NativeBridgeError
          ? error.message
          : "Não foi possível iniciar este modo.";
      setStatus(message, true);
    }
  };

  for (const button of buttons) {
    button.addEventListener("click", () => {
      const mode = button.dataset.mode;
      if (isCaptureMode(mode)) {
        void chooseMode(mode);
      }
    });
  }

  root.querySelector<HTMLButtonElement>('[data-action="close"]')?.addEventListener("click", () => {
    void bridge.hideLauncher();
  });

  window.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      void bridge.hideLauncher();
    }
    if (event.altKey && (event.key === "1" || event.key === "2" || event.key === "3")) {
      event.preventDefault();
      const option = LAUNCHER_OPTIONS[Number(event.key) - 1];
      if (option !== undefined) {
        void chooseMode(option.mode);
      }
    }
  });

  void bridge.onLauncherOpened(({ preferredMode }) => {
    setPreferredMode(preferredMode);
    setStatus("Escolha um modo.");
    // Reler a cada abertura blinda contra um evento de atualização perdido: a
    // dica exibida é sempre o atalho realmente registrado agora.
    void bridge.getHotkeySettings().then(renderHotkeys).catch(() => undefined);
  });
  void bridge.onHotkeysUpdated(renderHotkeys);
  void bridge.getHotkeySettings().then(renderHotkeys);

  setPreferredMode("screenshot");
}
