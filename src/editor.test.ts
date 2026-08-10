import { describe, expect, it } from "vitest";

import {
  EDITOR_TOOLS,
  EditRevisionState,
  moveKeyboardPoint,
  nextMarkerNumber,
  normalizeBox,
  settingsMenuMarkup,
  shouldHandleCopyShortcut,
  type Annotation,
} from "./editor";

describe("essential editor contract", () => {
  it("exposes exactly the approved tools", () => {
    expect(EDITOR_TOOLS).toEqual(["redact", "arrow", "rectangle", "text", "marker"]);
  });

  it("normalizes reverse drags and clamps them to the image", () => {
    expect(normalizeBox({ x: 1.2, y: 0.8 }, { x: -0.1, y: 0.2 })).toEqual({
      x: 0,
      y: 0.2,
      width: 1,
      height: 0.6000000000000001,
    });
  });

  it("numbers markers after the highest current marker", () => {
    const annotations: Annotation[] = [
      { kind: "marker", at: { x: 0, y: 0 }, number: 2 },
      { kind: "rectangle", box: { x: 0, y: 0, width: 1, height: 1 } },
      { kind: "marker", at: { x: 1, y: 1 }, number: 5 },
    ];
    expect(nextMarkerNumber(annotations)).toBe(6);
  });

  it("moves and clamps the accessible canvas cursor with arrow keys", () => {
    expect(moveKeyboardPoint({ x: 0.5, y: 0.5 }, "ArrowRight")).toEqual({ x: 0.52, y: 0.5 });
    expect(moveKeyboardPoint({ x: 0.95, y: 0.1 }, "ArrowRight", true)).toEqual({ x: 1, y: 0.1 });
    expect(moveKeyboardPoint({ x: 0, y: 0 }, "ArrowUp")).toEqual({ x: 0, y: 0 });
  });

  it("keeps Ctrl+C native inside textual controls", () => {
    expect(shouldHandleCopyShortcut("c", true, "CANVAS", false)).toBe(true);
    expect(shouldHandleCopyShortcut("C", true, "BUTTON", false)).toBe(true);
    expect(shouldHandleCopyShortcut("c", true, "INPUT", false)).toBe(false);
    expect(shouldHandleCopyShortcut("c", true, "DIV", true)).toBe(false);
    expect(shouldHandleCopyShortcut("c", false, "CANVAS", false)).toBe(false);
  });

  it("stays dirty until the latest revision is persisted", () => {
    const state = new EditRevisionState();
    const first = state.markDirty();
    const second = state.markDirty();
    state.markSaved(first);
    expect(state.dirty).toBe(true);
    state.markSaved(second);
    expect(state.dirty).toBe(false);
  });

  it("exposes a persistent settings menu with hotkeys and storage entries", () => {
    const markup = settingsMenuMarkup();
    expect(markup).toContain('data-role="settings-menu"');
    expect(markup).toContain('data-action="open-hotkeys"');
    expect(markup).toContain('data-action="open-storage"');
  });
});
