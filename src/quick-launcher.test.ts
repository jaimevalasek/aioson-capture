import { describe, expect, it } from "vitest";

import { LAUNCHER_OPTIONS, optionForMode } from "./quick-launcher";
import { formatHotkey } from "./hotkeys";

describe("quick launcher contract", () => {
  // AC-video-recording-01: o launcher passa a oferecer três modos, e o de vídeo
  // usa a mesma seleção de região dos outros dois.
  it("contains exactly the three approved choices", () => {
    expect(LAUNCHER_OPTIONS.map(({ label }) => label)).toEqual([
      "Capturar região",
      "Gravar 30 s",
      "Gravar vídeo",
    ]);
  });

  it("carries the factory accelerators, replaced at mount by the configured ones", () => {
    expect(optionForMode("screenshot").shortcut).toBe("Ctrl+Shift+4");
    expect(optionForMode("recording").shortcut).toBe("Ctrl+Shift+5");
    expect(optionForMode("video").shortcut).toBe("Ctrl+Shift+6");
  });

  it("gives each mode its own accelerator", () => {
    const shortcuts = LAUNCHER_OPTIONS.map(({ shortcut }) => shortcut);
    expect(new Set(shortcuts).size).toBe(shortcuts.length);
  });
});

describe("exibição de atalhos", () => {
  it("formata o acelerador salvo no estilo visual das dicas", () => {
    expect(formatHotkey("Ctrl+Shift+4")).toBe("Ctrl Shift 4");
    expect(formatHotkey("CommandOrControl+Shift+7")).toBe("Ctrl Shift 7");
    expect(formatHotkey("Alt+PrintScreen")).toBe("Alt PrintScreen");
  });
});
