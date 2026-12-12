import type { AppLanguage, LanguagePreference } from './languages';

export interface ServiceProfile {
  id: string;
  name: string;
  baseUrl: string;
  installDir: string;
  pythonPath: string;
  configPath: string;
  managed: boolean;
}

/** A read-only discovery result. Import revalidates the paths in the supervisor. */
export interface LocalCandidate {
  id: string;
  name: string;
  installDir: string;
  pythonPath: string;
  configPath: string;
  modelPath: string;
  modelBytes: number | null;
  configModifiedAt?: number;
  config?: JsonObject;
  modelGroupKey?: string;
  detectedPort?: number;
  detectedBaseUrl?: string;
  running?: boolean;
  reason?: string;
  /** Engine build (BUILD.json); not the Strata release users install. */
  runtimeVersion?: string;
  /** Strata release the folder was installed from (v0.2.2), when it records one. */
  releaseVersion?: string;
  /** Installed shape engine versions keyed by shape name (e.g. `q4_lite` -> `"0.1.75.1"`). */
  shapeEngineVersions?: Record<string, string>;
  source?: string;
  availability?: 'ready' | 'repair';
  pid?: number;
}

export interface SupervisorStatus {
  startupFailures?: import('./startup-diagnostics').StartupFailureDiagnostic[];
  /** Missing on older supervisors; never infer this from protocol or package version. */
  capabilities?: { fullScenarioTuning?: number; managerMcp?: number; quickCalibration?: number; tuningLive?: number };
  running: boolean;
  pid?: number;
  protocolVersion: number;
  startedAt?: number;
  activeServices: number;
  /** Supervisor selection may change through an external MCP client. Missing on older versions. */
  activeLocalInstallation?: string | null;
  localServiceDesired?: boolean | null;
  dataDir?: string;
  version?: string;
  expectedVersion?: string;
  executableHash?: string;
  updatePending?: boolean;
  updateReason?: string | null;
  recovery?: { attempts: number; nextRetryAt: number; lastStartedAt: number; repairRequired: boolean; lastError?: string | null };
  health?: Record<string, BackgroundHealthSnapshot>;
  migration?: LocalInstallationMigration;
  preparationFailures?: { profileId: string; lastError: string; failedAt: number; retryable: boolean; phase: 'prepare' }[];
}

export interface BackgroundHealthSnapshot {
  profileId: string;
  phase: 'healthy' | 'checking' | 'degraded' | 'deferred' | 'unknown' | 'stopped';
  apiHealthy: boolean | null;
  loaded: boolean | null;
  observerState: 'idle' | 'busy' | 'unknown';
  activeRequests: number | null;
  pid: number | null;
  reason: string;
  checkedAt: number;
  lastHealthyAt: number | null;
  probeAttempted: boolean;
  consecutiveFailures: number;
  failures: { at: number; kind: string; httpStatus: number | null; reason: string }[];
}

export interface LocalInstallationMigration {
  schemaVersion: number;
  entries: { id?: string; name?: string; status: 'imported' | 'failed' | 'ignored'; profileId?: string; reason?: string; completedAt: number }[];
  imported: number;
  failed: number;
}

export interface SetupHandoff {
  taskId: string;
  status: 'pending' | 'registered' | 'needs-choice' | 'failed' | 'cancelled';
  profileId?: string;
  error?: string;
  choices?: { configPath: string; name: string }[];
  /** #225: what differs between the model already in My models (`current`) and this preparation. */
  differences?: SetupHandoffDifference[];
}

export interface SetupHandoffDifference {
  field: 'model' | 'weights' | 'context' | 'images';
  current: string;
  prepared: string;
}

export type FloatingMonitorAction = 'main' | 'chat' | 'monitoring' | 'usage' | 'tasks' | 'quickBenchmark' | 'copyApiUrl' | 'refresh' | 'pause' | 'pin';
export type FloatingMonitorMetric = 'generation' | 'prefill' | 'gpu' | 'vram' | 'cpu' | 'ram' | 'temperature' | 'power' | 'totalPower' | 'running' | 'queued' | 'cache';
/** Layout presets: 条形 (strip) and 详细面板 (panel). The strip's rows are a separate choice. */
export type FloatingMonitorLayout = 'strip' | 'panel';
/** Retired presets still found in saved settings; normalize migrates them (see floating-monitor.ts). */
export type LegacyFloatingMonitorLayout = 'compact' | 'twoRow';
export type FloatingMonitorMode = 'floating' | 'taskbar';
/** Items the Windows taskbar widget can show, in display order. */
export type TaskbarWidgetItem = 'generation' | 'prefill' | 'gpu' | 'vram' | 'cpu' | 'temperature' | 'status';
/** Metric drawn as the ring gauge of the Windows taskbar widget. */
export type TaskbarWidgetRing = 'gpu' | 'vram' | 'context' | 'off';

/** Metrics whose taskbar colour can be overridden; the status dot stays semantic. `context` is ring-only. */
export type TaskbarWidgetColorItem = Exclude<TaskbarWidgetItem, 'status'> | 'context';

/**
 * Text rows (文字行数) of a monitor surface. Shared by the taskbar widget and the
 * desktop strip, each with its own saved value. `auto` is offered by the taskbar
 * only (one row on a short taskbar); the desktop strip is always single or double.
 */
export type MonitorRows = 'auto' | 'single' | 'double';
/** Rows of the desktop strip (条形): no `auto`. */
export type FloatingMonitorRows = Exclude<MonitorRows, 'auto'>;
/** Text rows of the taskbar widget; `auto` uses one row on a short taskbar. */
export type TaskbarWidgetRows = MonitorRows;

export interface TaskbarWidgetPreferences {
  ring: TaskbarWidgetRing;
  items: TaskbarWidgetItem[];
  /** Missing means `auto`. */
  rows?: TaskbarWidgetRows;
  /** Optional `#rrggbb` per metric; missing entries follow the light/dark taskbar palette. */
  colors?: Partial<Record<TaskbarWidgetColorItem, string>>;
}

export interface FloatingMonitorPreferences {
  actions: FloatingMonitorAction[];
  alwaysOnTop: boolean;
  showSampleTime: boolean;
  /** Optional on persisted settings from older desktop versions. */
  fontSize?: number;
  /** Older versions saved `compact` / `twoRow`; normalize maps them to `strip`. */
  layout?: FloatingMonitorLayout | LegacyFloatingMonitorLayout;
  /**
   * Strip rows (文字行数); the panel stays a grid and keeps this for later.
   * Missing (or `auto` from an earlier build) follows the saved preset:
   * `compact` → single, anything else → double.
   */
  rows?: MonitorRows;
  metrics?: FloatingMonitorMetric[];
  showGraphs?: boolean;
  showLabels?: boolean;
  showUnits?: boolean;
  showStatus?: boolean;
  snapToEdge?: boolean;
  /** Missing entries follow the light/dark default palette. */
  metricColors?: Partial<Record<FloatingMonitorMetric, string>>;
  mode?: FloatingMonitorMode;
  /** Windows taskbar monitor (任务栏监控). Off by default. */
  taskbarEnabled?: boolean;
  taskbar?: TaskbarWidgetPreferences;
  /**
   * Global show/hide shortcut recorded by the user, canonical form such as
   * `Ctrl+Alt+M` (see checkFloatingMonitorShortcut). Missing or `''` means
   * no shortcut; there is no default.
   */
  shortcut?: FloatingMonitorShortcut;
}

/** Canonical accelerator string, or `''` for none. */
export type FloatingMonitorShortcut = string;

export interface ResolvedFloatingMonitorPreferences extends FloatingMonitorPreferences {
  fontSize: number;
  layout: FloatingMonitorLayout;
  rows: FloatingMonitorRows;
  metrics: FloatingMonitorMetric[];
  showGraphs: boolean;
  showLabels: boolean;
  showUnits: boolean;
  showStatus: boolean;
  snapToEdge: boolean;
  metricColors: Partial<Record<FloatingMonitorMetric, string>>;
  mode: FloatingMonitorMode;
  taskbarEnabled: boolean;
  taskbar: TaskbarWidgetPreferences;
}

export interface AppSettings {
  language: AppLanguage;
  languagePreference?: LanguagePreference;
  theme: 'dark' | 'light' | 'system';
  closeToTray: boolean;
  skipExitConfirmation?: boolean;
  /** See CLOSE_TO_TRAY_REVISION: present once closeToTray reflects a real user choice. */
  closeToTrayRevision?: number;
  pollInterval: number;
  autoCheckUpdates?: boolean;
  floatingMonitor?: FloatingMonitorPreferences;
}

export interface LocalInstallationDetails {
  profileId: string;
  /** Successful explicit service activation, in Unix milliseconds; older history is unavailable. */
  lastActivatedAt?: number | null;
  originalConfigPath?: string | null;
  configModifiedAt?: number | null;
  config?: JsonObject | null;
}

export interface ModelDeletionFile { path: string; sizeBytes: number; modifiedAt: number }
export interface ModelDeletionPlan { files: ModelDeletionFile[]; totalBytes: number; blockedReason?: string | null }
export interface ModelDeletionSummary { removedFiles: ModelDeletionFile[]; removedBytes: number }

export interface StartupStatus {
  enabled: boolean;
  supported: boolean;
  backgroundOnly: boolean;
  configured?: boolean;
  healthy?: boolean;
  registeredVersion?: string;
  reasonCode?: string;
  executableHash?: string;
  reason?: string;
}

export interface BackgroundPolicy {
  mode: 'lazy' | 'alwaysReady';
  autoRecover: boolean;
  /** Older supervisors omit this field; current supervisors default to 15. */
  idleUnloadMinutes?: number;
}

export interface Attachment {
  id: string;
  name: string;
  type: 'image' | 'text';
  mimeType: string;
  content: string;
}

export interface ChatMessage {
  execution?: import('./chat-execution').ChatExecution;
  id: string;
  role: 'system' | 'user' | 'assistant';
  content: string;
  reasoning?: string;
  attachments?: Attachment[];
  tools?: ToolEvent[];
  createdAt: number;
  error?: string;
  usage?: JsonObject;
  elapsedMs?: number;
  firstTokenMs?: number;
  reasoningMs?: number;
  stopped?: boolean;
}

export interface ToolEvent {
  name: string; status: string; content?: string;
  id?: string; server?: string; tool?: string; arguments?: unknown; result?: string;
  round?: number; at?: number; ok?: boolean; skipped?: boolean; raw?: JsonObject;
}

export interface Conversation {
  id: string;
  title: string;
  profileId: string;
  messages: ChatMessage[];
  createdAt: number;
  updatedAt: number;
}

export interface ProcessStatus {
  running: boolean;
  owned: boolean;
  pid?: number;
  startedAt?: number;
  exitCode?: number;
  external?: boolean;
  canTakeOver?: boolean;
  reason?: string;
  creationTime?: string;
}

export interface LogEntry { timestamp: number; level: string; message: string }

/** A model shard that failed its check in the user's own `--gguf-dir`; upstream never deletes it. */
export interface BadShard { fileName: string; directory: string; path: string; sizeBytes: number | null }
export interface BadShardRemoval { removed: string[] }

export interface TaskStatus {
  diagnostic?: import('./startup-diagnostics').StartupFailureDiagnostic;
  id: string;
  kind: string;
  state: 'running' | 'completed' | 'failed' | 'cancelled';
  message: string;
  startedAt: number;
  finishedAt?: number;
}

export interface EnvironmentInfo {
  os: string;
  arch: string;
  cpuName: string;
  totalMemory: number;
  availableMemory: number;
  gpus: string[];
  /** Structured GPU facts (macOS): Apple Silicon unified memory, core count and Metal family. Absent elsewhere. */
  gpuDetails?: GpuDetail[];
  python: string | null;
  /** `python` is the app-private interpreter installed with one click (macOS / Linux). */
  pythonManaged?: boolean;
  git: string | null;
  appVersion: string;
}

/** One GPU as the native probe saw it (`system_profiler` / IOKit on macOS). Bytes are binary (GiB = 2^30). */
export interface GpuDetail {
  name: string;
  vendor: 'apple' | 'amd' | 'intel' | 'nvidia' | 'unknown' | string;
  cores?: number;
  /** Apple Silicon: the GPU shares system RAM; `memoryBytes` is then the whole unified pool, not extra VRAM. */
  unifiedMemory: boolean;
  memoryBytes?: number;
  /** Unified memory only: Metal's per-process GPU working set (`recommendedMaxWorkingSetSize`). */
  gpuBudgetBytes?: number;
  gpuBudgetEstimated: boolean;
  /** Highest Metal family, e.g. 4 for "Metal 4". */
  metal?: number;
  source: string;
}

export interface SetupDiskVolume {
  directory: string;
  mountPoint: string | null;
  availableBytes: number | null;
  requiredAdditionalBytesEstimate: number;
}

export type SetupDiskReasonCode =
  | 'ready'
  | 'insufficient'
  | 'unreadable'
  | 'readOnly'
  | 'directoryUnreadable'
  | 'notAbsolute'
  | 'notDirectory'
  | 'noMount'
  | 'zeroCapacity'
  | 'backends'
  | 'configuration';

export type UnreadableVolumeCause =
  | 'permissionDenied'
  | 'readOnly'
  | 'zeroCapacity'
  | 'noMount'
  | 'io';

export type DirectoryUnreadableCause =
  | 'notAbsolute'
  | 'notDirectory'
  | 'io';

export type SetupDiskReasonDetail =
  | { kind: 'insufficientVolume'; volume: string; availableBytes: number; requiredBytes: number }
  | { kind: 'unreadableVolume'; directory: string; volume?: string | null; cause: UnreadableVolumeCause; errno?: number | null }
  | { kind: 'directoryUnreadable'; directory: string; cause: DirectoryUnreadableCause; errno?: number | null }
  | { kind: 'backends'; message: string }
  | { kind: 'configuration'; message: string };

export interface SetupDiskPreflight {
  status: 'ready' | 'insufficient' | 'unknown';
  dataDirectory: string;
  modelDirectory: string;
  modelDownloadBytesEstimate: number | null;
  reusableModelBytes: number;
  additionalBytesEstimate: number | null;
  estimate: true;
  volumes: SetupDiskVolume[];
  reason: string;
  reasonCodes?: SetupDiskReasonCode[];
  reasonDetails?: SetupDiskReasonDetail[];
  source: string;
}

export interface StreamEvent { kind: 'data' | 'error' | 'done'; data?: string }
export type JsonObject = Record<string, unknown>;
