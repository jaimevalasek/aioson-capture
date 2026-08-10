import { describe, expect, it } from "vitest";

import {
  deselectAllFrames,
  formatSelectedPathPreview,
  orderedSelectedFrameIds,
  selectAllAvailableFrames,
  toggleFrameSelection,
} from "./review";
import type { SequenceFrame } from "./models";

function frame(index: number, removed = false): SequenceFrame {
  return {
    id: `frame-${index}`,
    index,
    offsetMs: index * 1_000,
    removed,
    edited: false,
    asset: {
      id: `asset-${index}`,
      path: `C:\\captures\\frame-${index}.png`,
      width: 640,
      height: 360,
      kept: false,
      createdAtMs: index * 1_000,
      expiresAtMs: 86_400_000,
    },
  };
}

describe("chronological frame review", () => {
  it("selects only available frames and preserves chronological ordering", () => {
    const frames = [frame(3), frame(1), frame(2, true)];
    const unavailable = new Set(["frame-3"]);
    const selected = selectAllAvailableFrames(frames, unavailable);
    expect(orderedSelectedFrameIds(frames, selected, unavailable)).toEqual(["frame-1"]);
    expect(deselectAllFrames()).toEqual(new Set());
  });

  it("supports individual keyboard-equivalent toggles", () => {
    const first = toggleFrameSelection(new Set<string>(), "frame-1", true);
    expect(first.has("frame-1")).toBe(true);
    const second = toggleFrameSelection(first, "frame-1", true);
    expect(second.has("frame-1")).toBe(false);
    expect(toggleFrameSelection(first, "frame-2", false)).toEqual(first);
  });

  it("formats absolute paths in terminal order", () => {
    expect(formatSelectedPathPreview([frame(1), frame(2)])).toBe(
      '"C:\\captures\\frame-1.png", "C:\\captures\\frame-2.png"',
    );
  });
});
