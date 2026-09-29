import type {
  BackdropInfo,
  CaptureMode,
  CaptureSelectionContext,
  CaptureTarget,
  PhysicalRect,
  RegionSelection,
} from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError } from "./native-bridge";

export interface Point {
  x: number;
  y: number;
}

export const MIN_SELECTION_EDGE = 12;

export function rectFromPoints(start: Point, end: Point): PhysicalRect {
  return {
    x: Math.min(start.x, end.x),
    y: Math.min(start.y, end.y),
    width: Math.abs(end.x - start.x),
    height: Math.abs(end.y - start.y),
  };
}

export function selectionIsLargeEnough(rect: PhysicalRect): boolean {
  return rect.width >= MIN_SELECTION_EDGE && rect.height >= MIN_SELECTION_EDGE;
}

export interface Viewport {
  width: number;
  height: number;
}

/**
 * Escala CSS → pixel físico em cada eixo.
 *
 * Com o viewport real, a escala sai de "quantos pixels do display cabem na
 * janela", e não do DPI anunciado: ao pular entre monitores com DPI diferente o
 * WebView2 pode demorar a adotar a nova escala, e o DPI do display apontaria
 * uma região diferente da que o operador viu. Sem viewport utilizável, vale o
 * DPI do display.
 */
export function cssToPhysicalScale(
  target: CaptureTarget,
  viewport?: Viewport,
): { x: number; y: number } {
  if (
    viewport !== undefined &&
    Number.isFinite(viewport.width) &&
    Number.isFinite(viewport.height) &&
    viewport.width > 0 &&
    viewport.height > 0
  ) {
    return { x: target.width / viewport.width, y: target.height / viewport.height };
  }
  return { x: target.scaleFactor, y: target.scaleFactor };
}

export function physicalRectFromCss(
  rect: PhysicalRect,
  target: CaptureTarget,
  viewport?: Viewport,
): PhysicalRect {
  const scale = cssToPhysicalScale(target, viewport);
  const localX = Math.max(0, Math.round(rect.x * scale.x));
  const localY = Math.max(0, Math.round(rect.y * scale.y));
  const availableWidth = Math.max(0, target.width - localX);
  const availableHeight = Math.max(0, target.height - localY);

  return {
    x: target.originX + localX,
    y: target.originY + localY,
    width: Math.min(availableWidth, Math.round(rect.width * scale.x)),
    height: Math.min(availableHeight, Math.round(rect.height * scale.y)),
  };
}

/**
 * O que a confirmação envia ao backend. Só depende do display e do arraste: a
 * imagem congelada pode faltar (BR-video-recording-22) sem mudar a região.
 */
export function regionSelectionFor(
  context: CaptureSelectionContext,
  selection: PhysicalRect,
  viewport?: Viewport,
): RegionSelection {
  return {
    targetId: context.target.id,
    rect: physicalRectFromCss(selection, context.target, viewport),
  };
}

/**
 * O fundo congelado só é pintado se a resposta ainda for da seleção corrente e
 * tiver exatamente os bytes RGBA anunciados — uma resposta atrasada de outro
 * display nunca aparece por cima do atual.
 */
export function backdropMatches(
  expected: BackdropInfo | null,
  receivedId: number,
  byteLength: number,
): boolean {
  return (
    expected !== null &&
    expected.id === receivedId &&
    byteLength === expected.width * expected.height * 4
  );
}

/** Onde o fundo congelado aparece; em produção, o canvas do overlay. */
export interface BackdropSurface {
  /** Tira a imagem da tela; com `release`, também libera o buffer do display. */
  hide(release: boolean): void;
  show(pixels: ArrayBuffer, info: BackdropInfo): void;
}

/**
 * Pinta o fundo congelado da seleção corrente.
 *
 * A imagem anterior sai da tela antes de a nova ser pedida, então o conteúdo de
 * outro display nunca aparece sobre o atual. Sem imagem, ou se ela não puder
 * ser lida, a superfície fica escondida e a seleção segue sobre a tela ao vivo
 * (BR-video-recording-22).
 */
export function createBackdropPainter(
  surface: BackdropSurface,
  read: (id: number) => Promise<ArrayBuffer>,
): (next: BackdropInfo | null | undefined) => Promise<void> {
  let current: BackdropInfo | null = null;
  return async (next) => {
    const wanted = next ?? null;
    if (wanted !== null && current !== null && wanted.id === current.id) {
      return;
    }
    current = wanted;
    // Largura zero libera o buffer do display inteiro (dezenas de MB em 4K).
    surface.hide(wanted === null);
    if (wanted === null) {
      return;
    }
    try {
      const buffer = await read(wanted.id);
      if (backdropMatches(current, wanted.id, buffer.byteLength)) {
        surface.show(buffer, wanted);
      }
    } catch {
      // Sem a imagem a seleção continua funcionando sobre a tela ao vivo.
    }
  };
}

function canvasBackdropSurface(canvas: HTMLCanvasElement): BackdropSurface {
  return {
    hide(release) {
      canvas.hidden = true;
      if (release) {
        canvas.width = 0;
        canvas.height = 0;
      }
    },
    show(pixels, info) {
      canvas.width = info.width;
      canvas.height = info.height;
      canvas
        .getContext("2d")
        ?.putImageData(new ImageData(new Uint8ClampedArray(pixels), info.width, info.height), 0, 0);
      canvas.hidden = false;
    },
  };
}

export function overlayReleaseStatus(mode: CaptureMode): string {
  return mode === "screenshot"
    ? "Solte o mouse para abrir o editor."
    : "Solte o mouse para marcar a região; a gravação começa quando você iniciar.";
}

function clampPoint(event: PointerEvent): Point {
  return {
    x: Math.max(0, Math.min(window.innerWidth, event.clientX)),
    y: Math.max(0, Math.min(window.innerHeight, event.clientY)),
  };
}

export function overlayShortcutHint(displayCount: number): string {
  const base = "Esc cancela · setas posicionam · Enter confirma";
  return displayCount > 1 ? `${base} · Tab troca de display` : base;
}

export function overlayContextStatus(context: CaptureSelectionContext): string {
  return context.displayCount > 1
    ? `Display ${context.target.name} · leve o cursor a outro monitor ou use Tab.`
    : `Display ${context.target.name} · arraste sem cruzar a borda.`;
}

export function mountCaptureOverlay(root: HTMLElement, bridge: NativeBridge): void {
  root.className = "surface surface--capture";
  root.innerHTML = `
    <section class="capture-overlay" aria-label="Selecionar região da tela">
      <canvas class="capture-overlay__backdrop" data-role="backdrop" aria-hidden="true" hidden></canvas>
      <div class="capture-overlay__shade" aria-hidden="true"></div>
      <div class="capture-selection" data-role="selection" aria-hidden="true">
        <span class="capture-selection__size" data-role="size"></span>
      </div>
      <div class="capture-hud">
        <span class="capture-hud__mark" aria-hidden="true"></span>
        <strong data-role="instruction">Arraste para capturar</strong>
        <span data-role="shortcut">Esc cancela · setas posicionam · Enter confirma</span>
      </div>
      <p class="capture-boundary" data-role="status" aria-live="polite">
        A seleção permanece no display atual para preservar DPI e pixels exatos.
      </p>
    </section>
  `;

  const surface = root.querySelector<HTMLElement>(".capture-overlay");
  const selectionNode = root.querySelector<HTMLElement>('[data-role="selection"]');
  const sizeNode = root.querySelector<HTMLElement>('[data-role="size"]');
  const statusNode = root.querySelector<HTMLElement>('[data-role="status"]');
  const instructionNode = root.querySelector<HTMLElement>('[data-role="instruction"]');
  const shortcutNode = root.querySelector<HTMLElement>('[data-role="shortcut"]');
  const backdropNode = root.querySelector<HTMLCanvasElement>('[data-role="backdrop"]');
  let context: CaptureSelectionContext | null = null;
  let start: Point | null = null;
  let selection: PhysicalRect | null = null;
  let busy = false;

  /**
   * Pinta a imagem congelada do display por baixo da sombra. Com ela o overlay
   * é opaco: o que aparece não depende mais da transparência da janela, que em
   * alguns monitores e drivers vira uma tela inteira preta.
   */
  const backdropPainter =
    backdropNode === null
      ? null
      : createBackdropPainter(canvasBackdropSurface(backdropNode), (id) =>
          bridge.readCaptureBackdrop(id),
        );
  const paintBackdrop = (next: BackdropInfo | null | undefined): void => {
    void backdropPainter?.(next);
  };

  const viewport = (): Viewport => ({ width: window.innerWidth, height: window.innerHeight });

  const setStatus = (message: string, isError = false): void => {
    if (statusNode !== null) {
      statusNode.textContent = message;
      statusNode.dataset.tone = isError ? "error" : "neutral";
    }
  };

  const renderSelection = (): void => {
    if (selectionNode === null || selection === null) {
      selectionNode?.classList.remove("is-visible");
      return;
    }

    selectionNode.classList.add("is-visible");
    selectionNode.style.left = `${selection.x}px`;
    selectionNode.style.top = `${selection.y}px`;
    selectionNode.style.width = `${selection.width}px`;
    selectionNode.style.height = `${selection.height}px`;
    if (sizeNode !== null) {
      sizeNode.textContent = `${Math.round(selection.width)} × ${Math.round(selection.height)}`;
    }
  };

  const finishSelection = async (): Promise<void> => {
    if (busy || context === null || selection === null) {
      return;
    }
    if (!selectionIsLargeEnough(selection)) {
      setStatus(`A região mínima é ${MIN_SELECTION_EDGE} × ${MIN_SELECTION_EDGE} px.`, true);
      return;
    }

    busy = true;
    setStatus(context.mode === "screenshot" ? "Gravando PNG local…" : "Marcando a região…");
    const payload = regionSelectionFor(context, selection, viewport());

    try {
      if (context.mode === "screenshot") {
        await bridge.completeRegionCapture(payload);
        setStatus("Captura salva.");
      } else {
        // Soltar o mouse não inicia a gravação: a região fica armada, o overlay
        // sai da frente e o painel oferece Iniciar (também pelo Enter ou pelo
        // atalho do modo), para o operador preparar a tela antes.
        await bridge.armRecording(payload);
        setStatus("Região pronta; inicie pelo painel ou pelo atalho.");
      }
      // A janela já saiu da tela; a imagem deste momento não pode reaparecer
      // na próxima seleção antes da nova chegar.
      paintBackdrop(null);
    } catch (error: unknown) {
      busy = false;
      const message =
        error instanceof NativeBridgeError ? error.message : "A captura não pôde ser concluída.";
      setStatus(message, true);
    }
  };

  surface?.addEventListener("pointerdown", (event) => {
    if (busy || event.button !== 0) {
      return;
    }
    surface.setPointerCapture(event.pointerId);
    start = clampPoint(event);
    selection = { x: start.x, y: start.y, width: 0, height: 0 };
    setStatus(overlayReleaseStatus(context?.mode ?? "screenshot"));
    renderSelection();
  });

  surface?.addEventListener("pointermove", (event) => {
    if (start === null || busy) {
      return;
    }
    selection = rectFromPoints(start, clampPoint(event));
    renderSelection();
  });

  surface?.addEventListener("pointerup", (event) => {
    if (start === null || busy) {
      return;
    }
    selection = rectFromPoints(start, clampPoint(event));
    start = null;
    renderSelection();
    void finishSelection();
  });

  window.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !busy) {
      event.preventDefault();
      void bridge.cancelRegionCapture();
      return;
    }

    if (event.key === "Tab") {
      // O foco não deve circular dentro do overlay; a tecla pertence à troca
      // de display e vira no-op com um monitor só ou durante um arraste.
      event.preventDefault();
      if (busy || start !== null || context === null || context.displayCount < 2) {
        return;
      }
      void bridge.cycleCaptureDisplay().catch((error: unknown) => {
        const message =
          error instanceof NativeBridgeError
            ? error.message
            : "A troca de display não pôde ser concluída.";
        setStatus(message, true);
      });
      return;
    }

    if (event.key === "Enter") {
      event.preventDefault();
      void finishSelection();
      return;
    }

    if (event.key.startsWith("Arrow") && !busy) {
      event.preventDefault();
      const step = event.shiftKey ? 10 : 1;
      selection ??= {
        x: Math.max(0, (window.innerWidth - 320) / 2),
        y: Math.max(0, (window.innerHeight - 180) / 2),
        width: Math.min(320, window.innerWidth),
        height: Math.min(180, window.innerHeight),
      };
      const dx = event.key === "ArrowLeft" ? -step : event.key === "ArrowRight" ? step : 0;
      const dy = event.key === "ArrowUp" ? -step : event.key === "ArrowDown" ? step : 0;
      selection.x = Math.max(0, Math.min(window.innerWidth - selection.width, selection.x + dx));
      selection.y = Math.max(0, Math.min(window.innerHeight - selection.height, selection.y + dy));
      renderSelection();
    }
  });

  const acceptContext = (nextContext: CaptureSelectionContext): void => {
    context = nextContext;
    start = null;
    selection = null;
    busy = false;
    paintBackdrop(nextContext.backdrop);
    renderSelection();
    if (instructionNode !== null) {
      instructionNode.textContent =
        nextContext.mode === "screenshot"
          ? "Arraste para capturar"
          : nextContext.mode === "recording"
            ? "Arraste a região para gravar"
            : "Arraste a região para gravar em vídeo";
    }
    if (shortcutNode !== null) {
      shortcutNode.textContent = overlayShortcutHint(nextContext.displayCount);
    }
    setStatus(overlayContextStatus(nextContext));
  };

  void bridge.onCaptureContext(acceptContext);
  // Cancelamento vindo de fora do overlay (Esc, tray, painel armado).
  void bridge.onRecordingDisarmed(() => paintBackdrop(null));
  void bridge.activeCaptureContext().then((activeContext) => {
    if (activeContext !== null) {
      acceptContext(activeContext);
    }
  });
}
