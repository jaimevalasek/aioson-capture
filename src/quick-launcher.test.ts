import { describe, expect, it } from "vitest";

import { LAUNCHER_OPTIONS, optionForMode } from "./quick-launcher";

describe("quick launcher contract", () => {
  it("contains exactly the two approved choices", () => {
    expect(LAUNCHER_OPTIONS.map(({ label }) => label)).toEqual([
      "Capturar região",
      "Gravar 30 s",
    ]);
  });

  it("maps direct shortcuts to the matching mode", () => {
    expect(optionForMode("screenshot").shortcut).toBe("Ctrl Shift 4");
    expect(optionForMode("recording").shortcut).toBe("Ctrl Shift 5");
  });
});
