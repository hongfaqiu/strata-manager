import { useEffect, useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { ArrowUpRight, Check, CircleAlert, Download, LoaderCircle, RefreshCw, Square } from 'lucide-react';
import * as core from '@strata-manager/core';
import type { AppLanguage } from '@strata-manager/core';
import { Dropdown } from '../OfficialControls';

export interface ShapeEnginePanelProps {
  language: AppLanguage;
  desktop: boolean;
}

const UPSTREAM_RELEASES_URL = 'https://github.com/Niko1221/Strata/releases';

/**
 * `strata-q4-lite` shape engine sub-section shown inside Qwen4Panel.
 * Handles four states: not installed & downloadable, downloading with progress,
 * installed & usable, and unavailable on this platform (upstream guidance).
 */
export function ShapeEnginePanel({ language, desktop }: ShapeEnginePanelProps) {
  const zh = language === 'zh-CN';
  const text = (cn: string, en: string) => (zh ? cn : en);
  const queryClient = useQueryClient();
  const [selectedAsset, setSelectedAsset] = useState<string>();
  const [action, setAction] = useState<'start' | 'cancel' | null>(null);
  const [error, setError] = useState('');

  const status = useQuery({
    queryKey: ['shape-engine-status'],
    queryFn: () => core.shapeEngineStatus(false),
    enabled: desktop,
    staleTime: 30_000,
    retry: false,
    refetchInterval: query => (query.state.data?.task?.state === 'running' ? 1000 : false),
  });

  const data = status.data;
  const phase = core.shapeEnginePhase(data);
  const defaultVariant = core.defaultShapeEngineVariant(data);
  const chosenVariant = (selectedAsset ? data?.variants.find(item => item.assetName === selectedAsset) : undefined) ?? defaultVariant;

  useEffect(() => {
    if (phase !== 'running' && action === 'cancel') setAction(null);
  }, [phase, action]);

  useEffect(() => {
    if (phase === 'installed') {
      void queryClient.invalidateQueries({ queryKey: ['tasks'] });
    }
  }, [phase, queryClient]);

  if (!desktop) {
    return <div className="shape-engine-box is-unavailable" data-testid="shape-engine-panel">
      <div className="shape-engine-head">
        <strong>{text('strata-q4-lite 形状引擎', 'strata-q4-lite shape engine')}</strong>
      </div>
      <p className="shape-engine-hint">{text('需要桌面后台才能检查或下载 strata-q4-lite 形状引擎。', 'Desktop backend is required to check or install the strata-q4-lite shape engine.')}</p>
    </div>;
  }

  if (status.isPending && !data) {
    return <div className="shape-engine-box is-loading" data-testid="shape-engine-panel" role="status">
      <LoaderCircle size={15} className="spin"/>
      <span>{text('正在检查本机与签名 feed 中的 strata-q4-lite 形状引擎…', 'Checking local and signed-feed strata-q4-lite shape engine…')}</span>
    </div>;
  }

  if (status.isError && !data) {
    const errMsg = core.shapeEngineLocalizedMessage(
      core.normalizeError(status.error).message,
      zh,
      'Could not read strata-q4-lite status.',
    );
    return <div className="shape-engine-box is-failed" data-testid="shape-engine-panel">
      <div className="shape-engine-head">
        <strong>{text('strata-q4-lite 形状引擎', 'strata-q4-lite shape engine')}</strong>
        <button type="button" onClick={() => void status.refetch()}><RefreshCw size={13}/>{text('重试', 'Retry')}</button>
      </div>
      <p className="shape-engine-error" role="alert" data-testid="shape-engine-error">{errMsg}</p>
    </div>;
  }

  const startInstall = async () => {
    setAction('start');
    setError('');
    try {
      await core.installShapeEngine(chosenVariant?.assetName);
    } catch (cause) {
      setError(core.shapeEngineLocalizedMessage(
        core.normalizeError(cause).message,
        zh,
        'Failed to start strata-q4-lite installation.',
      ));
    } finally {
      setAction(null);
      void status.refetch();
    }
  };

  const cancelInstall = async () => {
    const taskId = data?.task?.id;
    if (!taskId) return;
    setAction('cancel');
    setError('');
    try {
      await core.cancelTask(taskId);
    } catch (cause) {
      setError(core.shapeEngineLocalizedMessage(
        core.normalizeError(cause).message,
        zh,
        'Failed to cancel strata-q4-lite installation.',
      ));
    } finally {
      void status.refetch();
    }
  };

  // State 3: Installed & usable (download button hidden).
  if (phase === 'installed' && data?.installedVersion) {
    return <div className="shape-engine-box is-installed" role="status" data-testid="shape-engine-panel" data-state="installed">
      <div className="shape-engine-row">
        <Check size={16} className="shape-engine-icon"/>
        <div className="shape-engine-copy">
          <strong data-testid="shape-engine-installed-badge">
            {text(
              `已安装 strata-q4-lite ${data.installedVersion}`,
              `Installed strata-q4-lite ${data.installedVersion}`,
            )}
            {data.installedBackend ? <span className="shape-engine-tag">{data.installedBackend}</span> : null}
          </strong>
          <p className="shape-engine-hint">
            {text(
              '已安装在用户组件目录，Strata 启动 Qwen4-35B-A3B 时会自动解析使用。',
              'Installed in your user components folder; Strata will resolve it automatically for Qwen4-35B-A3B.',
            )}
          </p>
        </div>
      </div>
    </div>;
  }

  // State 2: Downloading / verifying / extracting with progress bar + cancel.
  if (phase === 'running') {
    const percent = core.shapeEngineProgress(data?.task?.message);
    const stepText = core.shapeEngineLocalizedMessage(
      data?.task?.message,
      zh,
      'Downloading and verifying strata-q4-lite…',
    );
    return <div className="shape-engine-box is-running" role="status" aria-live="polite" data-testid="shape-engine-panel" data-state="downloading">
      <div className="shape-engine-row">
        <LoaderCircle size={16} className="shape-engine-icon spin"/>
        <div className="shape-engine-copy">
          <strong>
            {text(
              `正在下载并安装 strata-q4-lite${percent !== undefined ? `（${percent}%）` : '…'}`,
              `Downloading & installing strata-q4-lite${percent !== undefined ? ` (${percent}%)` : '…'}`,
            )}
          </strong>
          <div
            className={`shape-engine-bar${percent === undefined ? ' is-indeterminate' : ''}`}
            role="progressbar"
            data-testid="shape-engine-progress"
            aria-label={text('strata-q4-lite 下载进度', 'strata-q4-lite download progress')}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={percent}
          >
            <i style={percent === undefined ? undefined : { width: `${percent}%` }}/>
          </div>
          {stepText && <p className="shape-engine-step" data-testid="shape-engine-step">{stepText}</p>}
        </div>
        <div className="shape-engine-actions">
          <button type="button" disabled={action === 'cancel'} data-testid="shape-engine-cancel-btn" onClick={() => void cancelInstall()}>
            <Square size={12}/>
            {action === 'cancel' ? text('正在取消…', 'Cancelling…') : text('取消', 'Cancel')}
          </button>
        </div>
      </div>
      {error && <p className="shape-engine-error" role="alert" data-testid="shape-engine-error">{error}</p>}
    </div>;
  }

  // State 4: Feed has NO package for this platform -> upstream guidance (download button hidden).
  if (phase === 'unavailable') {
    const reason = core.shapeEngineLocalizedMessage(
      data?.unavailableReason,
      zh,
      'No official strata-q4-lite package for this platform.',
    );
    return <div className="shape-engine-box is-unavailable" data-testid="shape-engine-panel" data-state="unavailable">
      <div className="shape-engine-row">
        <CircleAlert size={16} className="shape-engine-icon"/>
        <div className="shape-engine-copy">
          <strong>{text('strata-q4-lite 形状引擎', 'strata-q4-lite shape engine')}</strong>
          <p className="shape-engine-guidance" data-testid="shape-engine-upstream-guidance">
            {text('去上游安装：', 'Install from upstream Strata: ')}
            {reason}
          </p>
          <a className="shape-engine-upstream-link" href={UPSTREAM_RELEASES_URL} target="_blank" rel="noreferrer">
            {text('前往上游 Strata 发布页', 'Open upstream Strata releases')}
            <ArrowUpRight size={13}/>
          </a>
        </div>
      </div>
    </div>;
  }

  // State 1: Not installed & downloadable (with backend/variant selector, download button, error/cancel state).
  const failedMessage = phase === 'failed'
    ? core.shapeEngineLocalizedMessage(data?.task?.message, zh, 'strata-q4-lite installation failed.')
    : '';
  const cancelledMessage = phase === 'cancelled'
    ? core.shapeEngineLocalizedMessage(data?.task?.message, zh, 'Installation cancelled; partial download kept for resume.')
    : '';
  const alertMessage = error || failedMessage;
  const variants = data?.variants ?? [];
  const driverHint = chosenVariant?.nvidiaMinDriver
    ? text(`最低 NVIDIA 驱动 ${chosenVariant.nvidiaMinDriver}`, `Min NVIDIA driver ${chosenVariant.nvidiaMinDriver}`)
    : '';
  const archHint = chosenVariant?.archs?.length
    ? chosenVariant.archs.slice(0, 6).join(', ') + (chosenVariant.archs.length > 6 ? '…' : '')
    : '';

  return <div className={`shape-engine-box is-${phase}`} data-testid="shape-engine-panel" data-state="downloadable">
    <div className="shape-engine-row is-stacked">
      {alertMessage ? <CircleAlert size={16} className="shape-engine-icon is-error"/> : <Download size={16} className="shape-engine-icon"/>}
      <div className="shape-engine-copy">
        <strong>{text('strata-q4-lite 形状引擎', 'strata-q4-lite shape engine')}</strong>
        <p className="shape-engine-hint">
          {text(
            'Qwen4-35B-A3B 依赖上游 strata-q4-lite 形状引擎。下载后将校验签名清单与每个文件的 SHA-256，并安装到用户组件目录。',
            'Qwen4-35B-A3B uses the upstream strata-q4-lite shape engine. Downloads are verified against the signed manifest and per-file SHA-256 before installing into your components folder.',
          )}
        </p>
        {variants.length > 0 && <div className="shape-engine-selector">
          <span>{text('后端版本', 'Backend')}</span>
          <Dropdown
            compact
            className="shape-engine-dropdown"
            ariaLabel={text('选择 strata-q4-lite 后端变体', 'Select strata-q4-lite backend variant')}
            value={chosenVariant?.assetName ?? variants[0]!.assetName}
            disabled={action !== null}
            onValueChange={value => { setSelectedAsset(value); setError(''); }}
            options={variants.map(item => ({
              value: item.assetName,
              label: core.formatShapeEngineVariantLabel(item, zh),
            }))}
          />
        </div>}
        {(driverHint || archHint) && <small className="shape-engine-meta">
          {[driverHint, archHint ? `${text('架构', 'Archs')}: ${archHint}` : ''].filter(Boolean).join(' · ')}
        </small>}
        {cancelledMessage && <p className="shape-engine-hint" role="status">{cancelledMessage}</p>}
        {alertMessage && <p className="shape-engine-error" role="alert" data-testid="shape-engine-error">{alertMessage}</p>}
        <div className="shape-engine-actions">
          <button
            type="button"
            className="primary"
            data-testid="shape-engine-install-btn"
            disabled={action !== null || !chosenVariant}
            onClick={() => void startInstall()}
          >
            {action === 'start' ? <LoaderCircle size={14} className="spin"/> : <Download size={14}/>}
            {action === 'start'
              ? text('正在开始…', 'Starting…')
              : text('下载并安装 strata-q4-lite', 'Download & install strata-q4-lite')}
          </button>
        </div>
      </div>
    </div>
  </div>;
}
