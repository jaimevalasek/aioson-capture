import type { CopiedCapture } from "./models";

/**
 * Painel "Copiado" (AC-adjustable-selection-08).
 *
 * Vive na janela `recording`, que já é excluída das capturas: o caminho local
 * não aparece num print tirado enquanto o painel está na tela. Ele mostra o
 * caminho exatamente como foi para o clipboard e some sozinho; o backend
 * esconde a janela no mesmo prazo.
 */

/** Mesmo tempo do protótipo (`#/copiado`) e de `COPIED_TOAST_DURATION` no backend. */
export const COPIED_TOAST_MS = 4_500;

export const COPIED_TITLE = "Copiado";
export const COPIED_HINTS = [
  { target: "Terminal", text: "cola o caminho entre aspas." },
  { target: "Chat ou Paint", text: "cola a imagem." },
] as const;

const CHECK_ICON = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12l5 5 9-10"/></svg>';

/** Estrutura fixa; o caminho entra por `textContent`, nunca como HTML. */
export function copiedToastMarkup(): string {
  const hints = COPIED_HINTS.map((hint) => `<span><b>${hint.target}</b> ${hint.text}</span>`).join("");
  return `
    <section class="copied-toast" data-role="copied-toast" role="status" aria-live="polite">
      <div class="copied-toast__head">${CHECK_ICON}${COPIED_TITLE}</div>
      <div class="copied-toast__path" data-role="copied-path"></div>
      <div class="copied-toast__hints">${hints}</div>
    </section>
  `;
}

export interface ToastTimers {
  set(callback: () => void, ms: number): number;
  clear(handle: number): void;
}

const windowTimers: ToastTimers = {
  set: (callback, ms) => window.setTimeout(callback, ms),
  clear: (handle) => window.clearTimeout(handle),
};

/**
 * Um prazo por cópia: copiar de novo antes de o painel sumir recomeça a
 * contagem, em vez de o primeiro prazo esconder a segunda confirmação.
 */
export function createToastClock(timers: ToastTimers, onExpire: () => void) {
  let pending: number | null = null;
  const cancel = (): void => {
    if (pending !== null) {
      timers.clear(pending);
      pending = null;
    }
  };
  return {
    restart(): void {
      cancel();
      pending = timers.set(() => {
        pending = null;
        onExpire();
      }, COPIED_TOAST_MS);
    },
    cancel,
  };
}

export interface CopiedToast {
  show(copied: CopiedCapture): void;
  hide(): void;
}

export function mountCopiedToast(host: HTMLElement, timers: ToastTimers = windowTimers): CopiedToast {
  host.innerHTML = copiedToastMarkup();
  const panel = host.querySelector<HTMLElement>('[data-role="copied-toast"]');
  const pathNode = host.querySelector<HTMLElement>('[data-role="copied-path"]');
  const hide = (): void => {
    panel?.removeAttribute("data-state");
  };
  const clock = createToastClock(timers, hide);
  return {
    show(copied) {
      if (pathNode !== null) {
        pathNode.textContent = copied.quotedPath;
        pathNode.title = copied.quotedPath;
      }
      panel?.setAttribute("data-state", "success");
      clock.restart();
    },
    hide() {
      clock.cancel();
      hide();
    },
  };
}
