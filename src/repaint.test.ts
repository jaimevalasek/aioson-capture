import { describe, expect, it } from "vitest";

import { repaintFocusKey, restoredScrollTop } from "./repaint";

describe("âncora de repaint", () => {
  it("dá a mesma chave ao controle que reaparece depois do repaint", () => {
    expect(repaintFocusKey("toggle-frame", "frame-7")).toBe(
      repaintFocusKey("toggle-frame", "frame-7"),
    );
  });

  it("não confunde controles de frames diferentes nem ações diferentes", () => {
    expect(repaintFocusKey("toggle-frame", "frame-7")).not.toBe(
      repaintFocusKey("toggle-frame", "frame-8"),
    );
    expect(repaintFocusKey("toggle-frame", "frame-7")).not.toBe(
      repaintFocusKey("toggle-remove", "frame-7"),
    );
    // Sem separador explícito, "toggle" + "frame-7" colidiria com
    // "toggle-frame" + "7".
    expect(repaintFocusKey("toggle", "frame-7")).not.toBe(
      repaintFocusKey("toggle-frame", "7"),
    );
  });

  it("ignora um elemento sem ação: não há o que reancorar", () => {
    expect(repaintFocusKey(undefined, "frame-7")).toBeNull();
    expect(repaintFocusKey("", undefined)).toBeNull();
  });

  it("aceita ação sem frame, como os botões de seleção em lote", () => {
    expect(repaintFocusKey("select-all", undefined)).toBe(
      repaintFocusKey("select-all", ""),
    );
  });

  it("mantém a rolagem quando o conteúdo continua alto o bastante", () => {
    expect(restoredScrollTop(420, 900)).toBe(420);
  });

  it("limita a rolagem ao novo conteúdo depois de remover frames", () => {
    expect(restoredScrollTop(900, 120)).toBe(120);
  });

  it("volta ao topo quando não há mais o que rolar ou o valor não serve", () => {
    expect(restoredScrollTop(420, 0)).toBe(0);
    expect(restoredScrollTop(-10, 900)).toBe(0);
    expect(restoredScrollTop(Number.NaN, 900)).toBe(0);
    expect(restoredScrollTop(420, Number.NaN)).toBe(0);
  });
});
