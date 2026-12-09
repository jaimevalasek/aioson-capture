import { readFileSync } from "node:fs";

import { describe, expect, it } from "vitest";

import { CHOOSE_FLOW_LABEL, HOTKEY_FIELD_LABELS, captureEntryHint } from "./hotkeys";
import type { HotkeySettings } from "./models";

const customHotkeys: HotkeySettings = {
  launcher: "Ctrl+Alt+Space",
  screenshot: "CommandOrControl+Alt+4",
  recording: "Ctrl+Alt+5",
  video: "Ctrl+Alt+6",
};

const source = (file: string): string =>
  readFileSync(new URL(file, import.meta.url), "utf8").replace(/\r\n/g, "\n");

describe("name of the flow hotkey", () => {
  // AC-select-then-choose-10: o campo do atalho do fluxo se chama "Selecionar e escolher",
  // e a chave salva continua `launcher`.
  it("AC-select-then-choose-10 labels the 'launcher' key as 'Selecionar e escolher'", () => {
    expect(CHOOSE_FLOW_LABEL).toBe("Selecionar e escolher");
    expect(Object.keys(HOTKEY_FIELD_LABELS)).toEqual([
      "launcher",
      "screenshot",
      "recording",
      "video",
    ]);
    expect(HOTKEY_FIELD_LABELS.launcher).toBe("Selecionar e escolher");
    for (const label of Object.values(HOTKEY_FIELD_LABELS)) {
      expect(label).not.toMatch(/launcher/i);
    }
  });
});

describe("empty-state hint of the editor", () => {
  // AC-select-then-choose-10: no app nativo, toda tecla mostrada é a configurada.
  it("AC-select-then-choose-10 shows the configured keys and names the flow", () => {
    const hint = captureEntryHint(customHotkeys);
    expect(hint).toContain("Ctrl Alt 4");
    expect(hint).toContain("Ctrl Alt Space (Selecionar e escolher)");
    expect(hint).not.toMatch(/Ctrl Shift|launcher/i);
  });

  it("AC-select-then-choose-10 cites no key before the settings load", () => {
    const hint = captureEntryHint(null);
    expect(hint).toContain("Selecionar e escolher");
    expect(hint).not.toMatch(/Ctrl|launcher/i);
  });
});

describe("operator-visible text about the flow hotkey", () => {
  // AC-select-then-choose-10: rótulo do campo e estado vazio vêm de `hotkeys.ts`;
  // o `data-hotkey="launcher"` continua, então o valor salvo volta para o campo.
  it("AC-select-then-choose-10 builds the settings field and empty state from the shared labels", () => {
    const editor = source("./editor.ts");
    expect(editor).toContain(
      '<label><span>${HOTKEY_FIELD_LABELS.launcher}</span><input data-hotkey="launcher"',
    );
    expect(editor).toContain('<p data-role="empty-copy">${captureEntryHint(null)}</p>');
    expect(editor).toContain('this.#setText("empty-copy", captureEntryHint(settings));');
    expect(editor).not.toMatch(/<span>Launcher<\/span>|abra o launcher/);
  });

  // AC-select-then-choose-10: a faixa do preview do Play mantém as teclas padrão.
  it("AC-select-then-choose-10 keeps the default keys in the Play preview strip with the new name", () => {
    const app = source("./app.ts");
    expect(app).toContain("<span><kbd>Ctrl Shift Space</kbd> ${CHOOSE_FLOW_LABEL}</span>");
    expect(app).not.toMatch(/<\/kbd> launcher/);
  });
});
