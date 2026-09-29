import type { VideoAsset, VideoResult } from "./models";
import type { NativeBridge } from "./native-bridge";
import { NativeBridgeError, isNativeRuntime } from "./native-bridge";
import { appChromeMarkup, wireAppChrome } from "./chrome";
import { closeSettingsMenu, settingsMenuMarkup } from "./editor";

/**
 * Estado "vídeo pronto". Substitui a revisão de frames para o vídeo: ela existe
 * para escolher PNGs e não tem o que decidir aqui (RULE-video-recording-13). O
 * que o operador precisa é o custo do que gravou e o path para colar.
 */

/** Duração no formato que o operador lê de relance, não em milissegundos. */
export function videoDurationLabel(durationMs: number): string {
  const totalSeconds = Math.max(0, durationMs) / 1_000;
  if (totalSeconds < 60) {
    return `${totalSeconds.toFixed(1)} s`;
  }
  const rounded = Math.round(totalSeconds);
  const minutes = Math.floor(rounded / 60);
  const seconds = rounded % 60;
  return `${minutes}:${String(seconds).padStart(2, "0")}`;
}

/** Tamanho em disco na maior unidade que ainda mostra um dígito significativo. */
export function videoSizeLabel(sizeBytes: number): string {
  const bytes = Math.max(0, sizeBytes);
  if (bytes < 1_024) {
    return `${bytes} B`;
  }
  const units = ["KB", "MB", "GB"] as const;
  let value = bytes / 1_024;
  let unit = 0;
  while (value >= 1_024 && unit < units.length - 1) {
    value /= 1_024;
    unit += 1;
  }
  return `${value.toFixed(value >= 100 ? 0 : 1)} ${units[unit]}`;
}

/**
 * O mesmo formato entre aspas que os PNGs usam, para colar direto no terminal
 * (AC-video-recording-08). O texto que o operador vê é o mesmo que o clipboard
 * recebe do processo nativo.
 */
export function videoPathPreview(path: string): string {
  return `"${path}"`;
}

export function videoStatusCopy(result: VideoResult): string {
  if (result.status === "empty") {
    return result.failure?.message ?? "A gravação terminou sem registrar imagem.";
  }
  if (result.status === "partial") {
    return (
      result.failure?.message ??
      "A gravação foi interrompida; o vídeo até o ponto gravado foi preservado."
    );
  }
  return "Vídeo pronto para colar no terminal ou enviar por WhatsApp e Telegram.";
}

/** Sem arquivo em disco não há o que copiar nem pasta para abrir. */
export function videoHasFile(result: VideoResult): boolean {
  return result.status !== "empty" && result.asset.sizeBytes > 0;
}

function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#039;");
}

export interface VideoReadyViewOptions {
  onHistoryRequested?: () => void;
  onHotkeysRequested?: () => void;
  onStorageRequested?: () => void;
  onAccountRequested?: () => void;
}

export class VideoReadyView {
  readonly #root: HTMLElement;
  readonly #bridge: NativeBridge;
  readonly #options: VideoReadyViewOptions;
  #result: VideoResult;
  #status: string | null = null;
  #statusIsError = false;
  #abortController: AbortController | null = null;
  #mounted = false;

  constructor(
    root: HTMLElement,
    bridge: NativeBridge,
    result: VideoResult,
    options: VideoReadyViewOptions = {},
  ) {
    this.#root = root;
    this.#bridge = bridge;
    this.#result = result;
    this.#options = options;
  }

  mount(): void {
    this.unmount();
    this.#mounted = true;
    this.#abortController = new AbortController();
    const signal = this.#abortController.signal;
    this.#root.addEventListener("click", (event) => this.#handleClick(event), { signal });
    wireAppChrome(
      this.#root,
      this.#bridge,
      {
        onCapture: () =>
          void this.#bridge.beginRegionCapture().catch((error: unknown) => this.#report(error)),
        onRecord: () =>
          void this.#bridge.beginRecording().catch((error: unknown) => this.#report(error)),
        onVideo: () =>
          void this.#bridge.beginVideoRecording().catch((error: unknown) => this.#report(error)),
      },
      signal,
    );
    this.#render();
  }

  unmount(): void {
    this.#mounted = false;
    this.#abortController?.abort();
    this.#abortController = null;
  }

  result(): VideoResult {
    return this.#result;
  }

  #asset(): VideoAsset {
    return this.#result.asset;
  }

  #render(): void {
    if (!this.#mounted) {
      return;
    }
    const asset = this.#asset();
    const hasFile = videoHasFile(this.#result);
    const tone = this.#result.status === "ready" ? "ready" : this.#result.status;

    this.#root.className = "surface surface--editor";
    this.#root.innerHTML = `
      <section class="review-shell video-ready-shell" aria-labelledby="video-ready-title">
        ${appChromeMarkup({ windowControls: isNativeRuntime() })}
        <header class="editor-topbar review-topbar">
          <div class="brand-lockup">
            <span class="brand-lockup__mark" aria-hidden="true"></span>
            <div>
              <p class="eyebrow">VÍDEO LOCAL</p>
              <h1 id="video-ready-title">Vídeo pronto</h1>
            </div>
          </div>
          <div class="editor-topbar__actions">
            <button class="button button--ghost" data-action="open-history" type="button">Histórico</button>
            <button class="button button--ghost" data-action="new-video" type="button">Gravar de novo</button>
            <button class="button button--primary" data-action="copy-path" type="button" ${hasFile ? "" : "disabled"}>Copiar path</button>
            ${settingsMenuMarkup()}
          </div>
        </header>

        <div class="review-layout video-ready-layout">
          <aside class="review-evidence" aria-label="Resumo do vídeo">
            <p class="eyebrow">EVIDÊNCIA</p>
            <div class="review-summary" data-tone="${tone}">
              <strong>${escapeHtml(videoDurationLabel(asset.durationMs))}</strong>
              <span>de vídeo gravado</span>
            </div>
            <dl class="review-metadata">
              <div><dt>Tamanho</dt><dd>${escapeHtml(videoSizeLabel(asset.sizeBytes))}</dd></div>
              <div><dt>Região</dt><dd>${asset.width} × ${asset.height}</dd></div>
              <div><dt>Formato</dt><dd>MP4 · H.264</dd></div>
            </dl>
            <p class="review-help">${escapeHtml(videoStatusCopy(this.#result))}</p>
          </aside>

          <div class="video-ready">
            <p class="eyebrow">PATH ABSOLUTO</p>
            <code class="video-ready__path" data-role="path">${escapeHtml(hasFile ? videoPathPreview(asset.path) : "Nenhum arquivo foi preservado.")}</code>
            <div class="video-ready__actions">
              <button class="button button--ghost" data-action="open-folder" type="button" ${hasFile ? "" : "disabled"}>Abrir pasta</button>
            </div>
            <p class="video-ready__status" data-role="status" aria-live="polite" data-tone="${this.#statusIsError ? "error" : "neutral"}">${escapeHtml(this.#status ?? "")}</p>
          </div>
        </div>
      </section>
    `;
  }

  #setStatus(message: string, isError = false): void {
    this.#status = message;
    this.#statusIsError = isError;
    const node = this.#root.querySelector<HTMLElement>('[data-role="status"]');
    if (node !== null) {
      node.textContent = message;
      node.dataset.tone = isError ? "error" : "neutral";
    }
  }

  #report(error: unknown): void {
    this.#setStatus(
      error instanceof NativeBridgeError ? error.message : "A ação não pôde ser concluída.",
      true,
    );
  }

  #handleClick(event: MouseEvent): void {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const action = target.closest<HTMLElement>("[data-action]")?.dataset.action;
    if (action === undefined) {
      return;
    }
    switch (action) {
      case "copy-path":
        void this.#bridge
          .copyVideoPath(this.#asset().path)
          .then(() => this.#setStatus("Path copiado para o clipboard."))
          .catch((error: unknown) => this.#report(error));
        break;
      case "open-folder":
        void this.#bridge
          .openVideoFolder(this.#asset().path)
          .catch((error: unknown) => this.#report(error));
        break;
      case "new-video":
        void this.#bridge
          .beginVideoRecording()
          .catch((error: unknown) => this.#report(error));
        break;
      case "open-history":
        this.#options.onHistoryRequested?.();
        break;
      case "open-hotkeys":
        closeSettingsMenu(this.#root);
        this.#options.onHotkeysRequested?.();
        break;
      case "open-storage":
        closeSettingsMenu(this.#root);
        this.#options.onStorageRequested?.();
        break;
      case "open-account":
        closeSettingsMenu(this.#root);
        this.#options.onAccountRequested?.();
        break;
      default:
        break;
    }
  }
}
