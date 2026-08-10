import { describe, expect, it } from "vitest";

import {
  DEFAULT_TEXT_STYLE,
  EDITOR_TOOLS,
  EditRevisionState,
  MAX_TEXT_SCALE,
  MIN_TEXT_SCALE,
  boundsContainPoint,
  clampTextScale,
  moveKeyboardPoint,
  nextMarkerNumber,
  normalizeBox,
  settingsMenuMarkup,
  shouldHandleCopyShortcut,
  textAnnotationBounds,
  textFontSize,
  type Annotation,
  type TextAnnotation,
} from "./editor";

describe("essential editor contract", () => {
  it("exposes exactly the approved tools", () => {
    expect(EDITOR_TOOLS).toEqual(["redact", "arrow", "rectangle", "text", "marker"]);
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
