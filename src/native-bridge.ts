import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

import type {
  AccountState,
  AppFailure,
  ArmedRecording,
  AudioSource,
  AudioSourceState,
  AutostartState,
  CaptureAsset,
  CaptureMode,
  CaptureSelectionContext,
  CatalogItem,
  CopiedCapture,
  HotkeySettings,
  NativeEnvironment,
  RegionSelection,
  RuntimeSnapshot,
  SequenceReview,
  SequenceProgress,
  SequenceSession,
  StorageSettings,
  TrashPurgeResult,
  VideoAsset,
  VideoProgress,
  VideoResult,
  VideoSession,
} from "./models";
import { isAppFailure } from "./models";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export class NativeBridgeError extends Error implements AppFailure {
  readonly code: string;
  readonly recoverable: boolean;

  constructor(failure: AppFailure) {
    super(failure.message);
    this.name = "NativeBridgeError";
    this.code = failure.code;
    this.recoverable = failure.recoverable;
  }
}

export function isNativeRuntime(): boolean {
  return typeof window !== "undefined" && window.__TAURI_INTERNALS__ !== undefined;
}

function nativeRequired(): NativeBridgeError {
  return new NativeBridgeError({
    code: "native_runtime_required",
    message: "A captura nativa está disponível somente no aplicativo instalado.",
    recoverable: false,
  });
}

function normalizeFailure(error: unknown): NativeBridgeError {
  if (error instanceof NativeBridgeError) {
    return error;
  }

  if (isAppFailure(error)) {
    return new NativeBridgeError(error);
  }

  if (error instanceof Error) {
    return new NativeBridgeError({
      code: "native_command_failed",
      message: error.message,
      recoverable: true,
    });
  }

  return new NativeBridgeError({
    code: "native_command_failed",
    message: "O aplicativo nativo não concluiu a operação.",
    recoverable: true,
  });
}

async function callNative<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isNativeRuntime()) {
    throw nativeRequired();
  }

  try {
    return await invoke<T>(command, args);
  } catch (error: unknown) {
    throw normalizeFailure(error);
  }
}

async function callNativeBinary<T>(
  command: string,
  bytes: ArrayBuffer,
  headers: Record<string, string>,
): Promise<T> {
  if (!isNativeRuntime()) {
    throw nativeRequired();
  }

  try {
    return await invoke<T>(command, bytes, { headers });
  } catch (error: unknown) {
    throw normalizeFailure(error);
  }
}

async function subscribe<T>(
  eventName: string,
  handler: (payload: T) => void,
): Promise<UnlistenFn> {
  if (!isNativeRuntime()) {
    return () => undefined;
  }

  return listen<T>(eventName, (event) => handler(event.payload));
}

export const nativeBridge = {
  environment(): Promise<NativeEnvironment> {
    if (!isNativeRuntime()) {
      return Promise.resolve({
        kind: "play-preview",
        platform: "browser",
        nativeCaptureAvailable: false,
      });
    }
    return callNative<NativeEnvironment>("native_environment");
  },

  showLauncher(preferredMode: CaptureMode = "screenshot"): Promise<void> {
    return callNative<void>("show_launcher", { preferredMode });
  },

  hideLauncher(): Promise<void> {
    return callNative<void>("hide_launcher");
  },

  hideCurrentWindow(): Promise<void> {
    return callNative<void>("hide_current_window");
  },

  windowMinimize(): Promise<void> {
    return callNative<void>("window_minimize");
  },

  /** Devolve o estado depois da troca, para a barra reetiquetar o botão. */
  windowToggleMaximize(): Promise<boolean> {
    return callNative<boolean>("window_toggle_maximize");
  },

  windowIsMaximized(): Promise<boolean> {
    return callNative<boolean>("window_is_maximized");
  },

  windowClose(): Promise<void> {
    return callNative<void>("window_close");
  },

  windowStartDrag(): Promise<void> {
    return callNative<void>("window_start_drag");
  },

  beginRegionCapture(): Promise<CaptureSelectionContext> {
    return callNative<CaptureSelectionContext>("begin_region_capture");
  },

  beginRecording(): Promise<CaptureSelectionContext> {
    return callNative<CaptureSelectionContext>("begin_recording");
  },

  beginVideoRecording(): Promise<CaptureSelectionContext> {
    return callNative<CaptureSelectionContext>("begin_video_recording");
  },

  activeCaptureContext(): Promise<CaptureSelectionContext | null> {
    return callNative<CaptureSelectionContext | null>("active_capture_context");
  },

  completeRegionCapture(selection: RegionSelection): Promise<CaptureAsset> {
    return callNative<CaptureAsset>("complete_region_capture", { selection });
  },

  /** Copiar: PNG, imagem e caminho no clipboard e item no histórico, sem editor. */
  copyRegionCapture(selection: RegionSelection): Promise<CaptureAsset> {
    return callNative<CaptureAsset>("copy_region_capture", { selection });
  },

  cancelRegionCapture(): Promise<void> {
    return callNative<void>("cancel_region_capture");
  },

  /**
   * Região marcada no modo print: com `true`, o cursor em outro monitor não
   * leva mais a seleção embora; só o Tab troca de display.
   */
  setSelectionPinned(pinned: boolean): Promise<void> {
    return callNative<void>("set_selection_pinned", { pinned });
  },

  /** Tab no overlay: move a seleção para o próximo display na ordem visual. */
  cycleCaptureDisplay(): Promise<CaptureSelectionContext> {
    return callNative<CaptureSelectionContext>("cycle_capture_display");
  },

  /** Pixels RGBA da imagem congelada da seleção ativa (`backdrop.id`). */
  readCaptureBackdrop(id: number): Promise<ArrayBuffer> {
    return callNative<ArrayBuffer>("read_capture_backdrop", { id });
  },

  /**
   * Fixa a região de uma gravação sem iniciá-la. O worker só nasce em
   * `startArmedRecording`, pelo botão, pelo Enter ou pelo atalho do modo.
   * `mode` só vem da barra "Selecionar e escolher" (30 s ou Vídeo); as
   * seleções de 30 s e de Vídeo armam no próprio modo.
   */
  armRecording(
    selection: RegionSelection,
    mode?: Exclude<CaptureMode, "screenshot">,
  ): Promise<ArmedRecording> {
    return callNative<ArmedRecording>(
      "arm_recording",
      mode === undefined ? { selection } : { selection, mode },
    );
  },

  startArmedRecording(): Promise<void> {
    return callNative<void>("start_armed_recording");
  },

  activeArmedRecording(): Promise<ArmedRecording | null> {
    return callNative<ArmedRecording | null>("active_armed_recording");
  },

  stopSequenceRecording(): Promise<void> {
    return callNative<void>("stop_sequence_recording");
  },

  cancelSequenceRecording(): Promise<void> {
    return callNative<void>("cancel_sequence_recording");
  },

  activeSequenceSession(): Promise<SequenceSession | null> {
    return callNative<SequenceSession | null>("active_sequence_session");
  },

  currentSequenceReview(): Promise<SequenceReview | null> {
    return callNative<SequenceReview | null>("current_sequence_review");
  },

  readSequenceFramePreview(frameId: string): Promise<ArrayBuffer> {
    return callNative<ArrayBuffer>("read_sequence_frame_preview", { frameId });
  },

  setSequenceFrameRemoved(frameId: string, removed: boolean): Promise<SequenceReview> {
    return callNative<SequenceReview>("set_sequence_frame_removed", { frameId, removed });
  },

  copySelectedFramePaths(frameIds: string[]): Promise<SequenceReview> {
    return callNative<SequenceReview>("copy_selected_frame_paths", { frameIds });
  },

  activateSequenceFrame(frameId: string): Promise<CaptureAsset> {
    return callNative<CaptureAsset>("activate_sequence_frame", { frameId });
  },

  /**
   * Comandos e eventos de vídeo são próprios, e não reaproveitam os nomes
   * `sequence-*`: o HUD de sequência interpretaria o payload alheio como se
   * fosse dele.
   */
  stopVideoRecording(): Promise<void> {
    return callNative<void>("stop_video_recording");
  },

  pauseVideoRecording(): Promise<void> {
    return callNative<void>("pause_video_recording");
  },

  resumeVideoRecording(): Promise<void> {
    return callNative<void>("resume_video_recording");
  },

  cancelVideoRecording(): Promise<void> {
    return callNative<void>("cancel_video_recording");
  },

  activeVideoSession(): Promise<VideoSession | null> {
    return callNative<VideoSession | null>("active_video_session");
  },

  /**
   * Silencia uma fonte sem interromper a gravação (BR-video-recording-04). A
   * resposta é o estado das duas fontes, para o HUD repintar só os chips.
   */
  setVideoAudioMuted(source: AudioSource, muted: boolean): Promise<AudioSourceState[]> {
    return callNative<AudioSourceState[]>("set_video_audio_muted", { source, muted });
  },

  videoAudioSources(): Promise<AudioSourceState[]> {
    return callNative<AudioSourceState[]>("video_audio_sources");
  },

  currentVideoResult(): Promise<VideoResult | null> {
    return callNative<VideoResult | null>("current_video_result");
  },

  /** Mesmo formato entre aspas dos PNGs, para colar direto no terminal. */
  copyVideoPath(path: string): Promise<VideoAsset> {
    return callNative<VideoAsset>("copy_video_path", { path });
  },

  openVideoFolder(path: string): Promise<void> {
    return callNative<void>("open_video_folder", { path });
  },

  currentAsset(): Promise<CaptureAsset | null> {
    return callNative<CaptureAsset | null>("current_asset");
  },

  readAssetPreview(path: string): Promise<ArrayBuffer> {
    return callNative<ArrayBuffer>("read_asset_preview", { path });
  },

  /** As dimensões acompanham o PNG porque o recorte pode tê-las mudado. */
  saveEditedAsset(
    assetId: string,
    png: ArrayBuffer,
    width: number,
    height: number,
  ): Promise<CaptureAsset> {
    return callNativeBinary<CaptureAsset>("save_edited_asset", png, {
      "x-aioson-asset-id": assetId,
      "x-aioson-edit-width": String(width),
      "x-aioson-edit-height": String(height),
    });
  },

  copyAssetPath(path: string): Promise<CaptureAsset> {
    return callNative<CaptureAsset>("copy_asset_path", { path });
  },

  copyAssetImage(path: string): Promise<CaptureAsset> {
    return callNative<CaptureAsset>("copy_asset_image", { path });
  },

  setAssetKept(path: string, kept: boolean): Promise<CaptureAsset> {
    return callNative<CaptureAsset>("set_asset_kept", { path, kept });
  },

  openAssetFolder(path: string): Promise<void> {
    return callNative<void>("open_asset_folder", { path });
  },

  listHistory(): Promise<CatalogItem[]> {
    return callNative<CatalogItem[]>("list_history");
  },

  openHistoryItem(itemId: string): Promise<void> {
    return callNative<void>("open_history_item", { itemId });
  },

  copyHistoryItemPaths(itemId: string): Promise<CatalogItem> {
    return callNative<CatalogItem>("copy_history_item_paths", { itemId });
  },

  setHistoryItemKept(itemId: string, kept: boolean): Promise<CatalogItem> {
    return callNative<CatalogItem>("set_history_item_kept", { itemId, kept });
  },

  setHistoryItemTrashed(itemId: string, trashed: boolean): Promise<CatalogItem> {
    return callNative<CatalogItem>("set_history_item_trashed", { itemId, trashed });
  },

  saveHistoryItemPermanently(
    itemId: string,
    destinationDirectory?: string,
  ): Promise<CatalogItem> {
    return callNative<CatalogItem>("save_history_item_permanently", {
      itemId,
      destinationDirectory: destinationDirectory ?? null,
    });
  },

  setHistoryItemsTrashed(itemIds: string[], trashed: boolean): Promise<CatalogItem[]> {
    return callNative<CatalogItem[]>("set_history_items_trashed", { itemIds, trashed });
  },

  emptyHistoryTrash(): Promise<TrashPurgeResult> {
    return callNative<TrashPurgeResult>("empty_history_trash");
  },

  readHistoryItemPreview(itemId: string): Promise<ArrayBuffer> {
    return callNative<ArrayBuffer>("read_history_item_preview", { itemId });
  },

  /** Imagem em tamanho de leitura de um frame específico, para o visualizador. */
  readHistoryFrameImage(itemId: string, frameId: string): Promise<ArrayBuffer> {
    return callNative<ArrayBuffer>("read_history_frame_image", { itemId, frameId });
  },

  openHistoryItemFolder(itemId: string): Promise<void> {
    return callNative<void>("open_history_item_folder", { itemId });
  },

  getStorageSettings(): Promise<StorageSettings> {
    return callNative<StorageSettings>("get_storage_settings");
  },

  saveStorageSettings(storage: StorageSettings): Promise<StorageSettings> {
    return callNative<StorageSettings>("save_storage_settings", { storage });
  },

  getHotkeySettings(): Promise<HotkeySettings> {
    return callNative<HotkeySettings>("get_hotkey_settings");
  },

  saveHotkeySettings(settings: HotkeySettings): Promise<HotkeySettings> {
    return callNative<HotkeySettings>("save_hotkey_settings", { settings });
  },

  accountState(): Promise<AccountState> {
    return callNative<AccountState>("account_state");
  },

  /** A senha só existe nesta chamada: o processo nativo troca por token e a descarta. */
  accountSignIn(email: string, password: string): Promise<AccountState> {
    return callNative<AccountState>("account_sign_in", {
      credentials: { email, password },
    });
  },

  accountSignOut(): Promise<AccountState> {
    return callNative<AccountState>("account_sign_out");
  },

  /** O destino é validado no processo nativo: só páginas do aioson.com abrem. */
  openAiosonUrl(url: string): Promise<void> {
    return callNative<void>("open_aioson_url", { url });
  },

  getAutostartState(): Promise<AutostartState> {
    return callNative<AutostartState>("get_autostart_state");
  },

  /** Devolve o estado relido do registro, com o motivo quando o Windows recusa. */
  setAutostartEnabled(enabled: boolean): Promise<AutostartState> {
    return callNative<AutostartState>("set_autostart_enabled", { enabled });
  },

  runtimeSnapshot(): Promise<RuntimeSnapshot> {
    return callNative<RuntimeSnapshot>("runtime_snapshot");
  },

  onCaptureContext(
    handler: (context: CaptureSelectionContext) => void,
  ): Promise<UnlistenFn> {
    return subscribe("capture-context", handler);
  },

  /**
   * `Ctrl+Shift+5/6` com a seleção "Selecionar e escolher" aberta: o overlay
   * decide se arma o modo sobre a região marcada ou só fica na frente.
   */
  onCaptureChooseMode(
    handler: (payload: { mode: Exclude<CaptureMode, "screenshot"> }) => void,
  ): Promise<UnlistenFn> {
    return subscribe("capture-choose-mode", handler);
  },

  onCaptureReady(handler: (asset: CaptureAsset) => void): Promise<UnlistenFn> {
    return subscribe("capture-ready", handler);
  },

  /** A janela `recording` mostra "Copiado" com o caminho que foi para o clipboard. */
  onCaptureCopied(handler: (copied: CopiedCapture) => void): Promise<UnlistenFn> {
    return subscribe("capture-copied", handler);
  },

  onRecordingArmed(handler: (armed: ArmedRecording) => void): Promise<UnlistenFn> {
    return subscribe("recording-armed", handler);
  },

  /** O início foi pedido (botão, Enter ou atalho) e o worker está subindo. */
  onRecordingStarting(handler: (armed: ArmedRecording) => void): Promise<UnlistenFn> {
    return subscribe("recording-starting", handler);
  },

  /** Falha de um início pedido pelo atalho global, que não tem promessa esperando. */
  onRecordingStartFailed(handler: (failure: AppFailure) => void): Promise<UnlistenFn> {
    return subscribe("recording-start-failed", handler);
  },

  onRecordingDisarmed(handler: () => void): Promise<UnlistenFn> {
    return subscribe("recording-disarmed", handler);
  },

  onSequenceStarted(handler: (session: SequenceSession) => void): Promise<UnlistenFn> {
    return subscribe("sequence-started", handler);
  },

  onSequenceProgress(handler: (progress: SequenceProgress) => void): Promise<UnlistenFn> {
    return subscribe("sequence-progress", handler);
  },

  onSequenceFinished(handler: () => void): Promise<UnlistenFn> {
    return subscribe("sequence-finished", handler);
  },

  onSequenceReady(handler: (review: SequenceReview) => void): Promise<UnlistenFn> {
    return subscribe("sequence-ready", handler);
  },

  onVideoStarted(handler: (session: VideoSession) => void): Promise<UnlistenFn> {
    return subscribe("video-started", handler);
  },

  onVideoProgress(handler: (progress: VideoProgress) => void): Promise<UnlistenFn> {
    return subscribe("video-progress", handler);
  },

  onVideoFinished(handler: () => void): Promise<UnlistenFn> {
    return subscribe("video-finished", handler);
  },

  onVideoReady(handler: (result: VideoResult) => void): Promise<UnlistenFn> {
    return subscribe("video-ready", handler);
  },

  onLauncherOpened(
    handler: (payload: { preferredMode: CaptureMode }) => void,
  ): Promise<UnlistenFn> {
    return subscribe("launcher-opened", handler);
  },

  onHotkeysUpdated(handler: (settings: HotkeySettings) => void): Promise<UnlistenFn> {
    return subscribe("hotkeys-updated", handler);
  },

  onAccountChanged(handler: (state: AccountState) => void): Promise<UnlistenFn> {
    return subscribe("account-changed", handler);
  },
};

export type NativeBridge = typeof nativeBridge;
