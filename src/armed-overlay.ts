import type { AppFailure, ArmedRecording, HotkeySettings } from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError } from "./native-bridge";

/**
 * Painel da região armada.
 *
 * Soltar o mouse num modo com duração não inicia mais a gravação: a região fica
 * marcada por uma moldura verde, nada cobre a tela e este painel espera o
 * operador. Iniciar vem do botão, do Enter com o painel em foco ou do mesmo
 * atalho global do modo — este último funciona com o foco em qualquer janela,
 * que é o caso comum de quem acabou de preparar o conteúdo a gravar.
 */

export function armedTitle(mode: ArmedRecording["mode"]): string {
  return mode === "video" ? "Vídeo pronto para gravar" : "Sequência pronta para gravar";
}

/** Tamanho da região em pixels físicos, o que o arquivo de fato terá. */
export function armedSizeLabel(armed: ArmedRecording): string {
  return `${armed.region.width} × ${armed.region.height} px`;
}

/** O atalho que inicia é o mesmo que depois vai parar a gravação do modo. */
export function armedHotkey(mode: ArmedRecording["mode"], settings: HotkeySettings): string {
  return mode === "video" ? settings.video : settings.recording;
}

/**
 * Pedido de início repetido (atalho e botão quase juntos) não é falha para o
 * operador: a gravação já está subindo pelo primeiro pedido.
 */
export function isDuplicateStart(failure: AppFailure): boolean {
  return failure.code === "recording_not_armed";
}

export interface ArmedPanelState {
  armed: ArmedRecording | null;
  hotkeys: HotkeySettings | null;
  starting: boolean;
  failure: string | null;
}

export interface ArmedPanelView {
  title: string;
  size: string;
  startLabel: string;
  startDisabled: boolean;
  cancelDisabled: boolean;
  tone: "neutral" | "error";
  /** O atalho vai separado porque é pintado como `<kbd>`, nunca como HTML. */
  status: { text: string; hotkey: string | null; after: string };
}

/**
 * O que o painel mostra em cada estado. Tudo em texto, sem depender da cor:
 * qual modo está pronto, o tamanho, o atalho, o início em andamento e o motivo
 * de uma falha — que nunca vem acompanhado de um anúncio de sucesso.
 */
export function armedPanelView(state: ArmedPanelState): ArmedPanelView {
  const { armed, hotkeys, starting, failure } = state;
  const view = {
    title: armed === null ? "Pronto para gravar" : armedTitle(armed.mode),
    size: armed === null ? "" : armedSizeLabel(armed),
    startLabel: starting ? "Iniciando…" : "Iniciar",
    startDisabled: starting || armed === null,
    cancelDisabled: starting,
  };
  if (failure !== null) {
    return { ...view, tone: "error", status: { text: failure, hotkey: null, after: "" } };
  }
  if (starting) {
    const text =
      armed?.mode === "video"
        ? "Iniciando… preparando o encoder de vídeo."
        : "Iniciando a sequência…";
    return { ...view, tone: "neutral", status: { text, hotkey: null, after: "" } };
  }
  if (armed !== null && hotkeys !== null) {
    return {
      ...view,
      tone: "neutral",
      status: {
        text: "Prepare a tela · ",
        hotkey: armedHotkey(armed.mode, hotkeys),
        after: " ou Iniciar começa · Esc cancela",
      },
    };
  }
  return {
    ...view,
    tone: "neutral",
    status: { text: "Prepare a tela · Iniciar começa · Esc cancela", hotkey: null, after: "" },
  };
}

export function armedHudMarkup(): string {
  return `
    <section class="recording-hud recording-hud--armed" aria-label="Gravação pronta para iniciar" data-role="hud" data-state="armed" data-tauri-drag-region>
      <div class="recording-hud__main" data-tauri-drag-region>
        <i class="recording-dot" aria-hidden="true" data-tauri-drag-region></i>
        <strong class="recording-armed__title" data-role="title" data-tauri-drag-region>Pronto para gravar</strong>
        <span class="recording-count" data-role="size" data-tauri-drag-region></span>
      </div>
      <div class="recording-actions">
        <button class="button button--ghost" data-action="cancel" type="button">Cancelar</button>
        <button class="button button--primary" data-action="start" type="button">Iniciar</button>
      </div>
      <p data-role="status" aria-live="polite"></p>
    </section>
  `;
}

export interface ArmedHud {
  /** Mostra o painel para uma região recém-armada e põe o foco em Iniciar. */
  arm(armed: ArmedRecording): void;
  /** O host ficou visível ou escondido; o teclado só vale com ele visível. */
  setActive(active: boolean): void;
}

export function mountArmedHud(root: HTMLElement, bridge: NativeBridge): ArmedHud {
  let armed: ArmedRecording | null = null;
  let hotkeys: HotkeySettings | null = null;
  let starting = false;
  let failure: string | null = null;
  let active = false;

  root.className = "surface surface--recording";
  root.innerHTML = armedHudMarkup();

  const titleNode = root.querySelector<HTMLElement>('[data-role="title"]');
  const sizeNode = root.querySelector<HTMLElement>('[data-role="size"]');
  const statusNode = root.querySelector<HTMLElement>('[data-role="status"]');
  const startButton = root.querySelector<HTMLButtonElement>('[data-action="start"]');
  const cancelButton = root.querySelector<HTMLButtonElement>('[data-action="cancel"]');

  const paint = (): void => {
    const view = armedPanelView({ armed, hotkeys, starting, failure });
    if (titleNode !== null) titleNode.textContent = view.title;
    if (sizeNode !== null) sizeNode.textContent = view.size;
    if (startButton !== null) {
      startButton.disabled = view.startDisabled;
      startButton.textContent = view.startLabel;
    }
    if (cancelButton !== null) cancelButton.disabled = view.cancelDisabled;
    if (statusNode !== null) {
      statusNode.dataset.tone = view.tone;
      statusNode.replaceChildren(view.status.text);
      if (view.status.hotkey !== null) {
        // Nó, não HTML: o atalho vem das configurações do operador.
        const key = document.createElement("kbd");
        key.textContent = view.status.hotkey;
        statusNode.append(key, view.status.after);
      }
    }
  };

  /**
   * O início falhou e a região continua armada: o motivo aparece e o foco
   * volta a Iniciar, que o "Iniciando…" tinha desabilitado.
   */
  const fail = (message: string): void => {
    failure = message;
    starting = false;
    paint();
    startButton?.focus();
  };

  const report = (error: unknown): void => {
    if (error instanceof NativeBridgeError && isDuplicateStart(error)) {
      return;
    }
    fail(error instanceof NativeBridgeError ? error.message : "A gravação não pôde ser iniciada.");
  };

  const start = (): void => {
    if (starting || armed === null) return;
    starting = true;
    failure = null;
    paint();
    void bridge.startArmedRecording().catch(report);
  };

  const cancel = (): void => {
    if (starting) return;
    void bridge.cancelRegionCapture().catch(report);
  };

  startButton?.addEventListener("click", start);
  cancelButton?.addEventListener("click", cancel);

  // Enter com o foco num botão já vira clique nele; o atalho da janela cobre o
  // foco fora dos botões. Esc cancela como no overlay de seleção.
  window.addEventListener("keydown", (event) => {
    if (!active || event.defaultPrevented) return;
    if (event.key === "Escape") {
      event.preventDefault();
      cancel();
      return;
    }
    if (event.key === "Enter" && !(event.target instanceof HTMLButtonElement)) {
      event.preventDefault();
      start();
    }
  });

  void bridge.onRecordingStarting(() => {
    if (armed === null) return;
    starting = true;
    failure = null;
    paint();
  });
  void bridge.onRecordingStartFailed((error) => {
    if (isDuplicateStart(error)) return;
    fail(error.message);
  });

  const applyHotkeys = (settings: HotkeySettings): void => {
    hotkeys = settings;
    paint();
  };
  void bridge.onHotkeysUpdated(applyHotkeys);
  void bridge.getHotkeySettings().then(applyHotkeys).catch(() => undefined);

  paint();

  return {
    arm(next: ArmedRecording): void {
      armed = next;
      starting = false;
      failure = null;
      paint();
      startButton?.focus();
    },
    setActive(next: boolean): void {
      active = next;
      if (!next) {
        starting = false;
      }
    },
  };
}
