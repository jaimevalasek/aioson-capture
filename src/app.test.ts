import { describe, expect, it } from "vitest";

import { PLAY_PREVIEW_MESSAGE, surfaceFromUrl } from "./app";
import { retentionLabel, shouldHandleCopyShortcut } from "./editor";
import type { CaptureAsset } from "./models";

const asset: CaptureAsset = {
  id: "capture-1",
  path: "C:\\captures\\capture-1.png",
  width: 640,
  height: 480,
  kept: false,
  createdAtMs: 1_000,
  expiresAtMs: 86_401_000,
};

describe("application routing", () => {
  it("keeps the Play preview honest about native-only capabilities", () => {
    expect(PLAY_PREVIEW_MESSAGE).toContain("aplicativo Windows instalado");
    expect(PLAY_PREVIEW_MESSAGE).toContain("clipboard");
  });

  it("selects only known prewarmed surfaces", () => {
    expect(surfaceFromUrl("http://localhost/?surface=launcher")).toBe("launcher");
    expect(surfaceFromUrl("http://localhost/?surface=capture")).toBe("capture");
    expect(surfaceFromUrl("http://localhost/?surface=recording")).toBe("recording");
    expect(surfaceFromUrl("http://localhost/?surface=editor")).toBe("editor");
    expect(surfaceFromUrl("http://localhost/?surface=unknown")).toBe("editor");
  });
});

describe("specialized Ctrl+C", () => {
  it("owns copy outside text editing controls", () => {
    expect(shouldHandleCopyShortcut("c", true, "button", false)).toBe(true);
    expect(shouldHandleCopyShortcut("C", true, "canvas", false)).toBe(true);
  });

  it("preserves conventional copy in editable controls", () => {
    expect(shouldHandleCopyShortcut("c", true, "input", false)).toBe(false);
    expect(shouldHandleCopyShortcut("c", true, "div", true)).toBe(false);
  });
});

describe("visible retention status", () => {
  it("shows the remaining temporary retention", () => {
    expect(retentionLabel(asset, 1_000)).toBe("Expira em 24 h");
  });

  it("shows Keep as non-expiring", () => {
    expect(retentionLabel({ ...asset, kept: true, expiresAtMs: null }, 1_000)).toBe(
      "Sem expiração · Keep",
    );
  });
});
