import { describe, expect, it } from "vitest";

import {
  armedHotkey,
  armedHudMarkup,
  armedPanelView,
  armedSizeLabel,
  armedTitle,
  isDuplicateStart,
} from "./armed-overlay";
import type { ArmedRecording, HotkeySettings } from "./models";

const armed: ArmedRecording = {
  mode: "video",
  target: {
    id: "display-1",
    name: "Display 1",
    originX: 0,
    originY: 0,
    width: 1920,
    height: 1080,
    scaleFactor: 1,
  },
  region: { x: 100, y: 80, width: 1280, height: 720 },
};

const hotkeys: HotkeySettings = {
  launcher: "Ctrl+Shift+Space",
  screenshot: "Ctrl+Shift+4",
  recording: "Ctrl+Shift+5",
  video: "Ctrl+Shift+6",
};

/** Tags de abertura que declaram `data-tauri-drag-region`. */
function dragRegionTags(markup: string): string[] {
  return markup.match(/<[a-z][^>]*data-tauri-drag-region[^>]*>/g) ?? [];
}

describe("armed recording panel", () => {
  it("offers Start and Cancel without anything recording yet", () => {
    const markup = armedHudMarkup();
    expect(markup).toContain('data-action="start"');
    expect(markup).toContain('data-action="cancel"');
    expect(markup).not.toContain('data-action="stop"');
    expect(markup).toContain('data-state="armed"');
  });

  it("keeps buttons clickable while the panel itself can be dragged", () => {
    const tags = dragRegionTags(armedHudMarkup());
    expect(tags.length).toBeGreaterThan(0);
    for (const tag of tags) {
      expect(tag.startsWith("<button")).toBe(false);
    }
  });

  it("names the mode and the physical size the file will have", () => {
    expect(armedTitle("video")).toBe("Vídeo pronto para gravar");
    expect(armedTitle("recording")).toBe("Sequência pronta para gravar");
    expect(armedSizeLabel(armed)).toBe("1280 × 720 px");
  });

  /** A mesma tecla que seleciona inicia, e depois para, a gravação do modo. */
  it("teaches the global hotkey of the armed mode", () => {
    expect(armedHotkey("video", hotkeys)).toBe("Ctrl+Shift+6");
    expect(armedHotkey("recording", hotkeys)).toBe("Ctrl+Shift+5");
  });

  it("does not report a second start request as a failure", () => {
    expect(
      isDuplicateStart({ code: "recording_not_armed", message: "", recoverable: true }),
    ).toBe(true);
    expect(
      isDuplicateStart({ code: "capture_unavailable", message: "", recoverable: true }),
    ).toBe(false);
  });
});

/** Texto que o leitor de tela e o operador recebem do status do painel. */
function statusText(view: ReturnType<typeof armedPanelView>): string {
  return `${view.status.text}${view.status.hotkey ?? ""}${view.status.after}`;
}

describe("armed panel states", () => {
  // AC-video-recording-24: modo, tamanho, Iniciar, Cancelar e atalho, em texto.
  it("says in words which mode is ready, its size and the hotkey that starts it", () => {
    const view = armedPanelView({ armed, hotkeys, starting: false, failure: null });

    expect(view.title).toBe("Vídeo pronto para gravar");
    expect(view.size).toBe("1280 × 720 px");
    expect(view.status.hotkey).toBe("Ctrl+Shift+6");
    expect(statusText(view)).toBe("Prepare a tela · Ctrl+Shift+6 ou Iniciar começa · Esc cancela");
    expect(view.startLabel).toBe("Iniciar");
    expect(view.startDisabled).toBe(false);
    expect(view.cancelDisabled).toBe(false);
    expect(view.tone).toBe("neutral");
  });

  it("teaches the sequence hotkey when Gravar 30 s is armed", () => {
    const view = armedPanelView({
      armed: { ...armed, mode: "recording" },
      hotkeys,
      starting: false,
      failure: null,
    });

    expect(view.title).toBe("Sequência pronta para gravar");
    expect(view.status.hotkey).toBe("Ctrl+Shift+5");
  });

  // AC-video-recording-25: ação em andamento visível e sem repetição.
  it("shows the start in progress and blocks a second start or a cancel", () => {
    const view = armedPanelView({ armed, hotkeys, starting: true, failure: null });

    expect(view.startLabel).toBe("Iniciando…");
    expect(view.startDisabled).toBe(true);
    expect(view.cancelDisabled).toBe(true);
    expect(statusText(view)).toBe("Iniciando… preparando o encoder de vídeo.");
  });

  // AC-video-recording-25 / BR-video-recording-20: motivo visível, sem sucesso
  // anunciado, com Iniciar e Cancelar de volta.
  it("keeps the region armed with the failure reason and both actions available", () => {
    const reason = "Esta máquina não oferece o encoder de vídeo H.264.";
    const view = armedPanelView({ armed, hotkeys, starting: false, failure: reason });

    expect(view.tone).toBe("error");
    expect(statusText(view)).toBe(reason);
    expect(view.title).toBe("Vídeo pronto para gravar");
    expect(view.startLabel).toBe("Iniciar");
    expect(view.startDisabled).toBe(false);
    expect(view.cancelDisabled).toBe(false);
    expect(statusText(view)).not.toMatch(/gravando|iniciad[ao]/i);
  });

  it("offers no start before a region is armed", () => {
    const view = armedPanelView({ armed: null, hotkeys, starting: false, failure: null });

    expect(view.startDisabled).toBe(true);
    expect(view.size).toBe("");
  });

  // AC-video-recording-24: nomes acessíveis dos controles e da região do painel.
  it("gives the panel and its controls accessible names", () => {
    const markup = armedHudMarkup();

    expect(markup).toContain('aria-label="Gravação pronta para iniciar"');
    expect(markup).toMatch(/<button[^>]*data-action="start"[^>]*>Iniciar<\/button>/);
    expect(markup).toMatch(/<button[^>]*data-action="cancel"[^>]*>Cancelar<\/button>/);
    expect(markup).toMatch(/data-role="status" aria-live="polite"/);
  });
});
