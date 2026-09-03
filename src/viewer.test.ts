import { describe, expect, it } from "vitest";

import { buildViewerDeck, stepViewer, viewerCaption } from "./viewer";
import type { CatalogFrame, CatalogItem } from "./models";

function frame(id: string, index: number, overrides: Partial<CatalogFrame> = {}): CatalogFrame {
  return {
    id,
    index,
    offsetMs: 0,
    removed: false,
    edited: false,
    missing: false,
    asset: {
      id: `${id}-asset`,
      path: `C:\\captures\\${id}.png`,
      width: 800,
      height: 600,
      kept: false,
      createdAtMs: 1,
      expiresAtMs: null,
    },
    ...overrides,
  };
}

function item(id: string, kind: "screenshot" | "sequence", frames: CatalogFrame[]): CatalogItem {
  return {
    id,
    title: kind === "sequence" ? "Sequência de login" : "Screenshot",
    kind,
    createdAtMs: 1,
    trashedAtMs: null,
    pendingDelete: false,
    permanentPaths: [],
    frames,
  };
}

describe("baralho do visualizador", () => {
  const sequence = item("seq", "sequence", [frame("b", 1), frame("c", 2), frame("d", 3)]);

  it("percorre só os frames do item aberto, sem atravessar para outras capturas", () => {
    const deck = buildViewerDeck(sequence);
    expect(deck.map((slide) => slide.frameId)).toEqual(["b", "c", "d"]);
    expect(new Set(deck.map((slide) => slide.itemId))).toEqual(new Set(["seq"]));
  });

  it("ordena por índice, não pela ordem gravada no catálogo", () => {
    const shuffled = item("seq", "sequence", [frame("d", 3), frame("b", 1), frame("c", 2)]);
    expect(buildViewerDeck(shuffled).map((slide) => slide.frameId)).toEqual(["b", "c", "d"]);
  });

  it("deixa de fora o que não dá para desenhar", () => {
    const broken = item("seq", "sequence", [
      frame("b", 1),
      frame("c", 2, { removed: true }),
      frame("d", 3, { missing: true }),
    ]);
    expect(buildViewerDeck(broken).map((slide) => slide.frameId)).toEqual(["b"]);
  });

  it("distingue screenshot de frame numerado", () => {
    expect(buildViewerDeck(item("shot", "screenshot", [frame("a", 1)]))[0]?.frameLabel)
      .toBe("Screenshot");
    expect(buildViewerDeck(sequence)[1]?.frameLabel).toBe("Frame 02");
  });
});

describe("navegação do visualizador", () => {
  it("para nas pontas em vez de dar a volta", () => {
    expect(stepViewer(0, -1, 4)).toBe(0);
    expect(stepViewer(3, 1, 4)).toBe(3);
    expect(stepViewer(1, 1, 4)).toBe(2);
    expect(stepViewer(2, -1, 4)).toBe(1);
  });

  it("não sai do lugar com o baralho vazio", () => {
    expect(stepViewer(0, 1, 0)).toBe(0);
  });

  it("mostra a posição dentro do item e o que está na tela", () => {
    const deck = buildViewerDeck(item("seq", "sequence", [frame("b", 1), frame("c", 2, { edited: true })]));
    expect(viewerCaption(deck, 1)).toEqual({
      position: "2 de 2",
      detail: "Sequência de login · Frame 02 · 800 × 600 · editado",
    });
  });

  it("não inventa legenda para um índice que não existe", () => {
    expect(viewerCaption([], 0).position).toBe("0 de 0");
  });
});

/** RULE-video-recording-13: vídeo nunca entra no visualizador de imagens. */
it("never builds a deck for a video item", () => {
  const video: CatalogItem = {
    id: "clip",
    title: "Vídeo · 1:12",
    kind: "video",
    createdAtMs: 3,
    trashedAtMs: null,
    pendingDelete: false,
    permanentPaths: [],
    frames: [{
      id: "clip-frame", index: 1, offsetMs: 0, removed: false, edited: false, missing: false,
      asset: {
        id: "clip-asset", path: "C:\captures\clip.mp4", width: 1280, height: 720,
        kept: false, createdAtMs: 3, expiresAtMs: null,
      },
    }],
  };
  expect(buildViewerDeck(video)).toEqual([]);
});
