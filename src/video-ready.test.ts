import { describe, expect, it } from "vitest";

import type { VideoResult } from "./models";
import {
  videoDurationLabel,
  videoHasFile,
  videoPathPreview,
  videoSizeLabel,
  videoStatusCopy,
} from "./video-ready";

function result(overrides: Partial<VideoResult> = {}): VideoResult {
  return {
    sessionId: "session-1",
    asset: {
      id: "asset-1",
      path: String.raw`C:\Users\dev\AppData\Local\aioson\captures\capture-20260902-143001-1.mp4`,
      width: 1_280,
      height: 720,
      durationMs: 62_400,
      sizeBytes: 1_468_006,
      kept: false,
      createdAtMs: 1_700_000_000_000,
      expiresAtMs: 1_700_086_400_000,
    },
    status: "ready",
    failure: null,
    ...overrides,
  };
}

describe("resumo do vídeo pronto", () => {
  // AC-video-recording-18: duração e tamanho aparecem ao parar.
  it("mostra segundos com decimal em gravações curtas e relógio nas longas", () => {
    expect(videoDurationLabel(2_400)).toBe("2.4 s");
    expect(videoDurationLabel(59_900)).toBe("59.9 s");
    expect(videoDurationLabel(62_400)).toBe("1:02");
    expect(videoDurationLabel(600_000)).toBe("10:00");
  });

  it("nunca mostra duração negativa quando o relatório vem vazio", () => {
    expect(videoDurationLabel(0)).toBe("0.0 s");
    expect(videoDurationLabel(-5)).toBe("0.0 s");
  });

  it("escolhe a unidade que ainda mostra um dígito significativo", () => {
    expect(videoSizeLabel(0)).toBe("0 B");
    expect(videoSizeLabel(900)).toBe("900 B");
    expect(videoSizeLabel(1_468_006)).toBe("1.4 MB");
    expect(videoSizeLabel(600 * 1_024 * 1_024)).toBe("600 MB");
    expect(videoSizeLabel(3 * 1_024 * 1_024 * 1_024)).toBe("3.0 GB");
  });
});

describe("path copiável", () => {
  // AC-video-recording-08: o mesmo formato entre aspas dos PNGs, colável no
  // terminal sem edição.
  it("envolve o path absoluto em aspas, como a cópia dos PNGs", () => {
    const path = String.raw`C:\Users\dev\captures\capture-20260902-143001-1.mp4`;
    expect(videoPathPreview(path)).toBe(`"${path}"`);
  });
});

describe("estado da gravação", () => {
  it("confirma o destino quando o vídeo saiu inteiro", () => {
    expect(videoStatusCopy(result())).toContain("WhatsApp");
    expect(videoHasFile(result())).toBe(true);
  });

  // RULE-video-recording-04: interromper entrega o gravado junto com o motivo.
  it("mostra o motivo da interrupção sem esconder que o vídeo existe", () => {
    const interrupted = result({
      status: "partial",
      failure: {
        code: "target_lost",
        message: "O monitor selecionado foi desconectado.",
        recoverable: true,
      },
    });
    expect(videoStatusCopy(interrupted)).toBe("O monitor selecionado foi desconectado.");
    expect(videoHasFile(interrupted)).toBe(true);
  });

  it("não oferece copiar nem abrir pasta quando nenhum arquivo ficou", () => {
    const empty = result({
      status: "empty",
      failure: {
        code: "zero_frames",
        message: "A gravação terminou antes de registrar qualquer imagem.",
        recoverable: true,
      },
      asset: { ...result().asset, sizeBytes: 0, durationMs: 0 },
    });
    expect(videoHasFile(empty)).toBe(false);
    expect(videoStatusCopy(empty)).toBe("A gravação terminou antes de registrar qualquer imagem.");
  });

  it("tem texto próprio mesmo se o motivo vier ausente", () => {
    const partial = result({ status: "partial", failure: null });
    expect(videoStatusCopy(partial)).toContain("preservado");
  });
});
