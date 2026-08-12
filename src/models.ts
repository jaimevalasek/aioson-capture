export type AppSurface = "editor" | "launcher" | "capture" | "recording";
export type CaptureMode = "screenshot" | "recording";
export type CoordinatorPhase = "idle" | "selecting" | "recording" | "review";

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

export interface NativeEnvironment {
  kind: "native" | "play-preview";
  platform: "windows" | "browser";
  nativeCaptureAvailable: boolean;
}

export interface HotkeySettings {
  launcher: string;
  screenshot: string;
  recording: string;
}

export type CatalogKind = "screenshot" | "sequence";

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
