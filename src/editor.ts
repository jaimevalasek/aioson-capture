import type { CaptureAsset, HotkeySettings } from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError } from "./native-bridge";

export interface CaptureEditorOptions {
  listenForCaptureEvents?: boolean;
  onReviewRequested?: () => void;
  onHistoryRequested?: () => void;
  onStorageRequested?: () => void;
  openHotkeysOnMount?: boolean;
}

export const EDITOR_TOOLS = ["redact", "arrow", "rectangle", "text", "marker"] as const;
export type EditorTool = (typeof EDITOR_TOOLS)[number];

export interface NormalizedPoint {
  x: number;
  y: number;
}

export interface NormalizedBox extends NormalizedPoint {
  width: number;
  height: number;
}

export type Annotation =
  | { kind: "redact"; box: NormalizedBox }
  | { kind: "rectangle"; box: NormalizedBox }
  | { kind: "arrow"; start: NormalizedPoint; end: NormalizedPoint }
  | { kind: "text"; at: NormalizedPoint; value: string }
  | { kind: "marker"; at: NormalizedPoint; number: number };

const TOOL_LABELS: Record<EditorTool, string> = {
  redact: "Redact",
  arrow: "Seta",
  rectangle: "Retângulo",
  text: "Texto",
  marker: "Marcador",
};

const AUTOSAVE_DELAY_MS = 280;
const ANNOTATION_COLOR = "#ff655f";
const REDACT_COLOR = "#050708";

export const SETTINGS_GEAR_ICON =
  '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3.2"/><path d="M19.2 13.6a1.8 1.8 0 0 0 .36 1.98l.05.05a2.1 2.1 0 1 1-2.97 2.97l-.05-.05a1.8 1.8 0 0 0-1.98-.36 1.8 1.8 0 0 0-1.09 1.65V20a2.1 2.1 0 1 1-4.2 0v-.09a1.8 1.8 0 0 0-1.18-1.65 1.8 1.8 0 0 0-1.98.36l-.05.05a2.1 2.1 0 1 1-2.97-2.97l.05-.05a1.8 1.8 0 0 0 .36-1.98 1.8 1.8 0 0 0-1.65-1.09H4a2.1 2.1 0 1 1 0-4.2h.09a1.8 1.8 0 0 0 1.65-1.18 1.8 1.8 0 0 0-.36-1.98l-.05-.05A2.1 2.1 0 1 1 8.3 4.84l.05.05a1.8 1.8 0 0 0 1.98.36H10.4A1.8 1.8 0 0 0 11.49 3.6V3.5a2.1 2.1 0 1 1 4.2 0v.1a1.8 1.8 0 0 0 1.09 1.64 1.8 1.8 0 0 0 1.98-.36l.05-.05a2.1 2.1 0 1 1 2.97 2.97l-.05.05a1.8 1.8 0 0 0-.36 1.98v.09a1.8 1.8 0 0 0 1.65 1.09H23a2.1 2.1 0 1 1 0 4.2h-.1a1.8 1.8 0 0 0-1.65 1.09Z"/></svg>';

export function settingsMenuMarkup(): string {
  return `
    <details class="settings-menu" data-role="settings-menu">
      <summary class="icon-button settings-menu__trigger" aria-label="Configurações" title="Configurações">${SETTINGS_GEAR_ICON}</summary>
      <div class="settings-menu__panel" role="menu" aria-label="Opções de configurações">
        <button class="settings-menu__item" data-action="open-hotkeys" type="button" role="menuitem">Atalhos globais</button>
        <button class="settings-menu__item" data-action="open-storage" type="button" role="menuitem">Armazenamento e retenção</button>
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
  #baseImage: HTMLImageElement | null = null;
  #canvas: HTMLCanvasElement | null = null;
  #annotations: Annotation[] = [];
  #draft: Annotation | null = null;
  #tool: EditorTool = "redact";
  #dragStart: NormalizedPoint | null = null;
  #pointerId: number | null = null;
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
        <header class="editor-topbar">
          <div class="brand-lockup">
            <span class="brand-lockup__mark" aria-hidden="true"></span>
            <div><p class="eyebrow">AIOSON CAPTURE</p><h1 id="editor-title">Evidência atual</h1></div>
          </div>
          <div class="editor-topbar__actions">
            <button class="button button--ghost" data-action="open-history" type="button">Histórico</button>
            <button class="button button--ghost" data-action="new-capture" type="button">Nova captura</button>
            <button class="button button--ghost" data-action="new-recording" type="button">Gravar 30 s</button>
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
              <p data-role="empty-copy">Use Ctrl + Shift + 4 ou abra o launcher para selecionar uma região.</p>
              <button class="button button--primary" data-action="empty-capture" type="button">Capturar região</button>
            </div>
            <figure class="editor-canvas" data-role="canvas-shell" hidden>
              <div class="editor-toolstrip" role="toolbar" aria-label="Ferramentas de anotação">
                ${EDITOR_TOOLS.map((tool) => `<button type="button" data-tool="${tool}" aria-pressed="${tool === this.#tool}">${TOOL_LABELS[tool]}</button>`).join("")}
                <span class="editor-toolstrip__divider" aria-hidden="true"></span>
                <button type="button" data-action="undo" disabled>Undo</button>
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
              <label data-role="text-option" hidden><span>Texto da anotação</span><input data-role="annotation-text" maxlength="120" value="Observação" /></label>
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
                <button class="button button--secondary" data-action="save-hotkeys" type="button">Salvar atalhos</button>
                <p data-role="hotkey-status">A configuração anterior é preservada se houver conflito.</p>
              </div>
            </details>
          </aside>
        </div>

        <footer class="editor-statusbar">
          <span data-role="status" aria-live="polite">Aplicativo residente.</span>
          <span><kbd>Setas</kbd> + <kbd>Enter</kbd> anotam · <kbd>Ctrl C</kbd> salva e copia · <kbd>Ctrl Z</kbd> desfaz · <kbd>Esc</kbd> fecha</span>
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
    this.#root.querySelector('[data-action="new-capture"]')?.addEventListener("click", capture);
    this.#root.querySelector('[data-action="empty-capture"]')?.addEventListener("click", capture);
    this.#root.querySelector('[data-action="new-recording"]')?.addEventListener("click", () => {
      safeNavigate(() => void this.#bridge.beginRecording().catch((error: unknown) => this.#report(error)));
    });
    this.#root.querySelector('[data-action="back-review"]')?.addEventListener("click", () => {
      safeNavigate(() => this.#options.onReviewRequested?.());
    });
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
    this.#root.querySelector('[data-action="undo"]')?.addEventListener("click", () => this.#undo());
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
        this.#undo();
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
      this.#keyboardPoint = moveKeyboardPoint(this.#keyboardPoint, event.key, event.shiftKey);
      if (this.#keyboardStart !== null && this.#tool !== "text" && this.#tool !== "marker") {
        this.#draft = this.#dragAnnotation(this.#keyboardStart, this.#keyboardPoint);
      }
      this.#setStatus(
        `Cursor em ${Math.round(this.#keyboardPoint.x * 100)}%, ${Math.round(this.#keyboardPoint.y * 100)}%. ${this.#keyboardStart === null ? "Pressione Enter para aplicar." : "Pressione Enter para concluir."}`,
      );
      this.#renderCanvas();
      return true;
    }
    if (event.key === "Escape" && this.#keyboardStart !== null) {
      event.preventDefault();
      this.#keyboardStart = null;
      this.#draft = null;
      this.#setStatus("Aplicação por teclado cancelada; a captura continua aberta.");
      this.#renderCanvas();
      return true;
    }
    if (event.key !== "Enter" && event.key !== " ") return false;

    event.preventDefault();
    if (this.#tool === "text") {
      const input = this.#root.querySelector<HTMLInputElement>('[data-role="annotation-text"]');
      const value = input?.value.trim() ?? "";
      if (value.length === 0) {
        input?.focus();
        this.#setStatus("Digite o texto da anotação antes de posicioná-lo.", true);
      } else {
        this.#commit({ kind: "text", at: this.#keyboardPoint, value });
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
      this.#draft = this.#dragAnnotation(this.#keyboardStart, this.#keyboardPoint);
      this.#setStatus("Ponto inicial definido. Mova com as setas e pressione Enter para concluir.");
      this.#renderCanvas();
      return true;
    }

    const annotation = this.#dragAnnotation(this.#keyboardStart, this.#keyboardPoint);
    this.#keyboardStart = null;
    this.#draft = null;
    if (this.#isMeaningful(annotation)) {
      this.#commit(annotation);
    } else {
      this.#setStatus("Mova o cursor antes de concluir a anotação.", true);
      this.#renderCanvas();
    }
    return true;
  }

  #selectTool(tool: EditorTool): void {
    this.#tool = tool;
    this.#keyboardStart = null;
    this.#draft = null;
    for (const button of this.#root.querySelectorAll<HTMLButtonElement>("[data-tool]")) {
      button.setAttribute("aria-pressed", String(button.dataset.tool === tool));
    }
    this.#setText("tool-label", TOOL_LABELS[tool]);
    const help: Record<EditorTool, string> = {
      redact: "Arraste sobre dados sensíveis. O PNG salvo não mantém os pixels ocultos.",
      arrow: "Arraste da origem até o ponto que precisa de atenção.",
      rectangle: "Arraste para destacar uma área sem cobrir seu conteúdo.",
      text: "Defina o texto e clique na posição onde ele deve aparecer.",
      marker: "Clique para inserir marcadores numerados em sequência.",
    };
    this.#setText("tool-help", help[tool]);
    this.#renderCanvas();
    const textOption = this.#root.querySelector<HTMLElement>('[data-role="text-option"]');
    if (textOption !== null) textOption.hidden = tool !== "text";
  }

  #pointerDown(event: PointerEvent): void {
    if (this.#canvas === null || this.#baseImage === null || event.button !== 0) return;
    const point = this.#eventPoint(event);
    this.#keyboardStart = null;
    this.#draft = null;
    this.#canvas.focus({ preventScroll: true });
    if (this.#tool === "text") {
      const input = this.#root.querySelector<HTMLInputElement>('[data-role="annotation-text"]');
      const value = input?.value.trim() ?? "";
      if (value.length === 0) {
        input?.focus();
        this.#setStatus("Digite o texto da anotação antes de posicioná-lo.", true);
        return;
      }
      this.#commit({ kind: "text", at: point, value });
      return;
    }
    if (this.#tool === "marker") {
      this.#commit({ kind: "marker", at: point, number: nextMarkerNumber(this.#annotations) });
      return;
    }
    this.#dragStart = point;
    this.#pointerId = event.pointerId;
    this.#canvas.setPointerCapture(event.pointerId);
  }

  #pointerMove(event: PointerEvent): void {
    if (this.#dragStart === null || event.pointerId !== this.#pointerId) return;
    this.#draft = this.#dragAnnotation(this.#dragStart, this.#eventPoint(event));
    this.#renderCanvas();
  }

  #pointerUp(event: PointerEvent): void {
    if (this.#dragStart === null || event.pointerId !== this.#pointerId || this.#canvas === null) return;
    const annotation = this.#dragAnnotation(this.#dragStart, this.#eventPoint(event));
    this.#canvas.releasePointerCapture(event.pointerId);
    this.#dragStart = null;
    this.#pointerId = null;
    this.#draft = null;
    if (this.#isMeaningful(annotation)) this.#commit(annotation);
    else this.#renderCanvas();
  }

  #dragAnnotation(start: NormalizedPoint, end: NormalizedPoint): Annotation {
    return this.#tool === "arrow"
      ? { kind: "arrow", start, end }
      : { kind: this.#tool === "redact" ? "redact" : "rectangle", box: normalizeBox(start, end) };
  }

  #isMeaningful(annotation: Annotation): boolean {
    if (annotation.kind === "arrow") {
      return Math.hypot(annotation.end.x - annotation.start.x, annotation.end.y - annotation.start.y) >= 0.006;
    }
    if (annotation.kind === "redact" || annotation.kind === "rectangle") {
      return annotation.box.width >= 0.004 && annotation.box.height >= 0.004;
    }
    return true;
  }

  #cancelDraft(): void {
    this.#dragStart = null;
    this.#pointerId = null;
    this.#keyboardStart = null;
    this.#draft = null;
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
    this.#revisions.markDirty();
    this.#renderCanvas();
    this.#renderUndo();
    this.#setSaveState("saving", "Salvando…");
    this.#scheduleAutosave();
  }

  #undo(): void {
    if (this.#annotations.pop() === undefined) return;
    this.#revisions.markDirty();
    this.#renderCanvas();
    this.#renderUndo();
    this.#setSaveState("saving", "Salvando Undo…");
    this.#scheduleAutosave();
  }

  #renderUndo(): void {
    const undo = this.#root.querySelector<HTMLButtonElement>('[data-action="undo"]');
    if (undo !== null) undo.disabled = this.#annotations.length === 0;
  }

  #renderCanvas(includeTransient = true): void {
    const canvas = this.#canvas;
    const base = this.#baseImage;
    const context = canvas?.getContext("2d", { alpha: false });
    if (canvas === null || base === null || context == null) return;
    context.clearRect(0, 0, canvas.width, canvas.height);
    context.drawImage(base, 0, 0, canvas.width, canvas.height);
    for (const annotation of this.#annotations) this.#drawAnnotation(context, annotation);
    if (includeTransient && this.#draft !== null) this.#drawAnnotation(context, this.#draft);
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

  #drawAnnotation(context: CanvasRenderingContext2D, annotation: Annotation): void {
    const width = context.canvas.width;
    const height = context.canvas.height;
    const scale = Math.max(1, Math.min(width, height) / 700);
    context.save();
    context.lineJoin = "round";
    context.lineCap = "round";
    context.strokeStyle = ANNOTATION_COLOR;
    context.fillStyle = ANNOTATION_COLOR;
    context.lineWidth = Math.max(3, 4 * scale);
    if (annotation.kind === "redact" || annotation.kind === "rectangle") {
      const box = annotation.box;
      const x = box.x * width;
      const y = box.y * height;
      const boxWidth = box.width * width;
      const boxHeight = box.height * height;
      if (annotation.kind === "redact") {
        context.fillStyle = REDACT_COLOR;
        context.fillRect(x, y, boxWidth, boxHeight);
      } else {
        context.strokeRect(x, y, boxWidth, boxHeight);
      }
    } else if (annotation.kind === "arrow") {
      const startX = annotation.start.x * width;
      const startY = annotation.start.y * height;
      const endX = annotation.end.x * width;
      const endY = annotation.end.y * height;
      const angle = Math.atan2(endY - startY, endX - startX);
      const head = Math.max(14, 18 * scale);
      context.beginPath();
      context.moveTo(startX, startY);
      context.lineTo(endX, endY);
      context.stroke();
      context.beginPath();
      context.moveTo(endX, endY);
      context.lineTo(endX - head * Math.cos(angle - Math.PI / 6), endY - head * Math.sin(angle - Math.PI / 6));
      context.lineTo(endX - head * Math.cos(angle + Math.PI / 6), endY - head * Math.sin(angle + Math.PI / 6));
      context.closePath();
      context.fill();
    } else if (annotation.kind === "text") {
      const x = annotation.at.x * width;
      const y = annotation.at.y * height;
      const fontSize = Math.max(16, Math.round(20 * scale));
      context.font = `600 ${fontSize}px system-ui, sans-serif`;
      const metrics = context.measureText(annotation.value);
      const padding = Math.max(5, 6 * scale);
      context.fillStyle = "rgba(5, 7, 8, 0.88)";
      context.fillRect(x - padding, y - fontSize - padding, metrics.width + padding * 2, fontSize + padding * 2);
      context.fillStyle = "#ffffff";
      context.fillText(annotation.value, x, y);
    } else {
      const x = annotation.at.x * width;
      const y = annotation.at.y * height;
      const radius = Math.max(13, 16 * scale);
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
    const updated = await this.#bridge.saveEditedAsset(asset.id, await blob.arrayBuffer());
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
    if (launcher === null || screenshot === null || recording === null) return;
    const settings: HotkeySettings = { launcher: launcher.value, screenshot: screenshot.value, recording: recording.value };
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
    for (const key of ["launcher", "screenshot", "recording"] as const) {
      const input = this.#root.querySelector<HTMLInputElement>(`[data-hotkey="${key}"]`);
      if (input !== null && document.activeElement !== input) input.value = settings[key];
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
