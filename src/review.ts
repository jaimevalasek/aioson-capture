import type { CaptureAsset, SequenceFrame, SequenceReview } from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError, isNativeRuntime } from "./native-bridge";
import { closeSettingsMenu, settingsMenuMarkup, shouldHandleCopyShortcut } from "./editor";
import { appChromeMarkup, wireAppChrome } from "./chrome";
import { stepViewer } from "./viewer";

export function toggleFrameSelection(
  selected: ReadonlySet<string>,
  frameId: string,
  available: boolean,
): Set<string> {
  if (!available) {
    return new Set(selected);
  }
  const next = new Set(selected);
  if (next.has(frameId)) {
    next.delete(frameId);
  } else {
    next.add(frameId);
  }
  return next;
}

export function selectAllAvailableFrames(
  frames: readonly SequenceFrame[],
  unavailable: ReadonlySet<string> = new Set(),
): Set<string> {
  return new Set(
    frames
      .filter((frame) => !frame.removed && !unavailable.has(frame.id))
      .map((frame) => frame.id),
  );
}

export function deselectAllFrames(): Set<string> {
  return new Set();
}

export function orderedSelectedFrameIds(
  frames: readonly SequenceFrame[],
  selected: ReadonlySet<string>,
  unavailable: ReadonlySet<string> = new Set(),
): string[] {
  return [...frames]
    .filter((frame) => !frame.removed && !unavailable.has(frame.id) && selected.has(frame.id))
    .sort((left, right) => left.index - right.index)
    .map((frame) => frame.id);
}

export function formatSelectedPathPreview(frames: readonly SequenceFrame[]): string {
  return [...frames]
    .sort((left, right) => left.index - right.index)
    .map((frame) => `"${frame.asset.path}"`)
    .join(", ");
}

export interface SequenceReviewViewOptions {
  onEditFrame: (asset: CaptureAsset, review: SequenceReview) => void;
  onReviewChanged?: (review: SequenceReview) => void;
  onHistoryRequested?: () => void;
  onHotkeysRequested?: () => void;
  onStorageRequested?: () => void;
  onAccountRequested?: () => void;
}

function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

function timestampLabel(offsetMs: number): string {
  return `${(offsetMs / 1_000).toFixed(1)} s`;
}

function statusCopy(review: SequenceReview): string {
  if (review.status === "empty") {
    return review.failure?.message ?? "A gravação terminou sem produzir frames válidos.";
  }
  if (review.status === "partial") {
    return review.failure?.message ?? "A sequência foi interrompida; os PNGs completos foram preservados.";
  }
  return `${review.frames.length} PNG${review.frames.length === 1 ? "" : "s"} em ordem cronológica.`;
}

/**
 * Frames que o visualizador consegue mostrar agora: os que já têm preview
 * decodificado em memória, em ordem cronológica. Navegar para um frame sem
 * imagem só mostraria um quadro vazio, então ele fica fora do baralho — inclusive
 * os removidos, que nem chegam a ter preview.
 */
export function reviewPreviewDeck(
  frames: readonly SequenceFrame[],
  loaded: ReadonlySet<string>,
): SequenceFrame[] {
  return [...frames]
    .sort((left, right) => left.index - right.index)
    .filter((frame) => loaded.has(frame.id));
}

export class SequenceReviewView {
  readonly #root: HTMLElement;
  readonly #bridge: NativeBridge;
  readonly #options: SequenceReviewViewOptions;
  #review: SequenceReview;
  #selected = new Set<string>();
  #previewUrls = new Map<string, string>();
  #failedPreviews = new Set<string>();
  #removedHistory: string[] = [];
  /** Frame aberto no visualizador; `null` com o diálogo fechado. */
  #previewFrameId: string | null = null;
  #abortController: AbortController | null = null;
  #mounted = false;
  #status = "Selecione manualmente os frames que melhor explicam o comportamento.";
  #statusIsError = false;

  constructor(
    root: HTMLElement,
    bridge: NativeBridge,
    review: SequenceReview,
    options: SequenceReviewViewOptions,
  ) {
    this.#root = root;
    this.#bridge = bridge;
    this.#review = review;
    this.#options = options;
  }

  mount(): void {
    this.unmount();
    this.#mounted = true;
    this.#abortController = new AbortController();
    const signal = this.#abortController.signal;
    this.#root.addEventListener("click", (event) => this.#handleClick(event), { signal });
    this.#root.addEventListener("change", (event) => this.#handleChange(event), { signal });
    window.addEventListener("keydown", (event) => this.#handleKeydown(event), { signal });
    wireAppChrome(this.#root, this.#bridge, {
      onCapture: () => void this.#bridge.beginRegionCapture().catch((error: unknown) => this.#report(error)),
      onRecord: () => void this.#bridge.beginRecording().catch((error: unknown) => this.#report(error)),
    }, signal);
    this.#render();
    void this.#loadPreviews();
  }

  unmount(): void {
    this.#mounted = false;
    this.#previewFrameId = null;
    this.#abortController?.abort();
    this.#abortController = null;
    for (const url of this.#previewUrls.values()) {
      URL.revokeObjectURL(url);
    }
    this.#previewUrls.clear();
  }

  review(): SequenceReview {
    return this.#review;
  }

  #render(): void {
    if (!this.#mounted) {
      return;
    }
    const ordered = [...this.#review.frames].sort((left, right) => left.index - right.index);
    const selectedFrames = ordered.filter(
      (frame) => !frame.removed && !this.#failedPreviews.has(frame.id) && this.#selected.has(frame.id),
    );
    const availableCount = ordered.filter(
      (frame) => !frame.removed && !this.#failedPreviews.has(frame.id),
    ).length;
    const canUndo = this.#removedHistory.some((id) =>
      this.#review.frames.some((frame) => frame.id === id && frame.removed),
    );
    const cards = ordered.map((frame) => this.#frameCard(frame)).join("");
    const reviewTone = this.#review.status === "ready" ? "ready" : this.#review.status;

    this.#root.className = "surface surface--editor";
    this.#root.innerHTML = `
      <section class="review-shell" aria-labelledby="review-title">
        ${appChromeMarkup({ windowControls: isNativeRuntime() })}
        <header class="editor-topbar review-topbar">
          <div class="brand-lockup">
            <span class="brand-lockup__mark" aria-hidden="true"></span>
            <div>
              <p class="eyebrow">SEQUÊNCIA LOCAL</p>
              <h1 id="review-title">Revisar frames</h1>
            </div>
          </div>
          <div class="editor-topbar__actions">
            <button class="button button--ghost" data-action="open-history" type="button">Histórico</button>
            <button class="button button--ghost" data-action="new-sequence" type="button">Nova gravação</button>
            <button class="button button--primary" data-action="copy-selected" type="button" ${selectedFrames.length === 0 ? "disabled" : ""}>
              Copiar ${selectedFrames.length || ""} path${selectedFrames.length === 1 ? "" : "s"}
            </button>
            ${settingsMenuMarkup()}
          </div>
        </header>

        <div class="review-layout">
          <aside class="review-evidence" aria-label="Resumo da sequência">
            <p class="eyebrow">EVIDÊNCIA</p>
            <div class="review-summary" data-tone="${reviewTone}">
              <strong>${availableCount} / ${ordered.length}</strong>
              <span>frames disponíveis</span>
            </div>
            <dl class="review-metadata">
              <div><dt>Duração</dt><dd>${(this.#review.durationMs / 1_000).toFixed(1)} s</dd></div>
              <div><dt>Região</dt><dd>${this.#review.region.width} × ${this.#review.region.height}</dd></div>
              <div><dt>Estado</dt><dd>${escapeHtml(this.#review.status)}</dd></div>
            </dl>
            <p class="review-contract">Aioson Capture não escolhe por você: a ordem e a seleção continuam sob controle humano.</p>
          </aside>

          <main class="contact-sheet">
            <div class="contact-sheet__notice" data-tone="${reviewTone}">
              <strong>${this.#review.status === "partial" ? "Sequência parcial" : this.#review.status === "empty" ? "Nenhum frame" : "Sequência pronta"}</strong>
              <span>${escapeHtml(statusCopy(this.#review))}</span>
            </div>
            <div class="contact-sheet__toolbar" aria-label="Ações de seleção">
              <span>${selectedFrames.length} selecionado${selectedFrames.length === 1 ? "" : "s"}</span>
              <button data-action="select-all" type="button" ${availableCount === 0 ? "disabled" : ""}>Selecionar tudo</button>
              <button data-action="deselect-all" type="button" ${selectedFrames.length === 0 ? "disabled" : ""}>Limpar seleção</button>
              <button data-action="undo-remove" type="button" ${canUndo ? "" : "disabled"}>Desfazer remoção</button>
            </div>
            ${ordered.length === 0 ? this.#emptyState() : `<div class="frame-grid">${cards}</div>`}
          </main>

          <aside class="review-inspector" aria-label="Saída para o terminal">
            <div>
              <p class="eyebrow">SAÍDA</p>
              <h2>${selectedFrames.length} frame${selectedFrames.length === 1 ? "" : "s"}</h2>
              <p class="review-help">Paths absolutos, entre aspas e na ordem cronológica.</p>
            </div>
            <output class="path-batch" aria-label="Prévia dos caminhos">${selectedFrames.length === 0 ? "Selecione ao menos um frame." : escapeHtml(formatSelectedPathPreview(selectedFrames))}</output>
            <button class="button button--primary" data-action="copy-selected" type="button" ${selectedFrames.length === 0 ? "disabled" : ""}>Copiar paths selecionados</button>
            <p class="review-retention">Copiar renova o TTL de todos os frames selecionados somente depois que o lote inteiro é validado.</p>
          </aside>
        </div>

        <footer class="editor-statusbar">
          <span data-role="review-status" data-tone="${this.#statusIsError ? "error" : "neutral"}" aria-live="polite">${escapeHtml(this.#status)}</span>
          <span><kbd>Ctrl C</kbd> copia a seleção · <kbd>Esc</kbd> fecha</span>
        </footer>

        <dialog class="frame-preview-dialog" data-role="preview-dialog">
          <button class="icon-button frame-preview-dialog__close" data-action="close-preview" type="button" aria-label="Fechar preview">×</button>
          <div class="frame-preview-dialog__stage">
            <button class="viewer-step" data-action="preview-prev" type="button" aria-label="Frame anterior" title="Anterior (seta esquerda)">‹</button>
            <img data-role="dialog-image" alt="Preview ampliado do frame" />
            <button class="viewer-step" data-action="preview-next" type="button" aria-label="Próximo frame" title="Próximo (seta direita)">›</button>
          </div>
          <p data-role="dialog-caption"></p>
        </dialog>
      </section>
    `;
    // O `innerHTML` acima recria o `<dialog>`, o que fecha o que estava aberto.
    // Como o carregamento dos previews repinta a tela várias vezes, sem isto o
    // visualizador fecharia sozinho no meio da revisão.
    this.#syncPreviewDialog();
  }

  #previewDeck(): SequenceFrame[] {
    return reviewPreviewDeck(this.#review.frames, new Set(this.#previewUrls.keys()));
  }

  #syncPreviewDialog(): void {
    const dialog = this.#root.querySelector<HTMLDialogElement>('[data-role="preview-dialog"]');
    if (dialog === null) return;
    const frameId = this.#previewFrameId;
    if (frameId === null) {
      if (dialog.open) dialog.close();
      return;
    }
    const deck = this.#previewDeck();
    const index = deck.findIndex((frame) => frame.id === frameId);
    const frame = deck[index];
    const url = frame === undefined ? undefined : this.#previewUrls.get(frame.id);
    if (frame === undefined || url === undefined) {
      // O frame saiu do baralho (removido, ou o preview foi revogado): fecha em
      // vez de deixar uma imagem que já não corresponde ao que está escrito.
      this.#previewFrameId = null;
      if (dialog.open) dialog.close();
      return;
    }
    const image = dialog.querySelector<HTMLImageElement>('[data-role="dialog-image"]');
    const caption = dialog.querySelector<HTMLElement>('[data-role="dialog-caption"]');
    const previous = dialog.querySelector<HTMLButtonElement>('[data-action="preview-prev"]');
    const next = dialog.querySelector<HTMLButtonElement>('[data-action="preview-next"]');
    if (image !== null) image.src = url;
    if (caption !== null) {
      caption.textContent = `${index + 1} de ${deck.length} · Frame ${String(frame.index).padStart(2, "0")} · ${timestampLabel(frame.offsetMs)} · ${frame.asset.width} × ${frame.asset.height}`;
    }
    if (previous !== null) previous.disabled = index === 0;
    if (next !== null) next.disabled = index >= deck.length - 1;
    if (!dialog.open) dialog.showModal();
  }

  #stepPreview(delta: number): void {
    if (this.#previewFrameId === null) return;
    const deck = this.#previewDeck();
    const current = deck.findIndex((frame) => frame.id === this.#previewFrameId);
    if (current === -1) return;
    const target = deck[stepViewer(current, delta, deck.length)];
    if (target === undefined || target.id === this.#previewFrameId) return;
    this.#previewFrameId = target.id;
    this.#syncPreviewDialog();
  }

  #closePreview(): void {
    this.#previewFrameId = null;
    this.#root.querySelector<HTMLDialogElement>('[data-role="preview-dialog"]')?.close();
  }

  #frameCard(frame: SequenceFrame): string {
    const url = this.#previewUrls.get(frame.id);
    const failed = this.#failedPreviews.has(frame.id);
    const unavailable = frame.removed || failed;
    const preview = url === undefined
      ? `<div class="frame-card__placeholder">${failed ? "Preview indisponível" : "Carregando…"}</div>`
      : `<img src="${escapeHtml(url)}" alt="Frame ${frame.index} em ${timestampLabel(frame.offsetMs)}" />`;
    return `
      <article class="frame-card ${frame.removed ? "is-removed" : ""}" data-frame-id="${escapeHtml(frame.id)}">
        <label class="frame-card__select">
          <input data-action="toggle-frame" data-frame-id="${escapeHtml(frame.id)}" type="checkbox" ${this.#selected.has(frame.id) ? "checked" : ""} ${unavailable ? "disabled" : ""} />
          <span>Frame ${String(frame.index).padStart(2, "0")}</span>
          <time>${timestampLabel(frame.offsetMs)}</time>
        </label>
        <button class="frame-card__preview" data-action="preview-frame" data-frame-id="${escapeHtml(frame.id)}" type="button" ${url === undefined ? "disabled" : ""}>${preview}</button>
        <div class="frame-card__actions">
          <button data-action="edit-frame" data-frame-id="${escapeHtml(frame.id)}" type="button" ${unavailable ? "disabled" : ""}>Editar</button>
          ${failed ? `<button data-action="retry-preview" data-frame-id="${escapeHtml(frame.id)}" type="button">Tentar preview</button>` : ""}
          <button data-action="toggle-remove" data-frame-id="${escapeHtml(frame.id)}" type="button">${frame.removed ? "Restaurar" : "Remover"}</button>
        </div>
      </article>
    `;
  }

  #emptyState(): string {
    return `
      <div class="review-empty">
        <span class="empty-reticle" aria-hidden="true"></span>
        <h2>Nenhum PNG completo</h2>
        <p>${escapeHtml(statusCopy(this.#review))}</p>
        <button class="button button--primary" data-action="new-sequence" type="button">Tentar novamente</button>
      </div>
    `;
  }

  async #loadPreviews(): Promise<void> {
    const frames = [...this.#review.frames].sort((left, right) => left.index - right.index);
    let cursor = 0;
    const worker = async (): Promise<void> => {
      while (this.#mounted) {
        const frame = frames[cursor];
        cursor += 1;
        if (frame === undefined) {
          return;
        }
        await this.#loadPreview(frame);
        this.#render();
      }
    };
    // Decode one preview at a time. Contact sheets are short (30 frames max),
    // and bounded memory is more important than eager thumbnail throughput.
    await Promise.all(Array.from({ length: Math.min(1, frames.length) }, worker));
  }

  async #loadPreview(frame: SequenceFrame): Promise<void> {
    try {
      const buffer = await this.#bridge.readSequenceFramePreview(frame.id);
      if (!this.#mounted) return;
      const prior = this.#previewUrls.get(frame.id);
      if (prior !== undefined) URL.revokeObjectURL(prior);
      this.#previewUrls.set(frame.id, URL.createObjectURL(new Blob([buffer], { type: "image/png" })));
      this.#failedPreviews.delete(frame.id);
    } catch {
      this.#previewUrls.delete(frame.id);
      this.#failedPreviews.add(frame.id);
      this.#selected.delete(frame.id);
      this.#setStatus(`O frame ${frame.index} está ausente ou inválido. Ele foi removido da seleção; tente o preview novamente.`, true);
    }
  }

  async #retryPreview(frameId: string): Promise<void> {
    const frame = this.#review.frames.find((candidate) => candidate.id === frameId);
    if (frame === undefined) return;
    this.#failedPreviews.delete(frameId);
    this.#setStatus(`Verificando novamente o frame ${frame.index}…`);
    this.#render();
    await this.#loadPreview(frame);
    if (!this.#failedPreviews.has(frameId)) {
      this.#setStatus(`Preview do frame ${frame.index} restaurado.`);
    }
    this.#render();
  }

  #handleClick(event: Event): void {
    const action = event.target instanceof Element
      ? event.target.closest<HTMLElement>("[data-action]")
      : null;
    if (action === null || action instanceof HTMLInputElement) {
      return;
    }
    const name = action.dataset.action;
    const frameId = action.dataset.frameId;
    switch (name) {
      case "select-all":
        this.#selected = selectAllAvailableFrames(this.#review.frames, this.#failedPreviews);
        this.#setStatus("Todos os frames disponíveis foram selecionados.");
        break;
      case "deselect-all":
        this.#selected = deselectAllFrames();
        this.#setStatus("Seleção limpa.");
        break;
      case "undo-remove":
        void this.#undoRemove();
        return;
      case "toggle-remove":
        if (frameId !== undefined) {
          void this.#toggleRemove(frameId);
        }
        return;
      case "preview-frame":
        if (frameId !== undefined) {
          this.#openPreview(frameId);
        }
        return;
      case "close-preview":
        this.#closePreview();
        return;
      case "preview-prev":
        this.#stepPreview(-1);
        return;
      case "preview-next":
        this.#stepPreview(1);
        return;
      case "edit-frame":
        if (frameId !== undefined) {
          void this.#editFrame(frameId);
        }
        return;
      case "retry-preview":
        if (frameId !== undefined) {
          void this.#retryPreview(frameId);
        }
        return;
      case "copy-selected":
        void this.#copySelected();
        return;
      case "new-sequence":
        void this.#bridge.beginRecording().catch((error: unknown) => this.#report(error));
        return;
      case "open-history":
        this.#options.onHistoryRequested?.();
        return;
      case "open-hotkeys":
        closeSettingsMenu(this.#root);
        this.#options.onHotkeysRequested?.();
        return;
      case "open-storage":
        closeSettingsMenu(this.#root);
        this.#options.onStorageRequested?.();
        return;
      case "open-account":
        closeSettingsMenu(this.#root);
        this.#options.onAccountRequested?.();
        return;
      default:
        return;
    }
    this.#render();
  }

  #handleChange(event: Event): void {
    const input = event.target instanceof HTMLInputElement ? event.target : null;
    if (input?.dataset.action !== "toggle-frame") {
      return;
    }
    const frameId = input.dataset.frameId;
    const frame = this.#review.frames.find((candidate) => candidate.id === frameId);
    if (frame === undefined) {
      return;
    }
    this.#selected = toggleFrameSelection(
      this.#selected,
      frame.id,
      !frame.removed && !this.#failedPreviews.has(frame.id),
    );
    this.#setStatus(`${this.#selected.size} frame${this.#selected.size === 1 ? "" : "s"} selecionado${this.#selected.size === 1 ? "" : "s"}.`);
    this.#render();
  }

  #handleKeydown(event: KeyboardEvent): void {
    const dialog = this.#root.querySelector<HTMLDialogElement>('[data-role="preview-dialog"]');
    if (dialog?.open === true) {
      // Com o visualizador aberto ele fica com as setas: a seleção de frames por
      // trás continua onde está.
      switch (event.key) {
        case "Escape": event.preventDefault(); this.#closePreview(); return;
        case "ArrowRight": event.preventDefault(); this.#stepPreview(1); return;
        case "ArrowLeft": event.preventDefault(); this.#stepPreview(-1); return;
        default: break;
      }
    }
    const settingsMenu = this.#root.querySelector<HTMLDetailsElement>('[data-role="settings-menu"]');
    if (event.key === "Escape" && settingsMenu?.open === true) {
      event.preventDefault();
      settingsMenu.open = false;
      return;
    }
    const target = event.target instanceof HTMLElement ? event.target : null;
    if (shouldHandleCopyShortcut(
      event.key,
      event.ctrlKey || event.metaKey,
      target?.tagName ?? "",
      target?.isContentEditable ?? false,
    )) {
      event.preventDefault();
      void this.#copySelected();
      return;
    }
    if (event.key === "Escape") {
      event.preventDefault();
      void this.#bridge.hideCurrentWindow();
    }
  }

  async #toggleRemove(frameId: string): Promise<void> {
    const frame = this.#review.frames.find((candidate) => candidate.id === frameId);
    if (frame === undefined) {
      return;
    }
    try {
      const removed = !frame.removed;
      this.#review = await this.#bridge.setSequenceFrameRemoved(frameId, removed);
      if (removed) {
        this.#selected.delete(frameId);
        this.#removedHistory.push(frameId);
      }
      this.#options.onReviewChanged?.(this.#review);
      this.#setStatus(removed ? `Frame ${frame.index} removido da saída.` : `Frame ${frame.index} restaurado.`);
      this.#render();
    } catch (error: unknown) {
      this.#report(error);
    }
  }

  async #undoRemove(): Promise<void> {
    let frameId: string | undefined;
    while ((frameId = this.#removedHistory.pop()) !== undefined) {
      if (this.#review.frames.some((frame) => frame.id === frameId && frame.removed)) {
        break;
      }
    }
    if (frameId === undefined) {
      return;
    }
    try {
      this.#review = await this.#bridge.setSequenceFrameRemoved(frameId, false);
      this.#options.onReviewChanged?.(this.#review);
      this.#setStatus("Última remoção desfeita.");
      this.#render();
    } catch (error: unknown) {
      this.#report(error);
    }
  }

  #openPreview(frameId: string): void {
    if (!this.#previewUrls.has(frameId)) {
      return;
    }
    this.#previewFrameId = frameId;
    this.#syncPreviewDialog();
  }

  async #editFrame(frameId: string): Promise<void> {
    try {
      const asset = await this.#bridge.activateSequenceFrame(frameId);
      this.#options.onEditFrame(asset, this.#review);
    } catch (error: unknown) {
      this.#report(error);
    }
  }

  async #copySelected(): Promise<void> {
    const frameIds = orderedSelectedFrameIds(
      this.#review.frames,
      this.#selected,
      this.#failedPreviews,
    );
    if (frameIds.length === 0) {
      this.#setStatus("Selecione ao menos um frame antes de copiar.", true);
      this.#render();
      return;
    }
    this.#setStatus("Validando todos os PNGs antes de tocar no clipboard…");
    this.#render();
    try {
      this.#review = await this.#bridge.copySelectedFramePaths(frameIds);
      this.#options.onReviewChanged?.(this.#review);
      this.#setStatus(`${frameIds.length} path${frameIds.length === 1 ? "" : "s"} copiado${frameIds.length === 1 ? "" : "s"} em ordem cronológica.`);
      this.#render();
    } catch (error: unknown) {
      this.#report(error);
    }
  }

  #report(error: unknown): void {
    this.#setStatus(
      error instanceof NativeBridgeError ? error.message : "A operação não foi concluída.",
      true,
    );
    this.#render();
  }

  #setStatus(message: string, isError = false): void {
    this.#status = message;
    this.#statusIsError = isError;
  }
}
