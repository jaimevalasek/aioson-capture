import type {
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

export function physicalRectFromCss(rect: PhysicalRect, target: CaptureTarget): PhysicalRect {
  const localX = Math.max(0, Math.round(rect.x * target.scaleFactor));
  const localY = Math.max(0, Math.round(rect.y * target.scaleFactor));
  const availableWidth = Math.max(0, target.width - localX);
  const availableHeight = Math.max(0, target.height - localY);

  return {
    x: target.originX + localX,
    y: target.originY + localY,
    width: Math.min(availableWidth, Math.round(rect.width * target.scaleFactor)),
    height: Math.min(availableHeight, Math.round(rect.height * target.scaleFactor)),
  };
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
  let context: CaptureSelectionContext | null = null;
  let start: Point | null = null;
  let selection: PhysicalRect | null = null;
  let busy = false;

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
    setStatus(
      context.mode === "recording"
        ? "Iniciando sequência local…"
        : context.mode === "video"
          ? "Preparando o encoder de vídeo…"
          : "Gravando PNG local…",
    );
    const payload: RegionSelection = {
      targetId: context.target.id,
      rect: physicalRectFromCss(selection, context.target),
    };

    try {
      if (context.mode === "recording") {
        await bridge.startSequenceRecording(payload);
        surface?.classList.add("is-recording");
        setStatus("Gravação iniciada; use o controle flutuante para parar.");
      } else if (context.mode === "video") {
        // A preparação do encoder acontece antes de a promessa resolver: se esta
        // máquina não tiver H.264, o erro chega aqui com a seleção ainda na tela
        // e nenhum arquivo em disco (BR-video-recording-01).
        await bridge.startVideoRecording(payload);
        surface?.classList.add("is-recording");
        setStatus("Gravando vídeo; o atalho de vídeo encerra.");
      } else {
        await bridge.completeRegionCapture(payload);
        setStatus("Captura salva.");
      }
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
    setStatus(
      context?.mode === "screenshot"
        ? "Solte o mouse para abrir o editor."
        : "Solte o mouse para começar a gravar.",
    );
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
    surface?.classList.remove("is-recording");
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
  void bridge.activeCaptureContext().then((activeContext) => {
    if (activeContext !== null) {
      acceptContext(activeContext);
    }
  });
}
