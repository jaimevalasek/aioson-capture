import type {
  BackdropInfo,
  CaptureMode,
  CaptureNotes,
  CaptureSelectionContext,
  CaptureTarget,
  HotkeySettings,
  PhysicalRect,
  RegionSelection,
} from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError } from "./native-bridge";
import {
  type AdjustPhase,
  type Box,
  type Handle,
  type Point,
  type Size,
  MIN_REGION_EDGE,
  adjustingStatus,
  clampRegion,
  cssRectFromPhysical,
  isAccidentalClick,
  isHandle,
  keyboardStartRegion,
  moveRegion,
  nudgeRegion,
  physicalPointFromCss,
  placeRuler,
  placeToolbar,
  pointerIntent,
  regionFromPoints,
  regionHandlesMarkup,
  regionKeyAction,
  regionMeetsMinimum,
  regionRulerMarkup,
  regionToolbarMarkup,
  regionToolbarView,
  resizeRegion,
  rulerLabel,
  type ToolbarView,
} from "./region-adjust";
import {
  CHOICE_ARMING_NOTE,
  type ChoiceMode,
  choiceActionLabel,
  choiceAdjustingStatus,
  choiceReleaseStatus,
  createChoiceHotkeyHandler,
  createRegionChooser,
  offersChoice,
} from "./region-choice";

export type { Point } from "./region-adjust";

export const MIN_SELECTION_EDGE = MIN_REGION_EDGE;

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
    ? "Solte o mouse para marcar a região; nada é gravado até você Copiar ou Salvar."
    : "Solte o mouse para marcar a região; a gravação começa quando você iniciar.";
}

function clampPoint(event: PointerEvent): Point {
  return {
    x: Math.max(0, Math.min(window.innerWidth, event.clientX)),
    y: Math.max(0, Math.min(window.innerHeight, event.clientY)),
  };
}

export function overlayShortcutHint(displayCount: number, mode: CaptureMode = "recording"): string {
  const base =
    mode === "screenshot"
      ? "Esc cancela · setas marcam a região"
      : "Esc cancela · setas posicionam · Enter confirma";
  return displayCount > 1 ? `${base} · Tab troca de display` : base;
}

export function overlayContextStatus(context: CaptureSelectionContext): string {
  return context.displayCount > 1
    ? `Display ${context.target.name} · leve o cursor a outro monitor ou use Tab.`
    : `Display ${context.target.name} · arraste sem cruzar a borda.`;
}

export function overlayInstruction(mode: CaptureMode): string {
  return mode === "screenshot"
    ? "Arraste para marcar a região"
    : mode === "recording"
      ? "Arraste a região para gravar"
      : "Arraste a região para gravar em vídeo";
}

export const PROTECTED_BLOCKED_NOTE =
  "Parte da região está numa janela que o Windows protege e vai sair sem conteúdo (preta ou mostrando o que está atrás): nenhum caminho de captura entregou esses pixels. Copie ou salve assim mesmo, ou mova a região para fora da janela protegida.";
export const PROTECTED_RECOVERED_NOTE =
  "Parte da região saiu preta no primeiro caminho de captura; o caminho alternativo (GDI) entregou os pixels.";

function rectsIntersect(a: PhysicalRect, b: PhysicalRect): boolean {
  return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
}

/**
 * Nota de área protegida para a região marcada (pixels físicos locais ao display).
 * O aviso vem só de janelas que o Windows declara protegidas
 * (RULE-adjustable-selection-06): conteúdo naturalmente preto não gera nada.
 */
export function protectedAreaNote(
  region: PhysicalRect,
  notes: CaptureNotes | null | undefined,
): ToolbarView["note"] | null {
  if (notes == null) return null;
  if (notes.blocked.some((rect) => rectsIntersect(rect, region))) {
    return { tone: "warning", text: PROTECTED_BLOCKED_NOTE };
  }
  if (notes.recovered.some((rect) => rectsIntersect(rect, region))) {
    return { tone: "info", text: PROTECTED_RECOVERED_NOTE };
  }
  return null;
}

function errorMessage(error: unknown, fallback: string): string {
  return error instanceof NativeBridgeError ? error.message : fallback;
}

export type RegionDrag =
  | { kind: "draw"; origin: Point }
  | { kind: "move"; start: PhysicalRect; press: Point }
  | { kind: "resize"; handle: Handle; start: PhysicalRect; press: Point };

/**
 * Região resultante do arraste com o ponteiro em `point`. Vale para cada
 * `pointermove` e também para o `pointerup`: soltar logo depois de mover não
 * pode perder o último trecho do arraste.
 */
export function regionAfterDrag(drag: RegionDrag, point: Point, bounds: Size): PhysicalRect {
  if (drag.kind === "draw") {
    return regionFromPoints(drag.origin, point);
  }
  const dx = point.x - drag.press.x;
  const dy = point.y - drag.press.y;
  return drag.kind === "move"
    ? moveRegion(drag.start, dx, dy, bounds)
    : resizeRegion(drag.start, drag.handle, dx, dy, bounds);
}

export type RegionCommitAction = "save" | "copy";

export type RegionCommitOutcome =
  | { closed: true; status: string }
  | { closed: false; error: string };

/**
 * Salvar vai para o editor (AC-07); Copiar vai para o clipboard e o "Copiado",
 * sem editor (AC-08). Se o backend recusar, a seleção continua aberta com o
 * motivo que ele devolveu (AC-14, AC-15).
 */
export async function commitRegionSelection(
  bridge: Pick<NativeBridge, "completeRegionCapture" | "copyRegionCapture">,
  action: RegionCommitAction,
  selection: RegionSelection,
): Promise<RegionCommitOutcome> {
  try {
    if (action === "copy") {
      await bridge.copyRegionCapture(selection);
      return { closed: true, status: "Copiado." };
    }
    await bridge.completeRegionCapture(selection);
    return { closed: true, status: "Captura salva." };
  } catch (error: unknown) {
    const fallback =
      action === "copy" ? "A cópia não pôde ser concluída." : "A captura não pôde ser concluída.";
    return { closed: false, error: errorMessage(error, fallback) };
  }
}

export function mountCaptureOverlay(root: HTMLElement, bridge: NativeBridge): void {
  root.className = "surface surface--capture";
  root.innerHTML = `
    <section class="capture-overlay" data-flow="screenshot" data-mode="selecting" aria-label="Selecionar região da tela">
      <canvas class="capture-overlay__backdrop" data-role="backdrop" aria-hidden="true" hidden></canvas>
      <div class="capture-overlay__shade" aria-hidden="true"></div>
      <div class="capture-selection" data-role="selection" aria-hidden="true">
        ${regionHandlesMarkup()}
        <span class="capture-selection__size" data-role="size"></span>
      </div>
      ${regionRulerMarkup()}
      ${regionToolbarMarkup()}
      <div class="capture-hud">
        <span class="capture-hud__mark" aria-hidden="true"></span>
        <strong data-role="instruction">Arraste para marcar a região</strong>
        <span data-role="shortcut">Esc cancela · setas marcam a região</span>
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
  const rulerNode = root.querySelector<HTMLElement>('[data-role="ruler"]');
  const rulerSizeNode = root.querySelector<HTMLElement>('[data-role="ruler-size"]');
  const rulerPosNode = root.querySelector<HTMLElement>('[data-role="ruler-pos"]');
  const toolbarNode = root.querySelector<HTMLElement>('[data-role="toolbar"]');
  const noteNode = root.querySelector<HTMLElement>('[data-role="note"]');
  const noteTextNode = root.querySelector<HTMLElement>('[data-role="note-text"]');
  const actionButton = (action: string): HTMLButtonElement | null =>
    root.querySelector<HTMLButtonElement>(`[data-action="${action}"]`);
  const copyButton = actionButton("copy");
  const saveButton = actionButton("save");
  const cancelButton = actionButton("cancel");
  // 30 s e Vídeo só aparecem na barra do atalho "Selecionar e escolher".
  const armButtons: ReadonlyArray<[ChoiceMode, HTMLButtonElement | null]> = [
    ["recording", actionButton("arm-recording")],
    ["video", actionButton("arm-video")],
  ];

  let context: CaptureSelectionContext | null = null;
  // Modos com duração (30 s e Vídeo): seleção em px CSS, armada ao soltar.
  let start: Point | null = null;
  let selection: PhysicalRect | null = null;
  let busy = false;
  // Modo print: região em pixels físicos locais, ajustável até Copiar ou Salvar.
  let phase: AdjustPhase = "selecting";
  let region: PhysicalRect | null = null;
  let drag: RegionDrag | null = null;
  let saveError: string | null = null;
  // Nota da ação em andamento quando ela não é gravar o PNG (armar 30 s ou Vídeo).
  let pendingNote: string | undefined;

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
  const adjustable = (): boolean => context?.mode === "screenshot";
  const choosing = (): boolean => offersChoice(context);
  const displayBounds = (target: CaptureTarget): Size => ({
    width: target.width,
    height: target.height,
  });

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

  /** Etiqueta, alças e barra seguem a região física convertida para CSS. */
  const renderRegion = (): void => {
    if (surface !== null) {
      surface.dataset.mode = phase;
    }
    if (context === null || region === null || selectionNode === null) {
      selectionNode?.classList.remove("is-visible", "is-small");
      if (rulerNode !== null) rulerNode.hidden = true;
      if (toolbarNode !== null) toolbarNode.hidden = true;
      return;
    }
    const css = cssRectFromPhysical(region, cssToPhysicalScale(context.target, viewport()));
    selectionNode.classList.add("is-visible");
    selectionNode.classList.toggle("is-small", phase !== "drawing" && !regionMeetsMinimum(region));
    selectionNode.style.left = `${css.x}px`;
    selectionNode.style.top = `${css.y}px`;
    selectionNode.style.width = `${css.width}px`;
    selectionNode.style.height = `${css.height}px`;

    let rulerBox: Box & Size = { left: css.x, top: css.y, width: 0, height: 0 };
    if (rulerNode !== null) {
      const label = rulerLabel(region);
      if (rulerSizeNode !== null) rulerSizeNode.textContent = label.size;
      if (rulerPosNode !== null) rulerPosNode.textContent = `· ${label.position}`;
      rulerNode.hidden = false;
      const size = { width: rulerNode.offsetWidth, height: rulerNode.offsetHeight };
      rulerBox = { ...placeRuler(css, size, viewport()), ...size };
      rulerNode.style.left = `${rulerBox.left}px`;
      rulerNode.style.top = `${rulerBox.top}px`;
    }

    if (toolbarNode === null) {
      return;
    }
    if (phase !== "adjusting" && phase !== "saving") {
      toolbarNode.hidden = true;
      return;
    }
    const view = regionToolbarView(region, {
      saving: phase === "saving",
      error: saveError,
      captureNote: protectedAreaNote(region, context.captureNotes),
      pendingNote,
    });
    if (saveButton !== null) saveButton.disabled = view.saveDisabled;
    if (copyButton !== null) copyButton.disabled = view.copyDisabled;
    for (const [, button] of armButtons) {
      if (button === null) continue;
      button.hidden = !choosing();
      button.disabled = view.armDisabled;
    }
    if (cancelButton !== null) cancelButton.disabled = phase === "saving";
    if (noteNode !== null && noteTextNode !== null) {
      noteNode.hidden = view.note.tone === "none";
      noteNode.dataset.tone = view.note.tone;
      noteNode.setAttribute("aria-busy", String(view.note.tone === "loading"));
      noteTextNode.textContent = view.note.text;
    }
    toolbarNode.hidden = false;
    const barBox = placeToolbar(
      css,
      { width: toolbarNode.offsetWidth, height: toolbarNode.offsetHeight },
      viewport(),
      rulerBox,
    );
    toolbarNode.style.left = `${barBox.left}px`;
    toolbarNode.style.top = `${barBox.top}px`;
  };

  /** Pulso de 120 ms da etiqueta ao soltar; o CSS o desliga com reduced-motion. */
  const pulseRuler = (): void => {
    if (rulerNode === null) return;
    rulerNode.classList.remove("is-pulsing");
    void rulerNode.offsetWidth;
    rulerNode.classList.add("is-pulsing");
  };

  const resetRegion = (): void => {
    phase = "selecting";
    region = null;
    drag = null;
    saveError = null;
    pendingNote = undefined;
    renderRegion();
  };

  /**
   * Soltar o mouse marca a região sem gravar nada (RULE-adjustable-selection-01).
   * O backend fixa a seleção neste display: o cursor em outro monitor não a
   * move mais (RULE-adjustable-selection-03).
   */
  const enterAdjusting = (next: PhysicalRect): void => {
    if (context === null) return;
    region = clampRegion(next, displayBounds(context.target));
    phase = "adjusting";
    saveError = null;
    const hasBackdrop = context.backdrop != null;
    setStatus(choosing() ? choiceAdjustingStatus(hasBackdrop) : adjustingStatus(hasBackdrop));
    renderRegion();
    pulseRuler();
    void bridge.setSelectionPinned(true).catch(() => undefined);
  };

  /**
   * Salvar (AC-07) e Copiar (AC-08) gravam a mesma região final ajustada; só o
   * destino muda: o editor ou o clipboard com o "Copiado".
   */
  const commitRegion = async (action: RegionCommitAction): Promise<void> => {
    if (context === null || region === null || phase !== "adjusting" || !regionMeetsMinimum(region)) {
      return;
    }
    phase = "saving";
    saveError = null;
    renderRegion();
    const scale = cssToPhysicalScale(context.target, viewport());
    const payload = regionSelectionFor(context, cssRectFromPhysical(region, scale), viewport());
    const outcome = await commitRegionSelection(bridge, action, payload);
    if (outcome.closed) {
      // A janela já saiu da tela; a imagem deste momento não pode reaparecer
      // na próxima seleção antes da nova chegar.
      resetRegion();
      paintBackdrop(null);
      setStatus(outcome.status);
    } else {
      // O backend apagou qualquer arquivo parcial e devolveu o overlay: a
      // região continua marcada, com o motivo na barra (AC-14, AC-15).
      phase = "adjusting";
      saveError = outcome.error;
      renderRegion();
    }
  };
  const saveRegion = (): Promise<void> => commitRegion("save");
  const copyRegion = (): Promise<void> => commitRegion("copy");

  /**
   * 30 s e Vídeo na barra do fluxo de escolha: armam a região ajustada no modo
   * escolhido, como soltar o mouse arma nos próprios modos. A barra fica
   * bloqueada até o backend responder; a falha mantém a região com o motivo
   * (AC-select-then-choose-04/05/08).
   */
  const chooseRecording = createRegionChooser(bridge, {
    current: () => ({ phase, region: choosing() ? region : null }),
    selection: () =>
      context === null || region === null
        ? null
        : regionSelectionFor(
            context,
            cssRectFromPhysical(region, cssToPhysicalScale(context.target, viewport())),
            viewport(),
          ),
    pending: () => {
      phase = "saving";
      saveError = null;
      pendingNote = CHOICE_ARMING_NOTE;
      renderRegion();
    },
    armed: () => {
      // O overlay já saiu da tela; a imagem congelada não reaparece na próxima.
      resetRegion();
      paintBackdrop(null);
      setStatus("Região pronta; inicie pelo painel ou pelo atalho.");
    },
    failed: (error) => {
      phase = "adjusting";
      saveError = error;
      pendingNote = undefined;
      renderRegion();
    },
  });

  // `Ctrl+Shift+5/6` com a seleção do fluxo na frente: o mesmo escolhedor do
  // clique, só com a região marcada e livre (AC-select-then-choose-06).
  const chooseFromHotkey = createChoiceHotkeyHandler(chooseRecording, () =>
    choosing() ? { phase, busy, region } : null,
  );

  let hotkeys: HotkeySettings | null = null;
  const renderChoiceLabels = (): void => {
    for (const [mode, button] of armButtons) {
      if (button === null) continue;
      const label = choiceActionLabel(mode, hotkeys);
      button.setAttribute("aria-label", label.ariaLabel);
      button.title = label.title;
    }
  };

  const cancelSelection = (): void => {
    void bridge.cancelRegionCapture().then(resetRegion, (error: unknown) => {
      setStatus(errorMessage(error, "A seleção não pôde ser cancelada."), true);
    });
  };

  const cycleDisplay = (): void => {
    if (context === null || context.displayCount < 2) {
      return;
    }
    // O backend reemite o contexto do outro display e a região é descartada.
    void bridge.cycleCaptureDisplay().catch((error: unknown) => {
      setStatus(errorMessage(error, "A troca de display não pôde ser concluída."), true);
    });
  };

  /** Modos com duração: soltar o mouse arma a região, como antes. */
  const armSelection = async (): Promise<void> => {
    if (busy || context === null || selection === null) {
      return;
    }
    if (!selectionIsLargeEnough(selection)) {
      setStatus(`A região mínima é ${MIN_SELECTION_EDGE} × ${MIN_SELECTION_EDGE} px.`, true);
      return;
    }

    busy = true;
    setStatus("Marcando a região…");
    const payload = regionSelectionFor(context, selection, viewport());

    try {
      // Soltar o mouse não inicia a gravação: a região fica armada, o overlay
      // sai da frente e o painel oferece Iniciar (também pelo Enter ou pelo
      // atalho do modo), para o operador preparar a tela antes.
      await bridge.armRecording(payload);
      setStatus("Região pronta; inicie pelo painel ou pelo atalho.");
      paintBackdrop(null);
    } catch (error: unknown) {
      busy = false;
      setStatus(errorMessage(error, "A captura não pôde ser concluída."), true);
    }
  };

  const regionPointer = (event: PointerEvent): Point | null =>
    context === null
      ? null
      : physicalPointFromCss(
          { x: event.clientX, y: event.clientY },
          cssToPhysicalScale(context.target, viewport()),
          displayBounds(context.target),
        );

  const followRegionDrag = (
    current: RegionDrag,
    point: Point,
    active: CaptureSelectionContext,
  ): void => {
    region = regionAfterDrag(current, point, displayBounds(active.target));
    if (current.kind !== "draw") {
      saveError = null;
    }
  };

  surface?.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) {
      return;
    }
    if (adjustable()) {
      const element = event.target instanceof Element ? event.target : null;
      const handle = element?.closest<HTMLElement>("[data-handle]")?.dataset.handle;
      const intent = pointerIntent(phase, {
        handle: isHandle(handle) ? handle : null,
        inRegion: element?.closest('[data-role="selection"]') != null,
        onToolbar: element?.closest('[data-role="toolbar"]') != null,
      });
      const point = regionPointer(event);
      if (intent === "ignore" || point === null) {
        return;
      }
      surface.setPointerCapture(event.pointerId);
      if (intent === "draw") {
        drag = { kind: "draw", origin: point };
        region = regionFromPoints(point, point);
        phase = "drawing";
        setStatus(choosing() ? choiceReleaseStatus() : overlayReleaseStatus("screenshot"));
      } else if (region !== null) {
        event.preventDefault();
        drag =
          intent === "resize" && isHandle(handle)
            ? { kind: "resize", handle, start: { ...region }, press: point }
            : { kind: "move", start: { ...region }, press: point };
      }
      renderRegion();
      return;
    }
    if (busy) {
      return;
    }
    surface.setPointerCapture(event.pointerId);
    start = clampPoint(event);
    selection = { x: start.x, y: start.y, width: 0, height: 0 };
    setStatus(overlayReleaseStatus(context?.mode ?? "recording"));
    renderSelection();
  });

  surface?.addEventListener("pointermove", (event) => {
    if (adjustable()) {
      const point = regionPointer(event);
      if (drag === null || point === null || context === null) {
        return;
      }
      followRegionDrag(drag, point, context);
      renderRegion();
      return;
    }
    if (start === null || busy) {
      return;
    }
    selection = rectFromPoints(start, clampPoint(event));
    renderSelection();
  });

  const endRegionDrag = (releasePoint: Point | null): void => {
    const finished = drag;
    if (finished === null || context === null) {
      return;
    }
    if (releasePoint !== null) {
      followRegionDrag(finished, releasePoint, context);
    }
    drag = null;
    if (finished.kind !== "draw") {
      renderRegion();
      pulseRuler();
      return;
    }
    if (region === null || isAccidentalClick(region)) {
      resetRegion();
      setStatus(overlayContextStatus(context));
      return;
    }
    enterAdjusting(region);
  };

  surface?.addEventListener("pointerup", (event) => {
    if (adjustable()) {
      endRegionDrag(regionPointer(event));
      return;
    }
    if (start === null || busy) {
      return;
    }
    selection = rectFromPoints(start, clampPoint(event));
    start = null;
    renderSelection();
    void armSelection();
  });

  surface?.addEventListener("pointercancel", () => {
    if (adjustable()) {
      // O cancelamento não traz uma posição confiável: fica a do último movimento.
      endRegionDrag(null);
    }
  });

  // Pointer capture retargets dblclick to the overlay. Hit-test the actual
  // position so a double click inside the region still saves (AC-07).
  surface?.addEventListener("dblclick", (event) => {
    if (event.button !== 0 || !adjustable() || phase !== "adjusting" || selectionNode === null) {
      return;
    }
    const target = surface.ownerDocument.elementFromPoint(event.clientX, event.clientY);
    if (target?.closest('[data-role="selection"]') === selectionNode && !target.closest("[data-handle]")) {
      void saveRegion();
    }
  });

  toolbarNode?.addEventListener("click", (event) => {
    const element = event.target instanceof Element ? event.target : null;
    const action = element?.closest<HTMLElement>("[data-action]")?.dataset.action;
    if (action === "save") {
      void saveRegion();
    } else if (action === "copy") {
      void copyRegion();
    } else if (action === "arm-recording") {
      void chooseRecording("recording");
    } else if (action === "arm-video") {
      void chooseRecording("video");
    } else if (action === "cancel" && phase === "adjusting") {
      cancelSelection();
    }
  });

  const handleRegionKey = (event: KeyboardEvent): void => {
    if (event.key === "Tab") {
      // O foco não deve circular dentro do overlay; a tecla pertence à troca
      // de display e vira no-op com um monitor só, num arraste ou ao salvar.
      event.preventDefault();
    }
    if (phase === "saving" || context === null) {
      return;
    }
    if (phase === "drawing") {
      if (event.key === "Escape") {
        event.preventDefault();
        cancelSelection();
      }
      return;
    }
    if (phase === "selecting" || region === null) {
      if (event.key === "Escape") {
        event.preventDefault();
        cancelSelection();
      } else if (event.key === "Tab") {
        cycleDisplay();
      } else if (event.key.startsWith("Arrow")) {
        // Marcar só pelo teclado: a primeira seta já deixa uma região ajustável.
        event.preventDefault();
        const bounds = displayBounds(context.target);
        const first = keyboardStartRegion(bounds, cssToPhysicalScale(context.target, viewport()));
        enterAdjusting(nudgeRegion(first, event.key, event, bounds) ?? first);
      }
      return;
    }
    const onButton =
      document.activeElement instanceof Element && document.activeElement.closest("button") !== null;
    const action = regionKeyAction(
      {
        key: event.key,
        shiftKey: event.shiftKey,
        ctrlKey: event.ctrlKey,
        metaKey: event.metaKey,
        onButton,
      },
      region,
      displayBounds(context.target),
    );
    if (action.kind === "none") {
      return;
    }
    event.preventDefault();
    switch (action.kind) {
      case "cancel":
        cancelSelection();
        break;
      case "cycle-display":
        cycleDisplay();
        break;
      case "save":
        void saveRegion();
        break;
      case "copy":
        void copyRegion();
        break;
      case "adjust":
        region = action.region;
        saveError = null;
        renderRegion();
        pulseRuler();
        break;
    }
  };

  window.addEventListener("keydown", (event) => {
    if (adjustable()) {
      handleRegionKey(event);
      return;
    }

    if (event.key === "Escape" && !busy) {
      event.preventDefault();
      void bridge.cancelRegionCapture();
      return;
    }

    if (event.key === "Tab") {
      // O foco não deve circular dentro do overlay; a tecla pertence à troca
      // de display e vira no-op com um monitor só ou durante um arraste.
      event.preventDefault();
      if (busy || start !== null) {
        return;
      }
      cycleDisplay();
      return;
    }

    if (event.key === "Enter") {
      event.preventDefault();
      void armSelection();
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

  window.addEventListener("resize", () => {
    if (adjustable()) {
      renderRegion();
    }
  });

  const acceptContext = (nextContext: CaptureSelectionContext): void => {
    context = nextContext;
    start = null;
    selection = null;
    busy = false;
    if (surface !== null) {
      surface.dataset.flow = nextContext.mode === "screenshot" ? "screenshot" : "recording";
      surface.dataset.choice = String(nextContext.chooseMode === true);
    }
    // Contexto novo (outra seleção ou outro display): a região marcada some.
    resetRegion();
    paintBackdrop(nextContext.backdrop);
    renderSelection();
    if (instructionNode !== null) {
      instructionNode.textContent = overlayInstruction(nextContext.mode);
    }
    if (shortcutNode !== null) {
      shortcutNode.textContent = overlayShortcutHint(nextContext.displayCount, nextContext.mode);
    }
    setStatus(overlayContextStatus(nextContext));
  };

  // Tooltips de 30 s e Vídeo com o atalho configurado de cada modo.
  const applyHotkeys = (settings: HotkeySettings): void => {
    hotkeys = settings;
    renderChoiceLabels();
  };
  renderChoiceLabels();
  void bridge.onHotkeysUpdated(applyHotkeys);
  void bridge.getHotkeySettings().then(applyHotkeys).catch(() => undefined);

  void bridge.onCaptureContext(acceptContext);
  void bridge.onCaptureChooseMode(({ mode }) => {
    void chooseFromHotkey(mode);
  });
  // Cancelamento vindo de fora do overlay (Esc, tray, Alt+F4, painel armado).
  void bridge.onRecordingDisarmed(() => {
    paintBackdrop(null);
    resetRegion();
  });
  void bridge.activeCaptureContext().then((activeContext) => {
    if (activeContext !== null) {
      acceptContext(activeContext);
    }
  });
}
