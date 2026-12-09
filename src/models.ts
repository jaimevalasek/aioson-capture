export type AppSurface = "editor" | "launcher" | "capture" | "recording";
export type CaptureMode = "screenshot" | "recording" | "video";
export type CoordinatorPhase = "idle" | "selecting" | "armed" | "recording" | "review";

export interface PhysicalRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface CaptureTarget {
  id: string;
  name: string;
  originX: number;
  originY: number;
  width: number;
  height: number;
  scaleFactor: number;
}

export interface RegionSelection {
  targetId: string;
  rect: PhysicalRect;
}

export interface CaptureSelectionContext {
  mode: CaptureMode;
  target: CaptureTarget;
  /** Displays existentes ao abrir a seleção; > 1 habilita a troca por Tab. */
  displayCount: number;
  /**
   * Imagem congelada do display, pintada como fundo opaco do overlay. `null`
   * quando a captura falhou: o overlay volta ao fundo transparente.
   */
  backdrop?: BackdropInfo | null;
  /**
   * Notas de área protegida da imagem congelada, em pixels físicos locais ao
   * display. Ausente em contextos antigos ou sem imagem congelada.
   */
  captureNotes?: CaptureNotes | null;
  /**
   * Seleção aberta pelo atalho "Selecionar e escolher": o modo é `screenshot`
   * e a barra da região marcada também oferece 30 s e Vídeo. Ausente nas
   * seleções comuns.
   */
  chooseMode?: boolean;
}

/** Espelha `capture::protection::CaptureNotes`. */
export interface CaptureNotes {
  /** Áreas pretas no primeiro caminho cujos pixels vieram do alternativo (GDI). */
  recovered: PhysicalRect[];
  /** Janelas declaradas protegidas que nenhum caminho entregou. */
  blocked: PhysicalRect[];
}

/** Espelha `shell::BackdropInfo`: os pixels vêm por `read_capture_backdrop`. */
export interface BackdropInfo {
  id: number;
  width: number;
  height: number;
}

/**
 * Espelha `shell::ArmedRecording`: região escolhida num modo com duração,
 * esperando o operador iniciar. `region` está em pixels físicos do desktop.
 */
export interface ArmedRecording {
  mode: Exclude<CaptureMode, "screenshot">;
  target: CaptureTarget;
  region: PhysicalRect;
}

export interface CaptureAsset {
  id: string;
  path: string;
  width: number;
  height: number;
  kept: boolean;
  createdAtMs: number;
  expiresAtMs: number | null;
}

/** Payload de `capture-copied`: o caminho exatamente como foi para o clipboard. */
export interface CopiedCapture {
  quotedPath: string;
}

export type SequenceReviewStatus = "ready" | "partial" | "empty";

export interface SequenceFailure {
  code: string;
  message: string;
  recoverable: boolean;
}

export interface SequenceSession {
  id: string;
  targetId: string;
  region: PhysicalRect;
  startedAtMs: number;
  durationLimitMs: number;
  maxFrames: number;
}

export interface SequenceFrame {
  id: string;
  index: number;
  offsetMs: number;
  removed: boolean;
  edited: boolean;
  asset: CaptureAsset;
}

export interface SequenceReview {
  sessionId: string;
  region: PhysicalRect;
  durationMs: number;
  status: SequenceReviewStatus;
  failure: SequenceFailure | null;
  frames: SequenceFrame[];
}

export interface SequenceProgress {
  sessionId: string;
  elapsedMs: number;
  frameCount: number;
}

/** Espelha `video::VideoSession`. O `path` já é o nome definitivo do arquivo. */
export interface VideoSession {
  id: string;
  targetId: string;
  region: PhysicalRect;
  startedAtMs: number;
  path: string;
  phase: VideoPhase;
}

export type VideoPhase = "recording" | "pausing" | "paused" | "resuming" | "closing";

/** Espelha `video::AudioSource`. O MVP usa o dispositivo padrão de cada uma. */
export type AudioSource = "system" | "microphone";

/**
 * Espelha `video::AudioSourceState`. `available: false` nunca impede a gravação
 * (RULE-video-recording-03): a fonte aparece indisponível e o vídeo sai com o
 * que existia.
 */
export interface AudioSourceState {
  source: AudioSource;
  available: boolean;
  muted: boolean;
  detail: string | null;
}

/**
 * Espelha `video::VideoProgress`. Sem teto de duração o HUD mostra só grandezas
 * que crescem: nenhum campo aqui é progresso rumo a um fim.
 */
export interface VideoProgress {
  sessionId: string;
  elapsedMs: number;
  bytesWritten: number;
  diskWarning: boolean;
  phase: VideoPhase;
  audioSources: AudioSourceState[];
}

/** `recording` só existe no catálogo: é a gravação que ainda está sendo escrita. */
export type VideoStatus = "recording" | "ready" | "partial" | "empty";

export interface VideoFailure {
  code: string;
  message: string;
  recoverable: boolean;
}

export interface VideoAsset {
  id: string;
  path: string;
  width: number;
  height: number;
  durationMs: number;
  sizeBytes: number;
  kept: boolean;
  createdAtMs: number;
  expiresAtMs: number | null;
}

export interface VideoResult {
  sessionId: string;
  asset: VideoAsset;
  status: VideoStatus;
  failure: VideoFailure | null;
}

export interface NativeEnvironment {
  kind: "native" | "play-preview";
  platform: "windows" | "browser";
  nativeCaptureAvailable: boolean;
}

export interface HotkeySettings {
  launcher: string;
  screenshot: string;
  recording: string;
  video: string;
}

export type CatalogKind = "screenshot" | "sequence" | "video";

/** Espelha `catalog::CatalogVideoMetadata`. Ausente em itens que não são vídeo. */
export interface CatalogVideoMetadata {
  region: PhysicalRect;
  durationMs: number;
  sizeBytes: number;
  status: VideoStatus;
  failure?: VideoFailure | null;
  audioSources: string[];
}

export interface CatalogFrame {
  id: string;
  index: number;
  offsetMs: number;
  removed: boolean;
  edited: boolean;
  missing: boolean;
  asset: CaptureAsset;
}

export interface CatalogItem {
  id: string;
  title: string;
  kind: CatalogKind;
  createdAtMs: number;
  trashedAtMs: number | null;
  pendingDelete: boolean;
  frames: CatalogFrame[];
  permanentPaths: string[];
  video?: CatalogVideoMetadata | null;
}

export interface TrashPurgeResult {
  deletedItems: number;
  deletedFiles: number;
  missingFiles: number;
  pendingFiles: number;
  items: CatalogItem[];
}

export interface StorageSettings {
  version: number;
  retentionHours: number;
  captureDirectory: string;
  permanentDirectory: string;
}

/** Espelha `account::SessionState`. `revoked` é a credencial recusada pelo servidor. */
export type SessionState = "signedOut" | "connected" | "revoked";

export interface ConnectedAccount {
  userId: string;
  email: string;
  plan: string;
}

export interface AccountState {
  session: SessionState;
  account: ConnectedAccount | null;
}

/**
 * Espelha `autostart::AutostartState`. `enabled` vem sempre do registro do
 * Windows, nunca de uma preferência guardada em paralelo.
 */
export interface AutostartState {
  enabled: boolean;
  lastError: string | null;
}

export interface RuntimeSnapshot {
  phase: CoordinatorPhase;
  activeTarget: CaptureTarget | null;
  hasCurrentAsset: boolean;
  hasCurrentSequenceReview: boolean;
  hasCurrentVideoResult: boolean;
  activeMode: CaptureMode | null;
  captureInFlight: boolean;
  shortcutWarnings: string[];
}

export interface AppFailure {
  code: string;
  message: string;
  recoverable: boolean;
}

export function isAppFailure(value: unknown): value is AppFailure {
  if (typeof value !== "object" || value === null) {
    return false;
  }

  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.code === "string" &&
    typeof candidate.message === "string" &&
    typeof candidate.recoverable === "boolean"
  );
}
