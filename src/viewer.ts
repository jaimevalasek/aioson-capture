import type { CatalogItem } from "./models";

/**
 * Visualizador do histórico. Antes, abrir uma captura significava sair da tela
 * de gravações para o editor e voltar — um item por vez. O baralho abaixo põe
 * todos os frames disponíveis da lista atual em sequência, para avançar e
 * retroceder sem fechar nada.
 */

export interface ViewerSlide {
  itemId: string;
  frameId: string;
  /** Título do item; um mesmo item pode ocupar vários slides. */
  title: string;
  /** Posição do frame dentro da sequência, já formatada. */
  frameLabel: string;
  width: number;
  height: number;
  path: string;
  edited: boolean;
}

/**
 * Um slide por frame desenhável do item, em ordem cronológica. O baralho é de um
 * item só: avançar percorre a sequência que foi aberta e para nela, sem
 * atravessar para outras capturas do histórico.
 *
 * Frames ausentes ou removidos ficam de fora — o visualizador só oferece o que
 * consegue de fato desenhar.
 */
export function buildViewerDeck(item: CatalogItem): ViewerSlide[] {
  // Vídeo fica fora do visualizador embutido: ele desenha `<img>`, e um `.mp4`
  // ali seria imagem quebrada. O destino do vídeo é o player do sistema
  // (RULE-video-recording-13).
  if (item.kind === "video") {
    return [];
  }
  return [...item.frames]
    .sort((left, right) => left.index - right.index)
    .filter((frame) => !frame.missing && !frame.removed)
    .map((frame) => ({
      itemId: item.id,
      frameId: frame.id,
      title: item.title,
      // A posição ("3 de 12") já vem da legenda; aqui basta identificar o frame.
      frameLabel: item.kind === "sequence"
        ? `Frame ${String(frame.index).padStart(2, "0")}`
        : "Screenshot",
      width: frame.asset.width,
      height: frame.asset.height,
      path: frame.asset.path,
      edited: frame.edited,
    }));
}

/**
 * Navegação sem volta circular: na ponta o botão simplesmente não anda. Dar a
 * volta faria o usuário perder a noção de onde está numa lista longa, e os
 * botões ficam desabilitados nas pontas justamente para mostrar o limite.
 */
export function stepViewer(current: number, delta: number, total: number): number {
  if (total <= 0) {
    return 0;
  }
  return Math.max(0, Math.min(total - 1, current + delta));
}

export interface ViewerCaption {
  position: string;
  detail: string;
}

export function viewerCaption(deck: readonly ViewerSlide[], index: number): ViewerCaption {
  const slide = deck[index];
  if (slide === undefined) {
    return { position: "0 de 0", detail: "Nenhuma captura disponível para visualizar." };
  }
  const parts = [
    slide.frameLabel,
    `${slide.width} × ${slide.height}`,
  ];
  if (slide.edited) {
    parts.push("editado");
  }
  return {
    position: `${index + 1} de ${deck.length}`,
    detail: `${slide.title} · ${parts.join(" · ")}`,
  };
}
