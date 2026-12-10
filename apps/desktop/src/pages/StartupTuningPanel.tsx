import type { AppLanguage } from "@strata-manager/core";
import { useEffect, useRef, useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import * as core from '@strata-manager/core';
import type { JsonObject, ServiceProfile, StartupFieldGroup, StartupFieldSpec } from '@strata-manager/core';
import { CircleHelp, Copy, Plus, Search, Trash2 } from 'lucide-react';
import { Dialog } from '../components';
import { Checkbox, Dropdown, Segmented } from '../OfficialControls';
import { ConfigurationNode } from './StartupConfigurationNode';
import { StartupNetworkPowerSettings } from './StartupNetworkPowerSettings';
import { StartupQuickParams } from './StartupQuickParams';
import { Deepseek41RunOptions } from './Deepseek41RunOptions';
import { StartupControlVector } from './StartupControlVector';
import { ContextExtensionNotice } from './ContextExtensionNotice';
import { GpuRolesEditor, cardsFromEnvironment } from './GpuRolesEditor';
import { StartupDraftingControl } from './StartupDraftingControl';
import { StartupArgumentRow } from './StartupArgumentRow';
import './startup-tuning.css';
import './setup-tuning-interactions.css';
import { useDraftGuard, type SaveDraft } from '../useDraftGuard';

interface Props {
  profile?: ServiceProfile; desktop: boolean; language: AppLanguage;
  onError: (error: unknown) => void; onMessage?: (message: string) => void;
  /** Only supplied when this exact configuration can be restarted. */
  onRestart?: () => Promise<unknown>;
  onCopied?: (profile: ServiceProfile) => void | Promise<void>;
  onDeleted?: (profile: ServiceProfile) => void | Promise<void>;
  onDirtyChange?: (dirty: boolean) => void;
  onSaveDraftReady?: (save: SaveDraft | undefined) => void;
  /** Read-only consumers receive the current valid graph/JSON draft, never the saved baseline after an invalid edit. */
}
type SettingsCategory = StartupFieldGroup | 'context-extension';
const basicContextFields = new Set(['--max-context', '--kv', '--kv-grow']);
const groups: [SettingsCategory, string, string][] = [
  ['context', '对话容量', 'Conversation capacity'], ['context-extension', '上下文扩展（进阶）', 'Context extensions (advanced)'], ['cpu', '处理器', 'CPU'],
  ['memory', '内存与显卡', 'Memory and GPUs'], ['cache', '对话缓存', 'Conversation cache'],
  ['prefill', '输入处理', 'Input processing'], ['speculation', '生成加速', 'Generation acceleration'],
  ['ple', 'PLE 表读取', 'PLE table I/O'], ['model', '模型文件与专家配置', 'Model files and expert profiles'],
  ['server', 'API 服务与加载策略', 'API service and loading'], ['vision', '视觉编码', 'Vision encoder'],
  ['sampling', '默认采样', 'Default sampling'], ['paths', '路径与 GPU 分配', 'Paths and GPU allocation'],
];

export function StartupTuningPanel({ profile, desktop, language, onError, onMessage, onRestart, onCopied, onDeleted, onDirtyChange, onSaveDraftReady }: Props) {
  const zh = language === 'zh-CN'; const client = useQueryClient();
  const engineHelp = useQuery({ queryKey: ['engine-help-flags', profile?.id, profile?.configPath], queryFn: () => core.engineHelpFlags(profile!), enabled: desktop && !!profile?.managed, retry: false, staleTime: 10 * 60 * 1000 });
  const [draftConfig, setDraftConfig] = useState<JsonObject>();
  const [fieldEdits, setFieldEdits] = useState<Record<string, string>>({});
  const [treeIssues, setTreeIssues] = useState<Record<string, string>>({});
  const [error, setError] = useState(''); const [message, setMessage] = useState('');
  const [saving, setSaving] = useState(false);
  const [confirm, setConfirm] = useState<{ config: JsonObject; restart: boolean; profileId: string; configPath: string; expectedRevision: string } | null>(null);
  const [fileAction,setFileAction] = useState<{kind:'copy';config:JsonObject;profile:ServiceProfile}|{kind:'delete';profile:ServiceProfile}|null>(null);
  const [copyName,setCopyName] = useState('');
  const fileOperation = useRef(false);
  const restartTarget = useRef({ profileId: profile?.id, configPath: profile?.configPath, onRestart });
  restartTarget.current = { profileId: profile?.id, configPath: profile?.configPath, onRestart };
  const [view, setView] = useState('graph'); const [raw, setRaw] = useState(''); const [search, setSearch] = useState('');
  const [showParameterNames, setShowParameterNames] = useState(false);
  const [selectedGroup, setSelectedGroup] = useState<SettingsCategory>('context');
  const [helpOpen, setHelpOpen] = useState(false);
  const [newFlag, setNewFlag] = useState(''); const [newOperands, setNewOperands] = useState<string[]>([]);
  const [customArity, setCustomArity] = useState(1);
  const [addedRow, setAddedRow] = useState<number>();
  // Full argument list (#260): rows are keyed by parameter name. These remember the keys on screen before the last edit,
  // which parameters it touched, which of their boxes was typed in (to keep its text) and a half-typed flag name.
  const [argRowKeys, setArgRowKeys] = useState<string[]>([]);
  const [argTouchedKeys, setArgTouchedKeys] = useState<string[]>([]);
  const [argFocusKey, setArgFocusKey] = useState<Record<string, string>>({});
  const [argKeptText, setArgKeptText] = useState<Record<string, string>>({});
  const [addedKey, setAddedKey] = useState<string>();
  const environment = useQuery({ queryKey: ['environment'], queryFn: core.environmentInfo, enabled: desktop && !!profile?.managed, retry: false, staleTime: 30000 });
  const runningProcess = useQuery({
    queryKey: ['startup-process-status', profile?.id, profile?.baseUrl, profile?.configPath, profile?.managed],
    queryFn: () => core.serviceStatus(profile!.id, profile),
    enabled: desktop && !!profile?.managed,
    refetchOnWindowFocus: false,
    retry: false,
    staleTime: 10000,
  });
  const processOwnedRunning = runningProcess.isSuccess && runningProcess.data?.owned === true && runningProcess.data?.running === true;
  const runningDrafting = useQuery({
    queryKey: ['startup-running-drafting', profile?.id, runningProcess.data?.pid],
    queryFn: () => core.runningDrafting(profile!.id),
    enabled: desktop && !!profile?.managed && processOwnedRunning,
    refetchOnWindowFocus: false,
    retry: false,
    staleTime: 15000,
  });
  const actualDrafter = processOwnedRunning && runningDrafting.data?.verified ? (runningDrafting.data.drafter ?? null) : null;
  // The 0.1.48 drafting threshold is an engine version (BUILD.json runtimeVersion), never the release tag.
  const installation = useQuery({ queryKey: ['runtime-installation'], queryFn: core.localRuntimeInstallation, enabled: desktop && !!profile?.installDir, retry: false, staleTime: 30000 });
  const detectedRuntime = installation.data?.detectedRuntimes?.find(runtime => core.installDirKey(runtime.installDir) === core.installDirKey(profile?.installDir));
  const engineVersion = detectedRuntime?.runtimeVersion ?? null;
  const releaseVersion = detectedRuntime?.releaseVersion ?? null;
  const config = useQuery({ queryKey: ['startup-config', profile?.id, profile?.configPath], queryFn: () => core.readConfigSnapshot(profile!), enabled: desktop && !!profile?.configPath, retry: false, refetchOnWindowFocus: false });
  const baseline = useRef<core.ConfigSnapshot | undefined>(undefined);
  const dirtyRef = useRef(false);
  const reset = (data: core.ConfigSnapshot) => { baseline.current = structuredClone(data); dirtyRef.current = false; setDraftConfig(structuredClone(data.config)); setFieldEdits({}); setTreeIssues({}); setRaw(JSON.stringify(data.config, null, 2)); setError(''); setMessage(''); };
  useEffect(() => { if (config.data && !dirtyRef.current) reset(config.data); }, [config.data]);
  const draft = draftConfig ?? config.data?.config;
  const materialize = (checkTree = true) => {
    if (!draft) throw new Error(zh ? '配置尚未读取' : 'Configuration not loaded');
    const issue = Object.values(treeIssues).find(Boolean); if (checkTree && issue) throw new Error(issue);
    let next = structuredClone(draft);
    for (const field of core.STARTUP_TUNING_FIELDS) if (Object.hasOwn(fieldEdits, field.key) && core.startupFieldApplies(next, field)) next = core.applyStartupField(next, field, fieldEdits[field.key]!);
    return next;
  };
  const changed = (() => {
    if (!baseline.current) return false;
    try { return JSON.stringify(view === 'json' ? core.parseStartupConfiguration(raw) : materialize()) !== JSON.stringify(baseline.current.config); }
    catch { return true; }
  })();
  dirtyRef.current = changed;
  useEffect(() => { onDirtyChange?.(changed); return () => onDirtyChange?.(false); }, [changed, onDirtyChange]);
  const disabled = saving || config.isFetching || !draft;
  const mutate = (operation: (data: JsonObject) => JsonObject, ignoreTreeIssues = false) => {
    try {
      const next = operation(materialize(!ignoreTreeIssues));
      setDraftConfig(next); setFieldEdits({}); setAddedRow(undefined); setAddedKey(undefined); setArgTouchedKeys([]);
      // Keep what was typed for the rows that are still there: an edit re-reads the same parameters under new keys.
      keepTypedArgumentText(next);
      setError(''); setMessage('');
    }
    catch (failure) { setError(core.normalizeError(failure).message); }
  };
  const keepTypedArgumentText = (config: JsonObject) => {
    const keys = new Set(core.startupArgDisplayRows(config).map(row => row.key));
    setArgFocusKey(previous => Object.keys(previous).every(key => keys.has(key)) ? previous : Object.fromEntries(Object.entries(previous).filter(([key]) => keys.has(key))));
    setArgKeptText(previous => Object.keys(previous).every(key => keys.has(key)) ? previous : Object.fromEntries(Object.entries(previous).filter(([key]) => keys.has(key))));
  };
  const selectView = (next: string) => {
    if (view === next || disabled) return;
    try {
      if (next === 'json') { const data = materialize(); setDraftConfig(data); setFieldEdits({}); setRaw(JSON.stringify(data, null, 2)); }
      else { const data = core.parseStartupConfiguration(raw); setDraftConfig(data); setFieldEdits({}); setTreeIssues({}); }
      setView(next); setError(''); setMessage('');
    } catch (failure) { setError(core.normalizeError(failure).message); }
  };
  const prepareSave = (restart: boolean) => {
    try {
      if (!profile?.configPath || !config.data) throw new Error(zh ? '配置尚未读取' : 'Configuration not loaded');
      const next = view === 'json' ? core.parseStartupConfiguration(raw) : materialize(); core.validateStartupConfiguration(next); setError('');
      if (!baseline.current) throw new Error('Configuration not loaded');
      setConfirm({ config: next, restart, profileId: profile.id, configPath: profile.configPath, expectedRevision: baseline.current.revision });
    }
    catch (failure) { setError(core.normalizeError(failure).message); }
  };
  const prepareCopy = () => {
    try {
      if (!profile || !config.data) return;
      const next = view === 'json' ? core.parseStartupConfiguration(raw) : materialize();
      core.validateStartupConfiguration(next);
      setCopyName(`${profile.configPath.split(/[\\/]/).at(-1)?.replace(/\.json$/i,'') ?? 'configuration'}-copy.json`);
      setError('');setFileAction({kind:'copy',config:next,profile});
    } catch(failure) { setError(core.normalizeError(failure).message); }
  };
  const manageFile = async () => {
    if (!fileAction || saving || fileOperation.current) return;
    const action=fileAction;
    if(action.profile.id!==profile?.id || action.profile.configPath!==profile?.configPath) {setFileAction(null);setError(zh?'当前配置已改变，请重新选择操作。':'The selected configuration changed. Choose the action again.');return;}
    fileOperation.current=true;setSaving(true);setError('');
    try {
      if(action.kind==='copy') {
        const copied=await core.copyConfiguration(action.profile,copyName.trim(),action.config);
        setFileAction(null);
        // A copy of a registered configuration is registered (managed) by the backend; it is never started here.
        onMessage?.(copied.managed?(zh?'新配置已创建并加入配置列表，可直接选用；服务未启动。':'New configuration created and added to the configuration list. The service was not started.'):(zh?'新配置文件已创建。':'New configuration file created.'));
        await onCopied?.(copied);
      } else {
        const result=await core.deleteConfiguration(action.profile);
        setFileAction(null);onMessage?.(result.archivedPath?`${zh?'配置已删除，恢复副本保存在：':'Configuration deleted. Recovery copy: '}${result.archivedPath}`:(zh?'配置文件此前已不存在，已移除配置记录。':'The configuration file was already gone; its saved record was removed.'));
        await onDeleted?.(action.profile);
      }
      await client.invalidateQueries({queryKey:['discovered-local-models']});
      await client.invalidateQueries({queryKey:['localInstallationDetails']});
    } catch(failure) {const detail=core.normalizeError(failure).message;setError(detail);onError(failure);}
    finally {fileOperation.current=false;setSaving(false);}
  };
  const save = async (action = confirm): Promise<boolean> => {
    if (!profile || !config.data || !action || saving) return false;
    let persisted = false;
    setSaving(true); setError('');
    try {
      if (action.profileId !== profile.id || action.configPath !== profile.configPath) throw new Error(zh ? '正在查看的配置已改变，请重新确认保存。' : 'The selected configuration changed. Review and confirm the save again.');
      if (action.restart && !onRestart) throw new Error(zh ? '当前配置已经不能重启。请关闭弹窗并重新确认当前模型状态。' : 'This configuration can no longer be restarted. Close the dialog and check the current model state.');
      const written = await core.writeConfig(profile, action.config, action.expectedRevision);
      persisted = true; setConfirm(null); reset({ config: action.config, revision: written.revision });
      await client.invalidateQueries({ queryKey: ['official-config', profile.id] });
      await client.invalidateQueries({ queryKey: ['localInstallationDetails'] });
      const refreshed = await config.refetch();
      if (!refreshed.isError && refreshed.data) reset(refreshed.data);
      if (refreshed.isError) throw new Error(zh ? '文件已保存，但重新读取失败；当前显示刚保存的内容。' : 'The file was saved but could not be reloaded; the saved content is still displayed.');
      if (action.restart) {
        const target = restartTarget.current;
        if (!target.onRestart || target.profileId !== action.profileId || target.configPath !== action.configPath) throw new Error(zh ? '当前配置已经不能重启，请检查当前模型状态。' : 'This configuration can no longer be restarted. Check the current model state.');
        setMessage(zh ? '配置已保存，正在重启服务…' : 'Configuration saved; restarting…'); await target.onRestart();
      }
      const text = action.restart ? (zh ? '完整配置已保存并备份，服务已按新参数重启。' : 'Full configuration saved with a backup; service restarted with the new settings.') : (zh ? '完整配置已保存，原文件已备份。重启服务后生效。' : 'Full configuration saved and the previous file backed up. Restart to apply it.');
      setMessage(text); await onMessage?.(text);
      return true;
    } catch (failure) { setConfirm(null); const text = `${persisted ? (zh ? '配置已保存，但后续操作失败：' : 'Configuration saved, but the next step failed: ') : ''}${core.normalizeError(failure).message}`; setError(text); onError(failure); return false; }
    finally { setSaving(false); }
  };
  const saveDraft: SaveDraft = async () => {
    if (!changed) return true;
    try {
      if (!profile || !baseline.current) return false;
      const next = view === 'json' ? core.parseStartupConfiguration(raw) : materialize();
      core.validateStartupConfiguration(next);
      return await save({ config: next, restart: false, profileId: profile.id, configPath: profile.configPath, expectedRevision: baseline.current.revision });
    } catch (failure) { setError(core.normalizeError(failure).message); onError(failure); return false; }
  };
  useEffect(() => { onSaveDraftReady?.(saveDraft); return () => onSaveDraftReady?.(undefined); });
  const reloadGuard = useDraftGuard(changed, saveDraft, language);
  const reload = () => reloadGuard.request(() => {
    void config.refetch().then(result => { if (!result.isError && result.data) reset(result.data); });
  });
  let preview = draft;
  if (draft) try { preview = materialize(false); } catch { /* Invalid input remains visible until corrected. */ }
  let argumentError = '';
  const rows: core.StartupArgDisplayRow[] = preview ? core.startupArgDisplayRows(preview, argRowKeys, argTouchedKeys) : [];
  if (preview) try { core.startupArgumentRows(preview); } catch (failure) { argumentError = core.normalizeError(failure).message; }
  const rowKeys = rows.map(row => row.key);
  if (rowKeys.join('\u0001') !== argRowKeys.join('\u0001')) setArgRowKeys(rowKeys);
  /** An edit of one row: remember the keys on screen and the parameters it touches, then apply it. */
  const editArgumentRow = (row: core.StartupArgDisplayRow, tokens: string[]) => {
    setArgRowKeys(rowKeys);
    setArgTouchedKeys(preview ? core.startupArgTokenKeys(tokens, core.startupEngineFlagsFor(preview)) : []);
    setAddedRow(undefined);
    mutate(data => core.replaceStartupArgument(data, row, tokens));
  };
  /**
   * An edit made by typing in one of a row's boxes. Before it applies, the box's text is moved to the key the row will
   * have (a name being changed renames the row, which otherwise starts blank), so the box keeps what the user typed.
   */
  const editArgumentToken = (row: core.StartupArgDisplayRow, box: 'name' | number, tokens: string[]) => {
    const nextKey = tokens.length ? `flag:${(tokens[0] ?? '').split('=')[0]}` : row.key;
    if (nextKey !== row.key) {
      setArgFocusKey(previous => ({ ...previous, [nextKey]: box === 'name' ? 'name' : `value:${box}` }));
      setArgKeptText(previous => {
        if (!Object.hasOwn(previous, row.key)) return previous;
        const next = { ...previous };
        if (box === 'name') next[nextKey] = previous[row.key]!;
        delete next[row.key];
        return next;
      });
    }
    editArgumentRow(row, tokens);
  };
  /** Text typed into a row's name box that is not a full flag yet (kept visible until it is). */
  const keepArgumentText = (key: string, value: string) => setArgKeptText(previous => {
    if (previous[key] === value) return previous;
    const next = { ...previous };
    if (value === '' || /^\s*--[^\s=]+/.test(value)) delete next[key]; else next[key] = value;
    return next;
  });
  const needle = search.trim().toLowerCase();
  const fieldValue = (field: StartupFieldSpec) => {
    if (Object.hasOwn(fieldEdits, field.key)) return fieldEdits[field.key]!;
    try { return draft ? core.startupFieldValue(draft, field) : ''; } catch { return ''; }
  };
  const specOf = (key: string) => core.STARTUP_TUNING_FIELDS.find(field => field.key === key)!;
  const editField = (field: StartupFieldSpec, value: string) => {
    const edits: Record<string, string> = { [field.key]: value };
    // Past the trained 262K the official setup adds yarn + context/262144; automatic rope flags follow the context, explicit ones stay.
    if (field.key === '--max-context') {
      const scaling = fieldValue(specOf('--rope-scaling')), scale = fieldValue(specOf('--rope-scale'));
      const synced = core.syncContextExtension(fieldValue(field), value, scaling, scale);
      if (synced.scaling !== scaling) edits['--rope-scaling'] = synced.scaling;
      if (synced.scale !== scale) edits['--rope-scale'] = synced.scale;
    }
    setFieldEdits(previous => ({ ...previous, ...edits })); setMessage(''); setError('');
  };
  const contextValue = Number(fieldValue(specOf('--max-context')));
  const contextChoiceLabel = (option: string) => {
    const tokens = Number(option);
    if (!Number.isSafeInteger(tokens) || tokens <= 0) return option;
    return `${core.formatContextTokens(tokens, language)} · ${tokens.toLocaleString(language)}${core.isExtendedContext(tokens) ? (zh ? ' · 实验性' : ' · experimental') : ''}`;
  };
  const updateTreeIssue = (path: string, issue: string, removedIndex?: number) => setTreeIssues(previous => {
    if (issue) return { ...previous, [path]: issue };
    const cleared: string[] = JSON.parse(path);
    return Object.fromEntries(Object.entries(previous).flatMap(([key, message]) => {
      const current: string[] = JSON.parse(key);
      if (!cleared.every((part, index) => current[index] === part)) return [[key, message]];
      if (removedIndex !== undefined) {
        const index = Number(current[cleared.length]);
        if (index < removedIndex) return [[key, message]];
        if (index > removedIndex) { current[cleared.length] = String(index - 1); return [[JSON.stringify(current), message]]; }
      }
      return [];
    }));
  });
  // DeepSeek configs: strata-dsv41's own option table, and only the fields that apply (no Qwen engine option is shown or written).
  const engineFlags = core.startupEngineFlagsFor(draft);
  const flagOptions = Array.from(new Set([
    ...Object.keys(engineFlags),
    ...(!core.isDeepseek41Config(draft) ? (engineHelp.data?.flags ?? []) : []),
  ])).map(flag => ({ value: flag, label: flag }));
  const groupFieldsOf = (group: SettingsCategory) => core.STARTUP_TUNING_FIELDS.filter(field => field.group === (group === 'context-extension' ? 'context' : group) && (field.group !== 'context' || basicContextFields.has(field.key) !== (group === 'context-extension')) && (!draft || core.startupFieldApplies(draft, field)));
  const visibleGroups = groups.filter(([group]) => group === 'memory' || groupFieldsOf(group).length > 0);
  const activeGroup = visibleGroups.some(([group]) => group === selectedGroup) ? selectedGroup : visibleGroups[0]?.[0] ?? selectedGroup;
  const newArity = engineFlags[newFlag] ?? customArity;
  // A single-use option already in the list is updated in place, never added a second time (#226).
  let addTarget: core.StartupArgRow | undefined;
  if (preview && newFlag) try { addTarget = core.startupArgumentAddTarget(preview, newFlag); } catch { /* the list error is shown above */ }
  const addTargetNumber = addTarget ? addTarget.offset + 1 : 0;
  const addStartupArgument = () => {
    const tokens = [newFlag, ...Array.from({ length: newArity }, (_, index) => newOperands[index]!)];
    let offset: number | undefined;
    setArgRowKeys(rowKeys);
    setArgTouchedKeys(preview ? core.startupArgTokenKeys(tokens, core.startupEngineFlagsFor(preview)) : []);
    mutate(data => { const result = core.addStartupArgument(data, tokens); offset = result.offset; return result.config; });
    if (offset !== undefined) setAddedRow(offset);
    // The new row is marked by its parameter (an edit recorded in user_args lists it after args).
    setAddedKey(tokens[0] ? `flag:${tokens[0]}` : undefined);
    setNewFlag(''); setNewOperands([]);
  };
  const title = zh ? '启动参数' : 'Startup parameters';
  return <div className="st-card startup-tuning" aria-label={title}><div className="setup-tuning-panel-heading"><span className="card-title">{title}</span>{desktop && profile?.configPath && <div className="startup-file-actions"><code data-tooltip={profile.configPath}>{profile.configPath.split(/[\\/]/).at(-1)}</code><button type="button" disabled={disabled || !config.data} onClick={prepareCopy}><Copy size={14}/>{zh?'复制为新配置':'Copy to new configuration'}</button><button type="button" className="danger" disabled={disabled || !config.data} onClick={()=>{setError('');setFileAction({kind:'delete',profile});}}><Trash2 size={14}/>{zh?'删除此配置':'Delete configuration'}</button></div>}<button type="button" className="setup-tuning-help-button" aria-label={zh ? '启动设置帮助' : 'Startup settings help'} data-tooltip={zh ? '帮助' : 'Help'} onClick={() => setHelpOpen(true)}><CircleHelp size={16}/></button></div>
    {!desktop ? <p className="muted">{zh ? '请在桌面应用中编辑本地配置。' : 'Use the desktop app to edit local configuration.'}</p> : !profile?.configPath ? <p className="muted">{zh ? '请先导入一个模型配置。' : 'Import a model configuration first.'}</p> : <>
      {(error || config.error || argumentError) && <p role="alert" className="runtime-config-error">{error || (config.error ? core.normalizeError(config.error).message : argumentError)}</p>}
      {config.isPending && <p className="muted">{zh ? '读取配置中…' : 'Reading configuration…'}</p>}
      {draft && <><div className="startup-tuning-navigation"><Segmented value={view} onValueChange={selectView} ariaLabel={zh ? '配置编辑方式' : 'Configuration editor'} options={[{ value: 'graph', label: zh ? '图形界面' : 'Graphical', disabled }, { value: 'json', label: zh ? '完整 JSON' : 'Full JSON', disabled }]}/>{view === 'graph' && <label className="startup-tuning-search"><Search size={15}/><input className="st-input" aria-label={zh ? '搜索启动参数' : 'Search startup parameters'} placeholder={zh ? '搜索名称或参数标志' : 'Search names or flags'} value={search} onChange={event => setSearch(event.target.value)}/></label>}</div>
        {view === 'json' ? <div className="startup-tuning-json-editor"><label className="st-label" htmlFor="startup-full-config-json">{zh ? '完整本地 JSON 配置' : 'Full local JSON configuration'}</label><textarea className="startup-tuning-json st-input" id="startup-full-config-json" spellCheck={false} value={raw} disabled={disabled} onChange={event => { setRaw(event.target.value); setError(''); setMessage(''); }}/></div> : <>
          <StartupNetworkPowerSettings zh={zh} disabled={disabled} fallbackBaseUrl={profile.baseUrl} showParameterNames={showParameterNames} fieldValue={fieldValue} onFieldChange={editField}/>
          {core.isDeepseek41Config(draft) ? <Deepseek41RunOptions language={language} draft={preview ?? draft} disabled={disabled} showParameterNames={showParameterNames} onChange={operation => mutate(operation)}/> : <>
          <ContextExtensionNotice mode="config" language={language} context={contextValue} kv={fieldValue(specOf('--kv'))} scaling={fieldValue(specOf('--rope-scaling'))} scale={fieldValue(specOf('--rope-scale'))} expertCache={fieldValue(specOf('--expert-cache'))} disabled={disabled} onUseRecommended={() => { setFieldEdits(previous => ({ ...previous, '--rope-scaling': 'yarn', '--rope-scale': core.formatRopeFactor(core.ropeFactorFor(contextValue)) })); setMessage(''); setError(''); }}/>
          <StartupQuickParams engineFlags={engineHelp.data?.flags ?? null} engineHelpError={engineHelp.error ? core.normalizeError(engineHelp.error).message : null} language={language} draft={draft} disabled={disabled} showParameterNames={showParameterNames} fieldValue={fieldValue} onFieldChange={editField}/>
          {preview && <StartupDraftingControl zh={zh} config={preview} engineVersion={engineVersion} releaseVersion={releaseVersion} dflash2Served={core.engineServesDflash2(engineVersion)} profile={profile} mac={/mac|darwin/i.test(environment.data?.os ?? '')} gpus={environment.data?.gpuDetails?.length ? environment.data.gpuDetails : environment.data?.gpus} actualDrafter={actualDrafter} disabled={disabled} showParameterNames={showParameterNames} onChange={next => mutate(() => next)}/>}
          <StartupControlVector language={language} draft={preview} disabled={disabled} desktop={desktop} showParameterNames={showParameterNames} engineFlags={engineHelp.data?.flags ?? null} mac={/mac|darwin/i.test(environment.data?.os ?? '')} onApply={settings => mutate(data => core.applyControlVector(data, settings))}/>
          </>}
          <div className="startup-tuning-category"><label><span className="st-label">{zh ? '设置分类' : 'Settings category'}</span><Dropdown ariaLabel={zh ? '设置分类' : 'Settings category'} value={activeGroup} disabled={disabled || !!needle} options={visibleGroups.map(([value, labelZh, labelEn]) => ({ value, label: zh ? labelZh : labelEn }))} onValueChange={value => setSelectedGroup(value as SettingsCategory)}/></label><label className="startup-tuning-parameter-names"><Checkbox checked={showParameterNames} onChange={event => setShowParameterNames(event.target.checked)}/>{zh ? '显示技术参数名称' : 'Show technical parameter names'}</label></div>
          {preview && ((!needle && activeGroup === 'memory') || (!!needle && `gpu_roles gpu roles 显卡角色 主卡 辅助`.includes(needle))) && <GpuRolesEditor zh={zh} config={preview} cards={cardsFromEnvironment(environment.data?.gpus)} mac={/mac|darwin/i.test(environment.data?.os ?? '')} disabled={disabled} showParameterNames={showParameterNames} onChange={next => mutate(() => next)}/>}
          <div className="startup-tuning-groups">{visibleGroups.filter(([group]) => needle || group === activeGroup).map(([group, labelZh, labelEn]) => {
            const groupFields = groupFieldsOf(group).filter(field => !needle || `${field.key} ${field.zh} ${field.en}`.toLowerCase().includes(needle));
            if (!groupFields.length) return null;
            return <section className="startup-tuning-group startup-tuning-active-group" aria-label={zh ? labelZh : labelEn} key={group}>{needle && <h3>{zh ? labelZh : labelEn}</h3>}<div className="startup-tuning-fields">{groupFields.map(field => {
              const value = fieldValue(field); const label = zh ? field.zh : field.en;
              const choices = field.kind === 'boolean' ? [{ value: '', label: zh ? '使用默认设置' : 'Use default' }, { value: 'true', label: field.target === 'arg' ? (zh ? '启用此选项' : 'Enable option') : (zh ? '开启' : 'On') }, { value: 'false', label: field.target === 'arg' ? (zh ? '不启用' : 'Disable option') : (zh ? '关闭' : 'Off') }] : [{ value: '', label: zh ? '使用默认设置' : 'Use default' }, ...(field.choices ?? []).map(option => ({ value: option, label: field.key === '--max-context' ? contextChoiceLabel(option) : option }))];
              return <div className="st-field" key={field.key}><span className="st-label">{label}</span>{showParameterNames && <code>{field.key}</code>}<Dropdown editable={field.kind !== 'boolean'} ariaLabel={label} disabled={disabled} value={value} editableDisplayValue={field.kind === 'boolean' ? undefined : value} placeholder={zh ? '使用默认设置' : 'Use default'} options={choices} onValueChange={next => editField(field, next)}/>{core.STARTUP_FIELD_HINTS[field.key] && <small className="startup-field-hint">{zh ? core.STARTUP_FIELD_HINTS[field.key]!.zh : core.STARTUP_FIELD_HINTS[field.key]!.en}</small>}</div>;
            })}</div></section>;
          })}</div>
          <details className="startup-tuning-group startup-arguments"><summary><span>{zh ? '完整引擎参数列表（args）' : 'Full engine argument list (args)'}</span><small>{rows.length}</small></summary><div className="startup-argument-list">{rows.map((row, index) => {
            const field = core.STARTUP_TUNING_FIELDS.find(spec => spec.target === 'arg' && spec.key === row.tokens[0] && (!preview || core.startupFieldApplies(preview, spec)));
            const operandChoices = preview && core.isDeepseek41Config(preview) && row.tokens[0] === '--mmap-experts' ? ['auto', 'off', 'on'] : row.tokens[0] === '--draft' && (!preview || !core.isDeepseek41Config(preview)) ? ['dflash2'] : [];
            // Rows are keyed by the parameter they name, never by their position (#260): an edit may list the parameter
            // after `args` (it is written to user_args), but it keeps its own row, its own text and the caret.
            return <StartupArgumentRow key={row.key} row={row} index={index} zh={zh} disabled={disabled} added={row.key === addedKey || addedRow === row.offset}
              flagOptions={flagOptions} operandChoices={operandChoices} fieldChoices={field?.choices ? [...field.choices] : []} keptText={argKeptText[row.key]} nameKey={argFocusKey[row.key]}
              onTokens={tokens => editArgumentRow(row, tokens)} onToken={(box, tokens) => editArgumentToken(row, box, tokens)} onKeepText={value => keepArgumentText(row.key, value)}/>;
          })}</div><div className="startup-new-argument"><Dropdown editable ariaLabel={zh ? '新增参数名称' : 'New argument name'} disabled={disabled} value={newFlag} editableDisplayValue={newFlag} placeholder="--flag" options={flagOptions} onValueChange={value => { setNewFlag(value); setNewOperands([]); }}/>{!Object.hasOwn(engineFlags, newFlag) && <Dropdown ariaLabel={zh ? '自定义参数值数量' : 'Custom operand count'} disabled={disabled} value={String(customArity)} options={[0, 1, 2].map(value => ({ value: String(value), label: `${value} ${zh ? '个值' : 'operands'}` }))} onValueChange={value => setCustomArity(Number(value))}/>}{Array.from({ length: newArity }, (_, index) => <input className="st-input" key={index} aria-label={`${zh ? '新增参数值' : 'New operand'} ${index + 1}`} disabled={disabled} value={newOperands[index] ?? ''} onChange={event => setNewOperands(previous => { const next = [...previous]; next[index] = event.target.value; return next; })}/>)}<button type="button" disabled={disabled || !newFlag || (!!addTarget && newArity === 0) || Array.from({ length: newArity }, (_, index) => !newOperands[index]).some(Boolean)} onClick={addStartupArgument}>{!addTarget && <Plus size={14}/>}{addTarget ? (newArity === 0 ? (zh ? `已在第 ${addTargetNumber} 项` : `Already item ${addTargetNumber}`) : (zh ? `改第 ${addTargetNumber} 项` : `Update item ${addTargetNumber}`)) : (zh ? '添加参数' : 'Add argument')}</button>{addTarget && <small className="startup-new-argument-note" data-testid="startup-argument-exists">{zh ? `${newFlag} 只能出现一次，已在第 ${addTargetNumber} 项${newArity === 0 ? '' : '，会改成新值'}` : `${newFlag} can appear only once and is already item ${addTargetNumber}${newArity === 0 ? '' : '; its value will be replaced'}`}</small>}</div></details>
          <details className="startup-tuning-group startup-full-graph"><summary><span>{zh ? '完整配置字段（图形编辑）' : 'Every configuration field (graphical)'}</span></summary><ConfigurationNode value={preview} path={[]} disabled={disabled} zh={zh} onIssue={updateTreeIssue} onChange={value => mutate(() => value as JsonObject, true)}/></details>
        </>}
      </>}
      <div className="cfg-actions startup-save-bar" data-dirty={changed ? 'true' : undefined}><button className="st-btn st-btn--primary" disabled={disabled || !config.data || !changed} onClick={() => prepareSave(false)}>{zh ? '保存完整配置' : 'Save full configuration'}</button>{onRestart && <button className="st-btn st-btn--secondary" disabled={disabled || !config.data || !changed} onClick={() => prepareSave(true)}>{zh ? '保存并重启当前模型' : 'Save and restart current model'}</button>}<button className="st-btn st-btn--secondary" disabled={saving || config.isFetching} onClick={reload}>{zh ? '重新读取' : 'Reload'}</button><span className="muted small" role="status">{message || (changed ? (zh ? '有未保存的改动' : 'Unsaved changes') : '')}</span></div>
    </>}
    {helpOpen && <Dialog title={zh ? '启动设置帮助' : 'Startup settings help'} onClose={() => setHelpOpen(false)}><div className="setup-tuning-help-content"><p>{zh ? '不确定时保留现有设置。修改后保存，重启模型时生效；保存前会自动备份。' : 'Keep the current settings when unsure. Save changes and restart the model to apply them; the previous file is backed up.'}</p><p>{zh ? '通过分类选择设置，搜索会查找所有分类。图形界面与 JSON 编辑同一份配置。' : 'Choose a settings category; search covers every category. Graphical and JSON editors use the same configuration.'}</p><p>{zh ? '主模型 CPU 线程由 pool-workers / pool-affinity 控制；vision.threads 仅控制视觉编码，顶层 threads 不控制主模型。自定义输入是否可用取决于当前 Strata 版本。' : 'Main-model CPU workers use pool-workers / pool-affinity. vision.threads controls only vision; top-level threads does not control the main model. Custom inputs depend on the installed Strata version.'}</p><p>{zh ? '完整引擎参数保留顺序、重复和未知选项。每个输入值对应一个参数项，路径含空格也无需加引号。完整配置字段可编辑 MCP、环境变量和自定义字段。' : 'The full engine argument list preserves order, repetition and unknown options. Each input is one argument; paths with spaces need no added quotes. The full configuration editor includes MCP, environment variables and custom fields.'}</p>{profile?.configPath && <code className="startup-tuning-path">{profile.configPath}</code>}</div></Dialog>}
    {reloadGuard.dialog}
    {confirm && <Dialog title={confirm.restart ? (zh ? '保存并重启当前模型' : 'Save and restart current model') : (zh ? '保存完整配置' : 'Save full configuration')} onClose={() => { if (!saving) setConfirm(null); }}><p>{confirm.restart ? (zh ? '将备份并保存完整配置，然后重启当前模型服务。正在进行的请求会被中断。' : 'Back up and save the full configuration, then restart the current model service. Active requests will be interrupted.') : (zh ? '将备份并保存完整配置。当前服务继续使用已有设置，重启后应用新参数。' : 'Back up and save the full configuration. The running service keeps its existing settings until restarted.')}</p><div className="dialog-footer"><button disabled={saving} onClick={() => setConfirm(null)}>{zh ? '取消' : 'Cancel'}</button><button className="primary" disabled={saving} onClick={() => void save()}>{saving ? (zh ? '保存中…' : 'Saving…') : (zh ? '确认保存' : 'Save changes')}</button></div></Dialog>}
    {fileAction && <Dialog title={fileAction.kind==='copy'?(zh?'复制为新配置':'Copy configuration'):(zh?'删除配置文件':'Delete configuration file')} onClose={()=>{if(!saving)setFileAction(null);}}><div className="startup-file-dialog"><code>{fileAction.profile.configPath}</code>{fileAction.kind==='copy'?<label><span>{zh?'新文件名':'New file name'}</span><input value={copyName} disabled={saving} onChange={event=>setCopyName(event.target.value)} aria-label={zh?'新配置文件名':'New configuration file name'}/><p>{zh?'复制当前编辑内容，在同目录创建独立 JSON，并加入配置列表；不会启动服务，也不会覆盖已有文件。':'Copy the current edits into a separate JSON file in the same directory and add it to the configuration list. The service is not started and no existing file is overwritten.'}</p></label>:<p>{zh?'删除此 JSON 文件和对应保存记录，保留可恢复副本。正在运行的配置需要先停止服务。':'Delete this JSON file and its saved record, retaining a recovery copy. Stop the service before deleting an active configuration.'}</p>}{error&&<p className="notice error" role="alert">{error}</p>}<div className="dialog-footer"><button disabled={saving} onClick={()=>setFileAction(null)}>{zh?'取消':'Cancel'}</button><button className={fileAction.kind==='delete'?'danger-solid':'primary'} disabled={saving || fileAction.kind==='copy'&&!/^[^\\/:*?"<>|]+\.json$/i.test(copyName.trim())} onClick={()=>void manageFile()}>{saving?(zh?'处理中…':'Working…'):fileAction.kind==='copy'?(zh?'创建副本':'Create copy'):(zh?'确认删除':'Delete file')}</button></div></div></Dialog>}
  </div>;
}
