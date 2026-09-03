/**
 * Estado visual que um repaint por `innerHTML` destrói: onde a lista estava
 * rolada e qual controle tinha o foco. As telas desta app repintam a árvore
 * inteira a cada mudança de estado; sem reancorar, marcar um checkbox no fim de
 * uma sequência longa joga a rolagem de volta ao topo.
 *
 * As funções puras aqui são o contrato testável; a leitura e escrita no DOM
 * fica na tela que repinta, onde os nós existem.
 */

/** Rolagem por chave estável (`data-scroll-key`) e o foco vigente. */
export interface RepaintAnchor {
  readonly scroll: ReadonlyMap<string, number>;
  readonly focusKey: string | null;
}

const KEY_SEPARATOR = "\u0000";

/**
 * Identidade de um controle que sobrevive ao repaint. O nó some, mas a dupla
 * ação + frame reaparece igual no HTML novo.
 */
export function repaintFocusKey(
  action: string | undefined,
  frameId: string | undefined,
): string | null {
  if (action === undefined || action === "") {
    return null;
  }
  return `${action}${KEY_SEPARATOR}${frameId ?? ""}`;
}

/**
 * Posição a reaplicar depois do repaint. Conteúdo mais curto (frames removidos)
 * não pode virar uma rolagem impossível, e valor inválido volta ao topo.
 */
export function restoredScrollTop(saved: number, maxScrollTop: number): number {
  if (!Number.isFinite(saved) || saved <= 0) {
    return 0;
  }
  if (!Number.isFinite(maxScrollTop) || maxScrollTop <= 0) {
    return 0;
  }
  return Math.min(saved, maxScrollTop);
}
