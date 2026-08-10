import { describe, expect, it } from "vitest";

import {
  recordingClock,
  recordingClosingCopy,
  recordingElapsedSeconds,
  recordingFrameProgressPercent,
  recordingRegionFromPhysical,
} from "./recording-overlay";
import type { CaptureTarget, PhysicalRect } from "./models";

const target: CaptureTarget = {
  id: "display-2",
  name: "Display 2",
  originX: -2560,
  originY: 0,
  width: 2560,
  height: 1440,
  scaleFactor: 1.25,
};

describe("recording HUD", () => {
  it("keeps the clock running to the five minute ceiling", () => {
    expect(recordingElapsedSeconds(10_000, 9_000)).toBe(0);
    expect(recordingElapsedSeconds(10_000, 22_450)).toBe(12);
    expect(recordingElapsedSeconds(10_000, 50_000)).toBe(40);
    expect(recordingElapsedSeconds(10_000, 999_000)).toBe(300);
    expect(recordingClock(0)).toBe("00:00");
    expect(recordingClock(95)).toBe("01:35");
    expect(recordingClock(1_000)).toBe("05:00");
  });

  it("explains the wait between the stop click and the HUD closing", () => {
    expect(recordingClosingCopy("stop")).toContain("Parando…");
    expect(recordingClosingCopy("stop")).toContain("frame em andamento");
    expect(recordingClosingCopy("cancel")).toContain("Cancelando…");
    expect(recordingClosingCopy("cancel")).toContain("descartando");
  });

  it("tracks progress by captured frames, not by the clock", () => {
    expect(recordingFrameProgressPercent(0)).toBe(0);
    expect(recordingFrameProgressPercent(15)).toBe(50);
    expect(recordingFrameProgressPercent(30)).toBe(100);
    expect(recordingFrameProgressPercent(45)).toBe(100);
  });

  it("maps an absolute physical region back to overlay CSS pixels", () => {
    const region: PhysicalRect = { x: -2510, y: 25, width: 1_000, height: 500 };
    expect(recordingRegionFromPhysical(region, target)).toEqual({
      x: 40,
      y: 20,
      width: 800,
      height: 400,
    });
  });
});
