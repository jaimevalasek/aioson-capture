import { describe, expect, it } from "vitest";

import { cssToPhysicalScale, regionSelectionFor } from "./capture-overlay";
import type { CaptureSelectionContext, CaptureTarget, PhysicalRect } from "./models";
import {
  MINIMUM_NOTE,
  REGION_HANDLES,
  SAVING_NOTE,
  adjustingStatus,
  clampRegion,
  cssRectFromPhysical,
  isAccidentalClick,
  keyboardStartRegion,
  moveRegion,
  nudgeRegion,
  physicalPointFromCss,
  placeRuler,
  placeToolbar,
  pointerIntent,
  regionKeyAction,
  regionMeetsMinimum,
  regionToolbarMarkup,
  regionToolbarView,
  resizeRegion,
  rulerLabel,
} from "./region-adjust";

const bounds = { width: 2560, height: 1440 };
const region: PhysicalRect = { x: 400, y: 300, width: 600, height: 400 };

describe("moving by dragging the interior", () => {
  // AC-adjustable-selection-03
  it("moves the region without changing its size", () => {
    expect(moveRegion(region, 25, -40, bounds)).toEqual({ x: 425, y: 260, width: 600, height: 400 });
  });

  // AC-adjustable-selection-03 / RULE-adjustable-selection-03
  it("stops at every display edge and never crosses it", () => {
    expect(moveRegion(region, -5000, -5000, bounds)).toEqual({ x: 0, y: 0, width: 600, height: 400 });
    expect(moveRegion(region, 5000, 5000, bounds)).toEqual({
      x: 2560 - 600,
      y: 1440 - 400,
      width: 600,
      height: 400,
    });
  });
});

describe("resizing with the 8 handles", () => {
  // AC-adjustable-selection-04: cada alça mexe só no seu canto ou borda
  it.each([
    ["nw", { x: 410, y: 320, width: 590, height: 380 }],
    ["n", { x: 400, y: 320, width: 600, height: 380 }],
    ["ne", { x: 400, y: 320, width: 610, height: 380 }],
    ["e", { x: 400, y: 300, width: 610, height: 400 }],
    ["se", { x: 400, y: 300, width: 610, height: 420 }],
    ["s", { x: 400, y: 300, width: 600, height: 420 }],
    ["sw", { x: 410, y: 300, width: 590, height: 420 }],
    ["w", { x: 410, y: 300, width: 590, height: 400 }],
  ] as const)("handle %s resizes from its own corner or edge", (handle, expected) => {
    expect(resizeRegion(region, handle, 10, 20, bounds)).toEqual(expected);
  });

  it("covers exactly eight handles", () => {
    expect(REGION_HANDLES).toHaveLength(8);
  });

  // AC-adjustable-selection-04: inverter além da borda oposta não fica negativo
  it.each(REGION_HANDLES)("handle %s never yields a negative or zero size when inverted", (handle) => {
    const inverted = resizeRegion(region, handle, 5000, 5000, bounds);
    const invertedBack = resizeRegion(region, handle, -5000, -5000, bounds);
    for (const next of [inverted, invertedBack]) {
      expect(next.width).toBeGreaterThanOrEqual(1);
      expect(next.height).toBeGreaterThanOrEqual(1);
      expect(next.x).toBeGreaterThanOrEqual(0);
      expect(next.y).toBeGreaterThanOrEqual(0);
      expect(next.x + next.width).toBeLessThanOrEqual(bounds.width);
      expect(next.y + next.height).toBeLessThanOrEqual(bounds.height);
    }
  });

  it("dragging the west handle past the east edge stops at 1 px", () => {
    expect(resizeRegion(region, "w", 900, 0, bounds)).toEqual({ x: 999, y: 300, width: 1, height: 400 });
  });
});

describe("keyboard", () => {
  const plain = { shiftKey: false, ctrlKey: false };

  // AC-adjustable-selection-05
  it("arrow moves 1 physical px and Shift+arrow moves 10 px", () => {
    expect(nudgeRegion(region, "ArrowRight", plain, bounds)).toEqual({ ...region, x: 401 });
    expect(nudgeRegion(region, "ArrowUp", { shiftKey: true, ctrlKey: false }, bounds)).toEqual({
      ...region,
      y: 290,
    });
  });

  // AC-adjustable-selection-05: Ctrl+seta redimensiona pela borda direita/inferior
  it("Ctrl+arrow resizes from the right or bottom edge and the label follows", () => {
    const wider = nudgeRegion(region, "ArrowRight", { shiftKey: false, ctrlKey: true }, bounds)!;
    const shorter = nudgeRegion(region, "ArrowUp", { shiftKey: true, ctrlKey: true }, bounds)!;
    expect(wider).toEqual({ ...region, width: 601 });
    expect(shorter).toEqual({ ...region, height: 390 });
    expect(rulerLabel(wider).size).toBe("601 × 400");
    expect(rulerLabel(shorter).size).toBe("600 × 390");
  });

  it("Ctrl+arrow growth stops at the display edge without moving the region", () => {
    const atEdge = { x: 2550, y: 0, width: 10, height: 10 };
    expect(nudgeRegion(atEdge, "ArrowRight", { shiftKey: true, ctrlKey: true }, bounds)).toEqual(atEdge);
  });

  it("ignores keys that are not arrows", () => {
    expect(nudgeRegion(region, "a", plain, bounds)).toBeNull();
  });

  const key = (k: string, extra: Partial<{ shiftKey: boolean; ctrlKey: boolean; onButton: boolean }> = {}) => ({
    key: k,
    shiftKey: false,
    ctrlKey: false,
    metaKey: false,
    onButton: false,
    ...extra,
  });

  // AC-adjustable-selection-07 / AC-adjustable-selection-19
  it("Enter and Ctrl+S save; Enter on a toolbar button lets the button act", () => {
    expect(regionKeyAction(key("Enter"), region, bounds)).toEqual({ kind: "save" });
    expect(regionKeyAction(key("s", { ctrlKey: true }), region, bounds)).toEqual({ kind: "save" });
    expect(regionKeyAction(key("S", { ctrlKey: true }), region, bounds)).toEqual({ kind: "save" });
    expect(regionKeyAction(key("Enter", { onButton: true }), region, bounds)).toEqual({ kind: "none" });
  });

  // AC-adjustable-selection-10 / AC-adjustable-selection-11
  it("Esc cancels and Tab switches display", () => {
    expect(regionKeyAction(key("Escape"), region, bounds)).toEqual({ kind: "cancel" });
    expect(regionKeyAction(key("Tab"), region, bounds)).toEqual({ kind: "cycle-display" });
  });

  it("Ctrl+C asks to copy and plain letters do nothing", () => {
    expect(regionKeyAction(key("c", { ctrlKey: true }), region, bounds)).toEqual({ kind: "copy" });
    expect(regionKeyAction(key("s"), region, bounds)).toEqual({ kind: "none" });
  });

  it("arrows adjust the marked region", () => {
    expect(regionKeyAction(key("ArrowDown", { shiftKey: true }), region, bounds)).toEqual({
      kind: "adjust",
      region: { ...region, y: 310 },
    });
  });

  // AC-adjustable-selection-19: marcar só com o teclado
  it("the keyboard start region is centered and inside the display", () => {
    const start = keyboardStartRegion(bounds, { x: 1.5, y: 1.5 });
    expect(start).toEqual({ x: 1040, y: 585, width: 480, height: 270 });
  });
});

describe("pointer with a marked region", () => {
  const outside = { handle: null, inRegion: false, onToolbar: false };

  // AC-adjustable-selection-10: clique ou arraste fora não muda a região
  it("ignores pointer presses outside the marked region", () => {
    expect(pointerIntent("adjusting", outside)).toBe("ignore");
  });

  it("moves from the interior, resizes from a handle and leaves the toolbar alone", () => {
    expect(pointerIntent("adjusting", { ...outside, inRegion: true })).toBe("move");
    expect(pointerIntent("adjusting", { handle: "se", inRegion: true, onToolbar: false })).toBe("resize");
    expect(pointerIntent("adjusting", { ...outside, onToolbar: true })).toBe("ignore");
  });

  it("draws only while nothing is marked, and nothing reacts while saving", () => {
    expect(pointerIntent("selecting", outside)).toBe("draw");
    expect(pointerIntent("saving", { ...outside, inRegion: true })).toBe("ignore");
  });

  it("treats a release under 3 px as a click, not a region", () => {
    expect(isAccidentalClick({ x: 0, y: 0, width: 2, height: 2 })).toBe(true);
    expect(isAccidentalClick({ x: 0, y: 0, width: 2, height: 12 })).toBe(false);
  });
});

describe("minimum region in physical pixels", () => {
  // AC-adjustable-selection-13
  it("disables Copy and Save below 12 × 12 px and re-enables them when it grows", () => {
    const tiny = { x: 0, y: 0, width: 11, height: 40 };
    const view = regionToolbarView(tiny, { saving: false, error: null });
    expect(regionMeetsMinimum(tiny)).toBe(false);
    expect(view.saveDisabled).toBe(true);
    expect(view.copyDisabled).toBe(true);
    expect(view.note).toEqual({ tone: "error", text: MINIMUM_NOTE });
    expect(MINIMUM_NOTE).toContain("A região mínima é 12 × 12 px.");

    const grown = regionToolbarView({ ...tiny, width: 12 }, { saving: false, error: null });
    expect(grown.saveDisabled).toBe(false);
    expect(grown.note.tone).toBe("none");
  });
});

describe("Save action", () => {
  // AC-adjustable-selection-07: carregando, ações desabilitadas
  it("shows the saving note with every action disabled", () => {
    expect(regionToolbarView(region, { saving: true, error: null })).toEqual({
      saveDisabled: true,
      copyDisabled: true,
      armDisabled: true,
      note: { tone: "loading", text: SAVING_NOTE },
    });
    expect(SAVING_NOTE).toBe("Gravando PNG local…");
  });

  // AC-adjustable-selection-15: o motivo aparece e Salvar continua disponível
  it("keeps the region usable and shows the reason when the PNG cannot be written", () => {
    const view = regionToolbarView(region, { saving: false, error: "Disco cheio." });
    expect(view.saveDisabled).toBe(false);
    expect(view.note).toEqual({ tone: "error", text: "Disco cheio." });
  });
});

describe("label equals the PNG", () => {
  const targetAt = (scaleFactor: number): CaptureTarget => ({
    id: "display-1",
    name: "Display 1",
    originX: -1920,
    originY: 0,
    width: 2560,
    height: 1440,
    scaleFactor,
  });

  // AC-adjustable-selection-06 / RULE-adjustable-selection-04
  it.each([1, 1.5, 1.25])("at %sx the region sent to the backend has the label's exact pixels", (factor) => {
    const target = targetAt(factor);
    const context: CaptureSelectionContext = { mode: "screenshot", target, displayCount: 1 };
    const viewport = { width: target.width / factor, height: target.height / factor };
    const scale = cssToPhysicalScale(target, viewport);
    const marked = { x: 333, y: 101, width: 777, height: 431 };

    const sent = regionSelectionFor(context, cssRectFromPhysical(marked, scale), viewport);

    expect(rulerLabel(marked).size).toBe("777 × 431");
    expect(sent).toEqual({
      targetId: "display-1",
      rect: { x: -1920 + 333, y: 101, width: 777, height: 431 },
    });
  });

  it("maps the pointer to physical pixels clamped to the display", () => {
    expect(physicalPointFromCss({ x: 100.4, y: 50 }, { x: 1.5, y: 1.5 }, bounds)).toEqual({ x: 151, y: 75 });
    expect(physicalPointFromCss({ x: -4, y: 5000 }, { x: 1.5, y: 1.5 }, bounds)).toEqual({ x: 0, y: 1440 });
  });

  it("clamps a region bigger than the display to the display", () => {
    expect(clampRegion({ x: -10, y: -10, width: 9000, height: 9000 }, bounds)).toEqual({
      x: 0,
      y: 0,
      width: 2560,
      height: 1440,
    });
  });
});

describe("toolbar and label stay inside the display", () => {
  const viewport = { width: 1280, height: 720 };
  const ruler = { width: 120, height: 22 };
  const toolbar = { width: 260, height: 44 };

  const inside = (box: { left: number; top: number }, size: { width: number; height: number }) =>
    box.left >= 0 &&
    box.top >= 0 &&
    box.left + size.width <= viewport.width &&
    box.top + size.height <= viewport.height;

  // AC-adjustable-selection-12
  it.each([
    ["top-left", { x: 0, y: 0, width: 40, height: 40 }],
    ["top-right", { x: 1240, y: 0, width: 40, height: 40 }],
    ["bottom-left", { x: 0, y: 680, width: 40, height: 40 }],
    ["bottom-right", { x: 1240, y: 680, width: 40, height: 40 }],
  ])("a 40 × 40 region in the %s corner keeps the bar and the label whole", (_corner, cssRegion) => {
    const rulerBox = placeRuler(cssRegion, ruler, viewport);
    const barBox = placeToolbar(cssRegion, toolbar, viewport, { ...rulerBox, ...ruler });
    expect(inside(rulerBox, ruler)).toBe(true);
    expect(inside(barBox, toolbar)).toBe(true);
  });

  it("puts the bar below and right-aligned when there is room", () => {
    const cssRegion = { x: 400, y: 200, width: 300, height: 200 };
    const rulerBox = placeRuler(cssRegion, ruler, viewport);
    expect(rulerBox).toEqual({ left: 400, top: 200 - 22 - 6 });
    expect(placeToolbar(cssRegion, toolbar, viewport, { ...rulerBox, ...ruler })).toEqual({
      left: 700 - 260,
      top: 408,
    });
  });
});

describe("copy and markup", () => {
  // AC-adjustable-selection-18
  it("warns that the print comes from the live screen without a frozen image", () => {
    expect(adjustingStatus(true)).toContain("Nada foi gravado ainda.");
    expect(adjustingStatus(true)).not.toContain("Sem imagem congelada");
    expect(adjustingStatus(false)).toContain("o print sai da tela no momento de Copiar ou Salvar");
  });

  // AC-adjustable-selection-19: nome acessível e tooltip com o atalho
  it("renders a real toolbar whose buttons carry an accessible name and the shortcut", () => {
    const markup = regionToolbarMarkup();
    expect(markup).toContain('role="toolbar"');
    expect(markup).toContain('aria-label="Ações da região"');
    for (const [action, name, shortcut] of [
      ["copy", "Copiar (Ctrl+C)", "Ctrl+C"],
      ["save", "Salvar (Enter)", "Enter, Ctrl+S ou duplo clique"],
      ["cancel", "Cancelar (Esc)", "Esc"],
    ] as const) {
      const button = new RegExp(`<button[^>]*data-action="${action}"[^>]*>`).exec(markup)?.[0] ?? "";
      expect(button).toContain(`aria-label="${name}"`);
      expect(button).toMatch(new RegExp(`title="[^"]*\\(${shortcut.replace(/[+]/g, "\\+")}\\)"`));
    }
  });

  // AC-adjustable-selection-08
  it("offers Copy with image and path once the region meets the minimum", () => {
    expect(regionToolbarMarkup()).toContain(
      'title="Copiar: imagem e caminho no clipboard, sem abrir o editor (Ctrl+C)"',
    );
    expect(regionToolbarView(region, { saving: false, error: null }).copyDisabled).toBe(false);
  });
});

describe("choice toolbar of the select-and-choose flow", () => {
  const buttons = (markup: string): string[] =>
    [...markup.matchAll(/<button[^>]*>/g)].map((match) => match[0]);
  const actionOf = (button: string): string => /data-action="([^"]+)"/.exec(button)?.[1] ?? "";

  // AC-select-then-choose-02: Copiar, Salvar, 30 s, Vídeo e Cancelar, nessa ordem.
  it("AC-select-then-choose-02 orders Copy, Save, 30 s, Video and Cancel in one toolbar", () => {
    expect(buttons(regionToolbarMarkup()).map(actionOf)).toEqual([
      "copy",
      "save",
      "arm-recording",
      "arm-video",
      "cancel",
    ]);
  });

  // AC-select-then-choose-02 / D3: a barra do print continua com três ações até o
  // overlay mostrar as escolhas; Salvar segue como a ação primária.
  it("AC-select-then-choose-02 keeps 30 s and Video hidden outside the flow and Save as the primary action", () => {
    const markup = buttons(regionToolbarMarkup());
    for (const button of markup.filter((candidate) => actionOf(candidate).startsWith("arm-"))) {
      expect(button).toMatch(/\shidden[\s>]/);
      // Mesma classe das ações existentes: tamanho, foco visível e movimento.
      expect(button).toContain('class="capture-action"');
    }
    const save = markup.find((button) => actionOf(button) === "save") ?? "";
    expect(save).toContain("capture-action--save");
    expect(markup.filter((button) => button.includes("capture-action--save"))).toHaveLength(1);
  });

  // AC-select-then-choose-02: abaixo de 12 × 12 px as quatro ações ficam desabilitadas.
  it("AC-select-then-choose-02 disables the four actions below 12 × 12 px", () => {
    const tiny = { x: 0, y: 0, width: 40, height: 11 };
    expect(regionToolbarView(tiny, { saving: false, error: null })).toEqual({
      saveDisabled: true,
      copyDisabled: true,
      armDisabled: true,
      note: { tone: "error", text: MINIMUM_NOTE },
    });
    expect(regionToolbarView({ ...tiny, height: 12 }, { saving: false, error: null }).armDisabled).toBe(
      false,
    );
  });

  // AC-select-then-choose-02 / RULE-select-then-choose-03: com uma ação em andamento,
  // as outras ficam bloqueadas, com o texto da ação em curso.
  it("AC-select-then-choose-02 blocks every action while one is running, with its own note", () => {
    expect(
      regionToolbarView(region, { saving: true, error: null, pendingNote: "Preparando…" }),
    ).toEqual({
      saveDisabled: true,
      copyDisabled: true,
      armDisabled: true,
      note: { tone: "loading", text: "Preparando…" },
    });
  });

  // AC-select-then-choose-08: a recusa ao armar aparece na barra e a região segue utilizável.
  it("AC-select-then-choose-08 shows an arming refusal and keeps every action available", () => {
    const view = regionToolbarView(region, { saving: false, error: "Painel indisponível." });
    expect(view).toMatchObject({ saveDisabled: false, copyDisabled: false, armDisabled: false });
    expect(view.note).toEqual({ tone: "error", text: "Painel indisponível." });
  });

  // AC-select-then-choose-02: com cinco controles a barra fica inteira no display,
  // com a região pequena encostada em cada borda e em cada canto.
  it.each([
    ["top-left", { x: 0, y: 0, width: 12, height: 12 }],
    ["top-right", { x: 1268, y: 0, width: 12, height: 12 }],
    ["bottom-left", { x: 0, y: 708, width: 12, height: 12 }],
    ["bottom-right", { x: 1268, y: 708, width: 12, height: 12 }],
    ["left edge", { x: 0, y: 340, width: 40, height: 40 }],
    ["right edge", { x: 1240, y: 340, width: 40, height: 40 }],
    ["top edge", { x: 620, y: 0, width: 40, height: 40 }],
    ["bottom edge", { x: 620, y: 680, width: 40, height: 40 }],
    ["whole display", { x: 0, y: 0, width: 1280, height: 720 }],
  ])("AC-select-then-choose-02 keeps the five-control bar whole at the %s", (_place, cssRegion) => {
    const viewport = { width: 1280, height: 720 };
    const ruler = { width: 120, height: 22 };
    const wideBar = { width: 560, height: 88 };
    const rulerBox = placeRuler(cssRegion, ruler, viewport);
    const barBox = placeToolbar(cssRegion, wideBar, viewport, { ...rulerBox, ...ruler });
    expect(barBox.left).toBeGreaterThanOrEqual(0);
    expect(barBox.top).toBeGreaterThanOrEqual(0);
    expect(barBox.left + wideBar.width).toBeLessThanOrEqual(viewport.width);
    expect(barBox.top + wideBar.height).toBeLessThanOrEqual(viewport.height);
  });
});
