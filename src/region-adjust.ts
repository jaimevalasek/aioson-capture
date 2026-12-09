import type { PhysicalRect } from "./models";
import { iconForMode } from "./quick-launcher";

/**
 * Geometria da região marcada no modo print (CAP-adjustable-selection-hold /
 * CAP-adjustable-selection-adjust).
 *
 * Toda a região vive em pixels físicos locais ao display (origem no canto
 * superior esquerdo dele): são os mesmos números da etiqueta e do PNG gerado
 * (RULE-adjustable-selection-04). A conversão para CSS só acontece para pintar.
 */

export interface Point {
  x: number;
  y: number;
}

export interface Size {
  width: number;
  height: number;
}

export interface Box {
  left: number;
  top: number;
}

/** Lado mínimo em pixels físicos, o mesmo número que a etiqueta mostra. */
export const MIN_REGION_EDGE = 12;

/** Arraste menor que isto nos dois eixos é um clique, não uma região. */
const ACCIDENTAL_CLICK_EDGE = 3;

export type Handle = "nw" | "n" | "ne" | "e" | "se" | "s" | "sw" | "w";

export const REGION_HANDLES: readonly Handle[] = ["nw", "n", "ne", "e", "se", "s", "sw", "w"];

export function isHandle(value: string | undefined): value is Handle {
  return value !== undefined && (REGION_HANDLES as readonly string[]).includes(value);
}

function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value));
}

/** Mantém a região inteira dentro do display, com pelo menos 1 px por lado. */
export function clampRegion(rect: PhysicalRect, bounds: Size): PhysicalRect {
  const width = clamp(Math.round(rect.width), 1, bounds.width);
  const height = clamp(Math.round(rect.height), 1, bounds.height);
  return {
    x: clamp(Math.round(rect.x), 0, bounds.width - width),
    y: clamp(Math.round(rect.y), 0, bounds.height - height),
    width,
    height,
  };
}

export function regionMeetsMinimum(region: PhysicalRect): boolean {
  return region.width >= MIN_REGION_EDGE && region.height >= MIN_REGION_EDGE;
}

export function isAccidentalClick(region: PhysicalRect): boolean {
  return region.width < ACCIDENTAL_CLICK_EDGE && region.height < ACCIDENTAL_CLICK_EDGE;
}

/** Ponto do ponteiro (px CSS) em pixels físicos locais, preso ao display. */
export function physicalPointFromCss(point: Point, scale: Point, bounds: Size): Point {
  return {
    x: clamp(Math.round(point.x * scale.x), 0, bounds.width),
    y: clamp(Math.round(point.y * scale.y), 0, bounds.height),
  };
}

/**
 * Região física em px CSS, só para pintar. A volta por `physicalRectFromCss`
 * devolve os mesmos inteiros, então o que se envia ao backend é o da etiqueta.
 */
export function cssRectFromPhysical(region: PhysicalRect, scale: Point): PhysicalRect {
  return {
    x: region.x / scale.x,
    y: region.y / scale.y,
    width: region.width / scale.x,
    height: region.height / scale.y,
  };
}

/** Região do arraste inicial entre dois pontos físicos. */
export function regionFromPoints(start: Point, end: Point): PhysicalRect {
  return {
    x: Math.min(start.x, end.x),
    y: Math.min(start.y, end.y),
    width: Math.abs(end.x - start.x),
    height: Math.abs(end.y - start.y),
  };
}

/** Arrastar o interior: o tamanho não muda e a região para na borda. */
export function moveRegion(start: PhysicalRect, dx: number, dy: number, bounds: Size): PhysicalRect {
  return clampRegion({ ...start, x: start.x + dx, y: start.y + dy }, bounds);
}

/**
 * Arrastar uma alça desloca só as bordas dela. Passar da borda oposta não
 * inverte a região: ela para com 1 px, nunca com tamanho negativo.
 */
export function resizeRegion(
  start: PhysicalRect,
  handle: Handle,
  dx: number,
  dy: number,
  bounds: Size,
): PhysicalRect {
  let left = start.x;
  let top = start.y;
  let right = start.x + start.width;
  let bottom = start.y + start.height;
  if (handle.includes("w")) {
    left = clamp(start.x + dx, 0, right - 1);
  }
  if (handle.includes("e")) {
    right = clamp(start.x + start.width + dx, left + 1, bounds.width);
  }
  if (handle.includes("n")) {
    top = clamp(start.y + dy, 0, bottom - 1);
  }
  if (handle.includes("s")) {
    bottom = clamp(start.y + start.height + dy, top + 1, bounds.height);
  }
  return clampRegion({ x: left, y: top, width: right - left, height: bottom - top }, bounds);
}

export interface ArrowModifiers {
  shiftKey: boolean;
  ctrlKey: boolean;
}

/**
 * Setas: movem 1 px físico (Shift: 10 px). Com Ctrl redimensionam pela borda
 * direita ou inferior, sem empurrar a borda oposta. Outra tecla devolve `null`.
 */
export function nudgeRegion(
  region: PhysicalRect,
  key: string,
  modifiers: ArrowModifiers,
  bounds: Size,
): PhysicalRect | null {
  const step = modifiers.shiftKey ? 10 : 1;
  const dx = key === "ArrowLeft" ? -step : key === "ArrowRight" ? step : 0;
  const dy = key === "ArrowUp" ? -step : key === "ArrowDown" ? step : 0;
  if (dx === 0 && dy === 0) {
    return null;
  }
  if (modifiers.ctrlKey) {
    return {
      ...region,
      width: clamp(region.width + dx, 1, bounds.width - region.x),
      height: clamp(region.height + dy, 1, bounds.height - region.y),
    };
  }
  return moveRegion(region, dx, dy, bounds);
}

/** Região inicial do teclado: centrada, 320 × 180 px CSS convertidos para físico. */
export function keyboardStartRegion(bounds: Size, scale: Point): PhysicalRect {
  const width = Math.min(bounds.width, Math.round(320 * scale.x));
  const height = Math.min(bounds.height, Math.round(180 * scale.y));
  return clampRegion(
    {
      x: Math.round((bounds.width - width) / 2),
      y: Math.round((bounds.height - height) / 2),
      width,
      height,
    },
    bounds,
  );
}

const EDGE_GAP = 4;
const RULER_GAP = 6;
const TOOLBAR_GAP = 8;

function clampBox(box: Box, size: Size, viewport: Size): Box {
  return {
    left: clamp(box.left, EDGE_GAP, Math.max(EDGE_GAP, viewport.width - size.width - EDGE_GAP)),
    top: clamp(box.top, EDGE_GAP, Math.max(EDGE_GAP, viewport.height - size.height - EDGE_GAP)),
  };
}

/** Etiqueta acima e à esquerda da região; sem espaço, dentro dela. Em px CSS. */
export function placeRuler(region: PhysicalRect, ruler: Size, viewport: Size): Box {
  let top = region.y - ruler.height - RULER_GAP;
  if (top < EDGE_GAP) {
    top = region.y + RULER_GAP;
  }
  return clampBox({ left: region.x, top }, ruler, viewport);
}

/**
 * Barra abaixo e alinhada à direita da região; sem espaço, acima (pulando a
 * etiqueta); sem espaço, dentro do canto inferior. Sempre inteira no display.
 */
export function placeToolbar(
  region: PhysicalRect,
  toolbar: Size,
  viewport: Size,
  ruler: Box & Size,
): Box {
  const bottom = region.y + region.height;
  let top = bottom + TOOLBAR_GAP;
  if (top + toolbar.height > viewport.height - EDGE_GAP) {
    const rulerAbove = ruler.top < region.y;
    top = region.y - toolbar.height - TOOLBAR_GAP - (rulerAbove ? ruler.height + EDGE_GAP : 0);
  }
  if (top < EDGE_GAP) {
    top = bottom - toolbar.height - TOOLBAR_GAP;
  }
  return clampBox({ left: region.x + region.width - toolbar.width, top }, toolbar, viewport);
}

export function rulerLabel(region: PhysicalRect): { size: string; position: string } {
  return {
    size: `${region.width} × ${region.height}`,
    position: `${region.x}, ${region.y}`,
  };
}

/* ---------- decisões do overlay, sem DOM ---------- */

export type AdjustPhase = "selecting" | "drawing" | "adjusting" | "saving";

export type PointerIntent = "draw" | "move" | "resize" | "ignore";

export interface PointerTarget {
  handle: Handle | null;
  inRegion: boolean;
  onToolbar: boolean;
}

/** O que um `pointerdown` faz. Fora da região marcada ele é ignorado (AC-10). */
export function pointerIntent(phase: AdjustPhase, target: PointerTarget): PointerIntent {
  if (target.onToolbar || phase === "saving" || phase === "drawing") {
    return "ignore";
  }
  if (phase === "selecting") {
    return "draw";
  }
  if (target.handle !== null) {
    return "resize";
  }
  return target.inRegion ? "move" : "ignore";
}

export type RegionKeyAction =
  | { kind: "cancel" }
  | { kind: "cycle-display" }
  | { kind: "save" }
  | { kind: "copy" }
  | { kind: "adjust"; region: PhysicalRect }
  | { kind: "none" };

export interface RegionKeyInput {
  key: string;
  shiftKey: boolean;
  ctrlKey: boolean;
  metaKey: boolean;
  /** Foco num botão da barra: Enter aciona o próprio botão. */
  onButton: boolean;
}

/** Teclado com a região marcada (AC-05, AC-07, AC-10, AC-11, AC-19). */
export function regionKeyAction(
  input: RegionKeyInput,
  region: PhysicalRect,
  bounds: Size,
): RegionKeyAction {
  const command = input.ctrlKey || input.metaKey;
  const letter = input.key.toLowerCase();
  if (input.key === "Escape") {
    return { kind: "cancel" };
  }
  if (input.key === "Tab") {
    return { kind: "cycle-display" };
  }
  if (input.key === "Enter") {
    return input.onButton ? { kind: "none" } : { kind: "save" };
  }
  if (command && letter === "s") {
    return { kind: "save" };
  }
  if (command && letter === "c") {
    return { kind: "copy" };
  }
  const next = nudgeRegion(region, input.key, input, bounds);
  return next === null ? { kind: "none" } : { kind: "adjust", region: next };
}

export type NoteTone = "none" | "info" | "warning" | "error" | "loading";

export interface ToolbarView {
  saveDisabled: boolean;
  copyDisabled: boolean;
  /** 30 s e Vídeo da barra "Selecionar e escolher": mesma regra de Copiar e Salvar. */
  armDisabled: boolean;
  note: { tone: NoteTone; text: string };
}

export const SAVING_NOTE = "Gravando PNG local…";
export const MINIMUM_NOTE = `A região mínima é ${MIN_REGION_EDGE} × ${MIN_REGION_EDGE} px. Arraste uma alça para aumentar.`;

/**
 * `captureNote` é a nota de área protegida da região (AC-adjustable-selection-16/17):
 * informa, sem bloquear Copiar nem Salvar. Um erro da última ação tem prioridade.
 * Com uma ação em andamento, todas as outras ficam bloqueadas; `pendingNote`
 * troca o "Gravando PNG" pelo texto da ação em curso (armar 30 s ou Vídeo).
 */
export function regionToolbarView(
  region: PhysicalRect,
  state: {
    saving: boolean;
    error: string | null;
    captureNote?: ToolbarView["note"] | null;
    pendingNote?: string | undefined;
  },
): ToolbarView {
  if (state.saving) {
    return {
      saveDisabled: true,
      copyDisabled: true,
      armDisabled: true,
      note: { tone: "loading", text: state.pendingNote ?? SAVING_NOTE },
    };
  }
  if (!regionMeetsMinimum(region)) {
    return {
      saveDisabled: true,
      copyDisabled: true,
      armDisabled: true,
      note: { tone: "error", text: MINIMUM_NOTE },
    };
  }
  const note: ToolbarView["note"] =
    state.error !== null
      ? { tone: "error", text: state.error }
      : (state.captureNote ?? { tone: "none", text: "" });
  return { saveDisabled: false, copyDisabled: false, armDisabled: false, note };
}

/** Status depois de soltar o mouse (AC-01, AC-18). */
export function adjustingStatus(hasBackdrop: boolean): string {
  const base =
    "Região marcada. Nada foi gravado ainda. Copiar põe imagem e caminho no clipboard, sem editor. Salvar grava e abre o editor.";
  return hasBackdrop
    ? base
    : `${base} Sem imagem congelada: o print sai da tela no momento de Copiar ou Salvar.`;
}

const COPY_ICON =
  '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/></svg>';
const SAVE_ICON =
  '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 4h11l3 3v12a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V4z"/><path d="M8 4v5h7V4"/><rect x="8" y="13" width="8" height="5" rx="0.5"/></svg>';
const CANCEL_ICON = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"/></svg>';

export function regionHandlesMarkup(): string {
  return REGION_HANDLES.map(
    (handle) => `<span class="capture-handle capture-handle--${handle}" data-handle="${handle}"></span>`,
  ).join("");
}

export function regionRulerMarkup(): string {
  return `<div class="capture-ruler" data-role="ruler" aria-hidden="true"><span data-role="ruler-size"></span><span class="capture-ruler__pos" data-role="ruler-pos"></span></div>`;
}

export function regionToolbarMarkup(): string {
  return `
    <div class="capture-actions" data-role="toolbar" role="toolbar" aria-label="Ações da região">
      <div class="capture-actions__row">
        <button class="capture-action" type="button" data-action="copy" aria-label="Copiar (Ctrl+C)" title="Copiar: imagem e caminho no clipboard, sem abrir o editor (Ctrl+C)">
          ${COPY_ICON}Copiar <span class="capture-action__key">Ctrl+C</span>
        </button>
        <button class="capture-action capture-action--save" type="button" data-action="save" aria-label="Salvar (Enter)" title="Salvar: grava o PNG e abre o editor (Enter, Ctrl+S ou duplo clique)">
          ${SAVE_ICON}Salvar <span class="capture-action__key">Enter</span>
        </button>
        <button class="capture-action" type="button" data-action="arm-recording" aria-label="Preparar 30 s" title="30 s: prepara a sequência de 30 s nesta região, sem começar a gravar" hidden>
          ${iconForMode("recording")}30 s
        </button>
        <button class="capture-action" type="button" data-action="arm-video" aria-label="Preparar vídeo" title="Vídeo: prepara o vídeo MP4 nesta região, sem começar a gravar" hidden>
          ${iconForMode("video")}Vídeo
        </button>
        <span class="capture-actions__sep" aria-hidden="true"></span>
        <button class="capture-action capture-action--cancel" type="button" data-action="cancel" aria-label="Cancelar (Esc)" title="Cancelar: fecha sem arquivo (Esc)">
          ${CANCEL_ICON}
        </button>
      </div>
      <div class="capture-actions__note" data-role="note" aria-live="polite" hidden>
        <span class="capture-actions__dot" aria-hidden="true"></span><span data-role="note-text"></span>
      </div>
    </div>
  `;
}
