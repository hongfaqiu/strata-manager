import type { AppLanguage } from "@strata-manager/core";
import { ModelsLead, RequirementMeter, machineMemoryGB, machineVramGB } from './D2PageStrips';
import type { HardwareReading } from './D2Visuals';
import type { EnvironmentInfo } from '@strata-manager/core';
import { useEffect, useRef, useState } from 'react';
import { useQueries } from '@tanstack/react-query';
import { Archive, ChevronDown, FileText, FolderOpen, LoaderCircle, MessageSquare, Pencil, Play, RefreshCw, Server, Settings2, Square, Trash2 } from 'lucide-react';
import * as core from '@strata-manager/core';
import type { JsonObject, LocalCandidate, LocalInstallationDetails, LocalModelConfiguration, LocalModelGroup, ProcessStatus, ServiceProfile } from '@strata-manager/core';
import { Badge, Empty } from '../components';
import { OfficialDialog, Toggle } from '../OfficialControls';
import { ModelConfigurationDropdown } from './ModelConfigurationDropdown';
import { ModelDeletionDialog } from './ModelDeletionDialog';
import { ConfigurationDeletionDialog } from './ConfigurationDeletionDialog';
import { ConfigCleanupDialog } from './ConfigCleanupDialog';
import { useTranslation } from 'react-i18next';
import { useShowAllVersions } from '../useShowAllVersions';
import { DownloadedModelsCard } from './DownloadedModelsCard';
import { useDownloadedModels } from './downloadedModels';
import { serviceManagerText, type ServiceManagerStringKey } from './ServiceManagerStrings';
import { localizeRuntimeError } from '../errorLocalization';
import './service-manager.css';
import './config-versions.css';

const pythonDepRepair = (reason?: string) => !!reason && /Python|regex|jinja2|依赖|依赖检测/i.test(reason);

type Action = (profile: ServiceProfile) => void | Promise<unknown>;
type CandidateAction = (candidate: LocalCandidate) => void | Promise<unknown>;
type InspectedProcess = ProcessStatus & { external?: boolean; canTakeOver?: boolean; reason?: string };
type ConfirmationAction = 'stop' | 'restart' | 'takeover' | 'unload' | 'delete';

export interface ServiceManagerPageProps {
  /** Live hardware from /metrics and static environment info, used by the D2 capacity lead and per-config requirement meter. */
  hardware?: HardwareReading;
  environment?: EnvironmentInfo;
  hardwareOnline?: boolean;
  profiles: ServiceProfile[];
  activeId: string;
  lastUsedId?: string;
  preparingId?: string;
  details?: LocalInstallationDetails[];
  candidates?: LocalCandidate[];
  /** Detected Strata installations; used to label versions and pick the current one. */
  runtimes?: core.DetectedRuntime[];
  discoveryLoading?: boolean;
  discoveryError?: unknown;
  onUseCandidate?: CandidateAction;
  /** Register and open the configuration without loading the model. */
  onConfigCandidate?: CandidateAction;
  onRepairPython?: (installDir: string) => Promise<void>; onCopyDiagnostics?: (target: { installDir: string; pythonPath?: string; configPath?: string; reason?: string; runtimeVersion?: string; releaseVersion?: string; name?: string }) => Promise<void>; onRefreshDiscovery?: () => void | Promise<unknown>;
  /** Refresh saved records and discovery after deleting model weights or configuration JSON. */
  onModelDeleted?: () => void | Promise<unknown>;
  language: AppLanguage;
  desktop: boolean;
  pollInterval?: number;
  streaming?: boolean;
  busyProfileIds?: string[];
  onSelect: Action;
  onAdd: () => void;
  onImport: () => void;
  /** Directories the user added for discovery; used for empty-state guidance. */
  addedDirectories?: string[];
  /** 「发现 N 个已下载模型 · 一键加入」 in the empty state: 下载模型 → 使用已有模型 with that folder. */
  onUseDownloaded?: (model: core.DownloadedModel) => void;
  onEdit: Action;
  /** Called after this page's delete confirmation. Remove the profile, never the installation. */
  onDelete: Action;
  onStart: Action;
  onStop: Action;
  onRestart: Action;
  /** Called only after explicit confirmation, and only for a verified canTakeOver process. */
  onTakeover: Action;
  onLoad: Action;
  onUnload: Action;
  onConfig: Action;
  onLogs: Action;
  onChat: Action;
  onError?: (error: unknown, profile: ServiceProfile) => void;
}

const textValue = (value: unknown) => typeof value === 'string' && value.trim() ? value : typeof value === 'number' && Number.isFinite(value) ? String(value) : undefined;
const objectValue = (value: unknown): JsonObject => value && typeof value === 'object' && !Array.isArray(value) ? value as JsonObject : {};
const configurationName = (entry: LocalModelConfiguration) => (entry.profile?.configPath || entry.configPath).split(/[\\/]/).at(-1) || entry.profile?.name || entry.candidate?.name || '—';
const modifiedDate = (value: number | null | undefined, language: AppLanguage) => typeof value === 'number' && Number.isFinite(value) && value > 0 ? new Date(value).toLocaleString(language) : '—';
const modelSize = (value: number | null | undefined) => typeof value === 'number' && Number.isFinite(value) ? `${(value / 1024 ** 3).toFixed(1)} GiB` : '—';
const visibleConfiguration = (config: JsonObject) => JSON.stringify(config, (key, value) => /^(?:api[_-]?key|authorization|password|secret|access[_-]?token|refresh[_-]?token)$/i.test(key) ? undefined : value, 2);
const candidateProfile = (candidate: LocalCandidate): ServiceProfile => ({ id: `configuration-${candidate.id}`, name: candidate.name, baseUrl: candidate.detectedBaseUrl || `http://127.0.0.1:${candidate.detectedPort ?? 18081}`, installDir: candidate.installDir, pythonPath: candidate.pythonPath, configPath: candidate.configPath, managed: false });
const hasMissingModelFiles = (group: LocalModelGroup) => group.configurations.length > 0 && group.configurations.every(entry => {
  const candidate = entry.candidate;
  return !!candidate && candidate.availability === 'repair' && !(typeof candidate.modelBytes === 'number' && candidate.modelBytes > 0) && (!entry.profile || (!!entry.config && !!candidate.config && core.modelAssetKey(entry.profile, entry.config) === core.modelAssetKey(candidateProfile(candidate), candidate.config)));
});
const modelDeletionProfiles = (configurations: LocalModelConfiguration[]) => {
  const profiles = configurations.flatMap(entry => entry.profile ? [entry.profile] : []);
  const paths = new Set(profiles.map(profile => core.configurationPathKey(profile.configPath, profile.installDir)));
  for (const entry of configurations) {
    if (entry.candidate) {
      const candidate = entry.candidate;
      const discovered = candidateProfile(candidate);
      // A retained original JSON may now target another model than its saved copy.
      const path = core.configurationPathKey(discovered.configPath, discovered.installDir);
      if (!paths.has(path) && (!entry.profile || core.modelAssetKey(entry.profile, entry.config) === core.modelAssetKey(discovered, candidate.config))) { profiles.push(discovered); paths.add(path); }
    }
  }
  return profiles;
};
const configurationSummary = (config: JsonObject | null | undefined, language: AppLanguage, contextLabel: string, parallelLabel: string) => {
  const args = Array.isArray(config?.args) ? config.args : [];
  const option = (flag: string) => { let value: string | undefined; for (let index = 0; index < args.length; index++) { const arg = args[index]; if (arg === flag) { const next = textValue(args[index + 1]); if (next && !next.startsWith('-')) value = next; } else if (typeof arg === 'string' && arg.startsWith(`${flag}=`)) value = textValue(arg.slice(flag.length + 1)); } return value; };
  const context = option('--max-context') ?? option('--max-ctx') ?? option('--ctx');
  const kv = option('--kv');
  const parallel = textValue(config?.parallel) ?? option('--parallel');
  const model = option('--native') ?? option('--model') ?? option('-m') ?? option('--pack');
  const quant = model?.match(/(?:^|[\\/._\s-])((?:IQ\d_[A-Z\d_]+|Q\d(?:_[A-Z\d]+)+|BF16|FP16|F16|FP32))(?=$|[\\/.\s-])/i)?.[1]?.toUpperCase();
  const contextSize = context && (Number.isFinite(Number(context)) && Number(context) > 0 && Number(context) % 1024 === 0 ? `${Number(context) / 1024}K` : Number.isFinite(Number(context)) ? Number(context).toLocaleString(language) : context);
  return [quant, contextSize && `${contextSize} ${contextLabel}`, kv && `KV ${kv}`, parallel && `${parallelLabel} ${parallel}`].filter(Boolean).join(' · ');
};

/** All status requests are read-only and scoped to their own profile. Mutations remain explicit callbacks. */
export function ServiceManagerPage(props: ServiceManagerPageProps) {
  const { profiles, activeId, language, desktop, streaming = false, pollInterval = 5000, busyProfileIds = [] } = props;
  const { t } = useTranslation();
  const fallbackWords = serviceManagerText(language);
  const tr = (key: ServiceManagerStringKey) => { const value = String(t(key)); return value !== key ? value : fallbackWords[key]; };
  const w = {
    add: tr('smAdd'), refresh: tr('smRefresh'),
    chooseStep: tr('smChooseStep'), prepareStep: tr('smPrepareStep'), switchStep: tr('smSwitchStep'),
    service: tr('smService'), serviceHelp: tr('smServiceHelp'),
    model: tr('smModel'), modelHelp: tr('smModelHelp'), currentHelp: tr('smCurrentHelp'),
    noServices: tr('smNoServices'), noServicesHelp: tr('smNoServicesHelp'), noServicesDataHelp: tr('smNoServicesDataHelp'),
    checking: tr('smChecking'), online: tr('smOnline'), offline: tr('smOffline'), ready: tr('smReady'), unknown: tr('smUnknown'), loaded: tr('smLoaded'), unloaded: tr('smUnloaded'),
    owned: tr('smOwned'), external: tr('smExternal'), connectionOnly: tr('smConnectionOnly'), readyToStart: tr('smReadyToStart'), localModel: tr('smLocalModel'), api: tr('smApi'),
    process: tr('smProcess'), stopped: tr('smStopped'), running: tr('smRunning'), drafter: tr('smDrafter'), drafterUnverified: tr('smDrafterUnverified'), drafterChosen: tr('smDrafterChosen'),
    drafterOff: tr('smDrafterOff'), drafterAuto: tr('smDrafterAuto'), context: tr('smContext'), parallel: tr('smParallel'),
    modelState: tr('smModelState'), health: tr('smHealth'), selected: tr('smSelected'), select: tr('smSelect'), repairEnv: tr('smRepairEnv'), copyDiag: tr('smCopyDiag'),
    chat: tr('smChat'), start: tr('smStart'), retryEnable: tr('smRetryEnable'), prepare: tr('smPrepare'), stop: tr('smStop'), restart: tr('smRestart'),
    load: tr('smLoad'), unload: tr('smUnload'), takeover: tr('smTakeover'), config: tr('smConfig'), configShort: tr('smConfigShort'), logs: tr('smLogs'), lastActivated: tr('smLastActivated'),
    details: tr('smDetails'), hideDetails: tr('smHideDetails'), edit: tr('smEdit'), remove: tr('smRemove'), deleteModel: tr('smDeleteModel'), retainConfigurations: tr('smRetainConfigurations'),
    repairConfigurations: tr('smRepairConfigurations'), repairConfigurationsHelp: tr('smRepairConfigurationsHelp'),
    installDir: tr('smInstallDir'), python: tr('smPython'), configPath: tr('smConfigPath'), logPath: tr('smLogPath'), version: tr('smVersion'), pid: tr('smPid'),
    desktopRequired: tr('smDesktopRequired'), configure: tr('smConfigure'), takeoverHelp: tr('smTakeoverHelp'), externalHelp: tr('smExternalHelp'), waitingOwnership: tr('smWaitingOwnership'),
    offlineHelp: tr('smOfflineHelp'), invalidService: tr('smInvalidService'), noModelHelp: tr('smNoModelHelp'),
    inspectFailed: tr('smInspectFailed'), unverified: tr('smUnverified'), detailFailed: tr('smDetailFailed'), actionFailed: tr('smActionFailed'), cancel: tr('smCancel'), working: tr('smWorking'),
    stopTitle: tr('smStopTitle'), stopBody: tr('smStopBody'), restartTitle: tr('smRestartTitle'), restartBody: tr('smRestartBody'),
    takeoverTitle: tr('smTakeoverTitle'), takeoverBody: tr('smTakeoverBody'), unloadTitle: tr('smUnloadTitle'), unloadBody: tr('smUnloadBody'),
    deleteTitle: tr('smDeleteTitle'), deleteBody: tr('smDeleteBody'), authHelp: tr('smAuthHelp'), configurationMissing: tr('smConfigurationMissing'),
    total: tr('smTotal'), logsHint: tr('smLogsHint'), discovered: tr('smDiscovered'), repair: tr('smRepair'), scan: tr('smScan'), scanFailed: tr('smScanFailed'),
    modified: tr('smModified'), configurations: tr('smConfigurations'), browsing: tr('smBrowsing'), current: tr('smCurrent'), lastUsed: tr('smLastUsed'), preparing: tr('smPreparing'),
    currentConfiguration: tr('smCurrentConfiguration'), modelFile: tr('smModelFile'), modelSize: tr('smModelSize'), discoveredProcess: tr('smDiscoveredProcess'),
    useHelp: tr('smUseHelp'), configHelp: tr('smConfigHelp'), repairHelp: tr('smRepairHelp'), viewFullJson: tr('smViewFullJson'), detectAgain: tr('smDetectAgain'),
  };
  const errMsg = (error: unknown) => localizeRuntimeError(core.normalizeError(error).message, language);
  const configurationLabel = (entry: LocalModelConfiguration) => {
    const source = entry.profile ? props.details?.find(detail => detail.profileId === entry.profile!.id)?.originalConfigPath : undefined;
    return source?.split(/[\\/]/).at(-1) || configurationName(entry);
  };
  const mounted = useRef(true);
  useEffect(() => { mounted.current = true; return () => { mounted.current = false; }; }, []);
  const [expanded, setExpanded] = useState<string[]>([]);
  const [groupSelections, setGroupSelections] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState<Record<string, string>>({});
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [confirmation, setConfirmation] = useState<{ action: ConfirmationAction; profile: ServiceProfile } | null>(null);
  const [modelDeletion, setModelDeletion] = useState<{ modelName: string; profiles: ServiceProfile[] } | null>(null);
  const [configurationDeletion, setConfigurationDeletion] = useState<ServiceProfile | null>(null);
  const [cleanupOpen, setCleanupOpen] = useState(false);
  const [showAllVersions, setShowAllVersions] = useShowAllVersions();
  const [scanning, setScanning] = useState(false);
  const scanPending = useRef(false);
  const pendingAction = useRef<string | null>(null);
  const pageBusy = Object.values(busy).some(Boolean) || busyProfileIds.length > 0;
  const downloaded = useDownloadedModels(desktop && !!props.onUseDownloaded, props.addedDirectories ?? []);
  const interval = Math.max(1000, pollInterval);
  const processQueries = useQueries({ queries: profiles.map(profile => ({
    queryKey: ['service-manager-process', profile.id, profile.baseUrl, profile.installDir, profile.pythonPath, profile.configPath, profile.managed],
    queryFn: () => core.serviceStatus(profile.id, profile) as Promise<InspectedProcess>,
    enabled: desktop, refetchInterval: Math.max(10000, interval), refetchOnWindowFocus: false, retry: false,
  })) });
  const healthQueries = useQueries({ queries: profiles.map((profile, index) => ({
    queryKey: ['service-manager-health', profile.id, profile.baseUrl],
    queryFn: () => core.request(profile, '/health'),
    enabled: !desktop || processQueries[index]?.data?.running === true,
    refetchInterval: interval, refetchOnWindowFocus: false, retry: false,
  })) });
  const metricQueries = useQueries({ queries: profiles.map((profile, index) => ({
    queryKey: ['service-manager-details', profile.id, profile.baseUrl],
    queryFn: () => core.request(profile, '/metrics'),
    enabled: expanded.includes(`profile:${profile.id}`) && healthQueries[index]?.isSuccess === true && (!desktop || processQueries[index]?.data?.running === true),
    refetchOnWindowFocus: false, retry: false,
  })) });
  // The drafter the engine really runs (its verified command line): Auto, or a DFlash2 that failed, can end up on MTP.
  const draftingQueries = useQueries({ queries: profiles.map((profile, index) => ({
    queryKey: ['service-manager-running-drafting', profile.id, processQueries[index]?.data?.pid],
    queryFn: () => core.runningDrafting(profile.id),
    enabled: desktop && expanded.includes(`profile:${profile.id}`) && processQueries[index]?.data?.owned === true && processQueries[index]?.data?.running === true && healthQueries[index]?.isSuccess === true,
    refetchOnWindowFocus: false, retry: false, staleTime: 30_000,
  })) });
  const configQueries = useQueries({ queries: profiles.map(profile => ({
    queryKey: ['service-manager-local-config', profile.id, profile.configPath],
    queryFn: () => core.readConfig(profile),
    enabled: desktop && !!profile.configPath && (expanded.includes(`profile:${profile.id}`) || props.details?.find(item => item.profileId === profile.id)?.config === undefined),
    staleTime: 30_000,
    refetchOnWindowFocus: false, retry: false,
  })) });
  const refresh = (profile?: ServiceProfile) => {
    const indexes = profile ? [profiles.findIndex(item => item.id === profile.id)] : profiles.map((_, index) => index);
    const requests: Promise<unknown>[] = [];
    for (const index of indexes) if (index >= 0) { if (healthQueries[index] && (!desktop || processQueries[index]?.data?.running === true)) requests.push(healthQueries[index]!.refetch()); if (desktop && processQueries[index]) requests.push(processQueries[index]!.refetch()); if (desktop && profiles[index]?.configPath && configQueries[index]) requests.push(configQueries[index]!.refetch()); if (expanded.includes(`profile:${profiles[index]!.id}`) && metricQueries[index] && (!desktop || processQueries[index]?.data?.running === true)) requests.push(metricQueries[index]!.refetch()); }
    return Promise.allSettled(requests);
  };
  const run = async (name: string, profile: ServiceProfile, action: Action) => {
    if (pendingAction.current || streaming || busyProfileIds.includes(profile.id)) return;
    pendingAction.current = profile.id;
    setBusy(previous => ({ ...previous, [profile.id]: name }));
    setErrors(previous => ({ ...previous, [profile.id]: '' }));
    try { await action(profile); if (mounted.current) { setConfirmation(null); void refresh(profile); } }
    catch (error) { if (mounted.current) { setErrors(previous => ({ ...previous, [profile.id]: core.normalizeError(error).message })); props.onError?.(error, profile); } }
    finally { pendingAction.current = null; if (mounted.current) setBusy(previous => ({ ...previous, [profile.id]: '' })); }
  };
    const runRepair = async (entry: { key: string; profile?: core.ServiceProfile; candidate?: core.LocalCandidate }) => {
    const installDir = entry.profile?.installDir || entry.candidate?.installDir;
    if (!installDir || !props.onRepairPython) return;
    const key = entry.key;
    setBusy(old => ({ ...old, [key]: 'repair' })); setErrors(old => ({ ...old, [key]: '' }));
    try { await props.onRepairPython(installDir); }
    catch (error) { setErrors(old => ({ ...old, [key]: core.normalizeError(error).message })); }
    finally { setBusy(old => ({ ...old, [key]: '' })); }
  };
  const runCopyDiag = async (entry: { key: string; profile?: core.ServiceProfile; candidate?: core.LocalCandidate; configPath?: string }) => {
    if (!props.onCopyDiagnostics) return;
    const key = entry.key;
    setBusy(old => ({ ...old, [key]: 'copy' })); setErrors(old => ({ ...old, [key]: '' }));
    try {
      await props.onCopyDiagnostics({
        installDir: entry.profile?.installDir || entry.candidate?.installDir || '',
        pythonPath: entry.profile?.pythonPath || entry.candidate?.pythonPath,
        configPath: entry.profile?.configPath || entry.configPath || entry.candidate?.configPath,
        reason: entry.candidate?.reason,
        runtimeVersion: entry.candidate?.runtimeVersion,
        releaseVersion: entry.candidate?.releaseVersion,
        name: entry.profile?.name || entry.candidate?.name,
      });
    } catch (error) { setErrors(old => ({ ...old, [key]: core.normalizeError(error).message })); }
    finally { setBusy(old => ({ ...old, [key]: '' })); }
  };
  const runCandidate = async (name: string, entry: LocalModelConfiguration, action?: CandidateAction) => {
    if (!entry.candidate || !action || pendingAction.current || streaming || pageBusy) return;
    pendingAction.current = entry.key;
    setBusy(previous => ({ ...previous, [entry.key]: name }));
    setErrors(previous => ({ ...previous, [entry.key]: '' }));
    try { await action(entry.candidate); }
    catch (error) { if (mounted.current) setErrors(previous => ({ ...previous, [entry.key]: core.normalizeError(error).message })); }
    finally { pendingAction.current = null; if (mounted.current) setBusy(previous => ({ ...previous, [entry.key]: '' })); }
  };
  const confirmActions: Record<ConfirmationAction, { label: string; title: string; body: string; callback: Action }> = {
    stop: { label: w.stop, title: w.stopTitle, body: w.stopBody, callback: props.onStop },
    restart: { label: w.restart, title: w.restartTitle, body: w.restartBody, callback: props.onRestart },
    takeover: { label: w.takeover, title: w.takeoverTitle, body: w.takeoverBody, callback: props.onTakeover },
    unload: { label: w.unload, title: w.unloadTitle, body: w.unloadBody, callback: props.onUnload },
    delete: { label: w.remove, title: w.deleteTitle, body: w.deleteBody, callback: props.onDelete },
  };
  const confirm = confirmation ? confirmActions[confirmation.action] : null;
  const currentIndex = profiles.findIndex(item => item.id === activeId);
  const currentHealth = healthQueries[currentIndex]?.data;
  const currentProcess = processQueries[currentIndex]?.data;
  const currentReady = props.preparingId !== activeId && healthQueries[currentIndex]?.isSuccess === true && currentHealth?.service === 'strata' && currentHealth.status === 'ok' && currentHealth.loaded === true && (!desktop || (processQueries[currentIndex]?.isSuccess === true && currentProcess?.owned === true && currentProcess.running === true));
  const currentRunning = props.preparingId !== activeId && (desktop ? processQueries[currentIndex]?.isSuccess === true && currentProcess?.owned === true && currentProcess.running === true : healthQueries[currentIndex]?.isSuccess === true && currentHealth?.service === 'strata' && currentHealth.status === 'ok');
  const modelDetails = profiles.map((profile, index) => {
    const detail = props.details?.find(item => item.profileId === profile.id);
    return { ...detail, profileId: profile.id, config: detail?.config !== undefined ? detail.config : configQueries[index]?.data ?? null };
  });
  const groupIsRunning = (group: LocalModelGroup) => group.configurations.some(entry => currentRunning && entry.profile?.id === activeId || entry.candidate?.running === true);
  const groups = core.groupLocalModels(profiles, props.candidates, modelDetails).sort((a, b) => Number(groupIsRunning(b)) - Number(groupIsRunning(a)));
  const versions = core.runtimeVersionIndex(props.candidates, props.runtimes);
  const currentInstallDir = core.resolveCurrentInstallDir({ profiles, candidates: props.candidates, runtimes: props.runtimes, activeId, activeRunning: currentRunning, lastUsedId: props.lastUsedId });
  const currentInstallKey = core.installDirKey(currentInstallDir);
  const installKeys = new Set(groups.flatMap(group => group.configurations.map(entry => core.installDirKey(core.configurationInstallDir(entry)))).filter(Boolean));
  const multipleVersions = installKeys.size > 1;
  const hasOldVersions = !!currentInstallKey && [...installKeys].some(key => key !== currentInstallKey);
  const versionTag = (version?: string) => version ? t('mvVersionTag', { version }) : t('mvVersionUnknown');
  const repairGroups = groups.filter(hasMissingModelFiles);
  const repairKeys = new Set(repairGroups.map(group => group.key));
  const modelGroups = groups.filter(group => !repairKeys.has(group.key));
  const configurationCount = modelGroups.reduce((total, group) => total + group.configurations.length, 0);
  const repairConfigurationCount = repairGroups.reduce((total, group) => total + group.configurations.length, 0);
  const refreshing = scanning || (!groups.length && !!props.discoveryLoading);
  const scan = async () => {
    if (scanPending.current || pageBusy) return;
    scanPending.current = true; setScanning(true);
    try { await Promise.all([refresh(), props.onRefreshDiscovery?.()]); if (mounted.current) setErrors(previous => ({ ...previous, discovery: '' })); }
    catch (error) { if (mounted.current) setErrors(previous => ({ ...previous, discovery: core.normalizeError(error).message })); }
    finally { scanPending.current = false; if (mounted.current) setScanning(false); }
  };
  const refreshAfterDeletion = async () => { if (props.onModelDeleted) await props.onModelDeleted(); else await Promise.all([refresh(), props.onRefreshDiscovery?.()]); };
  const renderGroup = (group: LocalModelGroup) => {
      const ownedCurrentEntry = currentRunning ? group.configurations.find(item => item.profile?.id === activeId) : undefined;
      const currentEntry = ownedCurrentEntry ?? group.configurations.find(item => item.candidate?.running === true);
      const lastUsedEntry = props.lastUsedId ? group.configurations.find(item => item.profile?.id === props.lastUsedId && item !== currentEntry) : undefined;
      const preparingEntry = props.preparingId ? group.configurations.find(item => item.profile?.id === props.preparingId) : undefined;
      const activeEntry = group.configurations.find(item => item.profile?.id === activeId);
      // Running, preparing, active and last-used rows always stay visible as their own option.
      const focused = core.focusModelGroup(group, { currentInstallDir, versions, showAll: showAllVersions || !multipleVersions, pinned: [currentEntry, preparingEntry, activeEntry, lastUsedEntry].flatMap(item => item ? [item.key] : []) });
      const shownRows = [...focused.primary, ...focused.others];
      const representative = (key?: string) => key ? shownRows.find(row => row.entry.key === key || row.duplicates.some(item => item.entry.key === key))?.entry : undefined;
      const entry = representative(groupSelections[group.key]) ?? currentEntry ?? preparingEntry ?? activeEntry ?? lastUsedEntry ?? focused.primary[0]?.entry ?? group.configurations[0]!;
      const { profile, candidate } = entry;
      const index = profile ? profiles.findIndex(item => item.id === profile.id) : -1;
      const healthQuery = healthQueries[index]; const processQuery = processQueries[index];
      const health = healthQuery?.data ?? {}; const process = processQuery?.data;
      const owned = processQuery?.isSuccess === true && process?.owned === true && process.running === true;
      const runningProfile = ownedCurrentEntry?.profile ?? (owned ? profile : undefined);
      const online = healthQuery?.isSuccess === true && health.service === 'strata' && health.status === 'ok' && (!desktop || process?.running === true);
      const checking = !!profile && (healthQuery?.isLoading === true || (desktop && processQuery?.isLoading === true));
      const loaded = online && typeof health.loaded === 'boolean' ? health.loaded : undefined;
      const external = process?.external === true || (process?.running === true && !owned) || (online && !owned);
      const busyKey = profile?.id ?? entry.key;
      const isBusy = !!busy[busyKey] || (!!profile && busyProfileIds.includes(profile.id));
      const locked = pageBusy || isBusy || streaming;
      const canPrepare = !!profile && desktop && profile.managed && !!profile.installDir && !!profile.pythonPath && !!profile.configPath && processQuery?.isPending !== true && (!owned || !online);
      const canTakeOver = !!profile && desktop && !owned && process?.canTakeOver === true;
      const readyForChat = online && loaded === true && (!desktop || owned) && (!props.preparingId || props.preparingId !== profile?.id);
      const canLoad = owned && online && loaded === false;
      const needsRepair = repairKeys.has(group.key) || (!profile && candidate?.availability === 'repair');
      const isExpanded = expanded.includes(entry.key);
      const engine = objectValue(metricQueries[index]?.data?.engine);
      const version = textValue(engine.version) ?? textValue(health.engine_version) ?? candidate?.runtimeVersion;
      const installRoot = profile?.installDir || candidate?.installDir;
      const release = candidate?.releaseVersion ?? props.runtimes?.find(runtime => runtime.installDir === installRoot)?.releaseVersion;
      const versionLabel = core.runtimeVersionLabel({ release, engine: version }, language === 'zh-CN') || undefined;
      const config = entry.config ?? configQueries[index]?.data;
      const processLabel = !profile ? candidate?.running ? w.discoveredProcess : w.stopped : !desktop ? w.unknown : processQuery?.isPending ? w.checking : processQuery?.isError ? w.unknown : process?.reason && process.external && !process.pid ? w.unverified : process?.running ? w.running : process?.running === false ? w.stopped : w.unknown;
      const modelLabel = loaded === true ? w.loaded : loaded === false ? w.unloaded : w.unknown;
      const runningDrafting = index >= 0 ? draftingQueries[index] : undefined;
      const drafterNames = { dflash2: 'DFlash2', mtp: 'MTP', off: w.drafterOff, auto: w.drafterAuto } as const;
      const actualDrafter = runningDrafting?.data?.verified ? runningDrafting.data.drafter : undefined;
      const chosenDrafting = config && actualDrafter ? core.draftingModeOf(config) : undefined;
      const chosenNote = (mode: keyof typeof drafterNames) => language === 'zh-CN' || language === 'zh-TW' ? `（${w.drafterChosen}${drafterNames[mode]}）` : ` (${w.drafterChosen} ${drafterNames[mode]})`;
      // Auto, or a choice the engine did not honour, also names what the configuration asked for.
      const draftingLabel = runningDrafting?.isSuccess !== true ? undefined : !actualDrafter ? w.drafterUnverified
        : chosenDrafting && chosenDrafting !== actualDrafter ? `${drafterNames[actualDrafter]}${chosenNote(chosenDrafting)}` : drafterNames[actualDrafter];
      const ownerLabel = needsRepair && !owned ? w.repair : !profile ? w.discovered : owned ? w.owned : external ? w.external : profile.managed ? w.readyToStart : w.connectionOnly;
      const status = currentEntry ? ownedCurrentEntry && currentReady ? w.ready : w.running : preparingEntry ? w.preparing : needsRepair ? w.repair : !profile ? w.discovered : checking ? w.checking : readyForChat ? w.ready : external ? w.external : process?.running === false ? w.stopped : w.offline;
      return <section key={group.key} className={'service-manager-card st-card ' + (currentEntry ? 'is-current' : '')} data-profile-id={profile?.id} data-configuration-key={entry.key}>
        <div className="service-manager-card-top"><div className="service-manager-identity"><span className="service-manager-symbol"><Server size={23} strokeWidth={1.6} /></span><div><div className="service-manager-name"><h2>{group.name}</h2></div><span className="service-manager-subtitle">{group.configurations.length} {w.configurations}</span></div></div><Badge tone={currentEntry || readyForChat ? 'positive' : needsRepair ? 'warning' : ''}>{status}</Badge></div>
        <div className="model-config-selector"><ModelConfigurationDropdown ariaLabel={group.name + ' ' + w.config} value={entry.key} language={language} modifiedLabel={w.modified} disabled={pageBusy || streaming} onValueChange={value => setGroupSelections(previous => ({ ...previous, [group.key]: value }))} onDelete={desktop ? value => { const item = group.configurations.find(configuration => configuration.key === value); if (!item || pageBusy || streaming) return; const target = item.profile ?? (item.candidate ? candidateProfile(item.candidate) : undefined); if (target) setConfigurationDeletion(target); } : undefined} othersLabel={focused.others.length ? t('mvOtherVersions', { count: focused.others.length }) : undefined} options={shownRows.map(row => {
          const item = row.entry;
          const detail = configurationSummary(item.config, language, w.context, w.parallel);
          const marker = item === currentEntry ? w.current : item === preparingEntry ? w.preparing : item === lastUsedEntry ? w.lastUsed : undefined;
          return { value: item.key, name: configurationLabel(item), summary: detail, modifiedAt: item.modifiedAt, lastActivatedAt: item.lastActivatedAt, filePath: item.profile?.configPath || item.configPath, sourcePath: item.profile ? props.details?.find(record => record.profileId === item.profile!.id)?.originalConfigPath ?? item.candidate?.configPath : item.candidate?.configPath, stateLabel: marker, state: item === currentEntry ? 'current' as const : item === preparingEntry ? 'preparing' as const : item === lastUsedEntry ? 'lastUsed' as const : undefined,
            ...(multipleVersions ? { versionLabel: versionTag(row.version), versionCurrent: row.current } : {}),
            ...(row.duplicates.length ? { sameLabel: t('mvSameCopies', { count: row.duplicates.length }), sameTitle: `${t('mvSameCopiesTitle')}\n${row.duplicates.map(copy => `${versionTag(copy.version)} · ${copy.entry.configPath}`).join('\n')}` } : {}),
            ...(focused.others.includes(row) ? { section: 'other' as const } : {}) };
        })} /></div>
        {focused.fallback && multipleVersions && !showAllVersions && <p className="service-manager-version-note">{t('mvFallback')}</p>}
        <RequirementMeter label={`${group.name} ${configurationLabel(entry)} ${JSON.stringify(config ?? '')} ${entry.profile?.configPath ?? entry.configPath ?? ''}`} machineGB={props.hardware ? machineMemoryGB(props.hardware, props.environment) : undefined} vramGB={props.hardware || props.environment ? machineVramGB(props.hardware ?? {}, props.environment) : undefined}/>
        {currentEntry && currentEntry.key !== entry.key && <div className="service-manager-current-config"><span>{w.currentConfiguration}</span><strong>{configurationLabel(currentEntry)}</strong></div>}
        {profile && healthQuery?.isError && <div className="service-manager-hint"><span>{errMsg(healthQuery.error)}</span></div>}
        {profile && healthQuery?.isSuccess && (health.service !== 'strata' || health.status !== 'ok') && <p className="service-manager-error" role="alert">{w.invalidService}</p>}
        {canLoad && <p className="service-manager-hint">{w.noModelHelp}</p>}
        {profile && desktop && !owned && !checking && !canPrepare && !canTakeOver && <p className="service-manager-hint">{w.configure}</p>}
        {needsRepair && <div className="service-manager-hint model-config-repair"><p>{w.repairHelp}</p>{candidate?.reason && <span>{localizeRuntimeError(candidate.reason, language)}</span>}<div className="service-manager-repair-actions">{pythonDepRepair(candidate?.reason) && <button type="button" className="primary" disabled={locked || !desktop || !props.onRepairPython} onClick={() => void runRepair(entry)}>{w.repairEnv}</button>}<button type="button" disabled={locked || !desktop || !props.onCopyDiagnostics} onClick={() => void runCopyDiag(entry)}>{w.copyDiag}</button></div></div>}
        {profile && processQuery?.isError && <p className="service-manager-error" role="alert">{w.inspectFailed}: {errMsg(processQuery.error)}</p>}
        {errors[busyKey] && <p className="service-manager-error" role="alert">{w.actionFailed}: {localizeRuntimeError(errors[busyKey]!, language)}</p>}
        <div className="service-manager-actions">
          {profile ? <>
            {readyForChat && profile.id !== activeId && <button className="primary model-action-use" onClick={() => void run('select', profile, props.onSelect)} disabled={locked} data-tooltip={w.useHelp}><Play size={15} />{w.select}</button>}
            {readyForChat && <button className="primary model-action-use" onClick={() => void run('chat', profile, props.onChat)} disabled={locked}><MessageSquare size={15} />{w.chat}</button>}
            {canTakeOver ? <button className="primary model-action-use" onClick={() => setConfirmation({ action: 'takeover', profile })} disabled={locked}><Play size={15} />{w.takeover}</button> : canPrepare && <button className="primary model-action-use" onClick={() => void run('start', profile, props.onStart)} disabled={locked || needsRepair} data-tooltip={needsRepair ? w.repairHelp : w.useHelp}><Play size={15} />{w.select}</button>}
            {canLoad && <button className="primary model-action-use" onClick={() => void run('load', profile, profile.id === activeId ? props.onLoad : props.onStart)} disabled={locked || needsRepair} data-tooltip={needsRepair ? w.repairHelp : undefined}><Play size={15} />{w.load}</button>}
            <button className="model-action-config" onClick={() => void run('config', profile, props.onConfig)} disabled={locked} data-tooltip={w.configHelp}><Settings2 size={15} />{w.configShort}</button>
          </> : <>
            <button className="primary model-action-use" onClick={() => void runCandidate('use', entry, props.onUseCandidate)} disabled={locked || !desktop || !props.onUseCandidate || needsRepair} data-tooltip={!desktop ? w.desktopRequired : needsRepair ? w.repairHelp : w.useHelp}><Play size={15} />{w.select}</button>
            <button className="model-action-config" onClick={() => void runCandidate('config', entry, props.onConfigCandidate)} disabled={locked || !desktop || !props.onConfigCandidate} data-tooltip={w.configHelp}><Settings2 size={15} />{w.configShort}</button>
          </>}
          {runningProfile && <><button className="danger model-action-stop" onClick={() => setConfirmation({ action: 'stop', profile: runningProfile })} disabled={locked} data-tooltip={w.stopBody}><Square size={14} />{w.stop}</button><button className="model-action-restart" onClick={() => setConfirmation({ action: 'restart', profile: runningProfile })} disabled={locked} data-tooltip={w.restartBody}><RefreshCw size={14} />{w.restart}</button></>}
          {isBusy && <span className="service-manager-working" role="status"><LoaderCircle size={14} className="spin" />{w.working}</span>}
          <button className="service-manager-expand" aria-expanded={isExpanded} aria-controls={'service-details-' + entry.key} onClick={() => setExpanded(previous => previous.includes(entry.key) ? previous.filter(key => key !== entry.key) : [...previous, entry.key])}><ChevronDown size={15} />{isExpanded ? w.hideDetails : w.details}</button>
        </div>
        {isExpanded && <div className="service-manager-details" id={'service-details-' + entry.key}>
          <div className="service-manager-statuses"><div><span>{w.service}</span><strong>{ownerLabel}</strong></div><div><span>{w.process}</span><strong>{processLabel}</strong></div><div><span>{w.modelState}</span><strong>{modelLabel}</strong></div>{owned && online && draftingLabel && <div data-testid="service-manager-drafter"><span>{w.drafter}</span><strong>{draftingLabel}</strong></div>}<div className="service-manager-model"><span>{w.model}</span><strong>{online ? textValue(health.model) ?? w.unknown : textValue(config?.model_name) ?? group.name}</strong></div></div>
          {config && <details className="model-config-json"><summary>{w.viewFullJson}</summary><pre>{visibleConfiguration(config)}</pre></details>}
          <dl>
            {profile && <><div><dt>{w.health}</dt><dd>{online ? w.online : w.offline}</dd></div><div><dt>{w.api}</dt><dd><code>{profile.baseUrl}</code></dd></div></>}
            <div><dt>{w.version}</dt><dd>{metricQueries[index]?.isFetching ? w.checking : versionLabel ?? w.unknown}</dd></div><div><dt>{w.installDir}</dt><dd><code>{profile?.installDir || candidate?.installDir || w.configurationMissing}</code></dd></div><div><dt>{w.python}</dt><dd><code>{profile?.pythonPath || candidate?.pythonPath || w.configurationMissing}</code></dd></div><div><dt>{w.configPath}</dt><dd><code>{entry.configPath || w.configurationMissing}</code></dd></div><div><dt>{w.modified}</dt><dd>{modifiedDate(entry.modifiedAt, language)}</dd></div><div><dt>{w.lastActivated}</dt><dd>{modifiedDate(entry.lastActivatedAt, language)}</dd></div>
            {candidate?.modelPath && <><div><dt>{w.modelFile}</dt><dd><code>{candidate.modelPath}</code></dd></div><div><dt>{w.modelSize}</dt><dd>{modelSize(candidate.modelBytes)}</dd></div></>}
            <div><dt>{w.logPath}</dt><dd><code>{configQueries[index]?.isFetching ? w.checking : textValue(config?.log) ?? w.unknown}</code></dd></div>{process?.pid && <div><dt>{w.pid}</dt><dd>{process.pid}</dd></div>}
          </dl>
          {(metricQueries[index]?.isError || configQueries[index]?.isError) && <p className="service-manager-error">{w.detailFailed}: {errMsg(configQueries[index]?.error ?? metricQueries[index]?.error)}</p>}
          <div className="service-manager-detail-actions">{profile && <><button onClick={() => void run('edit', profile, props.onEdit)} disabled={locked || !desktop}><Pencil size={15} />{w.edit}</button><button onClick={() => void run('logs', profile, props.onLogs)} disabled={locked || !desktop} data-tooltip={desktop ? w.logsHint : w.desktopRequired}><FileText size={15} />{w.logs}</button>{owned && online && loaded === true && <button className="model-action-restart" onClick={() => setConfirmation({ action: 'unload', profile })} disabled={locked} data-tooltip={w.unloadBody}><Square size={14} />{w.unload}</button>}<button className="danger model-action-stop" onClick={() => setConfirmation({ action: 'delete', profile })} disabled={locked || !desktop} data-tooltip={w.deleteBody}><Trash2 size={15} />{w.remove}</button></>}<button className="danger model-action-stop" onClick={() => setModelDeletion({ modelName: group.name, profiles: modelDeletionProfiles(group.configurations) })} disabled={locked || !desktop} data-tooltip={w.retainConfigurations}><Trash2 size={15} />{w.deleteModel}</button></div>
          {profile && external && <div className="service-manager-ownership"><p>{canTakeOver ? w.takeoverHelp : w.externalHelp}</p>{process?.reason && <span>{errMsg(process.reason)}</span>}</div>}
          {profile && !owned && !canTakeOver && (!profile.managed || !profile.installDir || !profile.pythonPath || !profile.configPath) && <div className="service-manager-configure"><FolderOpen size={16} /><p>{w.configure}</p><button onClick={props.onImport} disabled={locked}>{w.detectAgain}</button></div>}
          {health.api_key === true && <p className="service-manager-hint">{w.authHelp}</p>}
        </div>}
      </section>;
  };
  return <div className="service-manager" data-testid="service-manager">
    <ModelsLead hardware={props.hardware ?? {}} environment={props.environment} online={!!props.hardwareOnline} models={modelGroups.length} configurations={configurationCount} current={props.hardwareOnline ? props.profiles.find(item => item.id === props.activeId)?.name : undefined}/>
    <div className="service-manager-list-heading"><span>{modelGroups.length} {w.total} · {configurationCount} {w.configurations}</span><div className="service-manager-toolbar">
      <button className="primary" onClick={props.onAdd} disabled={!desktop || streaming || pageBusy} data-tooltip={!desktop ? w.desktopRequired : undefined}><FolderOpen size={16} />{w.add}</button>
      {multipleVersions && <span className="service-manager-version-toggle"><Toggle checked={showAllVersions} onCheckedChange={setShowAllVersions} ariaLabel={t('mvShowAllVersions')} tooltip={t('mvShowAllVersionsHint')}/><span aria-hidden="true" onClick={() => setShowAllVersions(!showAllVersions)}>{t('mvShowAllVersions')}</span></span>}
      {desktop && hasOldVersions && <button onClick={() => setCleanupOpen(true)} disabled={streaming || pageBusy}><Archive size={14} />{t('mvCleanup')}</button>}
      <button onClick={() => void scan()} disabled={refreshing || pageBusy}><RefreshCw size={14} className={refreshing ? 'spin' : ''} />{w.refresh}</button>
    </div></div>
    {refreshing && <p className="service-manager-scanning" role="status"><LoaderCircle size={15} className="spin" />{w.scan}</p>}
    {(props.discoveryError || errors.discovery) && <p className="service-manager-error" role="alert">{w.scanFailed}: {localizeRuntimeError(errors.discovery || core.normalizeError(props.discoveryError).message, language)}</p>}
    {!groups.length && !props.discoveryLoading && <div className="service-manager-empty st-card">{props.onUseDownloaded && <DownloadedModelsCard language={language} models={downloaded.data ?? []} disabled={!desktop || streaming || pageBusy} onUse={props.onUseDownloaded}/>}<Empty title={w.noServices} hint={(props.addedDirectories?.length ?? 0) > 0 ? w.noServicesDataHelp : w.noServicesHelp}><div className="service-manager-toolbar"><button className="primary" onClick={props.onAdd} disabled={!desktop || streaming || pageBusy}><FolderOpen size={16} />{w.add}</button></div></Empty></div>}
    <div className="service-manager-list">{modelGroups.map(renderGroup)}</div>
    {!!repairGroups.length && <details className="service-manager-repair-configurations">
      <summary>{w.repairConfigurations} · {repairConfigurationCount} {w.configurations}</summary>
      <p>{w.repairConfigurationsHelp}</p>
      <div className="service-manager-list">{repairGroups.map(renderGroup)}</div>
    </details>}
    {confirmation && confirm && <OfficialDialog title={confirm.title} onClose={() => { if (!busy[confirmation.profile.id]) setConfirmation(null); }}>
      <p>{confirm.body}</p><div className="service-manager-confirm-identity"><strong>{confirmation.profile.name}</strong><code>{confirmation.profile.baseUrl}</code>{confirmation.action === 'takeover' && <><code>{confirmation.profile.installDir}</code><code>{confirmation.profile.configPath}</code></>}</div>
      {errors[confirmation.profile.id] && <p className="service-manager-error" role="alert">{errors[confirmation.profile.id]}</p>}
      <div className="dialog-footer"><button disabled={!!busy[confirmation.profile.id]} onClick={() => setConfirmation(null)}>{w.cancel}</button><button className={confirmation.action === 'delete' || confirmation.action === 'stop' ? 'danger' : 'primary'} disabled={!!busy[confirmation.profile.id] || streaming || busyProfileIds.includes(confirmation.profile.id)} onClick={() => void run(confirmation.action, confirmation.profile, confirm.callback)}>{busy[confirmation.profile.id] ? <><LoaderCircle size={15} className="spin" />{w.working}</> : confirm.label}</button></div>
    </OfficialDialog>}
    {modelDeletion && <ModelDeletionDialog {...modelDeletion} language={language} disabled={streaming || pageBusy} onClose={() => setModelDeletion(null)} onDeleted={refreshAfterDeletion} />}
    {cleanupOpen && currentInstallDir && <ConfigCleanupDialog currentInstallDir={currentInstallDir} directories={props.addedDirectories} onClose={() => setCleanupOpen(false)} onArchived={refreshAfterDeletion} />}
    {configurationDeletion && <ConfigurationDeletionDialog profile={configurationDeletion} language={language} onClose={() => setConfigurationDeletion(null)} onDeleted={refreshAfterDeletion} />}
  </div>;
}
