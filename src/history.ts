import type {
  AutostartState,
  CatalogFrame,
  CatalogItem,
  StorageSettings,
  TrashPurgeResult,
} from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError, isNativeRuntime } from "./native-bridge";
import { closeSettingsMenu, settingsMenuMarkup } from "./editor";
import { formatHotkey } from "./hotkeys";
import { appChromeMarkup, wireAppChrome } from "./chrome";
import { buildViewerDeck, stepViewer, viewerCaption, type ViewerSlide } from "./viewer";
import { futureSettingsNotice, validateStorageSettings } from "./settings";

export type HistoryFilter = "all" | "screenshots" | "sequences" | "videos" | "keep" | "trash";

export function itemIsKept(item: CatalogItem): boolean {
  return item.frames.length > 0 && item.frames.every((frame) => frame.asset.kept);
}

/**
 * Duração de um item de vídeo, no formato que o operador lê de relance. Uma
 * gravação em curso ainda não tem duração, e uma interrompida por queda nunca
 * terá: dizer "0:00" nos dois casos seria afirmar que nada foi gravado.
 */
export function videoDetailLabel(item: CatalogItem): string {
  const video = item.video ?? null;
  if (video === null) return "Vídeo";
  if (video.status === "recording") return "Vídeo · gravando";
  const megabytes = video.sizeBytes / (1024 * 1024);
  const size = `${megabytes.toFixed(megabytes >= 100 ? 0 : 1)} MB`;
  if (video.durationMs === 0) return `Vídeo · interrompido · ${size}`;
  const totalSeconds = Math.round(video.durationMs / 1_000);
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `Vídeo · ${minutes}:${String(seconds).padStart(2, "0")} · ${size}`;
}

/**
 * Vídeo nunca vai para o editor de imagem nem para o visualizador embutido
 * (RULE-video-recording-13). O destino de um item de vídeo é o player do
 * sistema, e é isso que o rótulo do botão precisa dizer.
 */
export function itemIsPlayable(item: CatalogItem): boolean {
  return item.kind === "video";
}

/**
 * Item que ainda serve para alguma coisa: tem pelo menos um frame desenhável e
 * não está na lixeira. Vale tanto para o visualizador quanto para abrir no
 * editor, que é a mesma condição — a lixeira preserva o path, mas o item não
 * volta ao consumo antes de ser restaurado.
 */
export function itemIsUsable(item: CatalogItem): boolean {
  return item.trashedAtMs === null
    && item.frames.some((frame) => !frame.missing && !frame.removed);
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
      if (filter === "videos" && item.kind !== "video") return false;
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
  screenshotHotkey = "o atalho de captura",
): string {
  if (allItemCount === 0) {
    return `Sua primeira captura aparecerá aqui. Use ${screenshotHotkey}; os PNGs permanecem no diretório local configurado.`;
  }
  if (query.trim().length > 0 || filter !== "all") {
    return "Nenhum item corresponde à busca e aos filtros atuais.";
  }
  return "Nenhum item disponível no histórico recente.";
}

export interface AutostartCopy {
  summary: string;
  tone: "neutral" | "error";
}

/**
 * O texto sob o toggle descreve o que o registro do Windows realmente tem. Uma
 * recusa aparece como erro e o toggle continua refletindo o estado real —
 * AC-SUBSCRIBER-GATE-AUTOSTART-CONTROL-01 e -02.
 */
export function autostartCopy(state: AutostartState | null): AutostartCopy {
  if (state === null) {
    return { summary: "Lendo a inicialização do Windows…", tone: "neutral" };
  }
  if (state.lastError !== null) {
    return { summary: state.lastError, tone: "error" };
  }
  return {
    summary: state.enabled
      ? "O app sobe no seu login, direto no tray, sem abrir janela."
      : "O app só abre quando você o executa.",
    tone: "neutral",
  };
}

interface HistoryViewOptions {
  onBack: () => void;
  initialMode?: HistoryMode;
  onHotkeysRequested?: () => void;
  onAccountRequested?: () => void;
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
    : item.kind === "video"
      ? videoDetailLabel(item)
      : "Screenshot";
  const size = frame === null
    ? `${item.kind === "video" ? "Vídeo" : "PNG"} ausente`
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
  #autostart: AutostartState | null = null;
  #mode: HistoryMode = "history";
  #filter: HistoryFilter = "all";
  #query = "";
  #selectedId: string | null = null;
  #loading = true;
  #error: string | null = null;
  #errorTone: "error" | "permission" = "error";
  #status = "Carregando histórico local…";
  #statusError = false;
  /** Atalho de captura formatado para a dica do estado vazio. */
  #screenshotHotkey = "o atalho de captura";
  #mounted = false;
  #abortController: AbortController | null = null;
  #hoveredId: string | null = null;
  #hoverTimer: number | null = null;
  #previewUrls = new Map<string, string>();
  #previewFailed = new Set<string>();
  #previewLoading = new Set<string>();
  #confirm: BulkAction | null = null;
  #viewerDeck: ViewerSlide[] = [];
  /** `null` significa fechado; o visualizador não guarda estado entre aberturas. */
  #viewerIndex: number | null = null;
  #viewerUrl: string | null = null;
  #viewerError: string | null = null;
  #viewerLoading = false;
  /** Uma abertura por vez: a resposta de uma navegação antiga não pode repintar. */
  #viewerRevision = 0;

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
    this.#root.addEventListener("dblclick", (event) => this.#handleDoubleClick(event), { signal });
    this.#root.addEventListener("mouseover", (event) => this.#handleHover(event), { signal });
    this.#root.addEventListener("focusin", (event) => this.#handleHover(event), { signal });
    this.#root.addEventListener("mouseleave", () => this.#clearPreview(), { signal });
    // `scroll` não borbulha: a fase de captura acompanha a rolagem da lista.
    this.#root.addEventListener("scroll", () => this.#repositionPreview(), { signal, capture: true });
    wireAppChrome(this.#root, this.#bridge, {
      onCapture: () => void this.#run(
        async () => { await this.#bridge.beginRegionCapture(); },
        "Selecione a região na tela.",
      ),
      onRecord: () => void this.#run(
        async () => { await this.#bridge.beginRecording(); },
        "Selecione a região que será gravada.",
      ),
      onVideo: () => void this.#run(
        async () => { await this.#bridge.beginVideoRecording(); },
        "Selecione a região do vídeo.",
      ),
    }, signal);
    window.addEventListener("keydown", (event) => {
      // O visualizador é modal: enquanto está aberto ele fica com as setas e com
      // o Escape, senão o Escape sairia da tela por baixo dele.
      if (this.#viewerIndex !== null) {
        switch (event.key) {
          case "Escape": event.preventDefault(); this.#closeViewer(); return;
          case "ArrowRight": event.preventDefault(); this.#moveViewer(1); return;
          case "ArrowLeft": event.preventDefault(); this.#moveViewer(-1); return;
          case "Home": event.preventDefault(); this.#goToSlide(0); return;
          case "End": event.preventDefault(); this.#goToSlide(this.#viewerDeck.length - 1); return;
          default: return;
        }
      }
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
    this.#dropViewerImage();
  }

  async #load(): Promise<void> {
    this.#loading = true;
    this.#error = null;
    this.#render();
    try {
      const [items, settings, autostart, hotkeys] = await Promise.all([
        this.#bridge.listHistory(),
        this.#bridge.getStorageSettings(),
        // A inicialização é lida do registro; uma falha aqui não impede o
        // histórico de carregar.
        this.#bridge.getAutostartState().catch(() => null),
        // A dica do estado vazio usa o atalho realmente configurado.
        this.#bridge.getHotkeySettings().catch(() => null),
      ]);
      if (!this.#mounted) return;
      this.#items = items;
      this.#settings = settings;
      this.#autostart = autostart;
      if (hotkeys !== null) this.#screenshotHotkey = formatHotkey(hotkeys.screenshot);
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
        ${appChromeMarkup({ windowControls: isNativeRuntime() })}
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
        ${this.#viewerMarkup()}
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
      ["all", "Tudo"], ["screenshots", "Screenshots"], ["sequences", "Sequências"], ["videos", "Vídeos"], ["keep", "Keep"], ["trash", "Lixeira"],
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
        ${filtered.length === 0 ? `<div class="history-empty"><h2>${this.#items.length === 0 ? "Primeiro uso" : "Sem resultados"}</h2><p>${escapeHtml(historyEmptyMessage(this.#items.length, this.#query, this.#filter, this.#screenshotHotkey))}</p>${this.#items.length > 0 ? '<button class="button button--secondary" data-action="clear-history-filters" type="button">Limpar filtros</button>' : ""}</div>` : filtered.map((item) => this.#itemRow(item)).join("")}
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
    const openHint = itemIsPlayable(item) ? "Duplo clique abre no player" : "Duplo clique abre no editor";
    const kindBadge = item.kind === "sequence" ? "SEQ" : item.kind === "video" ? "MP4" : "PNG";
    return `<button class="history-row" data-action="select-history-item" data-item-id="${escapeHtml(item.id)}" type="button" aria-pressed="${item.id === this.#selectedId}" title="${itemIsUsable(item) ? openHint : "Item indisponível: restaure da lixeira ou verifique o arquivo"}">
      <span class="history-row__kind" data-kind="${escapeHtml(item.kind)}">${kindBadge}</span>
      <span><strong>${escapeHtml(item.title)}</strong><small>${dateLabel(item.createdAtMs)} · ${available} arquivo${available === 1 ? "" : "s"}</small></span>
      <span class="history-row__badges">${itemIsKept(item) ? "Keep" : "24 h"}${missing > 0 ? ` · ${missing} ausente${missing === 1 ? "" : "s"}` : ""}${item.pendingDelete ? " · exclusão pendente" : ""}</span>
    </button>`;
  }

  #detail(item: CatalogItem): string {
    const trashed = item.trashedAtMs !== null;
    const hasMissing = item.frames.some((frame) => frame.missing);
    const paths = item.frames.map((frame) => `<li data-tone="${frame.missing ? "missing" : "available"}"><span>${String(frame.index).padStart(2, "0")}${frame.edited ? " · editado" : ""}${frame.missing ? " · arquivo ausente" : ""}</span><code>${escapeHtml(frame.asset.path)}</code></li>`).join("");
    const playable = itemIsPlayable(item);
    const kindLabel = item.kind === "sequence"
      ? "Sequência"
      : item.kind === "video"
        ? videoDetailLabel(item)
        : "Screenshot";
    return `<div class="library-detail__header"><p class="eyebrow">DETALHE</p><h2>${escapeHtml(item.title)}</h2><span>${escapeHtml(kindLabel)} · ${dateLabel(item.createdAtMs)}</span></div>
      ${hasMissing ? '<div class="history-missing" role="status"><strong>Arquivo local ausente</strong><p>O path foi preservado. Restaure o arquivo e verifique novamente, ou abra a pasta para investigar.</p><button class="button button--secondary" data-action="history-recheck" type="button">Verificar novamente</button></div>' : ""}
      <ul class="history-paths">${paths}</ul>
      ${item.permanentPaths.length === 0 ? "" : `<div class="permanent-paths"><strong>Cópias permanentes</strong>${item.permanentPaths.map((path) => `<code>${escapeHtml(path)}</code>`).join("")}</div>`}
      <label class="permanent-destination"><span>Destino permanente</span><input data-role="permanent-destination" value="${escapeHtml(this.#settings?.permanentDirectory ?? "")}" /></label>
      <div class="library-detail__actions">
        ${playable
          ? `<button class="button button--primary" data-action="history-open" data-item-id="${escapeHtml(item.id)}" type="button" ${itemIsUsable(item) ? "" : "disabled"}>Reproduzir</button>`
          : `<button class="button button--primary" data-action="history-view" data-item-id="${escapeHtml(item.id)}" type="button" ${itemIsUsable(item) ? "" : "disabled"}>Visualizar</button>
        <button class="button button--secondary" data-action="history-open" data-item-id="${escapeHtml(item.id)}" type="button" ${itemIsUsable(item) ? "" : "disabled"}>Abrir no editor</button>`}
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
    const autostart = autostartCopy(this.#autostart);
    return `<main class="storage-settings">
      <section><p class="eyebrow">NOVAS CAPTURAS</p><h2>Armazenamento previsível</h2><p>As alterações são persistidas localmente e valem apenas para ativos criados depois de salvar.</p>
        <div class="autostart-control">
          <p class="eyebrow">INICIALIZAÇÃO</p>
          <label class="autostart-toggle"><input data-role="autostart-toggle" type="checkbox" ${this.#autostart?.enabled === true ? "checked" : ""} ${this.#autostart === null ? "disabled" : ""} /><span>Iniciar com o Windows</span></label>
          <p data-role="autostart-summary" data-tone="${autostart.tone}">${escapeHtml(autostart.summary)}</p>
        </div>
      </section>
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

  /**
   * Selecionar troca o destaque das linhas e repinta só o painel de detalhe.
   *
   * Repintar a tela inteira aqui quebrava o duplo clique: o `innerHTML` do render
   * destrói a linha clicada, então o segundo clique cai num nó recém-criado e o
   * navegador não encontra mais um ancestral comum vivo entre os dois — o
   * `dblclick` nunca chega à linha. Também custava a rolagem da lista a cada
   * clique.
   */
  #selectItem(itemId: string): void {
    if (this.#selectedId === itemId) return;
    this.#selectedId = itemId;
    for (const row of this.#root.querySelectorAll<HTMLElement>(".history-row")) {
      row.setAttribute("aria-pressed", String(row.dataset.itemId === itemId));
    }
    const detail = this.#root.querySelector<HTMLElement>(".library-detail");
    if (detail === null) return;
    const selected = this.#items.find((item) => item.id === itemId);
    detail.innerHTML = selected === undefined
      ? "<p>Selecione um item para ver seus paths.</p>"
      : this.#detail(selected);
  }

  /**
   * Duplo clique na linha faz o mesmo que "Abrir no editor": um screenshot volta
   * para o editor e uma sequência abre a revisão de frames, que é onde se escolhe
   * quais prints copiar. O botão continua no detalhe — o gesto não se anuncia
   * sozinho e não existe para quem navega por teclado.
   */
  #handleDoubleClick(event: Event): void {
    if (this.#viewerIndex !== null) return;
    const target = event.target instanceof Element ? event.target : null;
    const itemId = target?.closest<HTMLElement>(".history-row")?.dataset.itemId;
    if (itemId === undefined) return;
    event.preventDefault();
    this.#openInEditor(itemId);
  }

  /**
   * Caminho único do botão de abrir e do duplo clique. O destino depende do
   * tipo: screenshot volta ao editor, sequência abre a revisão de frames e
   * vídeo vai para o player do sistema (RULE-video-recording-13). Quem decide
   * é o backend, pelo `kind` do item; aqui só muda o que a tela promete.
   */
  #openInEditor(itemId: string): void {
    const item = this.#items.find((candidate) => candidate.id === itemId);
    if (item === undefined || !itemIsUsable(item)) {
      const playable = item !== undefined && itemIsPlayable(item);
      this.#status = item?.trashedAtMs == null
        ? `Este item não tem ${playable ? "vídeo" : "PNG"} disponível para abrir.`
        : "Restaure o item da lixeira antes de abri-lo.";
      this.#statusError = true;
      this.#render();
      return;
    }
    void this.#run(
      () => this.#bridge.openHistoryItem(itemId),
      itemIsPlayable(item) ? "Vídeo aberto no player do sistema." : "Item reaberto no editor.",
    );
  }

  #handleHover(event: Event): void {
    // Com o visualizador aberto o preview de hover não tem para onde apontar: a
    // lista está atrás do overlay.
    if (this.#viewerIndex !== null) {
      return;
    }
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

  #viewerMarkup(): string {
    const index = this.#viewerIndex;
    if (index === null) {
      return "";
    }
    const caption = viewerCaption(this.#viewerDeck, index);
    const slide = this.#viewerDeck[index];
    const stage = this.#viewerError !== null
      ? `<p class="history-viewer__state" role="alert">${escapeHtml(this.#viewerError)}</p>`
      : this.#viewerUrl === null
        ? '<p class="history-viewer__state">Carregando imagem…</p>'
        : `<img class="history-viewer__image" src="${this.#viewerUrl}" alt="${escapeHtml(caption.detail)}" />`;
    return `
      <div class="history-viewer" data-role="history-viewer" role="dialog" aria-modal="true" aria-label="Visualizador de capturas">
        <div class="history-viewer__backdrop" data-action="viewer-close"></div>
        <div class="history-viewer__panel">
          <header class="history-viewer__header">
            <div>
              <p class="eyebrow">${escapeHtml(caption.position)}</p>
              <h2>${escapeHtml(caption.detail)}</h2>
            </div>
            <button class="button button--ghost" data-action="viewer-close" type="button">Fechar</button>
          </header>
          <div class="history-viewer__stage" data-busy="${this.#viewerLoading}">
            <button class="viewer-step" data-action="viewer-prev" type="button" aria-label="Captura anterior" title="Anterior (seta esquerda)" ${index === 0 ? "disabled" : ""}>‹</button>
            ${stage}
            <button class="viewer-step" data-action="viewer-next" type="button" aria-label="Próxima captura" title="Próxima (seta direita)" ${index >= this.#viewerDeck.length - 1 ? "disabled" : ""}>›</button>
          </div>
          <footer class="history-viewer__footer">
            <code>${escapeHtml(slide?.path ?? "")}</code>
            <button class="button button--primary" data-action="viewer-edit" type="button" ${slide === undefined ? "disabled" : ""}>Abrir no editor</button>
          </footer>
        </div>
      </div>
    `;
  }

  /**
   * O baralho é montado a partir da lista visível, então avançar respeita a busca
   * e o filtro que o usuário deixou na tela.
   */
  #openViewer(itemId: string): void {
    // O duplo clique alcança linhas que o botão "Visualizar" mostra desabilitadas,
    // inclusive as da lixeira: a mesma regra vale para os dois caminhos.
    const item = this.#items.find((candidate) => candidate.id === itemId);
    if (item !== undefined && itemIsPlayable(item)) {
      // O visualizador desenha `<img>`; um `.mp4` ali só produziria uma imagem
      // quebrada. Vídeo tem destino próprio (RULE-video-recording-13).
      this.#openInEditor(itemId);
      return;
    }
    if (item === undefined || !itemIsUsable(item)) {
      this.#status = item?.trashedAtMs == null
        ? "Este item não tem PNG disponível para visualizar."
        : "Restaure o item da lixeira antes de visualizá-lo.";
      this.#statusError = true;
      this.#render();
      return;
    }
    // Baralho do item clicado: as setas percorrem os frames desta captura e param
    // nela. `itemIsUsable` já garantiu que sobra pelo menos um frame.
    this.#viewerDeck = buildViewerDeck(item);
    this.#clearPreview();
    this.#viewerIndex = 0;
    this.#viewerError = null;
    this.#render();
    void this.#loadViewerImage();
  }

  #closeViewer(): void {
    this.#viewerIndex = null;
    this.#viewerDeck = [];
    this.#viewerRevision += 1;
    this.#viewerLoading = false;
    this.#viewerError = null;
    this.#dropViewerImage();
    this.#render();
  }

  #moveViewer(delta: number): void {
    if (this.#viewerIndex === null) return;
    this.#goToSlide(stepViewer(this.#viewerIndex, delta, this.#viewerDeck.length));
  }

  #goToSlide(next: number): void {
    if (this.#viewerIndex === null || next === this.#viewerIndex) return;
    this.#viewerIndex = next;
    this.#viewerError = null;
    this.#dropViewerImage();
    this.#render();
    void this.#loadViewerImage();
  }

  async #loadViewerImage(): Promise<void> {
    const index = this.#viewerIndex;
    const slide = index === null ? undefined : this.#viewerDeck[index];
    if (slide === undefined) return;
    const revision = ++this.#viewerRevision;
    this.#viewerLoading = true;
    try {
      const bytes = await this.#bridge.readHistoryFrameImage(slide.itemId, slide.frameId);
      if (!this.#mounted || revision !== this.#viewerRevision) return;
      this.#dropViewerImage();
      this.#viewerUrl = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
    } catch (error: unknown) {
      if (!this.#mounted || revision !== this.#viewerRevision) return;
      this.#viewerError = error instanceof NativeBridgeError
        ? error.message
        : "A imagem deste frame não pôde ser lida.";
    } finally {
      if (this.#mounted && revision === this.#viewerRevision) {
        this.#viewerLoading = false;
        this.#render();
      }
    }
  }

  #dropViewerImage(): void {
    if (this.#viewerUrl !== null) {
      URL.revokeObjectURL(this.#viewerUrl);
      this.#viewerUrl = null;
    }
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
    if (input?.dataset.role === "autostart-toggle") {
      // Vale no ato e é independente do formulário de armazenamento.
      void this.#applyAutostart(input.checked);
      return;
    }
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
      case "open-account": closeSettingsMenu(this.#root); this.#options.onAccountRequested?.(); return;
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
      case "select-history-item": if (itemId !== undefined) this.#selectItem(itemId); return;
      case "history-view": if (itemId !== undefined) this.#openViewer(itemId); return;
      case "viewer-close": this.#closeViewer(); return;
      case "viewer-prev": this.#moveViewer(-1); return;
      case "viewer-next": this.#moveViewer(1); return;
      case "viewer-edit": {
        const slide = this.#viewerIndex === null ? undefined : this.#viewerDeck[this.#viewerIndex];
        if (slide === undefined) return;
        const target = slide.itemId;
        this.#closeViewer();
        void this.#run(() => this.#bridge.openHistoryItem(target), "Item reaberto no editor.");
        return;
      }
      case "history-open": if (itemId !== undefined) this.#openInEditor(itemId); return;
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

  /**
   * O toggle nunca fica ligado por conta própria: o estado renderizado é sempre
   * o que o Rust releu do registro depois da escrita.
   */
  async #applyAutostart(requested: boolean): Promise<void> {
    try {
      this.#autostart = await this.#bridge.setAutostartEnabled(requested);
      this.#status = autostartCopy(this.#autostart).summary;
      this.#statusError = this.#autostart.lastError !== null;
    } catch (error: unknown) {
      this.#autostart = {
        enabled: false,
        lastError: error instanceof NativeBridgeError
          ? error.message
          : "A inicialização automática não pôde ser alterada.",
      };
      this.#status = this.#autostart.lastError ?? "";
      this.#statusError = true;
    }
    if (this.#mounted) this.#render();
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
