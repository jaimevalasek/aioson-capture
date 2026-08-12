import { describe, expect, it } from "vitest";

import {
  overlayContextStatus,
  overlayShortcutHint,
  physicalRectFromCss,
  rectFromPoints,
  selectionIsLargeEnough,
} from "./capture-overlay";
import type { CaptureTarget } from "./models";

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
