import type { NativeBridge } from "./native-bridge";

/**
 * Barra de título desenhada pelo app. A janela principal sobe com
 * `decorations(false)` (ver `src-tauri/src/shell.rs`), então minimizar,
 * maximizar, fechar e arrastar são responsabilidade daqui — as três ações de
 * captura ficam visíveis em todas as telas.
 */

const MINIMIZE_ICON =
  '<svg viewBox="0 0 10 10" aria-hidden="true" focusable="false"><path d="M0 5h10" /></svg>';

const MAXIMIZE_ICON =
  '<svg class="window-control__glyph window-control__glyph--maximize" viewBox="0 0 10 10" aria-hidden="true" focusable="false"><rect x="0.5" y="0.5" width="9" height="9" /></svg>';

const RESTORE_ICON =
  '<svg class="window-control__glyph window-control__glyph--restore" viewBox="0 0 10 10" aria-hidden="true" focusable="false"><path d="M2.5 2.5V0.5h7v7h-2" /><rect x="0.5" y="2.5" width="7" height="7" /></svg>';

const CLOSE_ICON =
  '<svg viewBox="0 0 10 10" aria-hidden="true" focusable="false"><path d="M0.5 0.5l9 9M9.5 0.5l-9 9" /></svg>';

/** Marcas de recorte: o mesmo vocabulário do retículo da tela vazia do editor. */
const CAPTURE_ICON =
  '<svg viewBox="0 0 16 16" aria-hidden="true" focusable="false"><path d="M1 5.5V2.5A1.5 1.5 0 0 1 2.5 1h3M10.5 1h3A1.5 1.5 0 0 1 15 2.5v3M15 10.5v3a1.5 1.5 0 0 1-1.5 1.5h-3M5.5 15h-3A1.5 1.5 0 0 1 1 13.5v-3" /></svg>';

/** Câmera de vídeo: a gravação produz uma sequência, não um print. */
const RECORD_ICON =
  '<svg viewBox="0 0 16 16" aria-hidden="true" focusable="false"><rect x="1" y="4" width="9.5" height="8" rx="2" /><path d="M10.5 7.2l4.5-2.6v6.8l-4.5-2.6z" /></svg>';

const VIDEO_ICON =
  '<svg viewBox="0 0 16 16" aria-hidden="true" focusable="false"><rect x="1" y="4" width="9.5" height="8" rx="2" /><path d="M10.5 7.2l4.5-2.6v6.8l-4.5-2.6z" /><circle cx="5.7" cy="8" r="1.5" class="chrome-button__record-dot" /></svg>';

export interface WindowControlCopy {
  label: string;
  title: string;
}

/**
 * O botão do meio alterna. O rótulo descreve o que o clique vai fazer, não o
 * estado em que a janela está — quem lê com leitor de tela precisa da ação.
 */
export function maximizeControlCopy(maximized: boolean): WindowControlCopy {
  return maximized
    ? { label: "Restaurar", title: "Restaurar o tamanho da janela" }
    : { label: "Maximizar", title: "Maximizar a janela" };
}

/**
 * Elementos que consomem o próprio clique. Começar um arrasto de janela a partir
 * de um deles roubaria o clique do botão.
 */
export const CHROME_NO_DRAG_SELECTOR =
  "button, a, input, select, textarea, summary, [data-no-drag]";

/**
 * Sem a barra nativa, arrastar a janela é um `mousedown` na faixa do topo. Só
 * que a faixa também hospeda botões, daí a exclusão acima.
 */
export function isChromeDragTarget(element: Element | null): boolean {
  if (element === null) {
    return false;
  }
  if (element.closest('[data-role="app-chrome"]') === null) {
    return false;
  }
  return element.closest(CHROME_NO_DRAG_SELECTOR) === null;
}

export interface AppChromeOptions {
  /** Fora do runtime nativo os três controles não fazem nada; melhor não desenhá-los. */
  windowControls: boolean;
}

export function appChromeMarkup(options: AppChromeOptions): string {
  const controls = options.windowControls
    ? `<div class="app-chrome__window" data-no-drag>
        <button class="window-control" data-action="window-minimize" type="button" aria-label="Minimizar" title="Minimizar">${MINIMIZE_ICON}</button>
        <button class="window-control" data-action="window-maximize" data-role="window-maximize" type="button" aria-label="Maximizar" title="Maximizar a janela">${MAXIMIZE_ICON}${RESTORE_ICON}</button>
        <button class="window-control window-control--close" data-action="window-close" type="button" aria-label="Fechar" title="Fechar">${CLOSE_ICON}</button>
      </div>`
    : "";
  return `
    <div class="app-chrome" data-role="app-chrome" data-maximized="false">
      <div class="app-chrome__brand">
        <span class="app-chrome__mark" aria-hidden="true"></span>
        <span class="app-chrome__name">AIOSON CAPTURE</span>
      </div>
      <div class="app-chrome__actions">
        <button class="chrome-button" data-action="chrome-capture" type="button" aria-label="Nova captura" title="Nova captura — selecionar uma região e capturar">${CAPTURE_ICON}</button>
        <button class="chrome-button" data-action="chrome-recording" type="button" aria-label="Gravar 30 s" title="Gravar 30 s — selecionar uma região e gravar a sequência">${RECORD_ICON}</button>
        <button class="chrome-button chrome-button--video" data-action="chrome-video" type="button" aria-label="Gravar vídeo" title="Gravar vídeo MP4 — selecionar uma região">${VIDEO_ICON}<span>Gravar vídeo</span></button>
      </div>
      ${controls}
    </div>
  `;
}

export interface AppChromeHandlers {
  onCapture: () => void;
  onRecord: () => void;
  onVideo: () => void;
}

/**
 * Um único conjunto de listeners delegados na raiz da view. Delegação porque as
 * telas repintam `innerHTML` inteiro a cada render: um listener preso ao botão
 * morreria no primeiro repaint, um listener na raiz sobrevive.
 */
export function wireAppChrome(
  root: HTMLElement,
  bridge: NativeBridge,
  handlers: AppChromeHandlers,
  signal: AbortSignal,
): void {
  const applyMaximized = (maximized: boolean): void => {
    const bar = root.querySelector<HTMLElement>('[data-role="app-chrome"]');
    const button = root.querySelector<HTMLButtonElement>('[data-role="window-maximize"]');
    if (bar !== null) {
      bar.dataset.maximized = String(maximized);
    }
    if (button !== null) {
      const copy = maximizeControlCopy(maximized);
      button.setAttribute("aria-label", copy.label);
      button.title = copy.title;
    }
  };

  const syncMaximized = (): void => {
    void bridge.windowIsMaximized().then(applyMaximized).catch(() => undefined);
  };

  const toggleMaximize = (): void => {
    void bridge.windowToggleMaximize().then(applyMaximized).catch(() => undefined);
  };

  root.addEventListener("click", (event) => {
    const action = event.target instanceof Element
      ? event.target.closest<HTMLElement>("[data-action]")
      : null;
    switch (action?.dataset.action) {
      case "chrome-capture":
        handlers.onCapture();
        return;
      case "chrome-recording":
        handlers.onRecord();
        return;
      case "chrome-video":
        handlers.onVideo();
        return;
      case "window-minimize":
        void bridge.windowMinimize().catch(() => undefined);
        return;
      case "window-maximize":
        toggleMaximize();
        return;
      case "window-close":
        void bridge.windowClose().catch(() => undefined);
        return;
      default:
        return;
    }
  }, { signal });

  root.addEventListener("mousedown", (event) => {
    if (event.button !== 0 || !isChromeDragTarget(event.target as Element | null)) {
      return;
    }
    // A partir daqui o Windows conduz o arrasto, então o encaixe nas bordas
    // continua funcionando. O `dblclick` abaixo cobre o outro gesto da barra.
    void bridge.windowStartDrag().catch(() => undefined);
  }, { signal });

  root.addEventListener("dblclick", (event) => {
    if (!isChromeDragTarget(event.target as Element | null)) {
      return;
    }
    toggleMaximize();
  }, { signal });

  // Win + seta e o arrasto para o topo maximizam sem passar pelo nosso botão:
  // o resize é o único aviso que chega.
  window.addEventListener("resize", syncMaximized, { signal });
  syncMaximized();
}
