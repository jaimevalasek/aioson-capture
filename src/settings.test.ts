import { describe, expect, it } from "vitest";

import { futureSettingsNotice, validateStorageSettings } from "./settings";
import type { StorageSettings } from "./models";

const valid: StorageSettings = {
  version: 1,
  retentionHours: 24,
  captureDirectory: "C:\\Temp\\Aioson Capture",
  permanentDirectory: "C:\\Users\\dev\\Documents\\Aioson Capture",
};

describe("storage settings", () => {
  it("accepts bounded retention and explicit directories", () => {
    expect(validateStorageSettings(valid)).toBeNull();
  });

  it("rejects missing directories and out-of-range retention", () => {
    expect(validateStorageSettings({ ...valid, retentionHours: 0 })).toContain("retenção");
    expect(validateStorageSettings({ ...valid, captureDirectory: " " })).toContain("diretórios");
  });

  it("communicates that defaults affect only future captures", () => {
    expect(futureSettingsNotice(valid)).toContain("Novas capturas");
    expect(futureSettingsNotice(valid)).toContain("não serão movidos");
  });
});
