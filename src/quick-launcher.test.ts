import { describe, expect, it } from "vitest";

import {
  beginLauncherMode,
  LAUNCHER_OPTIONS,
  type LauncherCaptureBridge,
  optionForMode,
} from "./quick-launcher";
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

  // AC-select-then-choose-10: o cartão do print descreve a barra Copiar / Salvar.
  it("AC-select-then-choose-10 describes the Copy/Save bar on the region card", () => {
    const { description } = optionForMode("screenshot");
    expect(description).toBe("Marque a região e escolha Copiar ou Salvar.");
    expect(description).not.toMatch(/editor/i);
  });

  it("gives each mode its own accelerator", () => {
    const shortcuts = LAUNCHER_OPTIONS.map(({ shortcut }) => shortcut);
    expect(new Set(shortcuts).size).toBe(shortcuts.length);
  });
});

describe("launcher entry into the adjustable selection", () => {
  const recordingBridge = (calls: string[]): LauncherCaptureBridge =>
    ({
      beginRegionCapture: async () => {
        calls.push("begin_region_capture");
      },
      beginRecording: async () => {
        calls.push("begin_recording");
      },
      beginVideoRecording: async () => {
        calls.push("begin_video_recording");
      },
    }) as unknown as LauncherCaptureBridge;

  // AC-adjustable-selection-02: o launcher abre o print pelo mesmo comando do
  // atalho (begin_region_capture → begin_selection(Screenshot)), então a seleção
  // marca a região ajustável como no AC-01.
  it("AC-adjustable-selection-02 opens the screenshot through begin_region_capture only", async () => {
    const calls: string[] = [];
    await beginLauncherMode(recordingBridge(calls), "screenshot");
    expect(calls).toEqual(["begin_region_capture"]);
  });

  it("AC-adjustable-selection-21 keeps the duration modes on their own commands", async () => {
    const calls: string[] = [];
    const bridge = recordingBridge(calls);
    await beginLauncherMode(bridge, "recording");
    await beginLauncherMode(bridge, "video");
    expect(calls).toEqual(["begin_recording", "begin_video_recording"]);
  });
});

describe("hotkey display", () => {
  it("formats the saved accelerator in the hint style", () => {
    expect(formatHotkey("Ctrl+Shift+4")).toBe("Ctrl Shift 4");
    expect(formatHotkey("CommandOrControl+Shift+7")).toBe("Ctrl Shift 7");
    expect(formatHotkey("Alt+PrintScreen")).toBe("Alt PrintScreen");
  });
});
