import { describe, expect, it } from "vitest";

import {
  deselectAllFrames,
  formatSelectedPathPreview,
  orderedSelectedFrameIds,
  reviewPreviewDeck,
  selectAllAvailableFrames,
  selectionSummary,
  toggleFrameSelection,
} from "./review";
import { stepViewer } from "./viewer";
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

describe("visualizador da revisão", () => {
  const frames = [frame(3), frame(1), frame(2)];

  it("navega em ordem cronológica, não na ordem em que os previews chegaram", () => {
    const loaded = new Set(["frame-3", "frame-1", "frame-2"]);
    expect(reviewPreviewDeck(frames, loaded).map((entry) => entry.id))
      .toEqual(["frame-1", "frame-2", "frame-3"]);
  });

  it("deixa de fora o frame sem preview decodificado", () => {
    // Sem imagem em memória, avançar até ele mostraria um quadro vazio.
    const loaded = new Set(["frame-1", "frame-3"]);
    expect(reviewPreviewDeck(frames, loaded).map((entry) => entry.id))
      .toEqual(["frame-1", "frame-3"]);
  });

  it("para nas pontas do baralho de frames", () => {
    const deck = reviewPreviewDeck(frames, new Set(["frame-1", "frame-2", "frame-3"]));
    expect(stepViewer(0, -1, deck.length)).toBe(0);
    expect(stepViewer(deck.length - 1, 1, deck.length)).toBe(deck.length - 1);
    expect(stepViewer(0, 1, deck.length)).toBe(1);
  });

  it("não navega quando nenhum preview carregou", () => {
    expect(reviewPreviewDeck(frames, new Set())).toEqual([]);
    expect(stepViewer(0, 1, 0)).toBe(0);
  });
});

describe("resumo da seleção", () => {
  it("descreve a seleção vazia sem prometer paths", () => {
    const summary = selectionSummary([]);
    expect(summary.hasSelection).toBe(false);
    expect(summary.countLabel).toBe("0 selecionados");
    expect(summary.outputHeading).toBe("0 frames");
    expect(summary.pathPreview).toBe("Selecione ao menos um frame.");
  });

  it("concorda no singular", () => {
    const summary = selectionSummary([frame(1)]);
    expect(summary.countLabel).toBe("1 selecionado");
    expect(summary.copyLabel).toBe("Copiar 1 path");
    expect(summary.outputHeading).toBe("1 frame");
    expect(summary.pathPreview).toBe('"C:\\captures\\frame-1.png"');
  });

  it("conta e lista os paths na ordem recebida", () => {
    const summary = selectionSummary([frame(1), frame(2)]);
    expect(summary.hasSelection).toBe(true);
    expect(summary.countLabel).toBe("2 selecionados");
    expect(summary.copyLabel).toBe("Copiar 2 paths");
    expect(summary.pathPreview).toBe(
      '"C:\\captures\\frame-1.png", "C:\\captures\\frame-2.png"',
    );
  });
});
