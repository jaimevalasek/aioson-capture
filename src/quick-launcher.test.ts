import { describe, expect, it } from "vitest";

import { LAUNCHER_OPTIONS, optionForMode } from "./quick-launcher";
import { formatHotkey } from "./hotkeys";

describe("quick launcher contract", () => {
  it("contains exactly the two approved choices", () => {
    expect(LAUNCHER_OPTIONS.map(({ label }) => label)).toEqual([
      "Capturar região",
      "Gravar 30 s",
    ]);
  });

  it("carries the factory accelerators, replaced at mount by the configured ones", () => {
    expect(optionForMode("screenshot").shortcut).toBe("Ctrl+Shift+4");
    expect(optionForMode("recording").shortcut).toBe("Ctrl+Shift+5");
  });
});

describe("exibição de atalhos", () => {
  it("formata o acelerador salvo no estilo visual das dicas", () => {
    expect(formatHotkey("Ctrl+Shift+4")).toBe("Ctrl Shift 4");
    expect(formatHotkey("CommandOrControl+Shift+7")).toBe("Ctrl Shift 7");
    expect(formatHotkey("Alt+PrintScreen")).toBe("Alt PrintScreen");
  });
});
