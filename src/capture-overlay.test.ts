import { readFileSync } from "node:fs";

import { describe, expect, it } from "vitest";

import {
  type BackdropSurface,
  backdropMatches,
  commitRegionSelection,
  createBackdropPainter,
  cssToPhysicalScale,
  overlayContextStatus,
  overlayInstruction,
  overlayReleaseStatus,
  overlayShortcutHint,
  PROTECTED_BLOCKED_NOTE,
  PROTECTED_RECOVERED_NOTE,
  physicalRectFromCss,
  protectedAreaNote,
  rectFromPoints,
  regionAfterDrag,
  regionSelectionFor,
  selectionIsLargeEnough,
} from "./capture-overlay";
import type {
  BackdropInfo,
  CaptureAsset,
  CaptureNotes,
  CaptureSelectionContext,
  CaptureTarget,
  RegionSelection,
} from "./models";
import { NativeBridgeError } from "./native-bridge";
import { regionToolbarView } from "./region-adjust";

const target: CaptureTarget = {
  id: "display-2",
  name: "Display 2",
  originX: -2560,
  originY: 0,
  width: 2560,
  height: 1440,
  scaleFactor: 1.25,
};

describe("free drag selection", () => {
  it.each([
    [{ x: 10, y: 20 }, { x: 110, y: 80 }],
    [{ x: 110, y: 20 }, { x: 10, y: 80 }],
    [{ x: 10, y: 80 }, { x: 110, y: 20 }],
    [{ x: 110, y: 80 }, { x: 10, y: 20 }],
  ])("normalizes all four drag directions", (start, end) => {
    expect(rectFromPoints(start, end)).toEqual({ x: 10, y: 20, width: 100, height: 60 });
  });

  it("rejects a tiny accidental click", () => {
    expect(selectionIsLargeEnough({ x: 0, y: 0, width: 4, height: 4 })).toBe(false);
    expect(selectionIsLargeEnough({ x: 0, y: 0, width: 12, height: 12 })).toBe(true);
  });

  it("maps logical CSS pixels into negative physical desktop coordinates", () => {
    expect(physicalRectFromCss({ x: 40, y: 20, width: 200, height: 100 }, target)).toEqual({
      x: -2510,
      y: 25,
      width: 250,
      height: 125,
    });
  });

  it("clamps a region at the active display boundary", () => {
    expect(physicalRectFromCss({ x: 2000, y: 1000, width: 500, height: 500 }, target)).toEqual({
      x: -60,
      y: 1250,
      width: 60,
      height: 190,
    });
  });
});

describe("selection mapped by the real overlay size", () => {
  it("agrees with the display DPI when the webview already adopted it", () => {
    const viewport = { width: 2560 / 1.25, height: 1440 / 1.25 };
    expect(cssToPhysicalScale(target, viewport)).toEqual({ x: 1.25, y: 1.25 });
    expect(physicalRectFromCss({ x: 40, y: 20, width: 200, height: 100 }, target, viewport)).toEqual(
      physicalRectFromCss({ x: 40, y: 20, width: 200, height: 100 }, target),
    );
  });

  /**
   * O overlay pulou de um monitor 100% para este 125% e o WebView2 ainda
   * renderiza com a escala antiga: o viewport tem 2560 px CSS. A região vem
   * do que o operador viu, não do DPI anunciado.
   */
  it("follows the viewport when the webview lags behind a DPI change", () => {
    const stale = { width: 2560, height: 1440 };
    expect(physicalRectFromCss({ x: 100, y: 50, width: 400, height: 300 }, target, stale)).toEqual({
      x: -2460,
      y: 50,
      width: 400,
      height: 300,
    });
  });

  it("falls back to the display DPI without a usable viewport", () => {
    expect(cssToPhysicalScale(target, { width: 0, height: 0 })).toEqual({ x: 1.25, y: 1.25 });
    expect(cssToPhysicalScale(target, { width: Number.NaN, height: 900 })).toEqual({
      x: 1.25,
      y: 1.25,
    });
  });
});

describe("frozen backdrop", () => {
  const backdrop = { id: 7, width: 4, height: 2 };

  it("paints only the current selection's exact RGBA bytes", () => {
    expect(backdropMatches(backdrop, 7, 4 * 2 * 4)).toBe(true);
  });

  it("drops a late response from a previous display or a short buffer", () => {
    expect(backdropMatches(backdrop, 6, 4 * 2 * 4)).toBe(false);
    expect(backdropMatches(backdrop, 7, 4 * 2 * 4 - 1)).toBe(false);
    expect(backdropMatches(null, 7, 32)).toBe(false);
  });
});

/** Superfície falsa que registra o que o overlay mostraria, na ordem. */
function recordingSurface(): BackdropSurface & { events: string[]; shownId: number | null } {
  const surface = {
    events: [] as string[],
    shownId: null as number | null,
    hide(release: boolean) {
      surface.shownId = null;
      surface.events.push(release ? "hide+release" : "hide");
    },
    show(_pixels: ArrayBuffer, info: BackdropInfo) {
      surface.shownId = info.id;
      surface.events.push(`show:${info.id}`);
    },
  };
  return surface;
}

function deferred(): { promise: Promise<ArrayBuffer>; resolve(bytes: number): void; reject(): void } {
  let resolve!: (value: ArrayBuffer) => void;
  let reject!: (reason: unknown) => void;
  const promise = new Promise<ArrayBuffer>((ok, fail) => {
    resolve = ok;
    reject = fail;
  });
  return { promise, resolve: (bytes) => resolve(new ArrayBuffer(bytes)), reject: () => reject(new Error("gone")) };
}

describe("frozen backdrop painter", () => {
  const first: BackdropInfo = { id: 1, width: 4, height: 2 };
  const second: BackdropInfo = { id: 2, width: 8, height: 2 };

  // AC-video-recording-27 / BR-video-recording-22
  it("keeps the live screen when the selection has no frozen image", async () => {
    const surface = recordingSurface();
    const reads: number[] = [];
    const paint = createBackdropPainter(surface, async (id) => {
      reads.push(id);
      return new ArrayBuffer(0);
    });

    await paint(undefined);
    await paint(null);

    expect(reads).toEqual([]);
    expect(surface.shownId).toBeNull();
    expect(surface.events).toEqual(["hide+release", "hide+release"]);
  });

  // AC-video-recording-27 / BR-video-recording-22
  it("stays on the live screen when the image cannot be read", async () => {
    const surface = recordingSurface();
    const paint = createBackdropPainter(surface, () => Promise.reject(new Error("replaced")));

    await expect(paint(first)).resolves.toBeUndefined();
    expect(surface.shownId).toBeNull();
  });

  // AC-video-recording-27 / BR-video-recording-23
  it("removes the previous display's image before the next one arrives", async () => {
    const surface = recordingSurface();
    const pending = new Map([
      [1, deferred()],
      [2, deferred()],
    ]);
    const paint = createBackdropPainter(surface, (id) => pending.get(id)!.promise);

    const firstPaint = paint(first);
    pending.get(1)!.resolve(4 * 2 * 4);
    await firstPaint;
    expect(surface.shownId).toBe(1);

    const secondPaint = paint(second);
    // Tab para o outro monitor: a imagem antiga sai antes de a nova ser lida.
    expect(surface.shownId).toBeNull();
    pending.get(2)!.resolve(8 * 2 * 4);
    await secondPaint;

    expect(surface.shownId).toBe(2);
    expect(surface.events).toEqual(["hide", "show:1", "hide", "show:2"]);
  });

  // AC-video-recording-27: o conteúdo do monitor anterior nunca aparece sobre o novo
  it("drops a late image from the display the selection already left", async () => {
    const surface = recordingSurface();
    const pending = new Map([
      [1, deferred()],
      [2, deferred()],
    ]);
    const paint = createBackdropPainter(surface, (id) => pending.get(id)!.promise);

    const stale = paint(first);
    const current = paint(second);
    pending.get(2)!.resolve(8 * 2 * 4);
    await current;
    pending.get(1)!.resolve(4 * 2 * 4);
    await stale;

    expect(surface.shownId).toBe(2);
    expect(surface.events).not.toContain("show:1");
  });

  it("does not read the same image twice for a repeated context", async () => {
    const surface = recordingSurface();
    let reads = 0;
    const paint = createBackdropPainter(surface, async () => {
      reads += 1;
      return new ArrayBuffer(4 * 2 * 4);
    });

    await paint(first);
    await paint({ ...first });

    expect(reads).toBe(1);
    expect(surface.shownId).toBe(1);
  });
});

describe("confirmation without a frozen image", () => {
  // AC-video-recording-27 / AC-video-recording-28: a imagem é só o que se vê;
  // a região confirmada é a mesma com ou sem ela.
  it("sends the same physical region whether or not the image arrived", () => {
    const withImage: CaptureSelectionContext = {
      mode: "screenshot",
      target,
      displayCount: 2,
      backdrop: { id: 3, width: 2560, height: 1440 },
    };
    const withoutImage: CaptureSelectionContext = { ...withImage, backdrop: null };
    const dragged = { x: 40, y: 20, width: 200, height: 100 };
    const viewport = { width: 2048, height: 1152 };

    expect(regionSelectionFor(withoutImage, dragged, viewport)).toEqual({
      targetId: "display-2",
      rect: { x: -2510, y: 25, width: 250, height: 125 },
    });
    expect(regionSelectionFor(withImage, dragged, viewport)).toEqual(
      regionSelectionFor(withoutImage, dragged, viewport),
    );
  });
});

describe("release behaviour", () => {
  it("never promises that releasing the mouse starts a recording", () => {
    for (const mode of ["recording", "video"] as const) {
      expect(overlayReleaseStatus(mode)).toContain("quando você iniciar");
      expect(overlayReleaseStatus(mode)).not.toContain("começar a gravar");
    }
  });

  // AC-adjustable-selection-01 / RULE-adjustable-selection-01
  it("tells the operator that releasing marks the region and writes nothing", () => {
    const status = overlayReleaseStatus("screenshot");
    expect(status).not.toBe("Solte o mouse para abrir o editor.");
    expect(status).not.toContain("editor");
    expect(status).toBe("Solte o mouse para marcar a região; nada é gravado até você Copiar ou Salvar.");
  });
});

describe("modes with a duration keep arming the region", () => {
  // AC-adjustable-selection-21: 30 s e Vídeo continuam armando, sem Copiar/Salvar
  it("keeps the recording copy and the Enter confirmation for 30 s and Video", () => {
    expect(overlayInstruction("recording")).toBe("Arraste a região para gravar");
    expect(overlayInstruction("video")).toBe("Arraste a região para gravar em vídeo");
    expect(overlayShortcutHint(1, "recording")).toBe("Esc cancela · setas posicionam · Enter confirma");
    expect(overlayShortcutHint(1, "video")).toContain("Enter confirma");
  });

  it("only the screenshot mode talks about marking an adjustable region", () => {
    expect(overlayInstruction("screenshot")).toBe("Arraste para marcar a região");
    expect(overlayShortcutHint(2, "screenshot")).toBe(
      "Esc cancela · setas marcam a região · Tab troca de display",
    );
    expect(overlayShortcutHint(1, "screenshot")).not.toContain("Enter confirma");
  });
});

describe("multi-display hints", () => {
  it("announces Tab only when there is another display to go to", () => {
    expect(overlayShortcutHint(1)).toBe("Esc cancela · setas posicionam · Enter confirma");
    expect(overlayShortcutHint(2)).toBe(
      "Esc cancela · setas posicionam · Enter confirma · Tab troca de display",
    );
  });

  it("teaches how to reach the other monitor in the status line", () => {
    const multi = overlayContextStatus({ mode: "screenshot", target, displayCount: 3 });
    const single = overlayContextStatus({ mode: "screenshot", target, displayCount: 1 });

    expect(multi).toBe("Display Display 2 · leve o cursor a outro monitor ou use Tab.");
    expect(single).toBe("Display Display 2 · arraste sem cruzar a borda.");
  });
});

describe("Copy and Save from the marked region", () => {
  const selection: RegionSelection = {
    targetId: "display-2",
    rect: { x: -2400, y: 100, width: 640, height: 360 },
  };
  const asset: CaptureAsset = {
    id: "capture-1",
    path: "C:\captures\capture-1.png",
    width: 640,
    height: 360,
    kept: false,
    createdAtMs: 1,
    expiresAtMs: 2,
  };

  function recordingBridge(failure: NativeBridgeError | null = null) {
    const calls: string[] = [];
    const respond = async (name: string): Promise<CaptureAsset> => {
      calls.push(name);
      if (failure !== null) throw failure;
      return asset;
    };
    return {
      calls,
      bridge: {
        copyRegionCapture: (payload: RegionSelection) => {
          expect(payload).toEqual(selection);
          return respond("copy");
        },
        completeRegionCapture: (payload: RegionSelection) => {
          expect(payload).toEqual(selection);
          return respond("save");
        },
      },
    };
  }

  // AC-adjustable-selection-08: Copiar fecha a seleção sem abrir o editor
  it("Copy sends the region to the clipboard command, never to the editor, and closes", async () => {
    const { bridge, calls } = recordingBridge();
    await expect(commitRegionSelection(bridge, "copy", selection)).resolves.toEqual({
      closed: true,
      status: "Copiado.",
    });
    expect(calls).toEqual(["copy"]);
  });

  // AC-adjustable-selection-07: Salvar continua indo para o editor
  it("Save keeps using the editor flow", async () => {
    const { bridge, calls } = recordingBridge();
    await expect(commitRegionSelection(bridge, "save", selection)).resolves.toEqual({
      closed: true,
      status: "Captura salva.",
    });
    expect(calls).toEqual(["save"]);
  });

  // AC-adjustable-selection-14: o motivo do backend vai para a barra e a região fica
  it("a refused clipboard keeps the region open with the backend's reason", async () => {
    const reason =
      "O clipboard não aceitou a cópia. Nada foi gravado; a região continua marcada. Tente Copiar de novo ou use Salvar.";
    const { bridge } = recordingBridge(
      new NativeBridgeError({ code: "clipboard_unavailable", message: reason, recoverable: true }),
    );
    await expect(commitRegionSelection(bridge, "copy", selection)).resolves.toEqual({
      closed: false,
      error: reason,
    });
  });

  it("an unexpected Copy failure still explains itself", async () => {
    const bridge = {
      copyRegionCapture: () => Promise.reject(new Error("boom")),
      completeRegionCapture: () => Promise.resolve(asset),
    };
    await expect(commitRegionSelection(bridge, "copy", selection)).resolves.toEqual({
      closed: false,
      error: "A cópia não pôde ser concluída.",
    });
  });

  // AC-select-then-choose-03 / RULE-select-then-choose-02: no fluxo de escolha, Copiar
  // e Salvar mandam a mesma região física pelos mesmos comandos do print.
  describe("in the select-and-choose flow", () => {
    const print: CaptureSelectionContext = { mode: "screenshot", target, displayCount: 2 };
    const flow: CaptureSelectionContext = { ...print, chooseMode: true };
    const viewport = { width: 2048, height: 1152 };
    const scale = cssToPhysicalScale(target, viewport);
    const marked = { x: 160, y: 100, width: 640, height: 360 };
    const css = { x: marked.x / scale.x, y: marked.y / scale.y, width: 512, height: 288 };

    it.each(["copy", "save"] as const)(
      "AC-select-then-choose-03 %s sends the print's exact region through the print's command",
      async (action) => {
        const fromFlow = regionSelectionFor(flow, css, viewport);
        expect(fromFlow).toEqual(regionSelectionFor(print, css, viewport));
        expect(fromFlow).toEqual(selection);

        const { bridge, calls } = recordingBridge();
        await expect(commitRegionSelection(bridge, action, fromFlow)).resolves.toMatchObject({
          closed: true,
        });
        expect(calls).toEqual([action]);
      },
    );

    it("AC-select-then-choose-03 keeps one Copy/Save path for both toolbars", () => {
      const overlay = readFileSync(new URL("./capture-overlay.ts", import.meta.url), "utf8");
      const commit = overlay.slice(
        overlay.indexOf("const commitRegion = async"),
        overlay.indexOf("const saveRegion ="),
      );
      expect(commit).toContain("commitRegionSelection(bridge, action, payload)");
      expect(commit).not.toMatch(/choosing\(\)|chooseMode|armRecording/);
    });

    it("AC-select-then-choose-08 a refused Copy in the flow keeps the region with the reason", async () => {
      const reason = "O clipboard não aceitou a cópia.";
      const { bridge } = recordingBridge(
        new NativeBridgeError({ code: "clipboard_unavailable", message: reason, recoverable: true }),
      );
      await expect(
        commitRegionSelection(bridge, "copy", regionSelectionFor(flow, css, viewport)),
      ).resolves.toEqual({ closed: false, error: reason });
    });
  });
});

describe("protected area note on the marked region", () => {
  // Pixels físicos locais ao display, como a região marcada.
  const notes: CaptureNotes = {
    recovered: [{ x: 0, y: 0, width: 640, height: 480 }],
    blocked: [{ x: 1200, y: 300, width: 400, height: 300 }],
  };

  it("warns before the action when the region touches a declared protected window without pixels (AC-adjustable-selection-17)", () => {
    const region = { x: 1100, y: 250, width: 200, height: 120 };
    expect(protectedAreaNote(region, notes)).toEqual({
      tone: "warning",
      text: PROTECTED_BLOCKED_NOTE,
    });
    expect(PROTECTED_BLOCKED_NOTE).toContain("preta ou mostrando o que está atrás");
    // O aviso informa; Copiar e Salvar continuam disponíveis.
    const view = regionToolbarView(region, {
      saving: false,
      error: null,
      captureNote: protectedAreaNote(region, notes),
    });
    expect(view.copyDisabled).toBe(false);
    expect(view.saveDisabled).toBe(false);
    expect(view.note.tone).toBe("warning");
  });

  it("tells the operator the alternative path delivered the black area (AC-adjustable-selection-16)", () => {
    const region = { x: 600, y: 400, width: 100, height: 100 };
    expect(protectedAreaNote(region, notes)).toEqual({
      tone: "info",
      text: PROTECTED_RECOVERED_NOTE,
    });
    expect(PROTECTED_RECOVERED_NOTE).toContain("caminho alternativo");
  });

  it("the warning wins when the region touches both a recovered and a blocked area", () => {
    const region = { x: 0, y: 0, width: 1920, height: 1080 };
    expect(protectedAreaNote(region, notes)?.tone).toBe("warning");
  });

  it("says nothing for a region outside every noted area, touching edges included (RULE-adjustable-selection-06)", () => {
    expect(protectedAreaNote({ x: 640, y: 480, width: 560, height: 300 }, notes)).toBeNull();
    expect(protectedAreaNote({ x: 0, y: 0, width: 100, height: 100 }, { recovered: [], blocked: [] })).toBeNull();
  });

  it("says nothing without notes, as in contexts without a frozen image", () => {
    const region = { x: 0, y: 0, width: 100, height: 100 };
    expect(protectedAreaNote(region, undefined)).toBeNull();
    expect(protectedAreaNote(region, null)).toBeNull();
  });

  it("an error from the last action still takes the note slot", () => {
    const region = { x: 1100, y: 250, width: 200, height: 120 };
    const view = regionToolbarView(region, {
      saving: false,
      error: "Disco cheio.",
      captureNote: protectedAreaNote(region, notes),
    });
    expect(view.note).toEqual({ tone: "error", text: "Disco cheio." });
  });
});

interface CssRule {
  selectors: string[];
  body: string;
}

/** Regras de um trecho de CSS sem aninhamento, com comentários removidos. */
function cssRules(css: string): CssRule[] {
  const rules: CssRule[] = [];
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  for (const match of css.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(pattern)) {
    const selectors = (match[1] ?? "").split(",").map((selector) => selector.trim());
    rules.push({ selectors, body: match[2] ?? "" });
  }
  return rules;
}

/** Separa o conteúdo dos blocos `@media (prefers-reduced-motion: reduce)` do resto. */
function splitReducedMotion(css: string): { base: string; reduced: string } {
  const opener = "@media (prefers-reduced-motion: reduce)";
  let base = "";
  let reduced = "";
  let cursor = 0;
  for (;;) {
    const start = css.indexOf(opener, cursor);
    if (start < 0) {
      base += css.slice(cursor);
      return { base, reduced };
    }
    base += css.slice(cursor, start);
    const open = css.indexOf("{", start);
    let depth = 1;
    let index = open + 1;
    while (depth > 0 && index < css.length) {
      if (css[index] === "{") depth += 1;
      if (css[index] === "}") depth -= 1;
      index += 1;
    }
    reduced += css.slice(open + 1, index - 1);
    cursor = index;
  }
}

function animationOf(rules: CssRule[], selector: string): string | undefined {
  const rule = rules.find((candidate) => candidate.selectors.includes(selector));
  return rule?.body.match(/animation:\s*([^;]+);/)?.[1]?.trim();
}

describe("reduced motion on the marked region", () => {
  const captureCss = readFileSync(new URL("./styles/capture.css", import.meta.url), "utf8");
  const { base, reduced } = splitReducedMotion(captureCss);
  const baseRules = cssRules(base);
  const reducedRules = cssRules(reduced);

  // AC-adjustable-selection-20: com prefers-reduced-motion, a entrada da barra e
  // o pulso da etiqueta não animam.
  it("AC-adjustable-selection-20 animates the toolbar entry and the ruler pulse by default", () => {
    expect(animationOf(baseRules, ".capture-actions")).toMatch(/^capture-actions-in\s/);
    expect(animationOf(baseRules, ".capture-ruler.is-pulsing")).toMatch(/^capture-ruler-tick\s/);
  });

  it("AC-adjustable-selection-20 turns both animations off under prefers-reduced-motion", () => {
    expect(animationOf(reducedRules, ".capture-actions")).toBe("none");
    expect(animationOf(reducedRules, ".capture-ruler.is-pulsing")).toBe("none");
  });

  // AC-select-then-choose-02: 30 s e Vídeo usam `.capture-action`, então herdam a
  // transição, o foco visível e o corte de movimento das ações existentes.
  it("AC-select-then-choose-02 gives every toolbar action a visible focus and no motion when reduced", () => {
    expect(baseRules.some((rule) => rule.selectors.includes(".capture-action:focus-visible"))).toBe(
      true,
    );
    const reducedAction = reducedRules.find((rule) => rule.selectors.includes(".capture-action"));
    expect(reducedAction?.body).toMatch(/transition:\s*none/);
  });

  // AC-select-then-choose-02: a barra de cinco controles só é limitada pelo display,
  // nunca por uma largura fixa menor do que a linha de botões.
  it("AC-select-then-choose-02 caps the toolbar width only by the display", () => {
    const bar = baseRules.find((rule) => rule.selectors.includes(".capture-actions"));
    expect(bar?.body).toMatch(/max-width:\s*calc\(100% - 8px\);/);
    expect(bar?.body).toMatch(/width:\s*max-content;/);
  });
});

describe("region follows the pointer up to the release", () => {
  const bounds = { width: 1920, height: 1080 };

  // AC-adjustable-selection-01 e AC-adjustable-selection-06: a região marcada
  // vai de onde o arraste começou até onde o mouse foi solto, inclusive quando
  // o último movimento chega junto com a soltura.
  it("AC-adjustable-selection-01 draws from the press to the release point", () => {
    const drag = { kind: "draw", origin: { x: 220, y: 180 } } as const;
    expect(regionAfterDrag(drag, { x: 860, y: 540 }, bounds)).toEqual({
      x: 220,
      y: 180,
      width: 640,
      height: 360,
    });
  });

  it("AC-adjustable-selection-03 moves by the full distance to the release point", () => {
    const drag = {
      kind: "move",
      start: { x: 100, y: 100, width: 200, height: 100 },
      press: { x: 150, y: 150 },
    } as const;
    expect(regionAfterDrag(drag, { x: 250, y: 190 }, bounds)).toEqual({
      x: 200,
      y: 140,
      width: 200,
      height: 100,
    });
  });

  it("AC-adjustable-selection-04 resizes the dragged edge to the release point", () => {
    const drag = {
      kind: "resize",
      handle: "se",
      start: { x: 100, y: 100, width: 200, height: 100 },
      press: { x: 300, y: 200 },
    } as const;
    expect(regionAfterDrag(drag, { x: 340, y: 260 }, bounds)).toEqual({
      x: 100,
      y: 100,
      width: 240,
      height: 160,
    });
  });
});

describe("mode hotkeys in the select-and-choose flow", () => {
  const source = (file: string): string =>
    readFileSync(new URL(file, import.meta.url), "utf8").replace(/\r\n/g, "\n");

  // AC-select-then-choose-06: `capture-choose-mode` passa pelo mesmo escolhedor do
  // clique, só no fluxo de escolha e com a fase, a trava e a região atuais.
  it("AC-select-then-choose-06 routes capture-choose-mode through the click's chooser", () => {
    const overlay = source("./capture-overlay.ts");
    expect(overlay).toContain(
      "createChoiceHotkeyHandler(chooseRecording, () =>\n    choosing() ? { phase, busy, region } : null,\n  );",
    );
    expect(overlay).toMatch(
      /bridge\.onCaptureChooseMode\(\(\{ mode \}\) => \{\s*void chooseFromHotkey\(mode\);/,
    );
    expect(source("./native-bridge.ts")).toContain('subscribe("capture-choose-mode", handler)');
  });
});
