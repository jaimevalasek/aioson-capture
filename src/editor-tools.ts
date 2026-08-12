// Modelo, geometria e desenho das anotações do editor. O que é puro — e
// testável sem DOM — mora aqui; o editor.ts fica com a orquestração da UI.

export const EDITOR_TOOLS = [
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
] as const;
export type EditorTool = (typeof EDITOR_TOOLS)[number];

/** Ferramentas que compartilham cor e espessura configuráveis. */
export const SHAPE_TOOLS: ReadonlyArray<EditorTool> = [
  "arrow",
  "line",
  "rectangle",
  "ellipse",
  "pen",
  "highlight",
];

export function isShapeTool(tool: EditorTool): boolean {
  return SHAPE_TOOLS.includes(tool);
}

export interface NormalizedPoint {
  x: number;
  y: number;
}

export interface NormalizedBox extends NormalizedPoint {
  width: number;
  height: number;
}

export interface TextStyle {
  color: string;
  /** `null` desenha o texto direto sobre a captura, sem tarja atrás. */
  background: string | null;
  /** Multiplicador sobre o tamanho base, que já acompanha a resolução da captura. */
  scale: number;
}

export interface ShapeStyle {
  color: string;
  /** Multiplicador sobre a espessura base: 0.6 fina, 1 média, 1.7 grossa. */
  stroke: number;
}

export type Annotation =
  | { kind: "redact"; box: NormalizedBox }
  | { kind: "rectangle"; box: NormalizedBox; style?: ShapeStyle }
  | { kind: "ellipse"; box: NormalizedBox; style?: ShapeStyle }
  | { kind: "highlight"; box: NormalizedBox; style?: ShapeStyle }
  | { kind: "arrow"; start: NormalizedPoint; end: NormalizedPoint; style?: ShapeStyle }
  | { kind: "line"; start: NormalizedPoint; end: NormalizedPoint; style?: ShapeStyle }
  | { kind: "pen"; points: NormalizedPoint[]; style?: ShapeStyle }
  | { kind: "text"; at: NormalizedPoint; value: string; style: TextStyle }
  | { kind: "marker"; at: NormalizedPoint; number: number };

export type TextAnnotation = Extract<Annotation, { kind: "text" }>;

export const TEXT_COLORS: ReadonlyArray<{ value: string; label: string }> = [
  { value: "#ffffff", label: "Branco" },
  { value: "#ff655f", label: "Vermelho" },
  { value: "#a6ef70", label: "Verde" },
  { value: "#e7b95c", label: "Âmbar" },
  { value: "#050708", label: "Preto" },
];

export const TEXT_BACKGROUNDS: ReadonlyArray<{ value: string | null; label: string }> = [
  { value: "rgba(5, 7, 8, 0.88)", label: "Escuro" },
  { value: "rgba(255, 255, 255, 0.92)", label: "Claro" },
  { value: null, label: "Sem fundo" },
];

export const DEFAULT_TEXT_STYLE: TextStyle = {
  color: "#ffffff",
  background: "rgba(5, 7, 8, 0.88)",
  scale: 1,
};

/** Mesma paleta do texto, com o vermelho — cor histórica das formas — primeiro. */
export const SHAPE_COLORS: ReadonlyArray<{ value: string; label: string }> = [
  { value: "#ff655f", label: "Vermelho" },
  { value: "#e7b95c", label: "Âmbar" },
  { value: "#a6ef70", label: "Verde" },
  { value: "#ffffff", label: "Branco" },
  { value: "#050708", label: "Preto" },
];

export const STROKE_OPTIONS: ReadonlyArray<{ value: number; label: string }> = [
  { value: 0.6, label: "Fina" },
  { value: 1, label: "Média" },
  { value: 1.7, label: "Grossa" },
];

export const DEFAULT_SHAPE_STYLE: ShapeStyle = { color: "#ff655f", stroke: 1 };

export const REDACT_COLOR = "#050708";
const HIGHLIGHT_ALPHA = 0.38;

export const MIN_TEXT_SCALE = 0.5;
export const MAX_TEXT_SCALE = 4;
export const TEXT_SCALE_STEP = 0.25;

export function clampTextScale(scale: number): number {
  if (!Number.isFinite(scale)) return DEFAULT_TEXT_STYLE.scale;
  const stepped = Math.round(scale / TEXT_SCALE_STEP) * TEXT_SCALE_STEP;
  return Math.min(MAX_TEXT_SCALE, Math.max(MIN_TEXT_SCALE, Number(stepped.toFixed(2))));
}

/** Fonte única para medir e para desenhar; se divergirem, a caixa não bate no texto. */
export function textFont(fontSize: number): string {
  return `600 ${fontSize}px system-ui, sans-serif`;
}

/**
 * Tamanho em pixels do canvas. Acompanha a resolução da captura — um recorte de
 * 4K não pode receber a mesma fonte de um de 400 px — e só então aplica o
 * multiplicador escolhido pelo usuário.
 */
export function textFontSize(style: TextStyle, canvasWidth: number, canvasHeight: number): number {
  const resolution = Math.max(1, Math.min(canvasWidth, canvasHeight) / 700);
  return Math.max(10, Math.round(20 * resolution * clampTextScale(style.scale)));
}

export function textPadding(fontSize: number): number {
  return Math.max(5, Math.round(fontSize * 0.3));
}

export interface TextBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * Caixa desenhada do texto, em pixels do canvas. `measureWidth` é injetado porque
 * a largura real vem do contexto 2D: assim a geometria — que decide o acerto do
 * clique e o arrasto — fica verificável sem um canvas de verdade.
 *
 * A âncora `at` é a linha de base do texto, como no desenho: a caixa sobe a
 * altura da fonte a partir dela.
 */
export function textAnnotationBounds(
  annotation: TextAnnotation,
  canvasWidth: number,
  canvasHeight: number,
  measureWidth: (value: string, fontSize: number) => number,
): TextBounds {
  const fontSize = textFontSize(annotation.style, canvasWidth, canvasHeight);
  const padding = textPadding(fontSize);
  return {
    x: annotation.at.x * canvasWidth - padding,
    y: annotation.at.y * canvasHeight - fontSize - padding,
    width: measureWidth(annotation.value, fontSize) + padding * 2,
    height: fontSize + padding * 2,
  };
}

export function boundsContainPoint(bounds: TextBounds, x: number, y: number): boolean {
  return x >= bounds.x
    && x <= bounds.x + bounds.width
    && y >= bounds.y
    && y <= bounds.y + bounds.height;
}

export function clampPoint(point: NormalizedPoint): NormalizedPoint {
  return {
    x: Math.min(1, Math.max(0, point.x)),
    y: Math.min(1, Math.max(0, point.y)),
  };
}

export function moveKeyboardPoint(
  point: NormalizedPoint,
  key: string,
  coarse = false,
): NormalizedPoint {
  const step = coarse ? 0.1 : 0.02;
  const delta: Record<string, NormalizedPoint> = {
    ArrowLeft: { x: -step, y: 0 },
    ArrowRight: { x: step, y: 0 },
    ArrowUp: { x: 0, y: -step },
    ArrowDown: { x: 0, y: step },
  };
  const movement = delta[key];
  return movement === undefined
    ? clampPoint(point)
    : clampPoint({ x: point.x + movement.x, y: point.y + movement.y });
}

export function normalizeBox(start: NormalizedPoint, end: NormalizedPoint): NormalizedBox {
  const first = clampPoint(start);
  const last = clampPoint(end);
  return {
    x: Math.min(first.x, last.x),
    y: Math.min(first.y, last.y),
    width: Math.abs(last.x - first.x),
    height: Math.abs(last.y - first.y),
  };
}

export function nextMarkerNumber(annotations: readonly Annotation[]): number {
  return annotations.reduce(
    (highest, annotation) => annotation.kind === "marker"
      ? Math.max(highest, annotation.number)
      : highest,
    0,
  ) + 1;
}

/** Espaçamento mínimo entre pontos da caneta; segura o tamanho da revisão. */
export const PEN_MIN_STEP = 0.003;

/** Acrescenta o ponto se ele andou o suficiente; devolve se o traço mudou. */
export function appendPenPoint(
  points: NormalizedPoint[],
  point: NormalizedPoint,
  minStep = PEN_MIN_STEP,
): boolean {
  const next = clampPoint(point);
  const last = points[points.length - 1];
  if (last !== undefined && Math.hypot(next.x - last.x, next.y - last.y) < minStep) {
    return false;
  }
  points.push(next);
  return true;
}

export function penPathLength(points: readonly NormalizedPoint[]): number {
  let length = 0;
  for (let index = 1; index < points.length; index += 1) {
    const previous = points[index - 1];
    const current = points[index];
    if (previous !== undefined && current !== undefined) {
      length += Math.hypot(current.x - previous.x, current.y - previous.y);
    }
  }
  return length;
}

/**
 * Anotação de arraste da ferramenta ativa; `null` para as ferramentas de clique
 * (texto, marcador), para a caneta — que acumula pontos — e para o recorte, que
 * não é anotação.
 */
export function buildDragAnnotation(
  tool: EditorTool,
  start: NormalizedPoint,
  end: NormalizedPoint,
  style: ShapeStyle,
): Annotation | null {
  switch (tool) {
    case "redact":
      return { kind: "redact", box: normalizeBox(start, end) };
    case "rectangle":
    case "ellipse":
    case "highlight":
      return { kind: tool, box: normalizeBox(start, end), style: { ...style } };
    case "arrow":
    case "line":
      return { kind: tool, start: clampPoint(start), end: clampPoint(end), style: { ...style } };
    default:
      return null;
  }
}

export function annotationIsMeaningful(annotation: Annotation): boolean {
  if (annotation.kind === "arrow" || annotation.kind === "line") {
    return Math.hypot(annotation.end.x - annotation.start.x, annotation.end.y - annotation.start.y) >= 0.006;
  }
  if (
    annotation.kind === "redact"
    || annotation.kind === "rectangle"
    || annotation.kind === "ellipse"
    || annotation.kind === "highlight"
  ) {
    return annotation.box.width >= 0.004 && annotation.box.height >= 0.004;
  }
  if (annotation.kind === "pen") {
    return annotation.points.length >= 2 && penPathLength(annotation.points) >= 0.006;
  }
  return true;
}

export function shapeStrokeWidth(resolutionScale: number, stroke: number): number {
  return Math.max(2, 4 * resolutionScale * stroke);
}

export function drawAnnotation(context: CanvasRenderingContext2D, annotation: Annotation): void {
  const width = context.canvas.width;
  const height = context.canvas.height;
  const scale = Math.max(1, Math.min(width, height) / 700);
  const style = "style" in annotation && annotation.style !== undefined && annotation.kind !== "text"
    ? annotation.style
    : DEFAULT_SHAPE_STYLE;
  context.save();
  context.lineJoin = "round";
  context.lineCap = "round";
  context.strokeStyle = style.color;
  context.fillStyle = style.color;
  context.lineWidth = shapeStrokeWidth(scale, style.stroke);
  if (annotation.kind === "redact") {
    const box = annotation.box;
    context.fillStyle = REDACT_COLOR;
    context.fillRect(box.x * width, box.y * height, box.width * width, box.height * height);
  } else if (annotation.kind === "rectangle") {
    const box = annotation.box;
    context.strokeRect(box.x * width, box.y * height, box.width * width, box.height * height);
  } else if (annotation.kind === "ellipse") {
    const box = annotation.box;
    context.beginPath();
    context.ellipse(
      (box.x + box.width / 2) * width,
      (box.y + box.height / 2) * height,
      Math.max(1, (box.width / 2) * width),
      Math.max(1, (box.height / 2) * height),
      0,
      0,
      Math.PI * 2,
    );
    context.stroke();
  } else if (annotation.kind === "highlight") {
    // Multiply escurece como marca-texto de verdade: o conteúdo embaixo
    // continua legível em vez de ganhar uma película opaca.
    const box = annotation.box;
    context.globalAlpha = HIGHLIGHT_ALPHA;
    context.globalCompositeOperation = "multiply";
    context.fillRect(box.x * width, box.y * height, box.width * width, box.height * height);
  } else if (annotation.kind === "arrow" || annotation.kind === "line") {
    const startX = annotation.start.x * width;
    const startY = annotation.start.y * height;
    const endX = annotation.end.x * width;
    const endY = annotation.end.y * height;
    context.beginPath();
    context.moveTo(startX, startY);
    context.lineTo(endX, endY);
    context.stroke();
    if (annotation.kind === "arrow") {
      const angle = Math.atan2(endY - startY, endX - startX);
      const head = Math.max(12, 18 * scale * style.stroke);
      context.beginPath();
      context.moveTo(endX, endY);
      context.lineTo(endX - head * Math.cos(angle - Math.PI / 6), endY - head * Math.sin(angle - Math.PI / 6));
      context.lineTo(endX - head * Math.cos(angle + Math.PI / 6), endY - head * Math.sin(angle + Math.PI / 6));
      context.closePath();
      context.fill();
    }
  } else if (annotation.kind === "pen") {
    const first = annotation.points[0];
    if (first !== undefined) {
      context.beginPath();
      context.moveTo(first.x * width, first.y * height);
      for (const point of annotation.points.slice(1)) {
        context.lineTo(point.x * width, point.y * height);
      }
      context.stroke();
    }
  } else if (annotation.kind === "text") {
    const x = annotation.at.x * width;
    const y = annotation.at.y * height;
    const fontSize = textFontSize(annotation.style, width, height);
    const padding = textPadding(fontSize);
    context.font = textFont(fontSize);
    const metrics = context.measureText(annotation.value);
    if (annotation.style.background !== null) {
      context.fillStyle = annotation.style.background;
      context.fillRect(x - padding, y - fontSize - padding, metrics.width + padding * 2, fontSize + padding * 2);
    } else {
      // Sem tarja o texto pode cair sobre um fundo da mesma cor; um contorno
      // fino mantém a leitura sem cobrir a captura.
      context.strokeStyle = annotation.style.color === "#050708" ? "#ffffff" : "rgba(5, 7, 8, 0.85)";
      context.lineWidth = Math.max(2, fontSize / 8);
      context.strokeText(annotation.value, x, y);
    }
    context.fillStyle = annotation.style.color;
    context.fillText(annotation.value, x, y);
  } else {
    const x = annotation.at.x * width;
    const y = annotation.at.y * height;
    const radius = Math.max(13, 16 * scale);
    context.fillStyle = DEFAULT_SHAPE_STYLE.color;
    context.beginPath();
    context.arc(x, y, radius, 0, Math.PI * 2);
    context.fill();
    context.fillStyle = "#ffffff";
    context.font = `700 ${Math.round(radius * 1.05)}px system-ui, sans-serif`;
    context.textAlign = "center";
    context.textBaseline = "middle";
    context.fillText(String(annotation.number), x, y + 0.5);
  }
  context.restore();
}

/** Distância do ponto ao segmento AB, tudo em pixels do canvas. */
function segmentDistance(
  px: number,
  py: number,
  ax: number,
  ay: number,
  bx: number,
  by: number,
): number {
  const abx = bx - ax;
  const aby = by - ay;
  const lengthSq = abx * abx + aby * aby;
  const t = lengthSq === 0
    ? 0
    : Math.max(0, Math.min(1, ((px - ax) * abx + (py - ay) * aby) / lengthSq));
  return Math.hypot(px - (ax + t * abx), py - (ay + t * aby));
}

/**
 * O clique acerta a anotação? Coordenadas em pixels do canvas. Preenchidos
 * (redact, marca-texto) aceitam o interior; retângulo e elipse pedem a borda —
 * eles emolduram conteúdo, e o interior deve continuar clicável para o que
 * estiver por baixo; traços medem a distância ao caminho.
 */
export function annotationHitTest(
  annotation: Annotation,
  x: number,
  y: number,
  canvasWidth: number,
  canvasHeight: number,
  measureWidth: (value: string, fontSize: number) => number,
): boolean {
  const scale = Math.max(1, Math.min(canvasWidth, canvasHeight) / 700);
  const stroke = "style" in annotation && annotation.style !== undefined && annotation.kind !== "text"
    ? annotation.style.stroke
    : DEFAULT_SHAPE_STYLE.stroke;
  const tolerance = Math.max(8, shapeStrokeWidth(scale, stroke) * 1.5);
  if (annotation.kind === "redact" || annotation.kind === "highlight") {
    const box = annotation.box;
    return x >= box.x * canvasWidth - tolerance
      && x <= (box.x + box.width) * canvasWidth + tolerance
      && y >= box.y * canvasHeight - tolerance
      && y <= (box.y + box.height) * canvasHeight + tolerance;
  }
  if (annotation.kind === "rectangle") {
    const box = annotation.box;
    const left = box.x * canvasWidth;
    const top = box.y * canvasHeight;
    const right = (box.x + box.width) * canvasWidth;
    const bottom = (box.y + box.height) * canvasHeight;
    const nearEdge = Math.min(
      segmentDistance(x, y, left, top, right, top),
      segmentDistance(x, y, right, top, right, bottom),
      segmentDistance(x, y, right, bottom, left, bottom),
      segmentDistance(x, y, left, bottom, left, top),
    );
    return nearEdge <= tolerance;
  }
  if (annotation.kind === "ellipse") {
    const box = annotation.box;
    const radiusX = Math.max(1, (box.width / 2) * canvasWidth);
    const radiusY = Math.max(1, (box.height / 2) * canvasHeight);
    const dx = (x - (box.x + box.width / 2) * canvasWidth) / radiusX;
    const dy = (y - (box.y + box.height / 2) * canvasHeight) / radiusY;
    const radial = Math.hypot(dx, dy);
    return Math.abs(radial - 1) * Math.min(radiusX, radiusY) <= tolerance;
  }
  if (annotation.kind === "arrow" || annotation.kind === "line") {
    return segmentDistance(
      x,
      y,
      annotation.start.x * canvasWidth,
      annotation.start.y * canvasHeight,
      annotation.end.x * canvasWidth,
      annotation.end.y * canvasHeight,
    ) <= tolerance;
  }
  if (annotation.kind === "pen") {
    for (let index = 1; index < annotation.points.length; index += 1) {
      const previous = annotation.points[index - 1];
      const current = annotation.points[index];
      if (previous === undefined || current === undefined) continue;
      const distance = segmentDistance(
        x,
        y,
        previous.x * canvasWidth,
        previous.y * canvasHeight,
        current.x * canvasWidth,
        current.y * canvasHeight,
      );
      if (distance <= tolerance) return true;
    }
    return false;
  }
  if (annotation.kind === "marker") {
    const radius = Math.max(13, 16 * scale);
    return Math.hypot(x - annotation.at.x * canvasWidth, y - annotation.at.y * canvasHeight)
      <= radius + 4;
  }
  return boundsContainPoint(
    textAnnotationBounds(annotation, canvasWidth, canvasHeight, measureWidth),
    x,
    y,
  );
}

/** Índice da anotação sob o ponto, da mais recente para a mais antiga. */
export function annotationAtPoint(
  annotations: readonly Annotation[],
  x: number,
  y: number,
  canvasWidth: number,
  canvasHeight: number,
  measureWidth: (value: string, fontSize: number) => number,
): number | null {
  for (let index = annotations.length - 1; index >= 0; index -= 1) {
    const annotation = annotations[index];
    if (annotation === undefined) continue;
    if (annotationHitTest(annotation, x, y, canvasWidth, canvasHeight, measureWidth)) {
      return index;
    }
  }
  return null;
}

/**
 * Desloca a anotação inteira em coordenadas normalizadas, prendendo o delta
 * para que nenhum ponto saia da imagem — a forma nunca se perde fora da borda.
 */
export function translateAnnotation(annotation: Annotation, dx: number, dy: number): void {
  const clampDelta = (
    delta: number,
    minimum: number,
    maximum: number,
  ): number => Math.min(1 - maximum, Math.max(-minimum, delta));

  if (
    annotation.kind === "redact"
    || annotation.kind === "rectangle"
    || annotation.kind === "ellipse"
    || annotation.kind === "highlight"
  ) {
    const box = annotation.box;
    box.x += clampDelta(dx, box.x, box.x + box.width);
    box.y += clampDelta(dy, box.y, box.y + box.height);
    return;
  }
  if (annotation.kind === "arrow" || annotation.kind === "line") {
    const minX = Math.min(annotation.start.x, annotation.end.x);
    const maxX = Math.max(annotation.start.x, annotation.end.x);
    const minY = Math.min(annotation.start.y, annotation.end.y);
    const maxY = Math.max(annotation.start.y, annotation.end.y);
    const stepX = clampDelta(dx, minX, maxX);
    const stepY = clampDelta(dy, minY, maxY);
    annotation.start.x += stepX;
    annotation.start.y += stepY;
    annotation.end.x += stepX;
    annotation.end.y += stepY;
    return;
  }
  if (annotation.kind === "pen") {
    let minX = 1;
    let maxX = 0;
    let minY = 1;
    let maxY = 0;
    for (const point of annotation.points) {
      minX = Math.min(minX, point.x);
      maxX = Math.max(maxX, point.x);
      minY = Math.min(minY, point.y);
      maxY = Math.max(maxY, point.y);
    }
    const stepX = clampDelta(dx, minX, maxX);
    const stepY = clampDelta(dy, minY, maxY);
    for (const point of annotation.points) {
      point.x += stepX;
      point.y += stepY;
    }
    return;
  }
  annotation.at = clampPoint({ x: annotation.at.x + dx, y: annotation.at.y + dy });
}

/** O recorte não pode encolher a captura abaixo do mínimo editável. */
export const MIN_CROP_EDGE = 12;

export interface CropRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * Converte o marquee normalizado em um retângulo inteiro de pixels contido no
 * canvas; `null` quando a área é pequena demais para virar a nova captura.
 */
export function cropRectFromBox(
  box: NormalizedBox,
  canvasWidth: number,
  canvasHeight: number,
): CropRect | null {
  const x = Math.min(Math.max(0, Math.round(box.x * canvasWidth)), canvasWidth);
  const y = Math.min(Math.max(0, Math.round(box.y * canvasHeight)), canvasHeight);
  const width = Math.min(canvasWidth - x, Math.round(box.width * canvasWidth));
  const height = Math.min(canvasHeight - y, Math.round(box.height * canvasHeight));
  if (width < MIN_CROP_EDGE || height < MIN_CROP_EDGE) return null;
  return { x, y, width, height };
}
