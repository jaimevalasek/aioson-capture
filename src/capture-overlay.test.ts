import { describe, expect, it } from "vitest";

import {
  type BackdropSurface,
  backdropMatches,
  createBackdropPainter,
  cssToPhysicalScale,
  overlayContextStatus,
  overlayReleaseStatus,
  overlayShortcutHint,
  physicalRectFromCss,
  rectFromPoints,
  regionSelectionFor,
  selectionIsLargeEnough,
} from "./capture-overlay";
import type { BackdropInfo, CaptureSelectionContext, CaptureTarget } from "./models";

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
    expect(overlayReleaseStatus("screenshot")).toBe("Solte o mouse para abrir o editor.");
    for (const mode of ["recording", "video"] as const) {
      expect(overlayReleaseStatus(mode)).toContain("quando você iniciar");
      expect(overlayReleaseStatus(mode)).not.toContain("começar a gravar");
    }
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
