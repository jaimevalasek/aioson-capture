import type { CaptureAsset, HotkeySettings } from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError, isNativeRuntime } from "./native-bridge";
import { appChromeMarkup, wireAppChrome } from "./chrome";
import { formatHotkey } from "./hotkeys";
import {
  DEFAULT_SHAPE_STYLE,
  DEFAULT_TEXT_STYLE,
  EDITOR_TOOLS,
  SHAPE_COLORS,
  STROKE_OPTIONS,
  TEXT_BACKGROUNDS,
  TEXT_COLORS,
  annotationAtPoint,
  annotationIsMeaningful,
  appendPenPoint,
  boundsContainPoint,
  buildDragAnnotation,
  clampPoint,
  clampTextScale,
  cropRectFromBox,
  drawAnnotation,
  isShapeTool,
  moveKeyboardPoint,
  nextMarkerNumber,
  normalizeBox,
  textAnnotationBounds,
  textFont,
  translateAnnotation,
  TEXT_SCALE_STEP,
  type Annotation,
  type EditorTool,
  type NormalizedBox,
  type NormalizedPoint,
  type ShapeStyle,
  type TextAnnotation,
  type TextStyle,
} from "./editor-tools";

// O modelo das anotações mora em editor-tools.ts; os re-exports preservam o
// contrato público deste módulo (testes e superfícies importam daqui).
export {
  DEFAULT_SHAPE_STYLE,
  DEFAULT_TEXT_STYLE,
  EDITOR_TOOLS,
  MAX_TEXT_SCALE,
  MIN_TEXT_SCALE,
  SHAPE_COLORS,
  STROKE_OPTIONS,
  TEXT_BACKGROUNDS,
  TEXT_COLORS,
  TEXT_SCALE_STEP,
  annotationAtPoint,
  annotationHitTest,
  annotationIsMeaningful,
  appendPenPoint,
  boundsContainPoint,
  buildDragAnnotation,
  clampPoint,
  clampTextScale,
  cropRectFromBox,
  moveKeyboardPoint,
  nextMarkerNumber,
  normalizeBox,
  penPathLength,
  textAnnotationBounds,
  textFont,
  textFontSize,
  textPadding,
  translateAnnotation,
  type Annotation,
  type EditorTool,
  type NormalizedBox,
  type NormalizedPoint,
  type ShapeStyle,
  type TextAnnotation,
  type TextBounds,
  type TextStyle,
} from "./editor-tools";

export interface CaptureEditorOptions {
  listenForCaptureEvents?: boolean;
  onReviewRequested?: () => void;
  onHistoryRequested?: () => void;
  onStorageRequested?: () => void;
  onAccountRequested?: () => void;
  openHotkeysOnMount?: boolean;
}

const TOOL_LABELS: Record<EditorTool, string> = {
  move: "Mover",
  redact: "Redact",
  arrow: "Seta",
  line: "Linha",
  rectangle: "Retângulo",
  ellipse: "Elipse",
  pen: "Caneta",
  highlight: "Marca-texto",
  text: "Texto",
  marker: "Marcador",
  crop: "Recortar",
};

/** Ícones da toolbar (stroke herda currentColor); o nome vive no tooltip. */
const TOOL_ICONS: Record<EditorTool | "undo" | "redo", string> = {
  move: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 3l7 17 2.2-7.2L22 10.5z"/></svg>',
  redact: '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="7" width="16" height="10" rx="1" class="icon-fill"/></svg>',
  arrow: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 19 19 5M19 5h-7M19 5v7"/></svg>',
  line: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 19 19 5"/></svg>',
  rectangle: '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="6" width="16" height="12" rx="1"/></svg>',
  ellipse: '<svg viewBox="0 0 24 24" aria-hidden="true"><ellipse cx="12" cy="12" rx="8" ry="5.5"/></svg>',
  pen: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M16.5 3.5l4 4L8 20l-5 1 1-5z"/></svg>',
  highlight: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 15l-5 5M14 4l6 6-8.5 8.5L5 12z"/></svg>',
  text: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 6h14M12 6v13"/></svg>',
  marker: '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="8"/><path d="M11 9.5l2-1.5V16"/></svg>',
  crop: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 3v14h14M3 7h14v14"/></svg>',
  undo: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5 3 10l5 5M3 10h11a6 6 0 0 1 0 12h-2"/></svg>',
  redo: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M16 5l5 5-5 5M21 10H10a6 6 0 0 0 0 12h-2"/></svg>',
};

const AUTOSAVE_DELAY_MS = 280;

export const SETTINGS_GEAR_ICON =
  '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3.2"/><path d="M19.2 13.6a1.8 1.8 0 0 0 .36 1.98l.05.05a2.1 2.1 0 1 1-2.97 2.97l-.05-.05a1.8 1.8 0 0 0-1.98-.36 1.8 1.8 0 0 0-1.09 1.65V20a2.1 2.1 0 1 1-4.2 0v-.09a1.8 1.8 0 0 0-1.18-1.65 1.8 1.8 0 0 0-1.98.36l-.05.05a2.1 2.1 0 1 1-2.97-2.97l.05-.05a1.8 1.8 0 0 0 .36-1.98 1.8 1.8 0 0 0-1.65-1.09H4a2.1 2.1 0 1 1 0-4.2h.09a1.8 1.8 0 0 0 1.65-1.18 1.8 1.8 0 0 0-.36-1.98l-.05-.05A2.1 2.1 0 1 1 8.3 4.84l.05.05a1.8 1.8 0 0 0 1.98.36H10.4A1.8 1.8 0 0 0 11.49 3.6V3.5a2.1 2.1 0 1 1 4.2 0v.1a1.8 1.8 0 0 0 1.09 1.64 1.8 1.8 0 0 0 1.98-.36l.05-.05a2.1 2.1 0 1 1 2.97 2.97l-.05.05a1.8 1.8 0 0 0-.36 1.98v.09a1.8 1.8 0 0 0 1.65 1.09H23a2.1 2.1 0 1 1 0 4.2h-.1a1.8 1.8 0 0 0-1.65 1.09Z"/></svg>';

export function settingsMenuMarkup(): string {
  return `
    <details class="settings-menu" data-role="settings-menu">
      <summary class="icon-button settings-menu__trigger" aria-label="Configurações" title="Configurações">${SETTINGS_GEAR_ICON}</summary>
      <div class="settings-menu__panel" role="menu" aria-label="Opções de configurações">
        <button class="settings-menu__item" data-action="open-hotkeys" type="button" role="menuitem">Atalhos globais</button>
        <button class="settings-menu__item" data-action="open-storage" type="button" role="menuitem">Armazenamento e retenção</button>
        <button class="settings-menu__item" data-action="open-account" type="button" role="menuitem">Conta AIOSON</button>
      </div>
    </details>
  `;
}

export function closeSettingsMenu(root: ParentNode): void {
  root.querySelector<HTMLDetailsElement>('[data-role="settings-menu"]')?.removeAttribute("open");
}

export function shouldHandleCopyShortcut(
  key: string,
  ctrlOrMeta: boolean,
  tagName: string,
  contentEditable: boolean,
): boolean {
  if (!ctrlOrMeta || key.toLowerCase() !== "c") {
    return false;
  }
  const normalizedTag = tagName.toLowerCase();
  return !contentEditable && normalizedTag !== "input" && normalizedTag !== "textarea";
}

export function retentionLabel(asset: CaptureAsset, nowMs = Date.now()): string {
  if (asset.kept || asset.expiresAtMs === null) {
    return "Sem expiração · Keep";
  }
  const remainingMs = Math.max(0, asset.expiresAtMs - nowMs);
  const remainingHours = Math.max(1, Math.ceil(remainingMs / (60 * 60 * 1_000)));
  return `Expira em ${remainingHours} h`;
}

/**
 * Uma entrada da pilha de undo/redo. `add`/`delete` carregam a anotação
 * envolvida; `crop` guarda o estado inteiro do outro lado da operação — quem
 * desfaz um recorte guarda o estado recortado para o refazer, e vice-versa.
 */
type CropOp = {
  type: "crop";
  base: HTMLImageElement | HTMLCanvasElement;
  annotations: Annotation[];
  width: number;
  height: number;
};

type EditOp =
  | { type: "add"; annotation: Annotation }
  | { type: "delete"; annotation: Annotation; index: number }
  | CropOp;

export class EditRevisionState {
  #revision = 0;
  #savedRevision = 0;

  markDirty(): number {
    this.#revision += 1;
    return this.#revision;
  }

  markSaved(revision: number): void {
    this.#savedRevision = Math.max(this.#savedRevision, Math.min(revision, this.#revision));
  }

  get current(): number {
    return this.#revision;
  }

  get dirty(): boolean {
    return this.#savedRevision < this.#revision;
  }
}

export class CaptureEditor {
  readonly #root: HTMLElement;
  readonly #bridge: NativeBridge;
  readonly #options: CaptureEditorOptions;
  readonly #revisions = new EditRevisionState();
  #asset: CaptureAsset | null = null;
  #previewUrl: string | null = null;
  /** Imagem original ou, depois de um recorte, o canvas achatado que virou base. */
  #baseImage: HTMLImageElement | HTMLCanvasElement | null = null;
  #canvas: HTMLCanvasElement | null = null;
  #annotations: Annotation[] = [];
  #draft: Annotation | null = null;
  /** Operações aplicadas, para Undo; desfazer move a entrada para o redo. */
  #history: EditOp[] = [];
  #redoStack: EditOp[] = [];
  #tool: EditorTool = "redact";
  /** Cor e espessura das próximas formas; espelhado no painel da ferramenta. */
  #shapeStyle: ShapeStyle = { ...DEFAULT_SHAPE_STYLE };
  /** Pontos acumulados do traço da caneta durante o arraste. */
  #penPoints: NormalizedPoint[] | null = null;
  /** Marquee do recorte em andamento; não é anotação e nunca entra no PNG. */
  #cropDraft: NormalizedBox | null = null;
  /** Objeto agarrado pela ferramenta Mover e o último ponto do arrasto. */
  #moveGrab: { index: number; last: NormalizedPoint } | null = null;
  /** Objeto pego pelo fluxo de teclado da ferramenta Mover. */
  #keyboardMoveIndex: number | null = null;
  #dragStart: NormalizedPoint | null = null;
  #pointerId: number | null = null;
  /** Índice em `#annotations` do texto selecionado; `null` sem seleção. */
  #selectedText: number | null = null;
  /** Estilo aplicado a textos novos, e espelho do selecionado enquanto houver um. */
  #textStyle: TextStyle = { ...DEFAULT_TEXT_STYLE };
  /** Distância entre o ponto agarrado e a âncora, para o texto não pular no arrasto. */
  #textGrab: NormalizedPoint | null = null;
  #keyboardPoint: NormalizedPoint = { x: 0.5, y: 0.5 };
  #keyboardStart: NormalizedPoint | null = null;
  #autosaveTimer: ReturnType<typeof setTimeout> | null = null;
  #savePromise: Promise<void> | null = null;
  #abortController: AbortController | null = null;
  #unlisteners: Array<() => void> = [];
  #mounted = false;

  constructor(root: HTMLElement, bridge: NativeBridge, options: CaptureEditorOptions = {}) {
    this.#root = root;
    this.#bridge = bridge;
    this.#options = options;
  }

  mount(): void {
    this.unmount();
    this.#mounted = true;
    this.#abortController = new AbortController();
    this.#root.className = "surface surface--editor";
    this.#root.innerHTML = `
      <section class="editor-shell" aria-labelledby="editor-title">
        ${appChromeMarkup({ windowControls: isNativeRuntime() })}
        <header class="editor-topbar">
          <div class="brand-lockup">
            <span class="brand-lockup__mark" aria-hidden="true"></span>
            <div><p class="eyebrow">AIOSON CAPTURE</p><h1 id="editor-title">Evidência atual</h1></div>
          </div>
          <div class="editor-topbar__actions">
            ${this.#options.onReviewRequested === undefined ? "" : '<button class="button button--ghost" data-action="back-review" type="button" title="Voltar à lista de frames da sequência">← Voltar aos frames</button>'}
            <button class="button button--ghost" data-action="open-history" type="button">Histórico</button>
            <button class="button button--primary" data-action="copy-path" type="button" disabled title="Copia o caminho absoluto do arquivo para a área de transferência (atalho: Ctrl+C).">Copiar caminho</button>
            ${settingsMenuMarkup()}
          </div>
        </header>

        <div class="editor-layout">
          <aside class="evidence-rail" aria-label="Trilho de evidência">
            <p class="eyebrow">EVIDÊNCIA</p>
            <button class="evidence-item is-active" type="button" disabled>
              <span class="evidence-item__index">01</span><span data-role="rail-label">Aguardando captura</span>
            </button>
            <button class="evidence-rail__future" data-action="back-review" type="button" ${this.#options.onReviewRequested === undefined ? "disabled" : ""}>
              <span>SEQUÊNCIA</span>
              <small>${this.#options.onReviewRequested === undefined ? "até 30 frames por gravação" : "voltar à revisão de frames"}</small>
            </button>
          </aside>

          <main class="editor-stage">
            <div class="editor-stage__empty" data-role="empty">
              <span class="empty-reticle" aria-hidden="true"></span>
              <h2 data-role="empty-title">Pronto no tray</h2>
              <p data-role="empty-copy">Use o atalho de captura ou abra o launcher para selecionar uma região.</p>
              <button class="button button--primary" data-action="empty-capture" type="button">Capturar região</button>
            </div>
            <figure class="editor-canvas" data-role="canvas-shell" hidden>
              <div class="editor-toolstrip" role="toolbar" aria-label="Ferramentas de anotação">
                ${EDITOR_TOOLS.map((tool) => `<button type="button" data-tool="${tool}" aria-pressed="${tool === this.#tool}" title="${TOOL_LABELS[tool]}" aria-label="${TOOL_LABELS[tool]}">${TOOL_ICONS[tool]}</button>`).join("")}
                <span class="editor-toolstrip__divider" aria-hidden="true"></span>
                <button type="button" data-action="undo" disabled title="Desfazer (Ctrl+Z)" aria-label="Desfazer">${TOOL_ICONS.undo}</button>
                <button type="button" data-action="redo" disabled title="Refazer (Ctrl+Y)" aria-label="Refazer">${TOOL_ICONS.redo}</button>
              </div>
              <div class="editor-canvas__viewport">
                <canvas data-role="edit-canvas" tabindex="0" aria-label="Captura editável. Arraste com o mouse ou use as setas e Enter para aplicar a ferramenta selecionada."></canvas>
              </div>
              <figcaption>
                <span data-role="dimensions"></span><span data-role="retention"></span>
                <span class="save-state" data-role="save-state" data-tone="saved"><i aria-hidden="true"></i><span>Salvo localmente</span></span>
              </figcaption>
            </figure>
          </main>

          <aside class="editor-inspector" aria-label="Ações da captura">
            <div><p class="eyebrow">ARQUIVO</p><p class="path-readout" data-role="path">Nenhum PNG criado.</p></div>
            <div class="tool-options" data-role="tool-options">
              <p class="eyebrow">FERRAMENTA</p>
              <strong data-role="tool-label">Redact</strong>
              <p data-role="tool-help">Arraste sobre dados sensíveis. O PNG salvo não mantém os pixels ocultos.</p>
              <div class="text-options" data-role="text-option" hidden>
                <label><span>Texto da anotação</span><input data-role="annotation-text" maxlength="120" placeholder="Digite e clique na imagem" /></label>
                <div class="text-options__row">
                  <span class="eyebrow">COR</span>
                  <div class="swatches" role="group" aria-label="Cor do texto">
                    ${TEXT_COLORS.map((color) => `<button class="swatch" data-action="text-color" data-value="${color.value}" type="button" style="--swatch: ${color.value}" title="${color.label}" aria-label="${color.label}"></button>`).join("")}
                  </div>
                </div>
                <div class="text-options__row">
                  <span class="eyebrow">FUNDO</span>
                  <div class="swatches" role="group" aria-label="Fundo do texto">
                    ${TEXT_BACKGROUNDS.map((background) => `<button class="swatch ${background.value === null ? "swatch--none" : ""}" data-action="text-background" data-value="${background.value ?? ""}" type="button" style="--swatch: ${background.value ?? "transparent"}" title="${background.label}" aria-label="${background.label}"></button>`).join("")}
                  </div>
                </div>
                <div class="text-options__row">
                  <span class="eyebrow">TAMANHO</span>
                  <div class="stepper">
                    <button data-action="text-smaller" type="button" aria-label="Diminuir o texto">−</button>
                    <output data-role="text-scale">100%</output>
                    <button data-action="text-larger" type="button" aria-label="Aumentar o texto">+</button>
                  </div>
                </div>
                <p class="text-options__hint" data-role="text-hint"></p>
              </div>
              <div class="text-options" data-role="shape-option" hidden>
                <div class="text-options__row">
                  <span class="eyebrow">COR</span>
                  <div class="swatches" role="group" aria-label="Cor da forma">
                    ${SHAPE_COLORS.map((color) => `<button class="swatch" data-action="shape-color" data-value="${color.value}" type="button" style="--swatch: ${color.value}" title="${color.label}" aria-label="${color.label}"></button>`).join("")}
                  </div>
                </div>
                <div class="text-options__row">
                  <span class="eyebrow">TRAÇO</span>
                  <div class="stepper" role="group" aria-label="Espessura do traço">
                    ${STROKE_OPTIONS.map((option) => `<button data-action="shape-stroke" data-value="${option.value}" type="button" aria-pressed="false" title="${option.label}" aria-label="Traço ${option.label.toLowerCase()}">${option.label.charAt(0)}</button>`).join("")}
                  </div>
                </div>
              </div>
            </div>
            <div class="inspector-actions">
              <button class="button button--secondary" data-action="copy-image" type="button" disabled aria-describedby="copy-image-hint" title="Coloca esta imagem na área de transferência para colar em outro programa. Para copiar o caminho do arquivo, use Ctrl+C.">Copiar imagem</button>
              <p class="inspector-actions__hint" data-role="copy-image-hint" id="copy-image-hint">Cola a imagem em outro programa. Para o caminho do arquivo, use Ctrl+C.</p>
              <button class="button button--secondary" data-action="keep" type="button" disabled aria-describedby="keep-hint" title="Mantido: o arquivo nunca expira automaticamente.">Manter</button>
              <p class="inspector-actions__hint" id="keep-hint" data-role="keep-hint"></p>
              <button class="button button--ghost" data-action="open-folder" type="button" disabled>Abrir pasta</button>
              <button class="button button--ghost" data-action="retry-save" type="button" hidden aria-describedby="retry-hint" title="A última alteração ainda não foi salva no disco. Clique para tentar salvar novamente.">Tentar salvar novamente</button>
              <p class="inspector-actions__hint" id="retry-hint" data-role="retry-hint" data-tone="error" hidden>A última alteração não foi salva no disco.</p>
            </div>
            <details class="hotkey-settings">
              <summary>Atalhos globais</summary>
              <div class="hotkey-settings__fields">
                <label><span>Launcher</span><input data-hotkey="launcher" autocomplete="off" spellcheck="false" /></label>
                <label><span>Screenshot</span><input data-hotkey="screenshot" autocomplete="off" spellcheck="false" /></label>
                <label><span>Gravação</span><input data-hotkey="recording" autocomplete="off" spellcheck="false" /></label>
                <label><span>Vídeo</span><input data-hotkey="video" autocomplete="off" spellcheck="false" /></label>
                <button class="button button--secondary" data-action="save-hotkeys" type="button">Salvar atalhos</button>
                <p data-role="hotkey-status">A configuração anterior é preservada se houver conflito.</p>
              </div>
            </details>
          </aside>
        </div>

        <footer class="editor-statusbar">
          <span data-role="status" aria-live="polite">Aplicativo residente.</span>
          <span><kbd>Setas</kbd> + <kbd>Enter</kbd> anotam · <kbd>Ctrl C</kbd> salva e copia · <kbd>Ctrl Z</kbd> desfaz · <kbd>Ctrl Y</kbd> refaz · <kbd>Esc</kbd> fecha</span>
        </footer>
      </section>
    `;

    this.#canvas = this.#root.querySelector<HTMLCanvasElement>('[data-role="edit-canvas"]');
    this.#bindActions();
    if (this.#options.openHotkeysOnMount === true) this.#openHotkeysPanel(false);
    if (this.#options.listenForCaptureEvents !== false) {
      this.#trackUnlisten(this.#bridge.onCaptureReady((asset) => void this.setAsset(asset)));
      void this.#bridge.currentAsset().then((asset) => {
        if (asset !== null && this.#mounted) void this.setAsset(asset);
      });
    }
    void this.#bridge.runtimeSnapshot().then((snapshot) => {
      if (!this.#mounted) return;
      const warning = snapshot.shortcutWarnings[0];
      if (warning !== undefined) {
        this.#setStatus(`${warning}. Use o tray ou abra Atalhos globais para corrigir.`, true);
        this.#setHotkeyStatus(warning, true);
      }
    });
    void this.#bridge.getHotkeySettings().then((settings) => {
      if (!this.#mounted) return;
      this.#renderHotkeys(settings);
      if (this.#options.openHotkeysOnMount === true) this.#focusFirstHotkeyField();
    });
    this.#trackUnlisten(this.#bridge.onHotkeysUpdated((settings) => this.#renderHotkeys(settings)));
  }

  unmount(): void {
    this.#mounted = false;
    this.#abortController?.abort();
    this.#abortController = null;
    if (this.#autosaveTimer !== null) clearTimeout(this.#autosaveTimer);
    this.#autosaveTimer = null;
    for (const unlisten of this.#unlisteners.splice(0)) unlisten();
    if (this.#previewUrl !== null) URL.revokeObjectURL(this.#previewUrl);
    this.#previewUrl = null;
    this.#baseImage = null;
    this.#canvas = null;
  }

  async setAsset(asset: CaptureAsset): Promise<void> {
    this.#asset = asset;
    this.#annotations = [];
    this.#draft = null;
    this.#history = [];
    this.#redoStack = [];
    this.#penPoints = null;
    this.#cropDraft = null;
    this.#moveGrab = null;
    this.#keyboardMoveIndex = null;
    // A captura anterior foi achatada no PNG: um índice guardado apontaria para
    // uma anotação que não existe mais.
    this.#selectedText = null;
    this.#textGrab = null;
    this.#keyboardPoint = { x: 0.5, y: 0.5 };
    this.#keyboardStart = null;
    const shell = this.#root.querySelector<HTMLElement>('[data-role="canvas-shell"]');
    const empty = this.#root.querySelector<HTMLElement>('[data-role="empty"]');
    shell?.setAttribute("hidden", "");
    empty?.removeAttribute("hidden");
    this.#setText("path", asset.path);
    this.#setText("dimensions", `${asset.width} × ${asset.height} px`);
    this.#setText("retention", retentionLabel(asset));
    this.#setText("rail-label", `Screenshot ${asset.width} × ${asset.height}`);
    this.#renderKeep();
    this.#setAssetActionsEnabled(false);
    this.#setText("empty-title", "Carregando captura");
    this.#setText("empty-copy", "O PNG já foi salvo; preparando o canvas local.");
    this.#setStatus("Carregando preview binário…");

    try {
      const buffer = await this.#bridge.readAssetPreview(asset.path);
      if (this.#asset?.id !== asset.id || !this.#mounted) return;
      const image = await this.#loadImage(buffer);
      if (this.#asset?.id !== asset.id || !this.#mounted || this.#canvas === null) return;
      this.#baseImage = image;
      this.#canvas.width = asset.width;
      this.#canvas.height = asset.height;
      this.#canvas.style.cursor = this.#tool === "move" ? "move" : "crosshair";
      this.#renderCanvas();
      shell?.removeAttribute("hidden");
      empty?.setAttribute("hidden", "");
      this.#setAssetActionsEnabled(true);
      this.#setSaveState("saved", "Salvo localmente");
      this.#setStatus("PNG pronto. Selecione uma ferramenta ou copie o caminho.");
    } catch (error: unknown) {
      if (this.#asset?.id === asset.id) {
        this.#setText("empty-title", "Preview indisponível");
        this.#setText("empty-copy", "O arquivo foi preservado. Tente novamente ou abra a pasta.");
        const openFolder = this.#root.querySelector<HTMLButtonElement>('[data-action="open-folder"]');
        if (openFolder !== null) openFolder.disabled = false;
        this.#report(error);
      }
    }
  }

  async #loadImage(buffer: ArrayBuffer): Promise<HTMLImageElement> {
    if (this.#previewUrl !== null) URL.revokeObjectURL(this.#previewUrl);
    this.#previewUrl = URL.createObjectURL(new Blob([buffer], { type: "image/png" }));
    const image = new Image();
    image.src = this.#previewUrl;
    await image.decode();
    URL.revokeObjectURL(this.#previewUrl);
    this.#previewUrl = null;
    return image;
  }

  #bindActions(): void {
    const safeNavigate = (action: () => void): void => {
      void this.#flushPendingEdits().then(action).catch((error: unknown) => this.#reportSave(error));
    };
    const capture = (): void => safeNavigate(() => {
      void this.#bridge.beginRegionCapture().catch((error: unknown) => this.#report(error));
    });
    const record = (): void => {
      safeNavigate(() => void this.#bridge.beginRecording().catch((error: unknown) => this.#report(error)));
    };
    const video = (): void => {
      safeNavigate(() => void this.#bridge.beginVideoRecording().catch((error: unknown) => this.#report(error)));
    };
    this.#root.querySelector('[data-action="empty-capture"]')?.addEventListener("click", capture);
    // As ações de captura moraram na topbar do editor; agora vivem na barra
    // de título, que aparece nas quatro telas. Aqui elas ganham a mesma proteção
    // de sempre: qualquer anotação pendente é gravada antes de sair da tela.
    if (this.#abortController !== null) {
      wireAppChrome(
        this.#root,
        this.#bridge,
        { onCapture: capture, onRecord: record, onVideo: video },
        this.#abortController.signal,
      );
    }
    // Dois caminhos de volta para a sequência: o botão da barra, que é o
    // descobrível, e o card do trilho, que o `.evidence-rail` esconde abaixo de
    // 560 px. `querySelector` pegaria só o primeiro e deixaria o outro morto.
    for (const back of this.#root.querySelectorAll('[data-action="back-review"]')) {
      back.addEventListener("click", () => {
        safeNavigate(() => this.#options.onReviewRequested?.());
      });
    }
    this.#root.querySelector('[data-action="open-history"]')?.addEventListener("click", () => {
      safeNavigate(() => this.#options.onHistoryRequested?.());
    });
    this.#root.querySelector('[data-action="copy-path"]')?.addEventListener("click", () => void this.#copyPath());
    this.#root.querySelector('[data-action="copy-image"]')?.addEventListener("click", () => void this.#copyImage());
    this.#root.querySelector('[data-action="keep"]')?.addEventListener("click", () => void this.#toggleKeep());
    this.#root.querySelector('[data-action="open-folder"]')?.addEventListener("click", () => void this.#openFolder());
    this.#root.querySelector('[data-action="retry-save"]')?.addEventListener("click", () => {
      void this.#flushPendingEdits().catch((error: unknown) => this.#reportSave(error));
    });
    this.#root.querySelector('[data-action="save-hotkeys"]')?.addEventListener("click", () => void this.#saveHotkeys());
    this.#root.querySelector('[data-action="open-hotkeys"]')?.addEventListener("click", () => this.#openHotkeysPanel());
    this.#root.querySelector('[data-action="open-storage"]')?.addEventListener("click", () => {
      closeSettingsMenu(this.#root);
      this.#options.onStorageRequested?.();
    });
    this.#root.querySelector('[data-action="open-account"]')?.addEventListener("click", () => {
      closeSettingsMenu(this.#root);
      this.#options.onAccountRequested?.();
    });
    this.#root.querySelector('[data-action="undo"]')?.addEventListener("click", () => this.#undo());
    this.#root.querySelector('[data-action="redo"]')?.addEventListener("click", () => this.#redo());
    this.#bindTextOptions();
    this.#bindShapeOptions();
    for (const button of this.#root.querySelectorAll<HTMLButtonElement>("[data-tool]")) {
      button.addEventListener("click", () => {
        const tool = button.dataset.tool as EditorTool | undefined;
        if (tool !== undefined && EDITOR_TOOLS.includes(tool)) this.#selectTool(tool);
      });
    }

    const canvas = this.#canvas;
    canvas?.addEventListener("pointerdown", (event) => this.#pointerDown(event));
    canvas?.addEventListener("pointermove", (event) => this.#pointerMove(event));
    canvas?.addEventListener("pointerup", (event) => this.#pointerUp(event));
    canvas?.addEventListener("pointercancel", () => this.#cancelDraft());
    canvas?.addEventListener("focus", () => this.#renderCanvas());
    canvas?.addEventListener("blur", () => {
      if (this.#keyboardStart === null) this.#renderCanvas();
    });

    const handleKeydown = (event: KeyboardEvent): void => {
      const target = event.target instanceof HTMLElement ? event.target : null;
      const tagName = target?.tagName ?? "";
      const textual = tagName.toLowerCase() === "input" || tagName.toLowerCase() === "textarea" || (target?.isContentEditable ?? false);
      if (target === canvas && this.#handleCanvasKeydown(event)) {
        return;
      }
      if (!textual && this.#selectedText !== null
        && (event.key === "Delete" || event.key === "Backspace")) {
        event.preventDefault();
        this.#deleteSelectedText();
        return;
      }
      if (event.key === "Escape" && this.#selectedText !== null) {
        // Soltar a seleção vem antes de fechar a janela: quem tem um texto pego
        // está a meio caminho de uma edição.
        event.preventDefault();
        this.#selectText(null);
        return;
      }
      if (event.key === "Escape") {
        const settingsMenu = this.#root.querySelector<HTMLDetailsElement>('[data-role="settings-menu"]');
        if (settingsMenu?.open === true) {
          event.preventDefault();
          settingsMenu.open = false;
          return;
        }
        event.preventDefault();
        safeNavigate(() => void this.#bridge.hideCurrentWindow());
        return;
      }
      if (!textual && (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "z") {
        event.preventDefault();
        if (event.shiftKey) this.#redo();
        else this.#undo();
        return;
      }
      if (!textual && (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "y") {
        event.preventDefault();
        this.#redo();
        return;
      }
      if (shouldHandleCopyShortcut(event.key, event.ctrlKey || event.metaKey, tagName, target?.isContentEditable ?? false)) {
        event.preventDefault();
        void this.#copyPath();
      }
    };
    const signal = this.#abortController?.signal;
    if (signal !== undefined) {
      window.addEventListener("keydown", handleKeydown, { signal });
      window.addEventListener("blur", () => {
        void this.#flushPendingEdits().catch((error: unknown) => this.#reportSave(error));
      }, { signal });
    }
  }

  #handleCanvasKeydown(event: KeyboardEvent): boolean {
    if (["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(event.key)) {
      event.preventDefault();
      const previousPoint = this.#keyboardPoint;
      this.#keyboardPoint = moveKeyboardPoint(this.#keyboardPoint, event.key, event.shiftKey);
      if (this.#tool === "move" && this.#keyboardMoveIndex !== null) {
        const grabbed = this.#annotations[this.#keyboardMoveIndex];
        if (grabbed !== undefined) {
          translateAnnotation(
            grabbed,
            this.#keyboardPoint.x - previousPoint.x,
            this.#keyboardPoint.y - previousPoint.y,
          );
        }
      }
      if (this.#keyboardStart !== null && this.#tool !== "text" && this.#tool !== "marker") {
        this.#applyKeyboardDraft(this.#keyboardStart, this.#keyboardPoint);
      }
      this.#setStatus(
        `Cursor em ${Math.round(this.#keyboardPoint.x * 100)}%, ${Math.round(this.#keyboardPoint.y * 100)}%. ${this.#keyboardStart === null ? "Pressione Enter para aplicar." : "Pressione Enter para concluir."}`,
      );
      this.#renderCanvas();
      return true;
    }
    if (event.key === "Escape" && (this.#keyboardStart !== null || this.#keyboardMoveIndex !== null)) {
      event.preventDefault();
      this.#keyboardStart = null;
      this.#draft = null;
      this.#cropDraft = null;
      if (this.#keyboardMoveIndex !== null) {
        // Os deslocamentos já aplicados ficam; soltar apenas encerra o gesto.
        this.#keyboardMoveIndex = null;
        this.#touchAnnotations("Salvando posição…");
      }
      this.#setStatus("Aplicação por teclado cancelada; a captura continua aberta.");
      this.#renderCanvas();
      return true;
    }
    if (event.key !== "Enter" && event.key !== " ") return false;

    event.preventDefault();
    if (this.#tool === "move") {
      if (this.#keyboardMoveIndex === null) {
        const hit = this.#annotationAt(this.#keyboardPoint);
        if (hit === null) {
          this.#setStatus("Nenhum objeto sob o cursor. Aproxime com as setas e pressione Enter.", true);
        } else {
          this.#keyboardMoveIndex = hit;
          this.#setStatus("Objeto pego. Mova com as setas e pressione Enter para soltar.");
        }
      } else {
        this.#keyboardMoveIndex = null;
        this.#touchAnnotations("Salvando posição…");
        this.#setStatus("Objeto reposicionado.");
      }
      return true;
    }
    if (this.#tool === "text") {
      const input = this.#root.querySelector<HTMLInputElement>('[data-role="annotation-text"]');
      const value = input?.value.trim() ?? "";
      if (value.length === 0) {
        input?.focus();
        this.#setStatus("Digite o texto da anotação antes de posicioná-lo.", true);
      } else {
        this.#commit({ kind: "text", at: this.#keyboardPoint, value, style: { ...this.#textStyle } });
        this.#selectText(this.#annotations.length - 1);
      }
      return true;
    }
    if (this.#tool === "marker") {
      this.#commit({
        kind: "marker",
        at: this.#keyboardPoint,
        number: nextMarkerNumber(this.#annotations),
      });
      return true;
    }
    if (this.#keyboardStart === null) {
      this.#keyboardStart = { ...this.#keyboardPoint };
      this.#applyKeyboardDraft(this.#keyboardStart, this.#keyboardPoint);
      this.#setStatus("Ponto inicial definido. Mova com as setas e pressione Enter para concluir.");
      this.#renderCanvas();
      return true;
    }

    const start = this.#keyboardStart;
    this.#keyboardStart = null;
    this.#draft = null;
    if (this.#tool === "crop") {
      const box = normalizeBox(start, this.#keyboardPoint);
      this.#cropDraft = null;
      if (!this.#applyCrop(box)) {
        this.#setStatus("Amplie a área antes de recortar.", true);
        this.#renderCanvas();
      }
      return true;
    }
    const annotation = this.#keyboardAnnotation(start, this.#keyboardPoint);
    if (annotation !== null && annotationIsMeaningful(annotation)) {
      this.#commit(annotation);
    } else {
      this.#setStatus("Mova o cursor antes de concluir a anotação.", true);
      this.#renderCanvas();
    }
    return true;
  }

  /** Prévia por teclado: o recorte desenha marquee, o resto desenha anotação. */
  #applyKeyboardDraft(start: NormalizedPoint, end: NormalizedPoint): void {
    if (this.#tool === "crop") {
      this.#cropDraft = normalizeBox(start, end);
      return;
    }
    this.#draft = this.#keyboardAnnotation(start, end);
  }

  /** Pelo teclado a caneta vira um traço reto entre os dois pontos. */
  #keyboardAnnotation(start: NormalizedPoint, end: NormalizedPoint): Annotation | null {
    if (this.#tool === "pen") {
      return {
        kind: "pen",
        points: [clampPoint(start), clampPoint(end)],
        style: { ...this.#shapeStyle },
      };
    }
    return buildDragAnnotation(this.#tool, start, end, this.#shapeStyle);
  }

  #selectTool(tool: EditorTool): void {
    this.#tool = tool;
    this.#keyboardStart = null;
    this.#draft = null;
    this.#penPoints = null;
    this.#cropDraft = null;
    this.#moveGrab = null;
    this.#keyboardMoveIndex = null;
    for (const button of this.#root.querySelectorAll<HTMLButtonElement>("[data-tool]")) {
      button.setAttribute("aria-pressed", String(button.dataset.tool === tool));
    }
    if (this.#canvas !== null) {
      this.#canvas.style.cursor = tool === "move" ? "move" : "crosshair";
    }
    this.#setText("tool-label", TOOL_LABELS[tool]);
    const help: Record<EditorTool, string> = {
      move: "Clique num objeto — seta, texto, traço — e arraste para reposicioná-lo.",
      redact: "Arraste sobre dados sensíveis. O PNG salvo não mantém os pixels ocultos.",
      arrow: "Arraste da origem até o ponto que precisa de atenção.",
      line: "Arraste para traçar uma linha reta, sem ponta.",
      rectangle: "Arraste para destacar uma área sem cobrir seu conteúdo.",
      ellipse: "Arraste para circular uma área sem cobrir seu conteúdo.",
      pen: "Arraste com o mouse para desenhar à mão livre.",
      highlight: "Arraste sobre o trecho: ele escurece como marca-texto e segue legível.",
      text: "Defina o texto e clique na posição onde ele deve aparecer.",
      marker: "Clique para inserir marcadores numerados em sequência.",
      crop: "Arraste a área que deve permanecer; o resto é descartado. Ctrl+Z desfaz.",
    };
    this.#setText("tool-help", help[tool]);
    this.#renderCanvas();
    const textOption = this.#root.querySelector<HTMLElement>('[data-role="text-option"]');
    if (textOption !== null) textOption.hidden = tool !== "text";
    const shapeOption = this.#root.querySelector<HTMLElement>('[data-role="shape-option"]');
    if (shapeOption !== null) shapeOption.hidden = !isShapeTool(tool);
    this.#renderShapeOptions();
    if (tool !== "text") {
      // Sair da ferramenta solta a seleção: o contorno pontilhado prometeria uma
      // edição que os outros gestos não fazem.
      this.#selectText(null);
    }
    this.#renderTextOptions();
    if (tool === "text") {
      // O campo agora só existe para esta ferramenta, então escolher Texto é o
      // mesmo que dizer "quero digitar": o cursor vai direto para lá.
      const input = this.#root.querySelector<HTMLInputElement>('[data-role="annotation-text"]');
      input?.focus();
      input?.select();
    }
  }

  #pointerDown(event: PointerEvent): void {
    if (this.#canvas === null || this.#baseImage === null || event.button !== 0) return;
    const point = this.#eventPoint(event);
    this.#keyboardStart = null;
    this.#draft = null;
    this.#canvas.focus({ preventScroll: true });
    if (this.#tool === "move") {
      const hit = this.#annotationAt(point);
      if (hit === null) {
        this.#setStatus("Clique sobre um objeto para movê-lo.");
        return;
      }
      this.#moveGrab = { index: hit, last: point };
      this.#pointerId = event.pointerId;
      this.#canvas.setPointerCapture(event.pointerId);
      return;
    }
    if (this.#tool === "text") {
      // Clicar sobre um texto existente pega ele; o resto do canvas cria um novo.
      const hit = this.#textAt(point);
      if (hit !== null) {
        this.#selectText(hit);
        const existing = this.#annotations[hit];
        if (existing?.kind === "text") {
          this.#textGrab = {
            x: point.x - existing.at.x,
            y: point.y - existing.at.y,
          };
          this.#pointerId = event.pointerId;
          this.#canvas.setPointerCapture(event.pointerId);
        }
        return;
      }
      const input = this.#root.querySelector<HTMLInputElement>('[data-role="annotation-text"]');
      const value = input?.value.trim() ?? "";
      if (value.length === 0) {
        input?.focus();
        this.#setStatus("Digite o texto da anotação antes de posicioná-lo.", true);
        return;
      }
      this.#commit({ kind: "text", at: point, value, style: { ...this.#textStyle } });
      this.#selectText(this.#annotations.length - 1);
      return;
    }
    this.#selectText(null);
    if (this.#tool === "marker") {
      this.#commit({ kind: "marker", at: point, number: nextMarkerNumber(this.#annotations) });
      return;
    }
    if (this.#tool === "pen") {
      this.#penPoints = [point];
    }
    this.#dragStart = point;
    this.#pointerId = event.pointerId;
    this.#canvas.setPointerCapture(event.pointerId);
  }

  #pointerMove(event: PointerEvent): void {
    if (event.pointerId !== this.#pointerId) return;
    if (this.#moveGrab !== null) {
      const point = this.#eventPoint(event);
      const annotation = this.#annotations[this.#moveGrab.index];
      if (annotation !== undefined) {
        translateAnnotation(
          annotation,
          point.x - this.#moveGrab.last.x,
          point.y - this.#moveGrab.last.y,
        );
        this.#moveGrab.last = point;
        this.#renderCanvas();
      }
      return;
    }
    if (this.#textGrab !== null) {
      this.#moveSelectedText(this.#eventPoint(event));
      return;
    }
    if (this.#dragStart === null) return;
    const point = this.#eventPoint(event);
    if (this.#tool === "pen" && this.#penPoints !== null) {
      if (!appendPenPoint(this.#penPoints, point)) return;
      this.#draft = { kind: "pen", points: this.#penPoints, style: { ...this.#shapeStyle } };
    } else if (this.#tool === "crop") {
      this.#cropDraft = normalizeBox(this.#dragStart, point);
    } else {
      this.#draft = buildDragAnnotation(this.#tool, this.#dragStart, point, this.#shapeStyle);
    }
    this.#renderCanvas();
  }

  #pointerUp(event: PointerEvent): void {
    if (event.pointerId !== this.#pointerId || this.#canvas === null) return;
    if (this.#moveGrab !== null) {
      this.#canvas.releasePointerCapture(event.pointerId);
      this.#moveGrab = null;
      this.#pointerId = null;
      // Como no arrasto de texto: o movimento inteiro é uma edição só.
      this.#touchAnnotations("Salvando posição…");
      return;
    }
    if (this.#textGrab !== null) {
      this.#moveSelectedText(this.#eventPoint(event));
      this.#canvas.releasePointerCapture(event.pointerId);
      this.#textGrab = null;
      this.#pointerId = null;
      // O arrasto inteiro é uma edição só: a gravação acontece ao soltar, não a
      // cada pixel percorrido.
      this.#touchAnnotations("Salvando posição…");
      return;
    }
    if (this.#dragStart === null) return;
    const start = this.#dragStart;
    const point = this.#eventPoint(event);
    this.#canvas.releasePointerCapture(event.pointerId);
    this.#dragStart = null;
    this.#pointerId = null;
    this.#draft = null;
    if (this.#tool === "crop") {
      const box = normalizeBox(start, point);
      this.#cropDraft = null;
      if (!this.#applyCrop(box)) {
        this.#setStatus("Amplie a área antes de recortar.", true);
        this.#renderCanvas();
      }
      return;
    }
    let annotation: Annotation | null;
    if (this.#tool === "pen" && this.#penPoints !== null) {
      appendPenPoint(this.#penPoints, point);
      annotation = { kind: "pen", points: this.#penPoints, style: { ...this.#shapeStyle } };
      this.#penPoints = null;
    } else {
      annotation = buildDragAnnotation(this.#tool, start, point, this.#shapeStyle);
    }
    if (annotation !== null && annotationIsMeaningful(annotation)) this.#commit(annotation);
    else this.#renderCanvas();
  }

  /** Índice do objeto sob o ponto — qualquer tipo — do mais recente ao mais antigo. */
  #annotationAt(point: NormalizedPoint): number | null {
    const canvas = this.#canvas;
    const context = canvas?.getContext("2d");
    if (canvas === null || context == null) return null;
    return annotationAtPoint(
      this.#annotations,
      point.x * canvas.width,
      point.y * canvas.height,
      canvas.width,
      canvas.height,
      (value, fontSize) => {
        context.save();
        context.font = textFont(fontSize);
        const width = context.measureText(value).width;
        context.restore();
        return width;
      },
    );
  }

  /** Índice do texto sob o ponto, do mais recente para o mais antigo. */
  #textAt(point: NormalizedPoint): number | null {
    const canvas = this.#canvas;
    const context = canvas?.getContext("2d");
    if (canvas === null || context == null) return null;
    const x = point.x * canvas.width;
    const y = point.y * canvas.height;
    for (let index = this.#annotations.length - 1; index >= 0; index -= 1) {
      const annotation = this.#annotations[index];
      if (annotation?.kind !== "text") continue;
      const bounds = textAnnotationBounds(
        annotation,
        canvas.width,
        canvas.height,
        (value, fontSize) => {
          context.save();
          context.font = textFont(fontSize);
          const width = context.measureText(value).width;
          context.restore();
          return width;
        },
      );
      if (boundsContainPoint(bounds, x, y)) return index;
    }
    return null;
  }

  #selectText(index: number | null): void {
    if (this.#selectedText === index) {
      this.#renderTextOptions();
      return;
    }
    this.#selectedText = index;
    const annotation = index === null ? null : this.#annotations[index];
    if (annotation?.kind === "text") {
      // O painel passa a refletir o texto selecionado, e o próximo texto novo
      // herda o estilo — mudar a cor uma vez vale para o que vier depois.
      this.#textStyle = { ...annotation.style };
      const input = this.#root.querySelector<HTMLInputElement>('[data-role="annotation-text"]');
      if (input !== null) input.value = annotation.value;
    }
    this.#renderTextOptions();
    this.#renderCanvas();
  }

  #selectedTextAnnotation(): TextAnnotation | null {
    const index = this.#selectedText;
    const annotation = index === null ? undefined : this.#annotations[index];
    return annotation?.kind === "text" ? annotation : null;
  }

  #moveSelectedText(point: NormalizedPoint): void {
    const annotation = this.#selectedTextAnnotation();
    const grab = this.#textGrab;
    if (annotation === null || grab === null) return;
    annotation.at = clampPoint({ x: point.x - grab.x, y: point.y - grab.y });
    this.#renderCanvas();
  }

  /** Uma anotação já existente mudou no lugar: marca sujo e regrava. */
  #touchAnnotations(message: string): void {
    this.#revisions.markDirty();
    this.#renderCanvas();
    this.#setSaveState("saving", message);
    this.#scheduleAutosave();
  }

  #updateSelectedText(change: (annotation: TextAnnotation) => void, message: string): void {
    const annotation = this.#selectedTextAnnotation();
    if (annotation === null) return;
    change(annotation);
    this.#touchAnnotations(message);
  }

  #deleteSelectedText(): void {
    const index = this.#selectedText;
    const annotation = index === null ? undefined : this.#annotations[index];
    if (index === null || annotation?.kind !== "text") return;
    this.#annotations.splice(index, 1);
    this.#history.push({ type: "delete", annotation, index });
    this.#redoStack = [];
    this.#selectedText = null;
    this.#renderUndo();
    this.#renderTextOptions();
    this.#touchAnnotations("Salvando remoção…");
    this.#setStatus("Texto removido.");
  }

  #cancelDraft(): void {
    this.#dragStart = null;
    this.#pointerId = null;
    this.#textGrab = null;
    this.#keyboardStart = null;
    this.#draft = null;
    this.#penPoints = null;
    this.#cropDraft = null;
    this.#moveGrab = null;
    this.#keyboardMoveIndex = null;
    this.#renderCanvas();
  }

  #eventPoint(event: PointerEvent): NormalizedPoint {
    const bounds = this.#canvas?.getBoundingClientRect();
    if (bounds === undefined || bounds.width === 0 || bounds.height === 0) return { x: 0, y: 0 };
    return clampPoint({
      x: (event.clientX - bounds.left) / bounds.width,
      y: (event.clientY - bounds.top) / bounds.height,
    });
  }

  #commit(annotation: Annotation): void {
    this.#annotations.push(annotation);
    this.#history.push({ type: "add", annotation });
    // Uma edição nova abre outra linha do tempo: o que foi desfeito não volta.
    this.#redoStack = [];
    this.#revisions.markDirty();
    this.#renderCanvas();
    this.#renderUndo();
    this.#setSaveState("saving", "Salvando…");
    this.#scheduleAutosave();
  }

  /** Estado corrente do canvas, empilhado no lado oposto de um crop desfeito/refeito. */
  #cropSnapshot(): CropOp | null {
    const canvas = this.#canvas;
    const base = this.#baseImage;
    if (canvas === null || base === null) return null;
    return {
      type: "crop",
      base,
      annotations: [...this.#annotations],
      width: canvas.width,
      height: canvas.height,
    };
  }

  /** Troca o canvas inteiro pelo estado guardado num op de crop. */
  #restoreCropState(op: CropOp): void {
    const canvas = this.#canvas;
    if (canvas === null) return;
    this.#baseImage = op.base;
    this.#annotations = [...op.annotations];
    canvas.width = op.width;
    canvas.height = op.height;
    this.#selectedText = null;
    this.#renderTextOptions();
    this.#renderDimensions();
  }

  #undo(): void {
    const op = this.#history.pop();
    if (op === undefined) return;
    if (op.type === "add") {
      this.#annotations.pop();
      this.#redoStack.push(op);
    } else if (op.type === "delete") {
      this.#annotations.splice(op.index, 0, op.annotation);
      this.#redoStack.push(op);
    } else {
      const current = this.#cropSnapshot();
      if (current !== null) this.#redoStack.push(current);
      this.#restoreCropState(op);
    }
    // O índice selecionado pode ter sido justamente o removido, ou passar a
    // apontar para fora da lista.
    if (this.#selectedText !== null && this.#selectedText >= this.#annotations.length) {
      this.#selectedText = null;
      this.#renderTextOptions();
    }
    this.#revisions.markDirty();
    this.#renderCanvas();
    this.#renderUndo();
    this.#setSaveState("saving", "Salvando Undo…");
    this.#scheduleAutosave();
  }

  #redo(): void {
    const op = this.#redoStack.pop();
    if (op === undefined) return;
    if (op.type === "add") {
      this.#annotations.push(op.annotation);
      this.#history.push(op);
    } else if (op.type === "delete") {
      this.#annotations.splice(op.index, 1);
      this.#history.push(op);
    } else {
      const current = this.#cropSnapshot();
      if (current !== null) this.#history.push(current);
      this.#restoreCropState(op);
    }
    this.#revisions.markDirty();
    this.#renderCanvas();
    this.#renderUndo();
    this.#setSaveState("saving", "Salvando Redo…");
    this.#scheduleAutosave();
  }

  #renderUndo(): void {
    const undo = this.#root.querySelector<HTMLButtonElement>('[data-action="undo"]');
    if (undo !== null) undo.disabled = this.#history.length === 0;
    const redo = this.#root.querySelector<HTMLButtonElement>('[data-action="redo"]');
    if (redo !== null) redo.disabled = this.#redoStack.length === 0;
  }

  #renderDimensions(): void {
    const canvas = this.#canvas;
    if (canvas === null) return;
    this.#setText("dimensions", `${canvas.width} × ${canvas.height} px`);
    this.#setText("rail-label", `Screenshot ${canvas.width} × ${canvas.height}`);
  }

  /**
   * O recorte comita: o estado visível vira a nova base e as anotações são
   * absorvidas por ela. O op de crop guarda o estado anterior inteiro, então
   * Ctrl+Z devolve a captura original com as anotações ainda editáveis.
   */
  #applyCrop(box: NormalizedBox): boolean {
    const canvas = this.#canvas;
    const base = this.#baseImage;
    if (canvas === null || base === null) return false;
    const rect = cropRectFromBox(box, canvas.width, canvas.height);
    if (rect === null) return false;

    const flattened = document.createElement("canvas");
    flattened.width = rect.width;
    flattened.height = rect.height;
    const context = flattened.getContext("2d", { alpha: false });
    if (context == null) return false;
    // Redesenha base + anotações no destino recortado, sem andaimes de edição.
    const staging = document.createElement("canvas");
    staging.width = canvas.width;
    staging.height = canvas.height;
    const stagingContext = staging.getContext("2d", { alpha: false });
    if (stagingContext == null) return false;
    stagingContext.drawImage(base, 0, 0, staging.width, staging.height);
    for (const annotation of this.#annotations) drawAnnotation(stagingContext, annotation);
    context.drawImage(staging, rect.x, rect.y, rect.width, rect.height, 0, 0, rect.width, rect.height);

    const previous = this.#cropSnapshot();
    if (previous === null) return false;
    this.#history.push(previous);
    this.#redoStack = [];
    this.#baseImage = flattened;
    this.#annotations = [];
    canvas.width = rect.width;
    canvas.height = rect.height;
    this.#selectedText = null;
    this.#renderTextOptions();
    this.#renderDimensions();
    this.#revisions.markDirty();
    this.#renderCanvas();
    this.#renderUndo();
    this.#setSaveState("saving", "Salvando recorte…");
    this.#setStatus(`Recorte aplicado: ${rect.width} × ${rect.height} px. Ctrl+Z desfaz.`);
    this.#scheduleAutosave();
    return true;
  }

  #renderCanvas(includeTransient = true): void {
    const canvas = this.#canvas;
    const base = this.#baseImage;
    const context = canvas?.getContext("2d", { alpha: false });
    if (canvas === null || base === null || context == null) return;
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.drawImage(base, 0, 0, canvas.width, canvas.height);
    for (const annotation of this.#annotations) drawAnnotation(context, annotation);
    if (includeTransient && this.#draft !== null) drawAnnotation(context, this.#draft);
    // O contorno da seleção é andaime de edição: `includeTransient` fica falso na
    // exportação, então ele nunca entra no PNG salvo.
    if (includeTransient) this.#drawSelection(context);
    if (includeTransient && this.#cropDraft !== null) this.#drawCropMarquee(context, this.#cropDraft);
    if (includeTransient && (document.activeElement === canvas || this.#keyboardStart !== null)) {
      const x = this.#keyboardPoint.x * canvas.width;
      const y = this.#keyboardPoint.y * canvas.height;
      const radius = Math.max(10, Math.min(canvas.width, canvas.height) / 80);
      context.save();
      context.strokeStyle = "#ffffff";
      context.lineWidth = Math.max(2, radius / 5);
      context.setLineDash([radius / 2, radius / 3]);
      context.beginPath();
      context.arc(x, y, radius, 0, Math.PI * 2);
      context.moveTo(x - radius * 1.5, y);
      context.lineTo(x + radius * 1.5, y);
      context.moveTo(x, y - radius * 1.5);
      context.lineTo(x, y + radius * 1.5);
      context.stroke();
      context.restore();
    }
  }

  /**
   * Um estilo mexido com texto selecionado edita aquele texto; sem seleção, vira
   * o padrão do próximo. Nos dois casos o painel continua mostrando o mesmo.
   */
  #bindTextOptions(): void {
    const panel = this.#root.querySelector<HTMLElement>('[data-role="text-option"]');
    if (panel === null) return;

    panel.addEventListener("click", (event) => {
      const button = event.target instanceof Element
        ? event.target.closest<HTMLElement>("[data-action]")
        : null;
      const action = button?.dataset.action;
      if (action === "text-color") {
        const color = button?.dataset.value ?? DEFAULT_TEXT_STYLE.color;
        this.#textStyle.color = color;
        this.#updateSelectedText((annotation) => { annotation.style.color = color; }, "Salvando cor…");
      } else if (action === "text-background") {
        const raw = button?.dataset.value ?? "";
        const background = raw === "" ? null : raw;
        this.#textStyle.background = background;
        this.#updateSelectedText((annotation) => { annotation.style.background = background; }, "Salvando fundo…");
      } else if (action === "text-smaller" || action === "text-larger") {
        const delta = action === "text-larger" ? TEXT_SCALE_STEP : -TEXT_SCALE_STEP;
        const scale = clampTextScale(this.#textStyle.scale + delta);
        this.#textStyle.scale = scale;
        this.#updateSelectedText((annotation) => { annotation.style.scale = scale; }, "Salvando tamanho…");
      } else {
        return;
      }
      this.#renderTextOptions();
      this.#renderCanvas();
    });

    const input = panel.querySelector<HTMLInputElement>('[data-role="annotation-text"]');
    input?.addEventListener("input", () => {
      const value = input.value.trim();
      if (value.length === 0) return;
      // Digitar com um texto selecionado reescreve ele na hora — era o que
      // faltava para "editar" significar editar.
      this.#updateSelectedText((annotation) => { annotation.value = value; }, "Salvando texto…");
    });
  }

  /** Marquee do recorte: escurece o descarte e contorna o que permanece. */
  #drawCropMarquee(context: CanvasRenderingContext2D, box: NormalizedBox): void {
    const width = context.canvas.width;
    const height = context.canvas.height;
    const x = box.x * width;
    const y = box.y * height;
    const boxWidth = box.width * width;
    const boxHeight = box.height * height;
    context.save();
    context.fillStyle = "rgba(5, 7, 8, 0.55)";
    context.beginPath();
    context.rect(0, 0, width, height);
    context.rect(x, y, boxWidth, boxHeight);
    context.fill("evenodd");
    context.strokeStyle = "#ffffff";
    context.lineWidth = Math.max(2, Math.min(width, height) / 400);
    context.setLineDash([10, 7]);
    context.strokeRect(x, y, boxWidth, boxHeight);
    context.restore();
  }

  #drawSelection(context: CanvasRenderingContext2D): void {
    const annotation = this.#selectedTextAnnotation();
    if (annotation === null) return;
    const width = context.canvas.width;
    const height = context.canvas.height;
    const bounds = textAnnotationBounds(annotation, width, height, (value, fontSize) => {
      context.save();
      context.font = textFont(fontSize);
      const measured = context.measureText(value).width;
      context.restore();
      return measured;
    });
    context.save();
    context.strokeStyle = "#a6ef70";
    context.lineWidth = Math.max(2, Math.min(width, height) / 400);
    context.setLineDash([8, 6]);
    context.strokeRect(bounds.x, bounds.y, bounds.width, bounds.height);
    context.restore();
  }

  #renderTextOptions(): void {
    const panel = this.#root.querySelector<HTMLElement>('[data-role="text-option"]');
    if (panel === null) return;
    for (const swatch of panel.querySelectorAll<HTMLElement>('[data-action="text-color"]')) {
      swatch.setAttribute("aria-pressed", String(swatch.dataset.value === this.#textStyle.color));
    }
    for (const swatch of panel.querySelectorAll<HTMLElement>('[data-action="text-background"]')) {
      const value = swatch.dataset.value === "" ? null : swatch.dataset.value ?? null;
      swatch.setAttribute("aria-pressed", String(value === this.#textStyle.background));
    }
    const scale = panel.querySelector<HTMLElement>('[data-role="text-scale"]');
    if (scale !== null) scale.textContent = `${Math.round(this.#textStyle.scale * 100)}%`;
    const hint = panel.querySelector<HTMLElement>('[data-role="text-hint"]');
    if (hint !== null) {
      hint.textContent = this.#selectedTextAnnotation() === null
        ? "Clique na imagem para posicionar. Clique num texto já posto para editá-lo."
        : "Arraste para mover · Delete apaga · Esc solta a seleção.";
    }
  }

  /** As formas novas herdam o estilo escolhido; o painel espelha a escolha. */
  #bindShapeOptions(): void {
    const panel = this.#root.querySelector<HTMLElement>('[data-role="shape-option"]');
    if (panel === null) return;
    panel.addEventListener("click", (event) => {
      const button = event.target instanceof Element
        ? event.target.closest<HTMLElement>("[data-action]")
        : null;
      const action = button?.dataset.action;
      if (action === "shape-color") {
        this.#shapeStyle.color = button?.dataset.value ?? DEFAULT_SHAPE_STYLE.color;
      } else if (action === "shape-stroke") {
        const stroke = Number(button?.dataset.value);
        this.#shapeStyle.stroke = Number.isFinite(stroke) && stroke > 0
          ? stroke
          : DEFAULT_SHAPE_STYLE.stroke;
      } else {
        return;
      }
      this.#renderShapeOptions();
    });
  }

  #renderShapeOptions(): void {
    const panel = this.#root.querySelector<HTMLElement>('[data-role="shape-option"]');
    if (panel === null) return;
    for (const swatch of panel.querySelectorAll<HTMLElement>('[data-action="shape-color"]')) {
      swatch.setAttribute("aria-pressed", String(swatch.dataset.value === this.#shapeStyle.color));
    }
    for (const option of panel.querySelectorAll<HTMLElement>('[data-action="shape-stroke"]')) {
      option.setAttribute(
        "aria-pressed",
        String(Number(option.dataset.value) === this.#shapeStyle.stroke),
      );
    }
  }

  #scheduleAutosave(): void {
    if (this.#autosaveTimer !== null) clearTimeout(this.#autosaveTimer);
    this.#autosaveTimer = setTimeout(() => {
      this.#autosaveTimer = null;
      void this.#flushPendingEdits().catch((error: unknown) => this.#reportSave(error));
    }, AUTOSAVE_DELAY_MS);
  }

  async #flushPendingEdits(): Promise<void> {
    if (!this.#revisions.dirty) return;
    if (this.#autosaveTimer !== null) clearTimeout(this.#autosaveTimer);
    this.#autosaveTimer = null;
    while (this.#revisions.dirty) {
      if (this.#savePromise !== null) {
        await this.#savePromise;
        continue;
      }
      const revision = this.#revisions.current;
      this.#savePromise = this.#saveRevision(revision).finally(() => {
        this.#savePromise = null;
      });
      await this.#savePromise;
    }
    this.#setSaveState("saved", "Salvo localmente");
    const retry = this.#root.querySelector<HTMLButtonElement>('[data-action="retry-save"]');
    if (retry !== null) retry.hidden = true;
    const retryHint = this.#root.querySelector<HTMLElement>('[data-role="retry-hint"]');
    if (retryHint !== null) retryHint.hidden = true;
  }

  async #saveRevision(revision: number): Promise<void> {
    const asset = this.#asset;
    const canvas = this.#canvas;
    if (asset === null || canvas === null) return;
    this.#setSaveState("saving", "Salvando…");
    this.#renderCanvas(false);
    // As dimensões viajam com o PNG e precisam ser as do instante do toBlob:
    // um recorte durante a espera mudaria o canvas e invalidaria a revisão.
    const width = canvas.width;
    const height = canvas.height;
    let blob: Blob;
    try {
      blob = await new Promise<Blob>((resolve, reject) => {
        canvas.toBlob((value) => {
          if (value === null) reject(new Error("O canvas não gerou um PNG."));
          else resolve(value);
        }, "image/png");
      });
    } finally {
      this.#renderCanvas();
    }
    const updated = await this.#bridge.saveEditedAsset(
      asset.id,
      await blob.arrayBuffer(),
      width,
      height,
    );
    if (this.#asset?.id !== asset.id) return;
    this.#asset = updated;
    this.#revisions.markSaved(revision);
  }

  #trackUnlisten(pending: Promise<() => void>): void {
    void pending.then((unlisten) => {
      if (!this.#mounted) unlisten();
      else this.#unlisteners.push(unlisten);
    });
  }

  async #copyPath(): Promise<void> {
    if (this.#asset === null) return;
    this.#setStatus("Salvando a revisão antes de copiar…");
    try {
      await this.#flushPendingEdits();
      this.#asset = await this.#bridge.copyAssetPath(this.#asset.path);
      this.#setText("retention", retentionLabel(this.#asset));
      this.#setStatus(this.#asset.kept ? "Caminho absoluto copiado; Keep preservado." : "Caminho absoluto copiado; TTL renovado por 24 h.");
    } catch (error: unknown) {
      this.#reportSave(error);
    }
  }

  async #copyImage(): Promise<void> {
    if (this.#asset === null) return;
    this.#setStatus("Salvando a revisão antes de copiar os pixels…");
    try {
      await this.#flushPendingEdits();
      this.#asset = await this.#bridge.copyAssetImage(this.#asset.path);
      this.#setText("retention", retentionLabel(this.#asset));
      this.#setStatus(this.#asset.kept ? "Imagem revisada copiada; Keep preservado." : "Imagem revisada copiada; TTL renovado por 24 h.");
    } catch (error: unknown) {
      this.#reportSave(error);
    }
  }

  async #toggleKeep(): Promise<void> {
    if (this.#asset === null) return;
    try {
      this.#asset = await this.#bridge.setAssetKept(this.#asset.path, !this.#asset.kept);
      this.#renderKeep();
      this.#setText("retention", retentionLabel(this.#asset));
      this.#setStatus(this.#asset.kept ? "Captura marcada para manter." : "Retenção temporária restaurada.");
    } catch (error: unknown) {
      this.#report(error);
    }
  }

  async #openFolder(): Promise<void> {
    if (this.#asset === null) return;
    try {
      await this.#bridge.openAssetFolder(this.#asset.path);
      this.#setStatus("Arquivo revelado no Explorer.");
    } catch (error: unknown) {
      this.#report(error);
    }
  }

  async #saveHotkeys(): Promise<void> {
    const launcher = this.#root.querySelector<HTMLInputElement>('[data-hotkey="launcher"]');
    const screenshot = this.#root.querySelector<HTMLInputElement>('[data-hotkey="screenshot"]');
    const recording = this.#root.querySelector<HTMLInputElement>('[data-hotkey="recording"]');
    const video = this.#root.querySelector<HTMLInputElement>('[data-hotkey="video"]');
    if (launcher === null || screenshot === null || recording === null || video === null) return;
    const settings: HotkeySettings = {
      launcher: launcher.value,
      screenshot: screenshot.value,
      recording: recording.value,
      video: video.value,
    };
    this.#setHotkeyStatus("Validando e registrando…");
    try {
      const saved = await this.#bridge.saveHotkeySettings(settings);
      this.#renderHotkeys(saved);
      this.#setHotkeyStatus("Atalhos salvos e ativos.");
      this.#setStatus("Configuração de atalhos atualizada.");
    } catch (error: unknown) {
      this.#setHotkeyStatus(error instanceof NativeBridgeError ? error.message : "Os atalhos não foram alterados.", true);
    }
  }

  #openHotkeysPanel(focusField = true): void {
    closeSettingsMenu(this.#root);
    const details = this.#root.querySelector<HTMLDetailsElement>(".hotkey-settings");
    if (details === null) return;
    details.open = true;
    details.scrollIntoView({ block: "nearest" });
    if (focusField) this.#focusFirstHotkeyField();
  }

  #focusFirstHotkeyField(): void {
    this.#root.querySelector<HTMLInputElement>('[data-hotkey="launcher"]')?.focus();
  }

  #renderHotkeys(settings: HotkeySettings): void {
    for (const key of ["launcher", "screenshot", "recording", "video"] as const) {
      const input = this.#root.querySelector<HTMLInputElement>(`[data-hotkey="${key}"]`);
      if (input !== null && document.activeElement !== input) input.value = settings[key];
    }
    // A dica do estado vazio mostra o atalho realmente configurado; o texto só
    // é reescrito no estado ocioso para não cobrir mensagens de erro/carga.
    const emptyTitle = this.#root.querySelector<HTMLElement>('[data-role="empty-title"]');
    if (emptyTitle?.textContent === "Pronto no tray") {
      this.#setText(
        "empty-copy",
        `Use ${formatHotkey(settings.screenshot)} ou abra o launcher para selecionar uma região.`,
      );
    }
  }

  #setHotkeyStatus(message: string, isError = false): void {
    const node = this.#root.querySelector<HTMLElement>('[data-role="hotkey-status"]');
    if (node !== null) {
      node.textContent = message;
      node.dataset.tone = isError ? "error" : "neutral";
    }
  }

  #renderKeep(): void {
    const button = this.#root.querySelector<HTMLButtonElement>('[data-action="keep"]');
    if (button !== null && this.#asset !== null) {
      button.textContent = this.#asset.kept ? "Mantido" : "Manter";
      button.classList.toggle("is-active", this.#asset.kept);
      button.setAttribute("aria-pressed", String(this.#asset.kept));
    }
    const hint = this.#root.querySelector<HTMLElement>('[data-role="keep-hint"]');
    if (hint !== null) {
      hint.textContent = this.#asset === null
        ? "Mantido impede que o arquivo expire; sem Keep, ele expira 24 h após a última cópia."
        : this.#asset.kept
          ? "Mantido: este arquivo não expira automaticamente."
          : `Sem Keep: ${retentionLabel(this.#asset).toLowerCase()}. Clique em Manter para não expirar.`;
    }
  }

  #setAssetActionsEnabled(enabled: boolean): void {
    for (const action of ["copy-path", "copy-image", "keep", "open-folder"]) {
      const button = this.#root.querySelector<HTMLButtonElement>(`[data-action="${action}"]`);
      if (button !== null) button.disabled = !enabled;
    }
  }

  #reportSave(error: unknown): void {
    this.#setSaveState("error", "Falha ao salvar");
    const retry = this.#root.querySelector<HTMLButtonElement>('[data-action="retry-save"]');
    if (retry !== null) retry.hidden = false;
    const retryHint = this.#root.querySelector<HTMLElement>('[data-role="retry-hint"]');
    if (retryHint !== null) {
      retryHint.hidden = false;
      retryHint.textContent = error instanceof NativeBridgeError
        ? `${error.message} A última alteração continua só nesta janela; clique para tentar salvar novamente.`
        : "A última alteração não foi salva no disco. Clique para tentar salvar novamente.";
    }
    this.#report(error);
  }

  #report(error: unknown): void {
    this.#setStatus(error instanceof NativeBridgeError ? error.message : "A operação não foi concluída.", true);
  }

  #setSaveState(tone: "saving" | "saved" | "error", message: string): void {
    const node = this.#root.querySelector<HTMLElement>('[data-role="save-state"]');
    if (node !== null) {
      node.dataset.tone = tone;
      const label = node.querySelector("span");
      if (label !== null) label.textContent = message;
    }
  }

  #setStatus(message: string, isError = false): void {
    const node = this.#root.querySelector<HTMLElement>('[data-role="status"]');
    if (node !== null) {
      node.textContent = message;
      node.dataset.tone = isError ? "error" : "neutral";
    }
  }

  #setText(role: string, value: string): void {
    const node = this.#root.querySelector<HTMLElement>(`[data-role="${role}"]`);
    if (node !== null) node.textContent = value;
  }
}
