import { Deepseek41ContextPreset } from './Deepseek41ContextPreset';
import { useEffect, useRef, useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { ArrowLeft, ArrowUpRight, ChevronRight, Download, FileInput, FolderOpen, HardDrive, RefreshCw, Search, Settings2, X } from 'lucide-react';
import * as core from '@strata-manager/core';
import type { AppLanguage, ServiceProfile, TaskStatus } from '@strata-manager/core';
import { NumberField, Radio, Toggle } from '../OfficialControls';
import type { SaveDraft } from '../useDraftGuard';
import { ModelInspectPanel } from './ModelInspectPanel';
import { ModelDownloadSettingsDialog } from './ModelDownloadSettingsDialog';
import { ModelLocationStrip } from './StorageLocation';
import { ResourceAssessmentPanel } from './ResourceAssessmentPanel';
import { ContextExtensionNotice } from './ContextExtensionNotice';
import { OrcaImportPanel } from './OrcaImportPanel';
import { ShapeEnginePanel } from './ShapeEnginePanel';
import { ExistingModelPanel, type LocalSetupRequest } from './ExistingModelPanel';
import { existingModelCopy } from './existingModelCopy';
import { orcaCopy } from './orcaCopy';
import './model-download.css';
import { D2DotAxis } from './D2Visuals';
import { quantLive, rowLive, useCatalogNews, useChangedRows } from './catalogLive';
import { DownloadedModelsCard, ModelSourceChoice, onboardCopy } from './DownloadedModelsCard';
import { unusedDownloaded, useDownloadedModels, type ExistingPrefill } from './downloadedModels';
import { CommunityModelDetail } from './CommunityModelDetail';
import { Segmented } from '../OfficialControls';
import { catalogCopy } from '../catalog/catalogCopy';
import { basisText, catalogHardware, MacBlockNotes, CommunityBadge, EstimateCell, MemoryNote, useCommunityModels } from '../catalog/catalogUi';

const DOWNLOAD_CONTEXT_PRESETS = [32768, 131072, 262144, 393216, 524288, 1048576];

export interface ModelDownloadPageProps {
  language: AppLanguage;
  desktop: boolean;
  fallbackRuntime?: ServiceProfile;
  runtimeOverride?: ServiceProfile | null;
  runtimes: ServiceProfile[];
  /** Detected Strata engine builds, releases, and shape engines keyed by install directory. */
  runtimeVersions?: { installDir: string; runtimeVersion?: string; releaseVersion?: string; shapeEngineVersions?: Record<string, string> }[];
  /** Detected runtimes; the first ready one is used when no runtime was chosen yet (#75). */
  detectedRuntimes?: core.DetectedRuntime[];
  /** START-HERE.bat vs. python setup.py in the 「使用已有模型」 command preview. */
  windows?: boolean;
  busy: boolean;
  tasks: TaskStatus[];
  /** Total system memory in GB, from /metrics or environment info. Undefined shows 未实测. */
  machineMemoryGB?: number;
  onRuntimeChange: (runtime: ServiceProfile | null) => void;
  onChooseDirectory: () => Promise<string | null>;
  onChooseFile: () => Promise<string | null>;
  onPrepare: (request: ReturnType<typeof core.snapshotModelDownloadRequest>) => Promise<void>;
  /** 「使用已有模型」(#75): official setup with --gguf-dir (and --data-dir for an existing MTP layer). */
  onLocalSetup?: (request: LocalSetupRequest) => Promise<TaskStatus | void | undefined>;
  onImportConfig: (path: string, runtime?: ServiceProfile) => Promise<void>;
  /** ORCA.md's OrcaRouter IQ3_XXS import; the section is hidden without it. */
  onOrcaImport?: (profile: ServiceProfile, request: core.OrcaImportRequest, options: core.OfficialSetupOptions) => Promise<TaskStatus | void | undefined>;
  /** A community model (pinned download + SHA-256, then setup --gguf-dir); the community list is browse-only without it. */
  onCommunitySetup?: (profile: ServiceProfile, request: core.CommunitySetupRequest, context: number, images: boolean, options: core.OfficialSetupOptions) => Promise<TaskStatus | void | undefined>;
  /** The environment's OS (preferred over the browser's user agent) and GPU lines, for availability and 估算. */
  platform?: core.RuntimePackagePlatform;
  gpus?: string[];
  onTasks: () => void;
  onEnvironment: () => void;
  onDirtyChange?: (dirty: boolean) => void;
  onSaveDraftReady?: (save: SaveDraft | undefined) => void;
  /** 「发现 N 个已下载模型」 on 我的模型: open 使用已有模型 with this folder. */
  existingRequest?: ExistingPrefill;
  /** Configurations found on this computer; a downloaded model they already use is not offered again. */
  knownModels?: { name: string; modelPath: string }[];
}

type Selection = Omit<core.ModelDownloadSelection, 'model'>;
const defaultsQueryKey = ['model-download-defaults'] as const;
const familyDescription = (family: string, zh: boolean) => ({
  qwen: zh ? '通用对话与长文' : 'General conversation and long text',
  swift: zh ? '官方系列模型' : 'Official model family',
  coder: zh ? '代码任务' : 'Coding tasks',
  unsloth: zh ? 'Unsloth 动态量化（含 v3.1）' : 'Unsloth dynamic quants (incl. v3.1)',
  qwen36: zh ? '读图与多请求并发（引擎 0.1.45+）' : 'Vision and concurrent requests (engine 0.1.45+)',
  nvfp4: zh ? 'NVIDIA 4-bit 专家格式，读图（仅 NVIDIA，引擎 0.1.44+）' : "NVIDIA's 4-bit expert format, reads pictures (NVIDIA only, engine 0.1.44+)",
  deepseek41: zh ? '284B 大模型，专家权重放内存或读盘，独立引擎（Strata 0.2.5+，仅文本；0.2.7+ 可选 8K–1M 上下文；0.2.9+ 可选 Unsloth 1-bit 版本、可用已有模型文件）' : '284B model with experts in memory or read from disk, separate engine (Strata 0.2.5+, text only; 8K–1M context on 0.2.7+; Unsloth 1-bit sets and existing model files on 0.2.9+)',
  qwen4: zh ? '实验性：Strata 0.2.26+ 官方 .strata、Unsloth 与 ISTA-DASLab GSQ-RCO GGUF（strata-q4-lite，未在真机验证）' : 'Experimental: Strata 0.2.26+ official .strata, Unsloth & ISTA-DASLab GSQ-RCO GGUF (strata-q4-lite, unverified on real hardware)',
  ling32: zh ? '实验性：Strata 0.2.25+ 官方 .strata，104B 混合专家模型（7.4B 激活），一个文件适配所有显卡，装不下的部分放内存或从 SSD 读取（速度较慢）；经上游 Strata 安装，Manager 未在真机验证' : 'Experimental: Strata 0.2.25+ official .strata, 104B MoE (7.4B active), one file for all GPUs — what does not fit spills to RAM or streams from SSD (slower); installed by upstream Strata, unverified on real hardware in Manager',
}[family] ?? (zh ? '官方模型' : 'Official model'));

/** Official families this platform runs, with only the sizes it offers (a Mac: docs/MAC.md sizes; NVFP4: an NVIDIA card). */
const platformCatalog = (platform: core.RuntimePackagePlatform, gpus?: string[]) => core.filterCatalogForPlatform(core.MODEL_CATALOG, platform)
  .filter(model => !core.officialFamilyBlock(model.family, platform, gpus))
  .map(model => ({ ...model, quants: core.platformQuants(model.quants, platform) }))
  .filter(model => model.quants.length > 0);

export type ModelDownloadPrepareReason =
  | 'no-desktop'
  | 'defaults-pending'
  | 'defaults-error'
  | 'no-runtime'
  | 'release-blocked'
  | 'backend-blocked'
  | 'shape-engine-missing'
  | 'shape-engine-too-old'
  | 'engine-blocked'
  | 'busy'
  | 'submitting'
  | 'settings-open'
  | 'invalid-context'
  | 'disk-pending'
  | 'disk-error'
  | 'disk-insufficient'
  | 'disk-unknown'
  | 'ready';

export interface ModelDownloadPrepareStatus {
  kind: ModelDownloadPrepareReason;
  message: string;
  role?: 'alert' | 'status';
}

function quantBackendNames(backends: readonly core.CatalogQuantBackend[]): string {
  return backends.map(backend => backend === 'nvidia' ? 'NVIDIA' : 'AMD').join(' / ');
}

function quantBackendOnlyLabel(backends: readonly core.CatalogQuantBackend[], zh: boolean): string {
  const names = quantBackendNames(backends);
  return zh ? `仅 ${names}` : `${names} only`;
}

function quantBackendBlockedNotice(
  quants: readonly string[],
  backends: readonly core.CatalogQuantBackend[],
  family: string,
  zh: boolean,
): string {
  const names = quantBackendNames(backends);
  if (zh) {
    const alternative = family === 'qwen4' ? 'Intel Arc 可选用 Unsloth UD GGUF 档位。' : '';
    return `这台电脑未检测到 ${names} 显卡：${quants.join('、')} 仅支持 ${names} 显卡（Intel / Metal 引擎不含其内核），已禁用。${alternative}`;
  }
  const alternative = family === 'qwen4' ? ' On Intel Arc, choose an Unsloth UD GGUF build.' : '';
  return `No ${names} GPU detected on this machine: ${quants.join(', ')} run on ${names} GPUs only (Intel / Metal engines do not include their kernels) and are disabled here.${alternative}`;
}

function shapeEngineGateNotice(gate: Extract<core.ShapeEngineGate, { ok: false }>, modelLabel: string, zh: boolean): string {
  if (gate.reason === 'too-old') {
    const current = gate.currentVersion ?? (zh ? '未知' : 'unknown');
    return zh
      ? `已安装的 ${gate.label} 为 ${current}，需要 ${gate.minEngine} 或更新；请在上游 Strata 应用或官方终端更新该引擎后重试。`
      : `Installed ${gate.label} is ${current}, which is older than the required ${gate.minEngine}; update this engine in the upstream Strata app or official terminal and retry.`;
  }
  return zh
    ? `尚未在本机找到 ${gate.label} 引擎；请先在上游 Strata 应用或官方终端安装或启动一次 ${modelLabel}（会下载该引擎），再回到 Manager 重试。`
    : `Could not find the ${gate.label} engine on this machine; install or launch ${modelLabel} once in the upstream Strata app or official terminal (which downloads this engine), then return to Manager and retry.`;
}

export function resolveModelDownloadPrepareStatus(input: {
  language: AppLanguage;
  desktop: boolean;
  defaultsPending: boolean;
  defaultsError: boolean;
  defaultsSuccess: boolean;
  hasRuntime: boolean;
  releaseBlocked: boolean;
  backendBlocked?: boolean;
  shapeEngineGate?: core.ShapeEngineGate | null;
  engineBlocked: boolean;
  busy: boolean;
  submitting: boolean;
  settingsOpen: boolean;
  contextValid: boolean;
  diskPending: boolean;
  diskError: boolean;
  diskErrorCause?: unknown;
  disk?: core.SetupDiskPreflight;
}): ModelDownloadPrepareStatus {
  const zh = input.language === 'zh-CN';
  const text = (cn: string, en: string) => zh ? cn : en;
  if (!input.desktop) return { kind: 'no-desktop', role: 'status', message: text('需要桌面后台执行模型准备。', 'Preparing models requires the desktop backend.') };
  if (input.defaultsPending) return { kind: 'defaults-pending', role: 'status', message: text('公共配置读取中，请稍候。', 'Loading shared settings, please wait.') };
  if (input.defaultsError || !input.defaultsSuccess) return { kind: 'defaults-error', role: 'alert', message: text('公共配置读取失败，请打开「模型下载配置」检查后保存。', 'Shared settings could not be read. Open "Download settings" to check and save.') };
  if (!input.hasRuntime) return { kind: 'no-runtime', role: 'alert', message: text('尚未选择运行环境，请点「选择运行环境」或「安装运行环境」。', 'No runtime selected yet. Click "Choose runtime" or "Install runtime".') };
  if (input.releaseBlocked) return { kind: 'release-blocked', role: 'alert', message: text('Strata 版本不足，无法准备此模型。', 'Strata release too old to prepare this model.') };
  if (input.backendBlocked) return { kind: 'backend-blocked', role: 'alert', message: text('当前显卡不支持所选量化档位，无法准备此模型。', 'The selected quantization is not supported on this GPU; cannot prepare this model.') };
  if (input.shapeEngineGate && !input.shapeEngineGate.ok) {
    const { label, reason } = input.shapeEngineGate;
    if (reason === 'too-old') {
      return { kind: 'shape-engine-too-old', role: 'alert', message: text(`shape 引擎 ${label} 版本不足，无法准备此模型。`, `Shape engine ${label} is too old to prepare this model.`) };
    }
    return { kind: 'shape-engine-missing', role: 'alert', message: text(`尚未找到 shape 引擎 ${label}，无法准备此模型。`, `Shape engine ${label} was not found; cannot prepare this model.`) };
  }
  if (input.engineBlocked) return { kind: 'engine-blocked', role: 'alert', message: text('引擎版本不足，无法准备此模型。', 'Engine too old to prepare this model.') };
  if (input.busy) return { kind: 'busy', role: 'status', message: text('请等待当前操作完成后再准备模型。', 'Wait for the current operation to finish before preparing a model.') };
  if (input.submitting) return { kind: 'submitting', role: 'status', message: text('正在检查并提交，请稍候…', 'Checking and submitting, please wait…') };
  if (input.settingsOpen) return { kind: 'settings-open', role: 'status', message: text('请先关闭「模型下载配置」对话框。', 'Close the "Download settings" dialog first.') };
  if (!input.contextValid) return { kind: 'invalid-context', role: 'alert', message: text('上下文需为 512–1,048,576 的整数。', 'Context must be an integer between 512 and 1,048,576.') };
  if (input.diskPending) return { kind: 'disk-pending', role: 'status', message: text('正在检查磁盘空间…', 'Checking disk space…') };
  if (input.diskError) {
    const detail = input.diskErrorCause != null ? core.normalizeError(input.diskErrorCause).message.trim() : '';
    return { kind: 'disk-error', role: 'alert', message: detail ? text(`磁盘空间检查失败：${detail}`, `Disk space check failed: ${detail}`) : text('磁盘空间检查失败，请重试。', 'Disk space check failed. Please try again.') };
  }
  if (input.disk?.status === 'insufficient') {
    const reason = core.setupDiskReasonText(input.disk, zh);
    return { kind: 'disk-insufficient', role: 'alert', message: reason ? text(`磁盘空间不足：${reason}`, `Insufficient disk space: ${reason}`) : text('磁盘空间不足，请检查存储位置或清理空间。', 'Insufficient disk space. Check the storage location or free up space.') };
  }
  if (input.disk?.status !== 'ready') {
    const reason = core.setupDiskReasonText(input.disk, zh);
    return { kind: 'disk-unknown', role: 'alert', message: reason ? text(`无法核验磁盘空间：${reason}`, `Unable to verify disk space: ${reason}`) : text('无法核验磁盘空间，请检查存储目录权限或挂载状态。', 'Unable to verify disk space. Check storage directory permissions or mount status.') };
  }
  return { kind: 'ready', message: text('下载 → 打包 → 生成配置，完成后在“我的模型”手动启用。', 'Download → pack → create configuration. Enable it from My models when ready.') };
}

export function ModelDownloadPage({ machineMemoryGB, language, desktop, fallbackRuntime, runtimeOverride, runtimes, runtimeVersions = [], detectedRuntimes = [], windows = false, busy, tasks, onRuntimeChange, onChooseDirectory, onChooseFile, onPrepare, onLocalSetup, onImportConfig, onOrcaImport, onCommunitySetup, platform, gpus, onTasks, onEnvironment, onDirtyChange, onSaveDraftReady, existingRequest, knownModels }: ModelDownloadPageProps) {
  const zh = language === 'zh-CN', text = (cn: string, en: string) => zh ? cn : en;
  const queryClient = useQueryClient();
  const [search, setSearch] = useState('');
  const packagePlatform = platform && platform !== 'other' ? platform : core.runtimePackagePlatform(typeof navigator !== 'undefined' ? navigator.userAgent : undefined);
  const initialCatalog = platformCatalog(packagePlatform, gpus);
  const copy = catalogCopy(language);
  const hardware = catalogHardware(packagePlatform, machineMemoryGB, gpus);
  const [scope, setScope] = useState<'official' | 'community'>('official');
  const [communityId, setCommunityId] = useState('');
  const community = useCommunityModels(packagePlatform, scope === 'community');
  const orcaSection = useRef<HTMLDetailsElement>(null);
  const [selectedId, setSelectedId] = useState(initialCatalog[0]?.id ?? '');
  const [selections, setSelections] = useState<Record<string, Selection>>({});
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [showDetail, setShowDetail] = useState(false);
  const [existingOpen, setExistingOpen] = useState(false);
  const [orcaOpen, setOrcaOpen] = useState(false);
  // 在线下载 | 使用已有模型 (no collapsed section): the existing-model flow is one click away, prefilled when a download was found.
  const [source, setSource] = useState<'online' | 'existing'>(existingRequest ? 'existing' : 'online');
  const [prefill, setPrefill] = useState<ExistingPrefill | undefined>(existingRequest);
  const [existingNotice, setExistingNotice] = useState('');
  const [existingJumpKey, setExistingJumpKey] = useState(0);
  const localSection = useRef<HTMLDivElement>(null);
  const onboard = onboardCopy(language);
  const [submitting, setSubmitting] = useState(false);
  // Free space of the model volume from the last disk preflight; the DeepSeek default set depends on it (dsv41_fit.recommend).
  const [diskFreeGB, setDiskFreeGB] = useState<number | undefined>(undefined);
  const [error, setError] = useState('');
  const submitLock = useRef(false);
  const detailHeading = useRef<HTMLHeadingElement>(null);
  const rowRefs = useRef(new Map<string, HTMLButtonElement>());
  const knownDirectory = useRef<{ runtimeKey: string; path: string } | undefined>(undefined);
  const defaults = useQuery({ queryKey: defaultsQueryKey, queryFn: async () => core.normalizeModelDownloadDefaults(await core.loadStore<unknown>(core.MODEL_DOWNLOAD_DEFAULTS_KEY, null)), staleTime: Infinity, retry: false, refetchOnWindowFocus: false });
  const saved = defaults.data ?? core.defaultModelDownloadDefaults();
  // A detected, ready runtime counts even before it is registered: preparing a model is what registers it (#75).
  const detectedReady = detectedRuntimes.find(item => item.readiness === 'ready' && !!item.profile.installDir)?.profile;
  const runtime = [runtimeOverride, saved.runtime, fallbackRuntime, detectedReady].find((candidate): candidate is ServiceProfile => !!candidate?.managed && !!candidate.installDir);
  const searchTerm = search.trim().toLocaleLowerCase();
  const runtimeEntry = runtime && runtimeVersions.find(item => item.installDir === runtime.installDir);
  const detectedEntry = runtime && detectedRuntimes.find(item => item.installDir === runtime.installDir);
  const runtimeRelease = runtimeEntry?.releaseVersion ?? detectedEntry?.releaseVersion;
  // A family whose installer ships with a newer Strata release (DeepSeek-V4.1-Flash: 0.2.5) is hidden for an older or unknown release.
  // A quant whose installer is newer still (DeepSeek's Unsloth UD-IQ1_S / UD-IQ1_M: 0.2.9) is hidden the same way.
  // Experimental families (Qwen4-35B-A3B, Ling-3.2-Air) stay visible on older releases so their cards show the experimental notice and disable install with an update prompt.
  const catalog = platformCatalog(packagePlatform, gpus).filter(model => !runtime || core.isExperimentalCatalogFamily(model.family) || core.catalogReleaseGate(model.family, runtimeRelease)?.ok !== false).map(model => core.catalogQuantsForRelease(model, runtimeRelease, !!runtime));
  const blockedCatalog = core.MODEL_CATALOG.filter(model => core.officialFamilyBlock(model.family, packagePlatform, gpus));
  const communityModels = community.models.filter(model => `${model.name} ${model.repo}`.toLocaleLowerCase().includes(searchTerm));
  const communityEntry = communityModels.find(model => model.id === communityId) ?? communityModels[0];
  const filtered = catalog.filter(model => `${model.name} ${model.family} ${familyDescription(model.family, zh)}`.toLocaleLowerCase().includes(searchTerm));
  const entry = filtered.find(model => model.id === selectedId) ?? filtered[0];
  const deepseek = entry?.family === 'deepseek41';
  const recommendedQuant = deepseek ? core.recommendDeepseek41(machineMemoryGB, diskFreeGB) : undefined;
  const selection: Selection = entry ? selections[entry.id] ?? { quant: recommendedQuant ?? entry.quants[0] ?? '', context: entry.fixedContext ?? entry.defaultContext ?? 32768, images: false } : { quant: '', context: 32768, images: false };
  const hasVisionReader = core.visionReaderOfInstall(runtime?.installDir, detectedRuntimes);
  const { quant, images: imagesChoice } = selection;
  const imagesAllowed = core.engineAllowsImageInput(!!entry?.images, hasVisionReader);
  const images = imagesAllowed && imagesChoice;
  // DeepSeek before Strata 0.2.7 keeps the fixed 8K even if a larger size was picked for a newer runtime.
  const context = entry?.fixedContext && core.catalogContextLocked(entry, runtimeRelease) ? entry.fixedContext : selection.context;
  const contextValid = Number.isInteger(context) && context >= 512 && context <= 1048576;
  const info = entry?.quantInfo[quant];
  const releaseGate = entry ? core.catalogReleaseGate(entry.family, runtimeRelease) : null;
  const releaseBlocked = !!runtime && !!releaseGate && !releaseGate.ok;
  const backendGate = entry ? core.catalogQuantBackendGate(entry.family, quant, gpus) : null;
  const backendBlocked = !!backendGate && !backendGate.ok;
  const backendBlockedRows = entry
    ? entry.quants
      .map(variant => ({ variant, gate: core.catalogQuantBackendGate(entry.family, variant, gpus) }))
      .filter((item): item is { variant: string; gate: core.QuantBackendGate } => !!item.gate && !item.gate.ok)
    : [];
  const runtimeVersion = runtimeEntry?.runtimeVersion ?? detectedEntry?.runtimeVersion;
  const shapeEngineVersions = runtimeEntry?.shapeEngineVersions ?? detectedEntry?.shapeEngineVersions;
  const shapeEngineVersion = entry?.shapeEngine ? shapeEngineVersions?.[entry.shapeEngine.shape] : undefined;
  const shapeEngineGate = entry?.shapeEngine ? core.catalogShapeEngineGate(entry.family, quant, shapeEngineVersion) : null;
  const shapeEngineBlocked = !!runtime && !!shapeEngineGate && !shapeEngineGate.ok;
  const engineGate = entry && !entry.shapeEngine ? (core.catalogQuantEngineGate(entry.family, quant, runtimeVersion) ?? core.catalogEngineGate(entry.family, runtimeVersion)) : null;
  const engineBlocked = !!engineGate && !engineGate.ok;
  const disk = useQuery({ queryKey: ['setupDisk', runtime?.id, runtime?.installDir, runtime?.configPath, runtime?.pythonPath, entry?.family, quant, images],
    queryFn: () => core.setupDiskPreflight(runtime!, entry!.family, quant, images), enabled: desktop && defaults.isSuccess && !!runtime?.installDir && !!entry, staleTime: 15000, refetchInterval: 60000, retry: false, refetchOnWindowFocus: false });
  const localModels = useQuery({ queryKey: ['localModels', runtime?.id, runtime?.installDir, runtime?.configPath], queryFn: () => core.listLocalModels(runtime!), enabled: desktop && !!runtime?.installDir, staleTime: 15000, refetchInterval: 30000, retry: false });
  const freeBytes = disk.data?.volumes[0]?.availableBytes;
  const freeGB = freeBytes != null ? freeBytes / 1e9 : undefined;
  useEffect(() => { if (freeGB !== undefined) setDiskFreeGB(current => current !== undefined && Math.abs(current - freeGB) < 1 ? current : freeGB); }, [freeGB]);
  const runtimeKey = JSON.stringify([runtime?.id, runtime?.installDir, runtime?.configPath]);
  if (disk.data?.dataDirectory && !disk.isError) knownDirectory.current = { runtimeKey, path: disk.data.dataDirectory };
  const modelDirectory = knownDirectory.current?.runtimeKey === runtimeKey ? knownDirectory.current.path : undefined;
  const downloaded = useDownloadedModels(desktop, [modelDirectory]);
  const found = downloaded.data ?? [];
  const unused = unusedDownloaded(found, [...(knownModels ?? []), ...(localModels.data ?? [])]);
  const selectedOnDisk = onLocalSetup && entry && quant ? quantLive(entry, quant, tasks, localModels.data, machineMemoryGB, packagePlatform, found).onDisk : undefined;
  const useExisting = (model?: core.DownloadedModel) => {
    setSource('existing'); setShowDetail(false); setError('');
    if (model) setPrefill({ directory: model.directory, groupId: model.group.id, key: Date.now() });
    setExistingNotice(model
      ? text(`已切到「使用已有模型」并预填：${model.directory}`, `Switched to "Use an existing model" with: ${model.directory}`)
      : text('已切到「使用已有模型」，请在下方选择模型文件夹或 GGUF 文件。', 'Switched to "Use an existing model". Choose a model folder or GGUF file below.'));
    setExistingJumpKey(current => current + 1);
  };
  useEffect(() => {
    if (source !== 'existing' || !existingJumpKey) return;
    const frame = requestAnimationFrame(() => {
      localSection.current?.scrollIntoView?.({ block: 'start', behavior: 'smooth' });
      localSection.current?.focus?.({ preventScroll: true });
    });
    return () => cancelAnimationFrame(frame);
  }, [source, existingJumpKey]);
  useEffect(() => { if (existingRequest) { setSource('existing'); setShowDetail(false); setPrefill(existingRequest); } }, [existingRequest?.key]);
  const runtimeStatus = useQuery({ queryKey: ['model-download-runtimes'], queryFn: core.localRuntimeInstallation, enabled: desktop && settingsOpen, staleTime: 15000, retry: false });
  const runtimeChoices = [...runtimes, ...(runtimeStatus.data?.result ? [runtimeStatus.data.result.profile] : []), ...(runtimeStatus.data?.detectedRuntimes ?? []).filter(item => item.readiness === 'ready').map(item => item.profile)].filter((item, index, all) => all.findIndex(other => other.id === item.id) === index);
  const sourceLabel = saved.options.source === 'modelscope' ? 'ModelScope' : saved.options.source === 'mirror' ? text('HF 镜像', 'HF mirror') : 'Hugging Face';
  const backendLabel = saved.options.backend === 'cuda' ? 'CUDA' : saved.options.backend === 'hip' ? 'HIP' : saved.options.backend === 'sycl' ? 'SYCL' : text('自动', 'Auto');
  const gpuLabel = saved.options.gpus ? `${text('显卡', 'GPU')} ${saved.options.gpus}` : text('显卡自动选择', 'Automatic GPU selection');
  const downloadCount = tasks.filter(task => task.kind.includes('setup') && task.state === 'running').length;
  // Live: while a download runs, refresh the shared task list every 3 s so row progress moves without a manual reload.
  const liveDownloads = tasks.some(task => /setup|download|prepare/i.test(task.kind) && task.state === 'running');
  useEffect(() => { if (!desktop || !liveDownloads) return; const timer = window.setInterval(() => { void queryClient.invalidateQueries({ queryKey: ['tasks'] }); }, 3000); return () => window.clearInterval(timer); }, [desktop, liveDownloads, queryClient]);
  const liveLocal = localModels.data;
  const rows = Object.fromEntries(catalog.map(model => [model.id, rowLive(model, tasks, liveLocal, machineMemoryGB, packagePlatform, found)]));
  const changedRows = useChangedRows(Object.fromEntries(Object.entries(rows).map(([id, row]) => [id, JSON.stringify([row.local, row.downloading, row.progress === undefined ? -1 : Math.floor(row.progress / 5), row.failed, row.fit])])));
  const news = useCatalogNews(catalog);
  const liveAt = Math.max(localModels.dataUpdatedAt || 0, disk.dataUpdatedAt || 0);
  const fitLabel = (fit?: string) => fit === 'fits' ? text('适合', 'Fits') : fit === 'tight' ? text('偏紧', 'Tight') : fit === 'over' ? text('内存不足', 'Too large') : text('未实测', 'Not measured');
  const maxRam = Math.max(machineMemoryGB ?? 0, ...catalog.flatMap(model => Object.values(model.quantInfo).map(value => value.ramGB))) * 1.05;
  const setSelection = (patch: Partial<Selection>) => { if (entry) { setSelections(current => ({ ...current, [entry.id]: { ...selection, ...patch } })); setError(''); } };
  const resourceRequest = defaults.isSuccess && runtime && entry && contextValid && saved.options.gpus !== 'all' ? {
    installationId: runtime.id, family: entry.family, quant, context, images, kv: context <= 8192 ? 'fp16' : 'int8', gpuIds: saved.options.gpus ? saved.options.gpus.split(',').map(Number) : [], parallel: 1,
  } : undefined;
  const prepareStatus = resolveModelDownloadPrepareStatus({
    language,
    desktop,
    defaultsPending: defaults.isPending,
    defaultsError: defaults.isError,
    defaultsSuccess: defaults.isSuccess,
    hasRuntime: !!runtime?.installDir,
    releaseBlocked,
    backendBlocked,
    shapeEngineGate: runtime ? shapeEngineGate : null,
    engineBlocked,
    busy,
    submitting,
    settingsOpen,
    contextValid,
    diskPending: disk.isPending,
    diskError: disk.isError,
    diskErrorCause: disk.error,
    disk: disk.data,
  });
  const resourceUnavailableReason = defaults.isPending ? text('正在读取公共配置，读取完成后将检查本机资源与磁盘空间。', 'Loading shared settings. Local resources and disk space will be checked once loaded.')
    : defaults.isError ? text('公共配置读取失败，请打开「模型下载配置」检查后保存。', 'Shared settings could not be read. Open "Download settings" to check and save.')
    : !runtime ? text('选择运行环境后可检查本机资源。', 'Choose a runtime to check local resources.')
    : !contextValid ? text('请填写有效的上下文长度后重新预估。', 'Enter a valid context length to estimate resources.')
    : saved.options.gpus === 'all' ? text('已选择全部 GPU，当前规则无法完整估算多卡配置。', 'All GPUs are selected. Current rules cannot fully estimate multi-GPU configurations.')
    : undefined;
  const diskUncheckedReason = !desktop ? undefined
    : defaults.isPending ? text('公共配置读取中，完成后将自动检查磁盘空间。', 'Loading shared settings; disk space will be checked once ready.')
    : defaults.isError ? text('公共配置读取失败，请打开「模型下载配置」检查后保存。', 'Shared settings could not be read. Open "Download settings" to check and save.')
    : !runtime?.installDir ? text('尚未选择运行环境，选择后将自动检查磁盘空间。', 'No runtime selected yet; disk space will be checked once a runtime is chosen.')
    : undefined;
  const saveDefaults = async (value: core.ModelDownloadDefaults) => {
    const normalized = core.normalizeModelDownloadDefaults(value);
    await core.saveStore(core.MODEL_DOWNLOAD_DEFAULTS_KEY, normalized);
    queryClient.setQueryData(defaultsQueryKey, normalized);
    onRuntimeChange(normalized.runtime);
    setSettingsOpen(false); setError('');
  };
  const prepare = async () => {
    if (submitLock.current || busy || settingsOpen || !desktop || !runtime || !entry || !defaults.isSuccess) return;
    submitLock.current = true; setSubmitting(true); setError('');
    try {
      const snapshot = core.snapshotModelDownloadRequest(runtime, { model: entry.family, ...selection, context }, saved.options, runtimeRelease);
      // Revalidate the captured target, not whichever model the user views after this await.
      const checked = await core.setupDiskPreflight(snapshot.profile, snapshot.model, snapshot.quant, snapshot.images);
      if (checked.status !== 'ready') throw new Error(checked.status === 'insufficient' ? text('磁盘空间不足，请检查存储位置或清理空间。', 'Insufficient disk space. Check the storage location or free space.') : text('磁盘空间尚未核验，请重新检查。', 'Disk space is unverified. Check again.'));
      await onPrepare(snapshot);
    } catch (cause) { setError(core.normalizeError(cause).message); }
    finally { submitLock.current = false; setSubmitting(false); }
  };
  const importConfig = async () => {
    try { const path = await onChooseFile(); if (path) await onImportConfig(path, runtime); }
    catch (cause) { setError(core.normalizeError(cause).message); }
  };
  const selectModel = (id: string) => { setSelectedId(id); setShowDetail(true); setError(''); requestAnimationFrame(() => { if (window.matchMedia('(max-width: 1050px)').matches) detailHeading.current?.focus(); }); };
  return <section className="model-download-page" data-testid="model-download-page" data-detail={showDetail}>
    <header className="model-download-header"><div><h2>{text('下载模型', 'Download models')}</h2><p>{text('浏览官方模型目录（以及标注清楚的社区版本），选择版本并准备到本机。', 'Browse the official catalog (and clearly labelled community builds), choose a variant, and prepare it locally.')}</p></div><div className="model-download-actions">{onLocalSetup && <button type="button" data-testid="existing-model-shortcut" onClick={() => useExisting()}><FileInput size={18}/>{existingModelCopy(language).title}</button>}<button type="button" disabled={defaults.isPending || submitting} onClick={() => setSettingsOpen(true)}><Settings2 size={18}/>{text('模型下载配置', 'Download settings')}</button><button type="button" onClick={onTasks}><Download size={18}/>{text('下载任务', 'Download tasks')}<span className="model-download-count">{downloadCount}</span></button></div></header>
    <div className="model-download-common"><Settings2 size={17}/><strong>{text('公共配置', 'Shared settings')}</strong>{defaults.isPending ? <span role="status">{text('正在读取…', 'Loading…')}</span> : defaults.isError ? <span role="alert" className="model-download-error">{text('公共配置读取失败，请打开配置检查后保存。', 'Shared settings could not be read. Open settings and save to recover.')}</span> : <><span>{sourceLabel}</span><span aria-hidden="true">·</span>{!(desktop && runtime?.installDir) && <><code title={modelDirectory ?? runtime?.installDir}>{runtime?.installDir ? modelDirectory ?? runtime.installDir : text('尚未选择运行环境', 'No runtime selected')}</code><span aria-hidden="true">·</span></>}<span>{gpuLabel}{saved.options.backend !== 'auto' ? ` (${backendLabel})` : ''}</span></>}<small>{text('新下载任务使用这些默认设置。', 'Defaults apply to new download tasks.')}</small></div>
    {runtime?.installDir && <ModelLocationStrip language={language} desktop={desktop} installDir={runtime.installDir} disabled={busy || submitting} onChooseDirectory={onChooseDirectory}/>}
    {!runtime?.installDir && !defaults.isPending && <div className="model-download-runtime-needed"><p>{text('选择已有 Strata 运行环境，或先安装运行环境。模型目录可以先浏览。', 'Choose an existing Strata runtime or install one first. You can browse the catalog now.')}</p><button type="button" onClick={() => setSettingsOpen(true)}>{text('选择运行环境', 'Choose runtime')}</button><button type="button" onClick={onEnvironment}>{text('安装运行环境', 'Install runtime')}</button></div>}
    {onLocalSetup && <DownloadedModelsCard language={language} models={unused} disabled={busy || submitting} onUse={useExisting}/>}
    {onLocalSetup && <ModelSourceChoice language={language} value={source} foundCount={found.length} onChange={value => { if (value === 'existing') useExisting(); else { setSource('online'); setExistingNotice(''); } }}/>}
    {(!onLocalSetup || source === 'online') && <div className="model-download-browser">
      <div className="model-download-list"><div className="d2-catalog-fit" data-testid="catalog-fit-basis"><strong>{text('适合这台电脑', 'Fits this machine')}</strong><span>{machineMemoryGB ? text(`按内存 ${Math.round(machineMemoryGB)} GB${disk.data?.volumes[0]?.availableBytes != null ? `、磁盘可用 ${Math.round(disk.data.volumes[0]!.availableBytes! / 1024 ** 3)} GB` : ''} 判断`, `Based on ${Math.round(machineMemoryGB)} GB memory${disk.data?.volumes[0]?.availableBytes != null ? ` and ${Math.round(disk.data.volumes[0]!.availableBytes! / 1024 ** 3)} GB free disk` : ''}`) : text('未取得本机内存，适配状态未实测', 'Machine memory unknown; fit not measured')}</span><span className={`d2-catalog-live${localModels.isError ? ' is-error' : ''}`} role="status" aria-live="polite"><i className={localModels.isError ? 'is-error' : desktop && runtime?.installDir ? 'is-on' : ''}/>{localModels.isError ? text('本机模型读取失败，下载进度仍实时更新', 'Local models unreadable; download progress still live') : <>{desktop && runtime?.installDir ? text(`实时更新${liveAt ? ` · ${new Date(liveAt).toLocaleTimeString(language, { hour: '2-digit', minute: '2-digit', second: '2-digit' })}` : ''}`, `Live${liveAt ? ` · ${new Date(liveAt).toLocaleTimeString(language, { hour: '2-digit', minute: '2-digit', second: '2-digit' })}` : ''}`) : text('目录快照', 'Catalog snapshot')}</>}</span></div><div className="model-download-search"><label><Search size={18}/><input type="search" aria-label={text('搜索模型', 'Search models')} placeholder={text('搜索模型', 'Search models')} value={search} onChange={event => { setSearch(event.target.value); setShowDetail(false); }}/>{search && <button type="button" className="model-download-clear" aria-label={text('清除搜索', 'Clear search')} onClick={() => setSearch('')}><X size={14}/></button>}</label><span>{text(`${scope === 'community' ? communityModels.length : filtered.length} 个模型`, `${scope === 'community' ? communityModels.length : filtered.length} models`)}</span></div>
        <div className="cat-scope" data-testid="catalog-scope"><Segmented ariaLabel={copy.scopeLabel} value={scope} onValueChange={value => { setScope(value as 'official' | 'community'); setShowDetail(false); }} options={[{ value: 'official', label: copy.scopeOfficial }, { value: 'community', label: copy.scopeCommunity }]}/>{scope === 'community' && <span className="cat-discovery" role="status">{copy.discovery[community.state]}{community.state !== 'loading' && <button type="button" onClick={() => void community.refresh()}>{copy.refresh}</button>}</span>}</div>{scope === 'community' && <p className="cat-scope-intro">{copy.communityIntro}</p>}{scope === 'community' ? <div className="model-download-models" aria-label={copy.scopeCommunity}>{communityModels.map(model => { const block = core.communityAvailability(model, packagePlatform); const status = block.downloadable ? '' : block.reason === 'orcaImport' ? text('ORCA 导入', 'ORCA import') : text('Mac 不可用', 'Not on Mac'); return <button key={model.id} type="button" className={`model-download-model${communityEntry?.id === model.id ? ' is-selected' : ''}${block.downloadable || block.reason === 'orcaImport' ? '' : ' cat-is-blocked'}`} aria-pressed={communityEntry?.id === model.id} onClick={() => { setCommunityId(model.id); setShowDetail(true); }}><span className="model-download-model-icon"><HardDrive size={24}/></span><span className="model-download-model-copy"><strong>{model.name}</strong><span><CommunityBadge model={model} copy={copy}/> {model.repo.split('/')[0]}</span><small>{text(`${model.quants.length} 个量化版本`, `${model.quants.length} ${model.quants.length === 1 ? 'quantization' : 'quantizations'}`)} · {Math.min(...model.quants.map(item => model.quantInfo[item]!.downloadGB))} GB{model.quants.length > 1 ? text(' 起', ' +') : ''}</small></span><span className="d2-catalog-status is-unknown"><span>{status}</span></span><ChevronRight size={17}/></button>; })}</div> : <div className="model-download-models" aria-label={text('模型目录', 'Model catalog')}>{filtered.map(model => <button key={model.id} ref={element => { if (element) rowRefs.current.set(model.id, element); else rowRefs.current.delete(model.id); }} type="button" className={`model-download-model${entry?.id === model.id ? ' is-selected' : ''}${changedRows.has(model.id) ? ' d2-flash' : ''}`} data-live-fit={rows[model.id]?.fit ?? 'unknown'} aria-pressed={entry?.id === model.id} onClick={() => selectModel(model.id)}><span className="model-download-model-icon"><HardDrive size={24}/></span><span className="model-download-model-copy"><strong>{model.name}{core.isExperimentalCatalogFamily(model.family) && <em className="qwen4-experimental-tag" data-testid={`${model.family}-list-badge`}>{text('实验性', 'Experimental')}</em>}</strong><span>{familyDescription(model.family, zh)}</span><small>{text(`${model.quants.length} 个量化版本`, `${model.quants.length} ${model.quants.length === 1 ? 'quantization' : 'quantizations'}`)} · {Math.min(...Object.values(model.quantInfo).map(value => value.downloadGB))} GB{model.quants.length > 1 ? text(' 起', ' +') : ''}</small></span><span className={`d2-catalog-status is-${rows[model.id]?.fit ?? 'unknown'}`}>{news[model.id] && <em className="d2-catalog-news">{news[model.id] === 'new' ? text('新', 'New') : text('已更新', 'Updated')}</em>}{rows[model.id]?.downloading ? <b className="d2-catalog-progress" role="progressbar" aria-label={text('下载进度', 'Download progress')} aria-valuenow={rows[model.id]?.progress !== undefined ? Math.round(rows[model.id]!.progress!) : undefined}><i style={{ width: `${rows[model.id]?.progress ?? 0}%` }}/>{rows[model.id]?.progress !== undefined ? `${Math.round(rows[model.id]!.progress!)}%` : text('下载中', 'Downloading')}</b> : rows[model.id]?.local ? <b className="is-local">{text('已下载', 'Downloaded')}</b> : rows[model.id]?.onDisk ? <b className="is-ondisk" data-testid="catalog-on-disk">{onboard.onDisk}</b> : rows[model.id]?.failed ? <b className="is-failed">{text('上次失败', 'Last attempt failed')}</b> : null}<span>{fitLabel(rows[model.id]?.fit)}{rows[model.id]?.bestQuant ? ` · ${rows[model.id]!.bestQuant}` : ''}</span></span><ChevronRight size={17}/></button>)}{blockedCatalog.length > 0 && <div className="cat-blocked" data-testid="catalog-mac-unavailable"><span className="cat-blocked-head">{packagePlatform === 'macos' ? copy.macUnavailableHeading : copy.unavailableHeading}</span>{blockedCatalog.map(model => <div key={model.id} className="cat-blocked-row" aria-disabled="true"><b>{model.name}</b><small>{model.quants.join(' · ')}</small></div>)}<MacBlockNotes models={blockedCatalog} platform={packagePlatform} gpus={gpus} copy={copy}/></div>}</div>}
        {!(scope === 'community' ? communityModels.length : filtered.length) && <div className="model-download-empty"><Search size={26}/><h3>{text('没有匹配的模型', 'No matching models')}</h3><p>{text('试试模型名称或用途，例如 Qwen、Swift、代码。', 'Try a model name or purpose, such as Qwen, Swift, or coding.')}</p><button type="button" onClick={() => setSearch('')}>{text('清除搜索', 'Clear search')}</button></div>}
        <p className="model-download-catalog-note">{text('目录来自官方安装器快照，实际支持以所选运行环境为准。', 'Catalog from the official installer snapshot. Actual support depends on the selected runtime.')}<span>{core.MODEL_CATALOG[0]?.snapshotDate}</span></p>
      </div>
      {scope === 'community' ? (communityEntry ? <CommunityModelDetail key={communityEntry.id} model={communityEntry} platform={packagePlatform} hardware={hardware} machineMemoryGB={machineMemoryGB} language={language} desktop={desktop} runtime={runtime} hasVisionReader={hasVisionReader} busy={busy} options={saved.options} onBack={() => setShowDetail(false)} onOpenOrca={() => { if (orcaSection.current) { orcaSection.current.open = true; orcaSection.current.scrollIntoView({ block: 'start', behavior: 'smooth' }); } }} onCommunitySetup={onCommunitySetup}/> : <div className="model-download-no-detail" aria-hidden="true"><HardDrive size={32}/></div>) : entry ? <div className="model-download-detail"><div className="model-download-detail-body"><button type="button" className="model-download-back" onClick={() => { setShowDetail(false); requestAnimationFrame(() => rowRefs.current.get(entry.id)?.focus()); }}><ArrowLeft size={16}/>{text('返回模型列表', 'Back to models')}</button>
        <div className="model-download-detail-heading"><span className="model-download-family">{entry.family}</span><h3 ref={detailHeading} tabIndex={-1}>{entry.name}</h3><a href={entry.source} target="_blank" rel="noreferrer">{text('官方目录', 'Official catalog')}<ArrowUpRight size={13}/></a><p>{familyDescription(entry.family, zh)}{text('。选择适合自己的量化版本。', '. Choose a quantization for your setup.')}</p></div>
        <fieldset className="model-download-variants" disabled={submitting}><legend>{text('1. 选择量化版本', '1. Choose a quantization')}</legend><div className="model-download-variant-head" aria-hidden="true"><span>{text('量化', 'Quantization')}</span><span>{text('下载大小', 'Download size')}</span><span>{text('参考 RAM', 'RAM guidance')}</span><span>{machineMemoryGB ? text(`本机 ${Math.round(machineMemoryGB)} GB`, `This machine ${Math.round(machineMemoryGB)} GB`) : text('适配', 'Fit')}</span><span>{copy.colSpeed}</span></div>{entry.quants.map(variant => { const details = entry.quantInfo[variant]; const variantBackendGate = core.catalogQuantBackendGate(entry.family, variant, gpus); const variantBackendBlocked = !!variantBackendGate && !variantBackendGate.ok; return <label key={variant} className={`model-download-variant${quant === variant ? ' is-selected' : ''}${variantBackendBlocked ? ' is-blocked' : ''}`} aria-disabled={variantBackendBlocked || undefined} data-quant={variant} data-backend-blocked={variantBackendBlocked ? 'true' : undefined}><span><Radio name="model-download-quant" value={variant} checked={quant === variant} disabled={variantBackendBlocked} onChange={() => { if (!variantBackendBlocked) setSelection({ quant: variant }); }}/><span>{variant}</span>{deepseek ? <>{variant === recommendedQuant && <small className="model-download-recommended" data-testid="dsv41-recommended">{text('推荐', 'Recommended')}</small>}{details?.manualOnly && <small className="model-download-manual">{text('仅手动选择', 'Manual only')}</small>}</> : variant === entry.quants[0] && <small>{text('起步版本', 'Starter')}</small>}{variantBackendBlocked && <small className="model-download-backend-blocked" data-testid={`quant-backend-blocked-badge-${variant}`}>{quantBackendOnlyLabel(variantBackendGate.backends, zh)}</small>}</span><span>{details?.downloadGB ?? '—'} GB</span><span>{details?.ramGB ?? '—'} GB</span><span className="d2-variant-fit">{(() => { const live = quantLive(entry, variant, tasks, liveLocal, machineMemoryGB, packagePlatform, found); return <>{machineMemoryGB && details ? <D2DotAxis value={details.ramGB} max={maxRam} limit={machineMemoryGB} warn={live.fit !== 'fits'} label={fitLabel(live.fit)}/> : null}<small className={live.onDisk && !live.downloading ? 'is-ondisk' : `is-${live.fit ?? 'unknown'}`}>{live.downloading ? (live.progress !== undefined ? `${text('下载中', 'Downloading')} ${Math.round(live.progress)}%` : text('下载中', 'Downloading')) : live.local ? text('已下载', 'Downloaded') : live.onDisk ? onboard.onDisk : fitLabel(live.fit)}</small></>; })()}</span><span><EstimateCell estimate={core.estimatePerformance(entry.family, variant, hardware)} copy={copy}/></span></label>; })}</fieldset>{backendBlockedRows.length > 0 && <p className="cat-block model-download-backend-note" data-testid="quant-backend-blocked-note">{quantBackendBlockedNotice(backendBlockedRows.map(item => item.variant), backendBlockedRows[0]!.gate.backends, entry.family, zh)}</p>}<MemoryNote estimate={core.estimatePerformance(entry.family, quant, hardware)} memoryGB={machineMemoryGB} copy={copy}/><p className="cat-note">{basisText(core.estimatePerformance(entry.family, quant, hardware), copy)}</p>
        {(info?.experimental || info?.nvidiaOnly || info?.backends?.length || info?.visionUntested || info?.minEngine || shapeEngineGate) && <p className="model-download-variant-warning" data-testid="model-download-variant-warning">{[info?.experimental && text('实验版本', 'Experimental'), info?.nvidiaOnly && text('仅支持 NVIDIA', 'NVIDIA only'), info?.backends?.length && quantBackendOnlyLabel(info.backends, zh), info?.visionUntested && text('图像能力未验证', 'Vision unverified'), shapeEngineGate ? (shapeEngineGate.ok ? text(`需要 shape 引擎 ${shapeEngineGate.label} ${shapeEngineGate.minEngine}+（已安装：${shapeEngineGate.currentVersion}）`, `Needs shape engine ${shapeEngineGate.label} ${shapeEngineGate.minEngine}+ (installed: ${shapeEngineGate.currentVersion})`) : !runtime ? text(`需要 shape 引擎 ${shapeEngineGate.label} ${shapeEngineGate.minEngine}+`, `Needs shape engine ${shapeEngineGate.label} ${shapeEngineGate.minEngine}+`) : shapeEngineGate.reason === 'too-old' ? text(`需要 shape 引擎 ${shapeEngineGate.label} ${shapeEngineGate.minEngine}+（已安装：${shapeEngineGate.currentVersion}）`, `Needs shape engine ${shapeEngineGate.label} ${shapeEngineGate.minEngine}+ (installed: ${shapeEngineGate.currentVersion})`) : text(`需要 shape 引擎 ${shapeEngineGate.label} ${shapeEngineGate.minEngine}+（未安装）`, `Needs shape engine ${shapeEngineGate.label} ${shapeEngineGate.minEngine}+ (not installed)`)) : info?.minEngine && text(`需要引擎 ${info.minEngine}+`, `Needs engine ${info.minEngine}+`)].filter(Boolean).join(' · ')}</p>}
        {entry.family === 'qwen4' && <Qwen4Panel language={language} quant={quant} desktop={desktop}/>}
        {entry.family === 'ling32' && <Ling32Panel language={language} quant={quant}/>}
        {entry.family === 'nvfp4' && <Nvfp4Panel language={language} quant={quant} images={images} disk={disk.data}/>}
        {deepseek && <Deepseek41Panel language={language} quant={quant} memoryGB={machineMemoryGB} gpus={gpus} disk={disk.data} recommended={recommendedQuant}/>}
        {entry.fixedContext && !core.catalogContextLocked(entry, runtimeRelease) ? <Deepseek41ContextPreset language={language} quant={quant} context={context} disabled={submitting} onChange={value => setSelection({ context: value })}/> : entry.fixedContext ? <div className="model-download-preset is-locked" data-testid="fixed-context-preset"><Settings2 size={17}/><strong>{text('启动预设', 'Startup preset')}</strong><span>{core.formatContextTokens(entry.fixedContext, language)} {text('上下文（固定）· 图像关闭', 'context (fixed) · Images off')}</span><small>{text('此模型的安装器只支持 8K 文本，速度档与加载方式在“运行配置”中调整。', 'This installer supports 8K text only; set the speed and load mode in the run configuration.')}</small></div> : <details className="model-download-preset" key={entry.id}><summary><Settings2 size={17}/><strong>{text('启动预设', 'Startup preset')}</strong><span>{contextValid ? core.formatContextTokens(context, language) : '—'} {text('上下文', 'context')}{contextValid && core.isExtendedContext(context) ? text(' · 实验性', ' · experimental') : ''} · {images ? text('图像开启', 'Images on') : text('图像关闭', 'Images off')}</span><ChevronRight size={16}/></summary><div className="model-download-preset-body"><div className="model-download-context-presets" role="group" aria-label={text('常用上下文', 'Common contexts')}>{DOWNLOAD_CONTEXT_PRESETS.map(value => <button key={value} type="button" className={context === value ? 'is-selected' : undefined} aria-pressed={context === value} disabled={submitting} onClick={() => setSelection({ context: value })}>{core.formatContextTokens(value, language)}{core.isExtendedContext(value) && <small>{text('实验性', 'exp.')}</small>}</button>)}</div><label><span>{text('上下文长度', 'Context length')}</span><NumberField aria-label={text('上下文长度', 'Context length')} min={512} max={1048576} step={512} value={context} disabled={submitting} onChange={event => setSelection({ context: Number(event.target.value) })}/></label><label className="model-download-image-toggle"><span>{text('启用图像支持', 'Enable image support')}</span><Toggle ariaLabel={text('启用图像支持', 'Enable image support')} checked={images} disabled={!imagesAllowed || submitting} onCheckedChange={images => setSelection({ images })}/></label>{!hasVisionReader && entry.images && <p className="model-download-note" data-testid="model-download-no-vision">{core.engineVisionTextOnly(language)}</p>}{!contextValid && <p role="alert" className="model-download-error">{text('上下文需为 512–1,048,576 的整数。', 'Context must be an integer between 512 and 1,048,576.')}</p>}<p>{text('较长上下文和图像支持可能增加资源占用。', 'Longer context and image support may increase resource use.')}</p></div></details>}
        {contextValid && entry.family !== 'deepseek41' && <ContextExtensionNotice mode="setup" language={language} context={context} kv={context <= 8192 ? 'fp16' : 'int8'}/>}
        <ResourceAssessmentPanel compact desktop={desktop} language={language} request={resourceRequest} unavailableReason={resourceUnavailableReason} disk={disk.data} diskPending={disk.isPending && !!runtime && desktop && defaults.isSuccess} diskError={disk.error} diskUncheckedReason={diskUncheckedReason} onRefreshDisk={() => void disk.refetch()}/>
      </div><footer className="model-download-submit"><div><span>{text('已选择', 'Selected')}: <strong>{quant} · {contextValid ? core.formatContextTokens(context, language) : '—'} · {images ? text('图像开启', 'Images on') : text('图像关闭', 'Images off')}</strong></span>{selectedOnDisk && <button type="button" className="primary" data-testid="use-downloaded-model" disabled={busy || submitting} title={selectedOnDisk.directory} onClick={() => useExisting(selectedOnDisk)}><HardDrive size={18}/>{onboard.useDirect} · {onboard.noRedownload}</button>}<button type="button" className={selectedOnDisk ? undefined : 'primary'} data-testid="model-download-prepare-btn" disabled={prepareStatus.kind !== 'ready'} onClick={() => void prepare()}><Download size={18}/>{submitting ? text('正在检查并提交…', 'Checking and submitting…') : `${text('下载并准备', 'Download and prepare')} · ${info?.downloadGB ?? '—'} GB`}</button></div>{error && <p role="alert" className="model-download-error">{error}</p>}{releaseBlocked && <p role="alert" className="model-download-error" data-testid="release-gate-error">{text(`此模型需要 Strata ${releaseGate!.minRelease} 或更新版本（当前：${runtimeRelease ?? '未知'}）。请先更新 Strata。`, `This model needs Strata ${releaseGate!.minRelease} or newer (current: ${runtimeRelease ?? 'unknown'}). Update Strata first.`)}</p>}{!releaseBlocked && backendBlocked && backendGate && <p role="alert" className="model-download-error" data-testid="backend-gate-error">{quantBackendBlockedNotice([quant], backendGate.backends, entry.family, zh)}</p>}{!releaseBlocked && !backendBlocked && shapeEngineBlocked && shapeEngineGate && !shapeEngineGate.ok && <p role="alert" className="model-download-error" data-testid="shape-engine-gate-error">{shapeEngineGateNotice(shapeEngineGate, entry.family === 'qwen4' ? 'Qwen4' : entry.name, zh)}</p>}{!releaseBlocked && !backendBlocked && engineBlocked && <p role="alert" className="model-download-error" data-testid="engine-gate-error">{text(`此模型需要引擎 ${engineGate!.minEngine} 或更新（当前：${runtimeVersion ?? '未知'}）。请先更新 Strata。`, `This model needs engine ${engineGate!.minEngine} or newer (current: ${runtimeVersion ?? 'unknown'}). Update Strata first.`)}</p>}<p data-testid="model-download-prepare-status" data-reason={prepareStatus.kind} role={prepareStatus.role} className={prepareStatus.role === 'alert' ? 'model-download-error' : undefined}>{prepareStatus.message}</p></footer></div> : <div className="model-download-no-detail" aria-hidden="true"><HardDrive size={32}/></div>}
    </div>}
    {onLocalSetup && source === 'existing' && <div ref={localSection} tabIndex={-1} className="model-source-existing" data-testid="existing-model-section">{existingNotice && <p className="model-source-existing-notice" role="status" data-testid="existing-model-switch-notice">{existingNotice}</p>}<ExistingModelPanel language={language} key={prefill?.key ?? 'manual'} initialPath={prefill?.directory} initialGroupId={prefill?.groupId} desktop={desktop} runtime={runtime} runtimeVersion={runtimeVersion} shapeEngineVersions={shapeEngineVersions} hasVisionReader={hasVisionReader} busy={busy} options={saved.options} windows={windows} onChooseDirectory={onChooseDirectory} onChooseFile={onChooseFile} onSetup={onLocalSetup} onOrcaImport={onOrcaImport}/></div>}
    <details className="model-download-existing" onToggle={event => setExistingOpen(event.currentTarget.open)}><summary>{text('已有模型与兼容性检查', 'Existing models and compatibility')}</summary><div className="model-download-existing-actions"><p>{text('导入已有配置，或检查其它模型文件是否可用于当前环境。', 'Import an existing configuration, or check model-file compatibility with this runtime.')}</p><button type="button" disabled={!desktop || busy} onClick={() => void importConfig()}><FolderOpen size={16}/>{text('导入配置', 'Import configuration')}</button></div>{existingOpen && <><ModelInspectPanel key={runtime?.id ?? 'none'} language={language} desktop={desktop} installationId={runtime?.id} disabled={busy} onInspect={core.inspectModel} onChooseTarget={onChooseFile}/><div className="model-download-local-heading"><strong>{text('本地模型配置', 'Local model configurations')}</strong><button type="button" disabled={!desktop || !runtime?.installDir || localModels.isFetching} onClick={() => void localModels.refetch()}><RefreshCw size={14}/>{text('重新扫描', 'Rescan')}</button></div>{localModels.isError ? <p role="alert" className="model-download-error">{core.normalizeError(localModels.error).message}</p> : localModels.isPending && runtime ? <p>{text('正在读取…', 'Loading…')}</p> : localModels.data?.length ? <ul className="model-download-local-list">{localModels.data.map(model => <li key={model.configPath}><div><strong>{model.name}</strong><code>{model.configPath}</code></div><button type="button" disabled={busy} onClick={() => void onImportConfig(model.configPath, runtime)}>{text('导入配置', 'Import configuration')}</button></li>)}</ul> : <p>{text('所选运行环境没有可识别的本地模型配置。', 'No local model configurations were found in this runtime.')}</p>}</>}</details>
    {onOrcaImport && <details ref={orcaSection} className="model-download-orca" data-testid="orca-import-section" onToggle={event => setOrcaOpen(event.currentTarget.open)}><summary>{(orcaCopy[language] ?? orcaCopy.en).title}<span className="orca-import-badge" data-testid="orca-import-badge">{(orcaCopy[language] ?? orcaCopy.en).badge}</span></summary>{orcaOpen && <OrcaImportPanel language={language} desktop={desktop} runtime={runtime} busy={busy} options={saved.options} onChooseFile={onChooseFile} onImport={onOrcaImport}/>}</details>}
    {settingsOpen && <ModelDownloadSettingsDialog value={runtimeOverride ? { ...saved, runtime: runtimeOverride } : saved} runtimes={runtimeChoices} effectiveRuntime={runtime} modelDirectory={modelDirectory} language={language} desktop={desktop} onChooseDirectory={onChooseDirectory} onSave={saveDefaults} onClose={() => setSettingsOpen(false)} onDirtyChange={onDirtyChange} onSaveDraftReady={onSaveDraftReady}/>}
  </section>;
}

const gb = (bytes: number | null | undefined) => bytes == null ? undefined : bytes / 1e9;
/** "IST-DAS-2.25bpw" → "2.25 bpw"; other names as they are. */
const quantLabel = (quant: string) => /^IST-DAS-(\d+(?:\.\d+)?)bpw$/.exec(quant)?.[1]?.concat(' bpw') ?? quant;

/** Qwen4-35B-A3B experimental disclaimer, strata-q4-lite shape engine installer, and per-quant extra disk note. */
function Qwen4Panel({ language, quant, desktop }: { language: AppLanguage; quant: string; desktop: boolean }) {
  const zh = language === 'zh-CN', text = (cn: string, en: string) => zh ? cn : en;
  const info = core.MODEL_CATALOG.find(model => model.family === 'qwen4')?.quantInfo[quant];
  return <section className="qwen4-experimental-panel" data-testid="qwen4-panel" aria-label={text('Qwen4-35B-A3B 实验性说明', 'Qwen4-35B-A3B experimental notice')}>
    <p className="qwen4-experimental-notice" data-testid="qwen4-experimental-notice">{text('实验性：Manager 尚未在真机上验证本模型的完整安装与启动流程；Manager 现可直接下载并安装 strata-q4-lite 形状引擎。', 'Experimental: Manager has not verified the full install and launch flow for this model on real hardware; Manager can now download and install the strata-q4-lite shape engine.')}</p>
    <ShapeEnginePanel language={language} desktop={desktop}/>
    {info?.qualityNote && <p>{text(info.qualityNote.zh, info.qualityNote.en)}</p>}
    {info?.extraDiskGB && <p>{text(`下载之外，安装时还需约 ${info.extraDiskGB} GB 额外磁盘空间（trunk view + iq_pack + MTP 运行时）。`, `Beyond the download, install writes about ${info.extraDiskGB} GB more on disk (trunk view + iq_pack + MTP runtime).`)}</p>}
  </section>;
}

/** inclusionAI Ling-3.2-Air experimental disclaimer, split-join peak disk note, and release floor. */
function Ling32Panel({ language, quant }: { language: AppLanguage; quant: string }) {
  const zh = language === 'zh-CN', text = (cn: string, en: string) => zh ? cn : en;
  const info = core.MODEL_CATALOG.find(model => model.family === 'ling32')?.quantInfo[quant];
  return <section className="qwen4-experimental-panel" data-testid="ling32-panel" aria-label={text('Ling-3.2-Air 实验性说明', 'Ling-3.2-Air experimental notice')}>
    <p className="qwen4-experimental-notice" data-testid="ling32-experimental-notice">{text('实验性：Manager 尚未在真机上验证本模型的完整安装与启动流程，安装由上游 Strata 完成。', 'Experimental: Manager has not verified the full install and launch flow for this model on real hardware; installation is done by upstream Strata.')}</p>
    {info?.qualityNote && <p>{text(info.qualityNote.zh, info.qualityNote.en)}</p>}
    <p>{text('安装拼接时峰值需约 133 GB 空闲磁盘（已拼好的模型文件 + 一个分段）。', 'Peak disk space during download and join is about 133 GB free (the joined model file + one split part).')}</p>
    <p>{text('需要 Strata 0.2.25+。', 'Requires Strata 0.2.25+.')}</p>
  </section>;
}

/** NVFP4 requirements: disk need vs free (NVFP4-QAD: the download plus the one-time conversion on this PC), and the NVIDIA-only GPU note. */
function Nvfp4Panel({ language, quant, images, disk }: { language: AppLanguage; quant: string; images: boolean; disk?: core.SetupDiskPreflight }) {
  const zh = language === 'zh-CN', text = (cn: string, en: string) => zh ? cn : en;
  const need = core.nvfp4DiskNeedGB(quant, images);
  if (!need) return null;
  const needGB = gb(disk?.additionalBytesEstimate) ?? need.totalGB;
  const freeGB = gb(disk?.volumes[0]?.availableBytes);
  const short = freeGB !== undefined && freeGB < needGB;
  const max = Math.max(needGB, freeGB ?? 0) * 1.08 || 1;
  const parts = need.prepareGB ? text(`下载 ${need.downloadGB} GB + 本机转换 ${need.prepareGB} GB`, `${need.downloadGB} GB download + ${need.prepareGB} GB converted here`) : text(`下载 ${need.downloadGB} GB`, `${need.downloadGB} GB download`);
  return <section className="dsv41-panel" data-testid="nvfp4-panel" aria-label={text('NVFP4 需求', 'NVFP4 requirements')}>
    <div><strong>{text('磁盘', 'Disk')}</strong><div className={`dsv41-bar${short ? ' is-warn' : ''}`} data-testid="nvfp4-disk"><div className="dsv41-bar-track"><i style={{ width: `${Math.min(100, needGB / max * 100)}%` }}/>{freeGB !== undefined && <b style={{ left: `${Math.min(100, freeGB / max * 100)}%` }}/>}</div><small>{text(`需要 ${needGB.toFixed(0)} GB（${parts}）`, `Needs ${needGB.toFixed(0)} GB (${parts})`)}{freeGB !== undefined ? text(` · 可用 ${freeGB.toFixed(0)} GB`, ` · ${freeGB.toFixed(0)} GB free`) : ''}</small></div></div>
    {need.prepareGB > 0 && <p className="is-warn" data-testid="nvfp4-prepare">{text(`安装时会在这台电脑上把 NVIDIA 的权重转换成 Strata 格式，只做一次：约 20–40 分钟，另写约 ${need.prepareGB} GB，并自动安装 PyTorch。转换完成后 ${need.downloadGB} GB 原文件可以删除。`, `Setup converts NVIDIA's weights into a Strata pack on this PC, once: about 20–40 minutes, about ${need.prepareGB} GB more disk, and it installs PyTorch. The ${need.downloadGB} GB of original files can be deleted afterwards.`)}</p>}
    <p>{text('仅 NVIDIA 显卡。RTX 50 系有 FP4 张量核心，其它 NVIDIA 卡按 8-bit 精度运行。全部专家放进内存约需 80 GB，内存更少时常用专家放内存、其余读盘。', 'NVIDIA cards only. RTX 50 cards have FP4 tensor cores; other NVIDIA cards run it at 8-bit precision. About 80 GB of RAM keeps every expert in memory; with less, the most-used ones stay in RAM and the rest are read from disk.')}</p>
  </section>;
}

/** DeepSeek-V4.1-Flash requirements: disk need vs free (GB = 10^9 bytes), the dsv41_fit memory class (GiB, as setup.py's ram_gb() measures it; the same judgment as the catalog card, quantFitState), and the GPU it was measured on. */
function Deepseek41Panel({ language, quant, memoryGB, gpus, disk, recommended }: { language: AppLanguage; quant: string; memoryGB?: number; gpus?: string[]; disk?: core.SetupDiskPreflight; recommended?: string }) {
  const zh = language === 'zh-CN', text = (cn: string, en: string) => zh ? cn : en;
  const info = core.MODEL_CATALOG.find(model => model.family === 'deepseek41')?.quantInfo[quant];
  const needGB = gb(disk?.additionalBytesEstimate) ?? core.deepseek41DiskNeedGB(quant) ?? 0;
  const freeGB = gb(disk?.volumes[0]?.availableBytes);
  const memory = core.deepseek41MemoryClass(quant, memoryGB);
  const card = core.deepseek41HasCard(gpus);
  const bar = (value: number, limit: number | undefined, warn: boolean, label: string, testId: string) => {
    const max = Math.max(value, limit ?? 0) * 1.08 || 1;
    return <div className={`dsv41-bar${warn ? ' is-warn' : ''}`} data-testid={testId}><div className="dsv41-bar-track"><i style={{ width: `${Math.min(100, value / max * 100)}%` }}/>{limit !== undefined && <b style={{ left: `${Math.min(100, limit / max * 100)}%` }}/>}</div><small>{label}</small></div>;
  };
  const memoryText = {
    fits: text('专家权重可全部放进内存', 'All experts fit in memory'),
    tight: text('内存偏紧：常用专家放在内存，其余从模型文件读取，速度略降', 'Tight: the most-used experts stay in RAM, the rest are read from the model files, a bit slower'),
    spills: text(`内存低于 ${info?.ramGB ?? '—'} GiB：专家会从 SSD 读取，明显变慢（仍可运行）`, `Below ${info?.ramGB ?? '—'} GiB: experts are read from the SSD, much slower (still runs)`),
    unknown: text('未取得本机内存', 'Machine memory unknown'),
  }[memory];
  return <section className="dsv41-panel" data-testid="dsv41-panel" aria-label={text('DeepSeek-V4.1-Flash 需求', 'DeepSeek-V4.1-Flash requirements')}>
    <div><strong>{text('磁盘', 'Disk')}</strong>{bar(needGB, freeGB, freeGB !== undefined && freeGB < needGB, freeGB !== undefined ? text(`需要 ${needGB.toFixed(0)} GB（含 6 GB 余量）· 可用 ${freeGB.toFixed(0)} GB · 1 GB = 10⁹ 字节`, `Needs ${needGB.toFixed(0)} GB (incl. 6 GB headroom) · ${freeGB.toFixed(0)} GB free · 1 GB = 10⁹ bytes`) : text(`需要 ${needGB.toFixed(0)} GB（含 6 GB 余量）· 1 GB = 10⁹ 字节`, `Needs ${needGB.toFixed(0)} GB (incl. 6 GB headroom) · 1 GB = 10⁹ bytes`), 'dsv41-disk')}</div>
    <div><strong>{text('内存', 'Memory')}</strong>{bar(info?.expertsGB ? info.expertsGB + 9 : 0, memoryGB, memory === 'spills', `${memoryGB ? text(`本机 ${Math.round(memoryGB)} GiB · `, `This machine ${Math.round(memoryGB)} GiB · `) : ''}${info?.expertsGB ? text(`全部专家放进内存约需 ${Math.round(info.expertsGB + 9)} GiB · `, `All experts in memory need about ${Math.round(info.expertsGB + 9)} GiB · `) : ''}${memoryText}`, 'dsv41-memory')}</div>
    <p className={card === false ? 'is-warn' : undefined}>{card === false ? text('未检测到 NVIDIA 或 AMD 显卡：此模型需要至少 8 GB 显存的独立显卡。', 'No NVIDIA or AMD card detected: this model needs a discrete GPU with at least 8 GB.') : text('显卡：NVIDIA RTX 30/40/50 系或 Radeon AI PRO R9700，至少 8 GB 显存（上游以 12 GB 显卡实测）。Ryzen AI Max（Strix Halo）只在 Windows 上有 DeepSeek 引擎，Linux 上暂无（上游 #4814）。', 'GPU: NVIDIA RTX 30/40/50 series or Radeon AI PRO R9700, at least 8 GB (measured upstream on 12 GB cards). Ryzen AI Max (Strix Halo) has a DeepSeek engine on Windows only, none on Linux yet (upstream #4814).')}</p>
    <p data-testid="dsv41-quality">{info?.qualityNote ? text(info.qualityNote.zh, info.qualityNote.en) : text(`质量损失 ${info?.qualityLoss ?? '—'}（相对完整模型）。`, `Quality loss ${info?.qualityLoss ?? '—'} vs. the full model.`)}{recommended && recommended !== quant ? text(` 本机推荐 ${recommended}。`, ` Recommended here: ${recommended}.`) : ''}{info?.manualOnly ? text(` ${quantLabel(quant)} 不会被自动推荐。`, ` ${quantLabel(quant)} is never picked automatically.`) : ''}</p>
  </section>;
}
