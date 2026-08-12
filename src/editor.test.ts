import { describe, expect, it } from "vitest";

import {
  DEFAULT_SHAPE_STYLE,
  DEFAULT_TEXT_STYLE,
  EDITOR_TOOLS,
  EditRevisionState,
  MAX_TEXT_SCALE,
  MIN_TEXT_SCALE,
  annotationAtPoint,
  annotationHitTest,
  annotationIsMeaningful,
  appendPenPoint,
  boundsContainPoint,
  buildDragAnnotation,
  clampTextScale,
  cropRectFromBox,
  moveKeyboardPoint,
  nextMarkerNumber,
  normalizeBox,
  settingsMenuMarkup,
  shouldHandleCopyShortcut,
  textAnnotationBounds,
  textFontSize,
  translateAnnotation,
  type Annotation,
  type TextAnnotation,
} from "./editor";

describe("essential editor contract", () => {
  it("exposes exactly the approved tools", () => {
    expect(EDITOR_TOOLS).toEqual([
      "move",
      "redact",
      "arrow",
      "line",
      "rectangle",
      "ellipse",
      "pen",
      "highlight",
      "text",
      "marker",
      "crop",
    ]);
  });

  it("normalizes reverse drags and clamps them to the image", () => {
    expect(normalizeBox({ x: 1.2, y: 0.8 }, { x: -0.1, y: 0.2 })).toEqual({
      x: 0,
      y: 0.2,
      width: 1,
      height: 0.6000000000000001,
    });
  });

  it("numbers markers after the highest current marker", () => {
    const annotations: Annotation[] = [
      { kind: "marker", at: { x: 0, y: 0 }, number: 2 },
      { kind: "rectangle", box: { x: 0, y: 0, width: 1, height: 1 } },
      { kind: "marker", at: { x: 1, y: 1 }, number: 5 },
    ];
    expect(nextMarkerNumber(annotations)).toBe(6);
  });

  it("moves and clamps the accessible canvas cursor with arrow keys", () => {
    expect(moveKeyboardPoint({ x: 0.5, y: 0.5 }, "ArrowRight")).toEqual({ x: 0.52, y: 0.5 });
    expect(moveKeyboardPoint({ x: 0.95, y: 0.1 }, "ArrowRight", true)).toEqual({ x: 1, y: 0.1 });
    expect(moveKeyboardPoint({ x: 0, y: 0 }, "ArrowUp")).toEqual({ x: 0, y: 0 });
  });

  it("keeps Ctrl+C native inside textual controls", () => {
    expect(shouldHandleCopyShortcut("c", true, "CANVAS", false)).toBe(true);
    expect(shouldHandleCopyShortcut("C", true, "BUTTON", false)).toBe(true);
    expect(shouldHandleCopyShortcut("c", true, "INPUT", false)).toBe(false);
    expect(shouldHandleCopyShortcut("c", true, "DIV", true)).toBe(false);
    expect(shouldHandleCopyShortcut("c", false, "CANVAS", false)).toBe(false);
  });

  it("stays dirty until the latest revision is persisted", () => {
    const state = new EditRevisionState();
    const first = state.markDirty();
    const second = state.markDirty();
    state.markSaved(first);
    expect(state.dirty).toBe(true);
    state.markSaved(second);
    expect(state.dirty).toBe(false);
  });

  it("exposes a persistent settings menu with hotkeys, storage and account entries", () => {
    const markup = settingsMenuMarkup();
    expect(markup).toContain('data-role="settings-menu"');
    expect(markup).toContain('data-action="open-hotkeys"');
    expect(markup).toContain('data-action="open-storage"');
    expect(markup).toContain('data-action="open-account"');
    expect(markup).toContain("Conta AIOSON");
  });
});

describe("texto anotado", () => {
  function text(overrides: Partial<TextAnnotation> = {}): TextAnnotation {
    return {
      kind: "text",
      at: { x: 0.5, y: 0.5 },
      value: "Observação",
      style: { ...DEFAULT_TEXT_STYLE },
      ...overrides,
    };
  }

  /** Cada caractere vale meia altura de fonte: previsível, sem canvas. */
  const measure = (value: string, fontSize: number): number => value.length * (fontSize / 2);

  it("acompanha a resolução da captura antes do multiplicador", () => {
    const style = { ...DEFAULT_TEXT_STYLE };
    // 700 px é a referência: abaixo dela a fonte não encolhe, acima ela cresce.
    expect(textFontSize(style, 700, 700)).toBe(20);
    expect(textFontSize(style, 400, 300)).toBe(20);
    expect(textFontSize(style, 2_800, 2_800)).toBe(80);
  });

  it("aplica o multiplicador escolhido", () => {
    expect(textFontSize({ ...DEFAULT_TEXT_STYLE, scale: 2 }, 700, 700)).toBe(40);
    expect(textFontSize({ ...DEFAULT_TEXT_STYLE, scale: 0.5 }, 700, 700)).toBe(10);
  });

  it("mantém o tamanho dentro dos limites e nos passos", () => {
    expect(clampTextScale(0.1)).toBe(MIN_TEXT_SCALE);
    expect(clampTextScale(99)).toBe(MAX_TEXT_SCALE);
    expect(clampTextScale(1.3)).toBe(1.25);
    // Um valor corrompido não pode zerar a fonte e sumir com a anotação.
    expect(clampTextScale(Number.NaN)).toBe(DEFAULT_TEXT_STYLE.scale);
  });

  it("mede a caixa a partir da linha de base, como o desenho faz", () => {
    const bounds = textAnnotationBounds(text(), 700, 700, measure);
    // fonte 20, padding 6, 10 caracteres → largura 100 + 12
    expect(bounds).toEqual({ x: 344, y: 324, width: 112, height: 32 });
  });

  it("acerta o clique dentro da caixa e recusa fora dela", () => {
    const bounds = textAnnotationBounds(text(), 700, 700, measure);
    expect(boundsContainPoint(bounds, 350, 330)).toBe(true);
    expect(boundsContainPoint(bounds, 344, 324)).toBe(true);
    expect(boundsContainPoint(bounds, 456, 356)).toBe(true);
    expect(boundsContainPoint(bounds, 343, 330)).toBe(false);
    expect(boundsContainPoint(bounds, 350, 357)).toBe(false);
  });

  it("cresce a área de acerto junto com o tamanho da fonte", () => {
    const small = textAnnotationBounds(text(), 700, 700, measure);
    const large = textAnnotationBounds(
      text({ style: { ...DEFAULT_TEXT_STYLE, scale: 2 } }),
      700,
      700,
      measure,
    );
    expect(large.width).toBeGreaterThan(small.width);
    expect(large.height).toBeGreaterThan(small.height);
  });

  it("aceita fundo nulo como estilo válido", () => {
    const transparent = text({ style: { ...DEFAULT_TEXT_STYLE, background: null } });
    expect(transparent.style.background).toBeNull();
    // Sem fundo a caixa não muda: o contorno do texto ocupa o mesmo espaço.
    expect(textAnnotationBounds(transparent, 700, 700, measure))
      .toEqual(textAnnotationBounds(text(), 700, 700, measure));
  });
});

describe("formas com estilo", () => {
  const style = { color: "#e7b95c", stroke: 1.7 };

  it("constrói a anotação de arraste da ferramenta ativa com o estilo escolhido", () => {
    expect(buildDragAnnotation("ellipse", { x: 0.1, y: 0.1 }, { x: 0.4, y: 0.3 }, style)).toEqual({
      kind: "ellipse",
      box: { x: 0.1, y: 0.1, width: 0.30000000000000004, height: 0.19999999999999998 },
      style,
    });
    expect(buildDragAnnotation("line", { x: 0, y: 0 }, { x: 0.5, y: 0.5 }, style)).toEqual({
      kind: "line",
      start: { x: 0, y: 0 },
      end: { x: 0.5, y: 0.5 },
      style,
    });
  });

  it("redact continua sem estilo: a tarja é sempre preta e opaca", () => {
    expect(buildDragAnnotation("redact", { x: 0, y: 0 }, { x: 0.2, y: 0.2 }, style)).toEqual({
      kind: "redact",
      box: { x: 0, y: 0, width: 0.2, height: 0.2 },
    });
  });

  it("clique, caneta e recorte não geram anotação de arraste", () => {
    expect(buildDragAnnotation("text", { x: 0, y: 0 }, { x: 1, y: 1 }, style)).toBeNull();
    expect(buildDragAnnotation("marker", { x: 0, y: 0 }, { x: 1, y: 1 }, style)).toBeNull();
    expect(buildDragAnnotation("pen", { x: 0, y: 0 }, { x: 1, y: 1 }, style)).toBeNull();
    expect(buildDragAnnotation("crop", { x: 0, y: 0 }, { x: 1, y: 1 }, style)).toBeNull();
  });

  it("descarta cliques acidentais em todas as formas", () => {
    const tiny = { x: 0.5, y: 0.5 };
    const nearby = { x: 0.501, y: 0.5 };
    for (const tool of ["arrow", "line", "rectangle", "ellipse", "highlight"] as const) {
      const annotation = buildDragAnnotation(tool, tiny, nearby, style);
      expect(annotation).not.toBeNull();
      if (annotation !== null) expect(annotationIsMeaningful(annotation)).toBe(false);
    }
    expect(annotationIsMeaningful({ kind: "pen", points: [tiny], style })).toBe(false);
    expect(annotationIsMeaningful({
      kind: "pen",
      points: [{ x: 0.1, y: 0.1 }, { x: 0.3, y: 0.3 }],
      style,
    })).toBe(true);
  });
});

describe("traço da caneta", () => {
  it("ignora pontos que não andaram o passo mínimo", () => {
    const points = [{ x: 0.5, y: 0.5 }];
    expect(appendPenPoint(points, { x: 0.5001, y: 0.5 })).toBe(false);
    expect(points).toHaveLength(1);
    expect(appendPenPoint(points, { x: 0.51, y: 0.5 })).toBe(true);
    expect(points).toHaveLength(2);
  });

  it("prende os pontos dentro da imagem", () => {
    const points: Array<{ x: number; y: number }> = [];
    appendPenPoint(points, { x: -0.2, y: 1.4 });
    expect(points[0]).toEqual({ x: 0, y: 1 });
  });
});

describe("recorte", () => {
  it("converte o marquee normalizado em pixels inteiros contidos no canvas", () => {
    expect(cropRectFromBox({ x: 0.25, y: 0.25, width: 0.5, height: 0.5 }, 800, 600)).toEqual({
      x: 200,
      y: 150,
      width: 400,
      height: 300,
    });
  });

  it("recusa uma área menor que o mínimo editável", () => {
    expect(cropRectFromBox({ x: 0.5, y: 0.5, width: 0.005, height: 0.5 }, 800, 600)).toBeNull();
    expect(cropRectFromBox({ x: 0, y: 0, width: 0, height: 0 }, 800, 600)).toBeNull();
  });

  it("nunca deixa o retângulo escapar do canvas", () => {
    const rect = cropRectFromBox({ x: 0.9, y: 0.9, width: 0.4, height: 0.4 }, 1000, 1000);
    expect(rect).toEqual({ x: 900, y: 900, width: 100, height: 100 });
  });

  it("o estilo padrão das formas preserva a cor histórica", () => {
    expect(DEFAULT_SHAPE_STYLE).toEqual({ color: "#ff655f", stroke: 1 });
  });
});

describe("ferramenta mover", () => {
  const measure = (value: string, fontSize: number): number => value.length * (fontSize / 2);

  it("acerta a seta pela proximidade do traço e erra longe dele", () => {
    const arrow: Annotation = {
      kind: "arrow",
      start: { x: 0.1, y: 0.1 },
      end: { x: 0.5, y: 0.5 },
    };
    // Diagonal de (70,70) a (350,350): o ponto (200,210) fica a ~7 px do traço.
    expect(annotationHitTest(arrow, 200, 210, 700, 700, measure)).toBe(true);
    expect(annotationHitTest(arrow, 200, 400, 700, 700, measure)).toBe(false);
  });

  it("retângulo pega pela borda e deixa o interior livre", () => {
    const rectangle: Annotation = {
      kind: "rectangle",
      box: { x: 0.2, y: 0.2, width: 0.4, height: 0.4 },
    };
    // Borda esquerda em x=140; o centro (280, 280) não pertence à moldura.
    expect(annotationHitTest(rectangle, 141, 280, 700, 700, measure)).toBe(true);
    expect(annotationHitTest(rectangle, 280, 280, 700, 700, measure)).toBe(false);
  });

  it("redact e marca-texto pegam pelo interior preenchido", () => {
    const redact: Annotation = { kind: "redact", box: { x: 0.2, y: 0.2, width: 0.4, height: 0.4 } };
    expect(annotationHitTest(redact, 280, 280, 700, 700, measure)).toBe(true);
  });

  it("escolhe o objeto mais recente quando dois se sobrepõem", () => {
    const annotations: Annotation[] = [
      { kind: "redact", box: { x: 0.1, y: 0.1, width: 0.5, height: 0.5 } },
      { kind: "marker", at: { x: 0.3, y: 0.3 }, number: 1 },
    ];
    expect(annotationAtPoint(annotations, 210, 210, 700, 700, measure)).toBe(1);
    expect(annotationAtPoint(annotations, 100, 100, 700, 700, measure)).toBe(0);
    expect(annotationAtPoint(annotations, 690, 690, 700, 700, measure)).toBeNull();
  });

  it("move o objeto inteiro e prende o delta na borda da imagem", () => {
    const line: Annotation = {
      kind: "line",
      start: { x: 0.8, y: 0.5 },
      end: { x: 0.95, y: 0.5 },
    };
    translateAnnotation(line, 0.2, 0.1);
    // O delta X é preso em 0.05 para o ponto mais à direita não passar de 1.
    expect(line.start.x).toBeCloseTo(0.85);
    expect(line.end.x).toBeCloseTo(1);
    expect(line.start.y).toBeCloseTo(0.6);

    const pen: Annotation = {
      kind: "pen",
      points: [{ x: 0.1, y: 0.2 }, { x: 0.3, y: 0.4 }],
    };
    translateAnnotation(pen, -0.5, 0);
    // Preso em -0.1: o primeiro ponto encosta na borda esquerda.
    expect(pen.points[0]).toEqual({ x: 0, y: 0.2 });
    expect(pen.points[1]?.x).toBeCloseTo(0.2);
  });
});
