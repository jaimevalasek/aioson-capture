import type { CatalogFrame, CatalogItem, StorageSettings, TrashPurgeResult } from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError } from "./native-bridge";
import { closeSettingsMenu, settingsMenuMarkup } from "./editor";
import { futureSettingsNotice, validateStorageSettings } from "./settings";

export type HistoryFilter = "all" | "screenshots" | "sequences" | "keep" | "trash";

export function itemIsKept(item: CatalogItem): boolean {
  return item.frames.length > 0 && item.frames.every((frame) => frame.asset.kept);
}

export function filterHistoryItems(
  items: readonly CatalogItem[],
  query: string,
  filter: HistoryFilter,
): CatalogItem[] {
  const normalizedQuery = query.trim().toLocaleLowerCase("pt-BR");
  return [...items]
    .filter((item) => {
      const trashed = item.trashedAtMs !== null;
      if (filter === "trash") return trashed;
      if (trashed) return false;
      if (filter === "screenshots" && item.kind !== "screenshot") return false;
      if (filter === "sequences" && item.kind !== "sequence") return false;
      if (filter === "keep" && !itemIsKept(item)) return false;
      return true;
    })
    .filter((item) => {
      if (normalizedQuery.length === 0) return true;
      const haystack = [
        item.title,
        ...item.frames.map((frame) => frame.asset.path),
        ...item.permanentPaths,
      ].join("\n").toLocaleLowerCase("pt-BR");
      return haystack.includes(normalizedQuery);
    })
    .sort((left, right) => right.createdAtMs - left.createdAtMs);
}

export type BulkAction = "trash-listed" | "empty-trash";

export interface BulkConfirmCopy {
  title: string;
  body: string;
  confirmLabel: string;
  tone: "neutral" | "danger";
}

function plural(count: number, singular: string, pluralForm: string): string {
  return `${count} ${count === 1 ? singular : pluralForm}`;
}

export function bulkConfirmCopy(action: BulkAction, count: number): BulkConfirmCopy {
  if (action === "empty-trash") {
    return {
      title: `Apagar ${plural(count, "item", "itens")} definitivamente?`,
      body: "Os PNGs temporários saem do disco agora, inclusive os marcados com Keep. Cópias permanentes salvas em outra pasta não são tocadas. Não há como desfazer.",
      confirmLabel: "Apagar definitivamente",
      tone: "danger",
    };
  }
  return {
    title: `Mover ${plural(count, "item", "itens")} para a lixeira?`,
    body: "Vale só para o que está listado agora, com a busca e o filtro atuais. Nenhum arquivo é apagado: dá para restaurar item a item pelo filtro Lixeira.",
    confirmLabel: "Mover para a lixeira",
    tone: "neutral",
  };
}

export function trashPurgeMessage(result: TrashPurgeResult): string {
  if (result.deletedItems === 0 && result.pendingFiles === 0) {
    return "A lixeira já estava vazia.";
  }
  const parts = [
    `${plural(result.deletedItems, "item apagado", "itens apagados")}`,
    `${plural(result.deletedFiles, "PNG removido", "PNGs removidos")}`,
  ];
  if (result.missingFiles > 0) {
    parts.push(`${plural(result.missingFiles, "arquivo já ausente", "arquivos já ausentes")}`);
  }
  if (result.pendingFiles > 0) {
    parts.push(`${plural(result.pendingFiles, "arquivo em uso", "arquivos em uso")}; tente novamente`);
  }
  return `${parts.join(" · ")}.`;
}

export function historyEmptyMessage(
  allItemCount: number,
  query: string,
  filter: HistoryFilter,
): string {
  if (allItemCount === 0) {
    return "Sua primeira captura aparecerá aqui. Use Ctrl + Shift + 4; os PNGs permanecem no diretório local configurado.";
  }
  if (query.trim().length > 0 || filter !== "all") {
    return "Nenhum item corresponde à busca e aos filtros atuais.";
  }
  return "Nenhum item disponível no histórico recente.";
}

interface HistoryViewOptions {
  onBack: () => void;
  initialMode?: HistoryMode;
  onHotkeysRequested?: () => void;
}

export type HistoryMode = "history" | "settings";

/** Espaço mínimo entre o painel de preview, a linha ancorada e as bordas da janela. */
export const HISTORY_PREVIEW_GAP = 12;
/** Atraso antes de buscar um preview ainda não carregado, para não ler PNG ao varrer a lista. */
const HISTORY_PREVIEW_DELAY_MS = 140;
/** Limite de blob URLs mantidas em memória; as mais antigas são revogadas. */
const HISTORY_PREVIEW_CACHE_LIMIT = 24;

export interface PreviewAnchorRect {
  top: number;
  left: number;
  right: number;
  height: number;
}

export interface PreviewBox {
  width: number;
  height: number;
}

/**
 * Posiciona o preview ao lado da linha, preferindo a direita e caindo para a
 * esquerda quando não há espaço; sempre dentro da janela.
 */
export function historyPreviewPosition(
  anchor: PreviewAnchorRect,
  panel: PreviewBox,
  viewport: PreviewBox,
): { left: number; top: number } {
  const gap = HISTORY_PREVIEW_GAP;
  const rightSide = anchor.right + gap;
  const preferred = rightSide + panel.width <= viewport.width - gap
    ? rightSide
    : anchor.left - gap - panel.width;
  const maxLeft = Math.max(gap, viewport.width - gap - panel.width);
  const maxTop = Math.max(gap, viewport.height - gap - panel.height);
  const centered = anchor.top + anchor.height / 2 - panel.height / 2;
  return {
    left: Math.round(Math.max(gap, Math.min(preferred, maxLeft))),
    top: Math.round(Math.max(gap, Math.min(centered, maxTop))),
  };
}

/** Mesma escolha do backend (`CatalogItem::primary_asset`): o primeiro frame utilizável. */
export function historyPreviewFrame(item: CatalogItem): CatalogFrame | null {
  return item.frames.find((frame) => !frame.removed && !frame.missing)
    ?? item.frames.find((frame) => !frame.missing)
    ?? null;
}

export function historyPreviewCaption(item: CatalogItem): string {
  const frame = historyPreviewFrame(item);
  const kind = item.kind === "sequence"
    ? `Sequência · ${item.frames.length} frame${item.frames.length === 1 ? "" : "s"} · frame ${String(frame?.index ?? 1).padStart(2, "0")}`
    : "Screenshot";
  const size = frame === null
    ? "PNG ausente"
    : `${frame.asset.width} × ${frame.asset.height}`;
  return `${kind} · ${size} · ${dateLabel(item.createdAtMs)}`;
}

function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

function dateLabel(timestamp: number): string {
  return new Intl.DateTimeFormat("pt-BR", {
    dateStyle: "short",
    timeStyle: "short",
  }).format(new Date(timestamp));
}

export class HistoryView {
  readonly #root: HTMLElement;
  readonly #bridge: NativeBridge;
  readonly #options: HistoryViewOptions;
  #items: CatalogItem[] = [];
  #settings: StorageSettings | null = null;
  #mode: HistoryMode = "history";
  #filter: HistoryFilter = "all";
  #query = "";
  #selectedId: string | null = null;
  #loading = true;
  #error: string | null = null;
  #errorTone: "error" | "permission" = "error";
  #status = "Carregando histórico local…";
  #statusError = false;
  #mounted = false;
  #abortController: AbortController | null = null;
  #hoveredId: string | null = null;
  #hoverTimer: number | null = null;
  #previewUrls = new Map<string, string>();
  #previewFailed = new Set<string>();
  #previewLoading = new Set<string>();
  #confirm: BulkAction | null = null;

  constructor(root: HTMLElement, bridge: NativeBridge, options: HistoryViewOptions) {
    this.#root = root;
    this.#bridge = bridge;
    this.#options = options;
    this.#mode = options.initialMode ?? "history";
  }

  mount(): void {
    this.unmount();
    this.#mounted = true;
    this.#abortController = new AbortController();
    const signal = this.#abortController.signal;
    this.#root.addEventListener("click", (event) => this.#handleClick(event), { signal });
    this.#root.addEventListener("input", (event) => this.#handleInput(event), { signal });
    this.#root.addEventListener("mouseover", (event) => this.#handleHover(event), { signal });
    this.#root.addEventListener("focusin", (event) => this.#handleHover(event), { signal });
    this.#root.addEventListener("mouseleave", () => this.#clearPreview(), { signal });
    // `scroll` não borbulha: a fase de captura acompanha a rolagem da lista.
    this.#root.addEventListener("scroll", () => this.#repositionPreview(), { signal, capture: true });
    window.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        if (this.#confirm !== null) {
          event.preventDefault();
          this.#confirm = null;
          this.#render();
          return;
        }
        const settingsMenu = this.#root.querySelector<HTMLDetailsElement>('[data-role="settings-menu"]');
        if (settingsMenu?.open === true) {
          event.preventDefault();
          settingsMenu.open = false;
          return;
        }
        event.preventDefault();
        this.#options.onBack();
      }
    }, { signal });
    this.#render();
    void this.#load();
  }

  unmount(): void {
    this.#mounted = false;
    this.#abortController?.abort();
    this.#abortController = null;
    this.#cancelHoverTimer();
    this.#hoveredId = null;
    this.#dropPreviewCache();
  }

  async #load(): Promise<void> {
    this.#loading = true;
    this.#error = null;
    this.#render();
    try {
      const [items, settings] = await Promise.all([
        this.#bridge.listHistory(),
        this.#bridge.getStorageSettings(),
      ]);
      if (!this.#mounted) return;
      this.#items = items;
      this.#settings = settings;
      // O catálogo recarregado pode ter paths novos ou removidos: previews antigos saem.
      this.#dropPreviewCache();
      this.#selectedId = items.find((item) => item.trashedAtMs === null)?.id ?? items[0]?.id ?? null;
      this.#status = `${items.length} item${items.length === 1 ? "" : "s"} no catálogo local.`;
      this.#statusError = false;
    } catch (error: unknown) {
      if (!this.#mounted) return;
      this.#error = error instanceof NativeBridgeError ? error.message : "O histórico local não pôde ser carregado.";
      this.#errorTone = error instanceof NativeBridgeError && error.code === "directory_unavailable"
        ? "permission"
        : "error";
      this.#statusError = true;
    } finally {
      if (this.#mounted) {
        this.#loading = false;
        this.#render();
      }
    }
  }

  #render(): void {
    if (!this.#mounted) return;
    this.#root.className = "surface surface--editor";
    const body = this.#loading
      ? this.#statePanel("Carregando histórico", "Lendo somente os snapshots JSON locais…", "loading")
      : this.#error !== null
        ? this.#statePanel(
          this.#errorTone === "permission" ? "Diretório sem permissão" : "Histórico indisponível",
          this.#error,
          this.#errorTone,
          true,
        )
        : this.#mode === "settings" ? this.#settingsView() : this.#historyView();
    this.#root.innerHTML = `
      <section class="library-shell" aria-labelledby="library-title">
        <header class="editor-topbar">
          <div class="brand-lockup"><span class="brand-lockup__mark" aria-hidden="true"></span><div><p class="eyebrow">BIBLIOTECA LOCAL</p><h1 id="library-title">Histórico e armazenamento</h1></div></div>
          <div class="editor-topbar__actions">
            <button class="button button--ghost" data-action="library-history" type="button" aria-pressed="${this.#mode === "history"}">Histórico</button>
            <button class="button button--primary" data-action="library-back" type="button">Voltar</button>
            ${settingsMenuMarkup()}
          </div>
        </header>
        ${body}
        <footer class="editor-statusbar"><span data-tone="${this.#statusError ? "error" : "neutral"}" aria-live="polite">${escapeHtml(this.#status)}</span><span>Local · sem conta · sem upload</span></footer>
      </section>
    `;
    // O painel de hover vive fora do fluxo do render: repinta a partir do estado atual.
    this.#paintPreview();
    this.#syncConfirmDialog();
  }

  #statePanel(title: string, copy: string, tone: string, retry = false): string {
    return `<main class="library-state" data-tone="${tone}" aria-busy="${tone === "loading"}">
      <span class="empty-reticle" aria-hidden="true"></span><h2>${escapeHtml(title)}</h2><p>${escapeHtml(copy)}</p>
      ${retry ? '<button class="button button--primary" data-action="library-retry" type="button">Tentar novamente</button>' : ""}
    </main>`;
  }

  #historyView(): string {
    const filtered = filterHistoryItems(this.#items, this.#query, this.#filter);
    if (!filtered.some((item) => item.id === this.#selectedId)) this.#selectedId = filtered[0]?.id ?? null;
    const selected = filtered.find((item) => item.id === this.#selectedId) ?? null;
    const filters: Array<[HistoryFilter, string]> = [
      ["all", "Tudo"], ["screenshots", "Screenshots"], ["sequences", "Sequências"], ["keep", "Keep"], ["trash", "Lixeira"],
    ];
    const trashedCount = this.#items.filter((item) => item.trashedAtMs !== null).length;
    return `<div class="library-layout">
      <aside class="library-filters" aria-label="Filtros do histórico">
        <label class="library-search"><span>Buscar título ou path</span><input data-role="history-query" value="${escapeHtml(this.#query)}" type="search" placeholder="capture-…" /></label>
        <nav>${filters.map(([filter, label]) => `<button data-filter="${filter}" type="button" aria-pressed="${this.#filter === filter}">${label}</button>`).join("")}</nav>
        <p>${this.#items.length} item${this.#items.length === 1 ? "" : "s"} persistido${this.#items.length === 1 ? "" : "s"}</p>
        <div class="library-cleanup">
          <p class="eyebrow">LIMPEZA</p>
          <button class="button button--secondary" data-action="trash-listed" type="button" ${filtered.length === 0 || this.#filter === "trash" ? "disabled" : ""}>Mover listados (${filtered.length})</button>
          <button class="button button--ghost" data-action="empty-trash" type="button" data-tone="danger" ${trashedCount === 0 ? "disabled" : ""}>Esvaziar lixeira (${trashedCount})</button>
        </div>
      </aside>
      <main class="library-list" aria-label="Itens recentes">
        ${filtered.length === 0 ? `<div class="history-empty"><h2>${this.#items.length === 0 ? "Primeiro uso" : "Sem resultados"}</h2><p>${escapeHtml(historyEmptyMessage(this.#items.length, this.#query, this.#filter))}</p>${this.#items.length > 0 ? '<button class="button button--secondary" data-action="clear-history-filters" type="button">Limpar filtros</button>' : ""}</div>` : filtered.map((item) => this.#itemRow(item)).join("")}
      </main>
      <aside class="library-detail" aria-label="Detalhes do item">${selected === null ? "<p>Selecione um item para ver seus paths.</p>" : this.#detail(selected)}</aside>
      <div class="history-preview" data-role="history-preview" aria-hidden="true" hidden></div>
      ${this.#confirmDialog(filtered.length, trashedCount)}
    </div>`;
  }

  #confirmDialog(listedCount: number, trashedCount: number): string {
    const action = this.#confirm;
    if (action === null) return "";
    const copy = bulkConfirmCopy(action, action === "empty-trash" ? trashedCount : listedCount);
    return `<dialog class="confirm-dialog" data-role="confirm-dialog" data-tone="${copy.tone}" aria-labelledby="confirm-title">
      <h2 id="confirm-title">${escapeHtml(copy.title)}</h2>
      <p>${escapeHtml(copy.body)}</p>
      <div class="confirm-dialog__actions">
        <button class="button button--ghost" data-action="confirm-cancel" type="button">Cancelar</button>
        <button class="button button--primary" data-action="confirm-accept" type="button">${escapeHtml(copy.confirmLabel)}</button>
      </div>
    </dialog>`;
  }

  #syncConfirmDialog(): void {
    const dialog = this.#root.querySelector<HTMLDialogElement>('[data-role="confirm-dialog"]');
    if (dialog === null || dialog.open) return;
    dialog.showModal();
    dialog.querySelector<HTMLButtonElement>('[data-action="confirm-cancel"]')?.focus();
  }

  #itemRow(item: CatalogItem): string {
    const available = item.frames.filter((frame) => !frame.removed && !frame.missing).length;
    const missing = item.frames.filter((frame) => frame.missing).length;
    return `<button class="history-row" data-action="select-history-item" data-item-id="${escapeHtml(item.id)}" type="button" aria-pressed="${item.id === this.#selectedId}">
      <span class="history-row__kind">${item.kind === "sequence" ? "SEQ" : "PNG"}</span>
      <span><strong>${escapeHtml(item.title)}</strong><small>${dateLabel(item.createdAtMs)} · ${available} arquivo${available === 1 ? "" : "s"}</small></span>
      <span class="history-row__badges">${itemIsKept(item) ? "Keep" : "24 h"}${missing > 0 ? ` · ${missing} ausente${missing === 1 ? "" : "s"}` : ""}${item.pendingDelete ? " · exclusão pendente" : ""}</span>
    </button>`;
  }

  #detail(item: CatalogItem): string {
    const trashed = item.trashedAtMs !== null;
    const available = item.frames.filter((frame) => !frame.removed && !frame.missing).length;
    const hasMissing = item.frames.some((frame) => frame.missing);
    const paths = item.frames.map((frame) => `<li data-tone="${frame.missing ? "missing" : "available"}"><span>${String(frame.index).padStart(2, "0")}${frame.edited ? " · editado" : ""}${frame.missing ? " · arquivo ausente" : ""}</span><code>${escapeHtml(frame.asset.path)}</code></li>`).join("");
    return `<div class="library-detail__header"><p class="eyebrow">DETALHE</p><h2>${escapeHtml(item.title)}</h2><span>${item.kind === "sequence" ? "Sequência" : "Screenshot"} · ${dateLabel(item.createdAtMs)}</span></div>
      ${hasMissing ? '<div class="history-missing" role="status"><strong>Arquivo local ausente</strong><p>O path foi preservado. Restaure o arquivo e verifique novamente, ou abra a pasta para investigar.</p><button class="button button--secondary" data-action="history-recheck" type="button">Verificar novamente</button></div>' : ""}
      <ul class="history-paths">${paths}</ul>
      ${item.permanentPaths.length === 0 ? "" : `<div class="permanent-paths"><strong>Cópias permanentes</strong>${item.permanentPaths.map((path) => `<code>${escapeHtml(path)}</code>`).join("")}</div>`}
      <label class="permanent-destination"><span>Destino permanente</span><input data-role="permanent-destination" value="${escapeHtml(this.#settings?.permanentDirectory ?? "")}" /></label>
      <div class="library-detail__actions">
        <button class="button button--primary" data-action="history-open" data-item-id="${escapeHtml(item.id)}" type="button" ${trashed || available === 0 ? "disabled" : ""}>Reabrir</button>
        <button class="button button--secondary" data-action="history-copy" data-item-id="${escapeHtml(item.id)}" type="button" ${trashed || hasMissing ? "disabled" : ""}>Copiar path${item.frames.length === 1 ? "" : "s"}</button>
        <button class="button button--secondary" data-action="history-keep" data-item-id="${escapeHtml(item.id)}" type="button" ${trashed || hasMissing ? "disabled" : ""}>${itemIsKept(item) ? "Remover Keep" : "Keep"}</button>
        <button class="button button--secondary" data-action="history-permanent" data-item-id="${escapeHtml(item.id)}" type="button" ${trashed || hasMissing ? "disabled" : ""}>Salvar permanentemente</button>
        <button class="button button--ghost" data-action="history-folder" data-item-id="${escapeHtml(item.id)}" type="button">Abrir pasta</button>
        <button class="button button--ghost" data-action="history-trash" data-item-id="${escapeHtml(item.id)}" type="button">${trashed ? "Restaurar" : "Mover para lixeira"}</button>
      </div>`;
  }

  #settingsView(): string {
    const settings = this.#settings;
    if (settings === null) return this.#statePanel("Configurações indisponíveis", "Tente carregar novamente.", "error", true);
    return `<main class="storage-settings">
      <section><p class="eyebrow">NOVAS CAPTURAS</p><h2>Armazenamento previsível</h2><p>As alterações são persistidas localmente e valem apenas para ativos criados depois de salvar.</p></section>
      <form data-role="storage-form">
        <label><span>Retenção (horas)</span><input data-setting="retention" type="number" min="1" max="720" value="${settings.retentionHours}" /></label>
        <label><span>Diretório temporário</span><input data-setting="capture-directory" value="${escapeHtml(settings.captureDirectory)}" /></label>
        <label><span>Diretório de cópias permanentes</span><input data-setting="permanent-directory" value="${escapeHtml(settings.permanentDirectory)}" /></label>
        <button class="button button--primary" data-action="save-storage-settings" type="button">Salvar configurações</button>
        <p>${escapeHtml(futureSettingsNotice(settings))}</p>
      </form>
      <aside><strong>Limite do V1</strong><p>PowerShell, CMD, Windows Terminal e Git Bash usam os paths locais. WSL, terminal remoto, macOS, Linux e integração AIOSON não fazem parte desta versão.</p></aside>
    </main>`;
  }

  #handleHover(event: Event): void {
    const target = event.target instanceof Element ? event.target : null;
    const itemId = target?.closest<HTMLElement>(".history-row")?.dataset.itemId;
    if (itemId === undefined) {
      this.#clearPreview();
      return;
    }
    this.#hoverPreview(itemId);
  }

  #hoverPreview(itemId: string): void {
    if (this.#hoveredId === itemId) return;
    this.#cancelHoverTimer();
    this.#hoveredId = itemId;
    if (this.#previewUrls.has(itemId) || this.#previewFailed.has(itemId)) {
      this.#paintPreview();
      return;
    }
    this.#hidePreviewPanel();
    this.#hoverTimer = window.setTimeout(() => {
      this.#hoverTimer = null;
      if (this.#hoveredId !== itemId || !this.#mounted) return;
      this.#paintPreview();
      void this.#loadPreview(itemId);
    }, HISTORY_PREVIEW_DELAY_MS);
  }

  async #loadPreview(itemId: string): Promise<void> {
    if (this.#previewLoading.has(itemId)) return;
    this.#previewLoading.add(itemId);
    try {
      const buffer = await this.#bridge.readHistoryItemPreview(itemId);
      if (!this.#mounted) return;
      this.#cachePreview(itemId, URL.createObjectURL(new Blob([buffer], { type: "image/png" })));
      this.#previewFailed.delete(itemId);
    } catch {
      if (!this.#mounted) return;
      this.#previewFailed.add(itemId);
    } finally {
      this.#previewLoading.delete(itemId);
    }
    if (this.#mounted && this.#hoveredId === itemId) this.#paintPreview();
  }

  #cachePreview(itemId: string, url: string): void {
    const previous = this.#previewUrls.get(itemId);
    if (previous !== undefined) URL.revokeObjectURL(previous);
    this.#previewUrls.set(itemId, url);
    while (this.#previewUrls.size > HISTORY_PREVIEW_CACHE_LIMIT) {
      const oldest = this.#previewUrls.keys().next();
      if (oldest.done === true) break;
      URL.revokeObjectURL(this.#previewUrls.get(oldest.value) ?? "");
      this.#previewUrls.delete(oldest.value);
    }
  }

  #dropPreviewCache(): void {
    for (const url of this.#previewUrls.values()) URL.revokeObjectURL(url);
    this.#previewUrls.clear();
    this.#previewFailed.clear();
  }

  #clearPreview(): void {
    this.#cancelHoverTimer();
    this.#hoveredId = null;
    this.#hidePreviewPanel();
  }

  #cancelHoverTimer(): void {
    if (this.#hoverTimer === null) return;
    window.clearTimeout(this.#hoverTimer);
    this.#hoverTimer = null;
  }

  #previewPanel(): HTMLElement | null {
    return this.#root.querySelector<HTMLElement>('[data-role="history-preview"]');
  }

  #rowElement(itemId: string): HTMLElement | null {
    return [...this.#root.querySelectorAll<HTMLElement>(".history-row")]
      .find((row) => row.dataset.itemId === itemId) ?? null;
  }

  #hidePreviewPanel(): void {
    const panel = this.#previewPanel();
    if (panel === null) return;
    panel.hidden = true;
    panel.innerHTML = "";
  }

  #paintPreview(): void {
    const panel = this.#previewPanel();
    if (panel === null) return;
    const itemId = this.#hoveredId;
    const item = itemId === null ? undefined : this.#items.find((candidate) => candidate.id === itemId);
    const row = itemId === null ? null : this.#rowElement(itemId);
    // Com o atraso ainda pendente nada aparece: varrer a lista não pisca painéis.
    if (this.#hoverTimer !== null || itemId === null || item === undefined || row === null) {
      this.#hidePreviewPanel();
      return;
    }
    const url = this.#previewUrls.get(itemId);
    if (url === undefined && !this.#previewFailed.has(itemId)) {
      // Recarregar o histórico descarta o cache: retoma a busca em vez de
      // deixar "Carregando…" preso enquanto o cursor não sai da linha.
      void this.#loadPreview(itemId);
    }
    const body = this.#previewFailed.has(itemId)
      ? '<p class="history-preview__state">Preview indisponível: o PNG não está no path registrado.</p>'
      : url === undefined
        ? '<p class="history-preview__state">Carregando preview…</p>'
        : `<img src="${escapeHtml(url)}" alt="" />`;
    panel.innerHTML = `${body}<p class="history-preview__caption">${escapeHtml(item.title)} · ${escapeHtml(historyPreviewCaption(item))}</p>`;
    panel.hidden = false;
    this.#positionPreview(row, panel);
    // A altura só é definitiva depois que o PNG decodifica; reposiciona uma vez.
    panel.querySelector("img")?.addEventListener("load", () => {
      if (this.#hoveredId === itemId) this.#positionPreview(row, panel);
    }, { once: true });
  }

  #repositionPreview(): void {
    const panel = this.#previewPanel();
    if (panel === null || panel.hidden || this.#hoveredId === null) return;
    const row = this.#rowElement(this.#hoveredId);
    if (row === null) {
      this.#clearPreview();
      return;
    }
    this.#positionPreview(row, panel);
  }

  #positionPreview(row: HTMLElement, panel: HTMLElement): void {
    const anchor = row.getBoundingClientRect();
    const position = historyPreviewPosition(
      { top: anchor.top, left: anchor.left, right: anchor.right, height: anchor.height },
      { width: panel.offsetWidth, height: panel.offsetHeight },
      { width: window.innerWidth, height: window.innerHeight },
    );
    panel.style.left = `${position.left}px`;
    panel.style.top = `${position.top}px`;
  }

  #handleInput(event: Event): void {
    const input = event.target instanceof HTMLInputElement ? event.target : null;
    if (input?.dataset.role === "history-query") {
      this.#query = input.value;
      this.#render();
      const replacement = this.#root.querySelector<HTMLInputElement>('[data-role="history-query"]');
      replacement?.focus();
      replacement?.setSelectionRange(this.#query.length, this.#query.length);
    }
  }

  #handleClick(event: Event): void {
    const action = event.target instanceof Element ? event.target.closest<HTMLElement>("[data-action], [data-filter]") : null;
    if (action === null) return;
    const filter = action.dataset.filter as HistoryFilter | undefined;
    if (filter !== undefined) {
      this.#filter = filter;
      this.#render();
      return;
    }
    const itemId = action.dataset.itemId;
    switch (action.dataset.action) {
      case "library-back": this.#options.onBack(); return;
      case "library-history": this.#mode = "history"; this.#render(); return;
      case "open-storage": this.#mode = "settings"; this.#render(); return;
      case "open-hotkeys": closeSettingsMenu(this.#root); this.#options.onHotkeysRequested?.(); return;
      case "library-retry": void this.#load(); return;
      case "history-recheck": void this.#load(); return;
      case "clear-history-filters": this.#filter = "all"; this.#query = ""; this.#render(); return;
      case "trash-listed": this.#confirm = "trash-listed"; this.#clearPreview(); this.#render(); return;
      case "empty-trash": this.#confirm = "empty-trash"; this.#clearPreview(); this.#render(); return;
      case "confirm-cancel": this.#confirm = null; this.#render(); return;
      case "confirm-accept": {
        const pending = this.#confirm;
        this.#confirm = null;
        this.#render();
        if (pending === "trash-listed") void this.#trashListed();
        if (pending === "empty-trash") void this.#emptyTrash();
        return;
      }
      case "select-history-item": this.#selectedId = itemId ?? null; this.#render(); return;
      case "history-open": if (itemId !== undefined) void this.#run(() => this.#bridge.openHistoryItem(itemId), "Item reaberto no editor."); return;
      case "history-copy": if (itemId !== undefined) void this.#updateItem(() => this.#bridge.copyHistoryItemPaths(itemId), "Caminho(s) copiado(s); TTL renovado."); return;
      case "history-keep": if (itemId !== undefined) {
        const item = this.#items.find((candidate) => candidate.id === itemId);
        if (item !== undefined) void this.#updateItem(() => this.#bridge.setHistoryItemKept(itemId, !itemIsKept(item)), itemIsKept(item) ? "Keep removido." : "Item mantido sem expiração.");
      } return;
      case "history-trash": if (itemId !== undefined) {
        const item = this.#items.find((candidate) => candidate.id === itemId);
        if (item !== undefined) void this.#updateItem(() => this.#bridge.setHistoryItemTrashed(itemId, item.trashedAtMs === null), item.trashedAtMs === null ? "Item movido para a lixeira." : "Item restaurado.");
      } return;
      case "history-permanent": if (itemId !== undefined) {
        const destination = this.#root.querySelector<HTMLInputElement>('[data-role="permanent-destination"]')?.value;
        void this.#updateItem(() => this.#bridge.saveHistoryItemPermanently(itemId, destination), "Cópia permanente criada; o temporário foi preservado.");
      } return;
      case "history-folder": if (itemId !== undefined) void this.#run(() => this.#bridge.openHistoryItemFolder(itemId), "Pasta aberta no Explorer."); return;
      case "save-storage-settings": void this.#saveSettings(); return;
      default: return;
    }
  }

  async #trashListed(): Promise<void> {
    const ids = filterHistoryItems(this.#items, this.#query, this.#filter).map((item) => item.id);
    if (ids.length === 0) return;
    await this.#run(
      async () => { this.#items = await this.#bridge.setHistoryItemsTrashed(ids, true); },
      `${ids.length} item${ids.length === 1 ? "" : "s"} movido${ids.length === 1 ? "" : "s"} para a lixeira.`,
    );
  }

  async #emptyTrash(): Promise<void> {
    let message = "A lixeira já estava vazia.";
    await this.#run(async () => {
      const result = await this.#bridge.emptyHistoryTrash();
      this.#items = result.items;
      this.#clearPreview();
      this.#dropPreviewCache();
      message = trashPurgeMessage(result);
    }, () => message);
  }

  async #run<T>(operation: () => Promise<T>, success: string | (() => string)): Promise<void> {
    this.#status = "Concluindo operação local…";
    this.#statusError = false;
    this.#render();
    try {
      await operation();
      this.#status = typeof success === "string" ? success : success();
    } catch (error: unknown) {
      this.#status = error instanceof NativeBridgeError ? error.message : "A operação não foi concluída.";
      this.#statusError = true;
    }
    if (this.#mounted) this.#render();
  }

  async #updateItem(operation: () => Promise<CatalogItem>, success: string): Promise<void> {
    await this.#run(async () => {
      const updated = await operation();
      this.#items = this.#items.map((item) => item.id === updated.id ? updated : item);
      return updated;
    }, success);
  }

  async #saveSettings(): Promise<void> {
    const retention = this.#root.querySelector<HTMLInputElement>('[data-setting="retention"]');
    const captureDirectory = this.#root.querySelector<HTMLInputElement>('[data-setting="capture-directory"]');
    const permanentDirectory = this.#root.querySelector<HTMLInputElement>('[data-setting="permanent-directory"]');
    if (this.#settings === null || retention === null || captureDirectory === null || permanentDirectory === null) return;
    const candidate: StorageSettings = {
      version: this.#settings.version,
      retentionHours: Number(retention.value),
      captureDirectory: captureDirectory.value.trim(),
      permanentDirectory: permanentDirectory.value.trim(),
    };
    const error = validateStorageSettings(candidate);
    if (error !== null) {
      this.#status = error;
      this.#statusError = true;
      this.#render();
      return;
    }
    await this.#run(async () => {
      this.#settings = await this.#bridge.saveStorageSettings(candidate);
    }, futureSettingsNotice(candidate));
  }
}
