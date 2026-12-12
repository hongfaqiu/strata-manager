// Models page: one community entry (built-in or discovered) — source, Mac availability, quantizations with the
// 估算 figures, risks, and the one-click download (pinned files + SHA-256, then setup --gguf-dir).
import { useState } from 'react';
import { ArrowLeft, Download } from 'lucide-react';
import * as core from '@strata-manager/core';
import type { CommunityModel, PerformanceHardware, RuntimePackagePlatform, ServiceProfile, TaskStatus } from '@strata-manager/core';
import { Radio, Toggle } from '../OfficialControls';
import { catalogCopy } from '../catalog/catalogCopy';
import { basisText, BlockNote, CommunityBadge, CommunityDisk, CommunityRisks, CommunitySource, EstimateCell, MemoryNote, memoryLine } from '../catalog/catalogUi';
import { OrcaImportPanel } from './OrcaImportPanel';
import { ShapeEnginePanel } from './ShapeEnginePanel';

const CONTEXTS = [32768, 131072, 262144];

export interface CommunityModelDetailProps {
  model: CommunityModel;
  platform: RuntimePackagePlatform;
  hardware: PerformanceHardware;
  machineMemoryGB?: number;
  language: core.AppLanguage;
  desktop: boolean;
  runtime?: ServiceProfile;
  runtimeRelease?: string;
  runtimeVersion?: string;
  shapeEngineVersions?: Record<string, string>;
  gpus?: string[];
  /** When false, the installed engine package has no `strata-vision`. */
  hasVisionReader?: boolean;
  busy: boolean;
  options: core.OfficialSetupOptions;
  onBack: () => void;
  onChooseFile?: () => Promise<string | null>;
  onOrcaImport?: (profile: ServiceProfile, request: core.OrcaImportRequest, options: core.OfficialSetupOptions) => Promise<TaskStatus | void | undefined>;
  onCommunitySetup?: (profile: ServiceProfile, request: core.CommunitySetupRequest, context: number, images: boolean, options: core.OfficialSetupOptions) => Promise<TaskStatus | void | undefined>;
}

export function CommunityModelDetail({ model, platform, hardware, machineMemoryGB, language, desktop, runtime, runtimeRelease, runtimeVersion, shapeEngineVersions, gpus, hasVisionReader, busy, options, onBack, onChooseFile, onOrcaImport, onCommunitySetup }: CommunityModelDetailProps) {
  const copy = catalogCopy(language);
  const zh = language === 'zh-CN' || language === 'zh-TW', text = (cn: string, en: string) => zh ? cn : en;
  const first = model.quants.find(item => core.communityQuantAvailability(model, item, platform).downloadable) ?? model.quants[0] ?? '';
  const [quant, setQuant] = useState(first);
  const [context, setContext] = useState(32768);
  const [images, setImages] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState('');
  const chosen = model.quants.includes(quant) ? quant : first;
  const availability = core.communityQuantAvailability(model, chosen, platform);
  const entryBlock = core.communityAvailability(model, platform);
  const info = model.quantInfo[chosen];
  const estimate = core.estimatePerformance(model.family, chosen, hardware);
  const releaseGate = core.catalogReleaseGate(model.family, runtimeRelease);
  const releaseBlocked = !!runtime && !!releaseGate && !releaseGate.ok;
  const backendGate = core.catalogQuantBackendGate(model.family, chosen, gpus);
  const backendBlocked = !!backendGate && !backendGate.ok;
  const shapeEngineGate = model.family === 'qwen4' ? core.catalogShapeEngineGate('qwen4', chosen, shapeEngineVersions?.['q4_lite']) : null;
  const shapeEngineBlocked = !!runtime && !!shapeEngineGate && !shapeEngineGate.ok;
  const engineGate = model.family !== 'qwen4' ? (core.catalogQuantEngineGate(model.family, chosen, runtimeVersion) ?? core.catalogEngineGate(model.family, runtimeVersion)) : null;
  const engineBlocked = !!runtime && !!engineGate && !engineGate.ok;
  const gateMessage = releaseBlocked
    ? text(`此模型需要 Strata ${releaseGate!.minRelease} 或更新版本（当前：${runtimeRelease ?? '未知'}）。请先更新 Strata。`, `This model needs Strata ${releaseGate!.minRelease} or newer (current: ${runtimeRelease ?? 'unknown'}). Update Strata first.`)
    : backendBlocked && backendGate
      ? text(`当前显卡不支持所选量化档位（仅 ${backendGate.backends.map(b => b === 'nvidia' ? 'NVIDIA' : 'AMD').join(' / ')}）。`, `The selected quantization is not supported on this GPU (${backendGate.backends.map(b => b === 'nvidia' ? 'NVIDIA' : 'AMD').join(' / ')} only).`)
      : shapeEngineBlocked && shapeEngineGate && !shapeEngineGate.ok
        ? (shapeEngineGate.reason === 'too-old'
          ? text(`已安装的 ${shapeEngineGate.label} 为 ${shapeEngineGate.currentVersion ?? '未知'}，需要 ${shapeEngineGate.minEngine}+。请先更新该引擎。`, `Installed ${shapeEngineGate.label} is ${shapeEngineGate.currentVersion ?? 'unknown'}, needs ${shapeEngineGate.minEngine}+.`)
          : text(`尚未在本机找到 ${shapeEngineGate.label} 引擎（需要 ${shapeEngineGate.minEngine}+）。请先在上游 Strata 安装或启动一次，或在下方安装。`, `Could not find ${shapeEngineGate.label} (${shapeEngineGate.minEngine}+) on this machine.`))
        : engineBlocked && engineGate
          ? text(`此模型需要引擎 ${engineGate.minEngine} 或更新（当前：${runtimeVersion ?? '未知'}）。请先更新 Strata。`, `This model needs engine ${engineGate.minEngine} or newer (current: ${runtimeVersion ?? 'unknown'}). Update Strata first.`)
          : undefined;
  const submit = async () => {
    if (!runtime || !onCommunitySetup || submitting) return;
    setSubmitting(true); setError('');
    try {
      const snapshot = core.snapshotCommunityDownloadRequest(runtime, model, chosen, context, images && core.engineAllowsImageInput(model.images, hasVisionReader), options);
      await onCommunitySetup(snapshot.profile, core.communitySetupRequest(model, chosen), snapshot.context, snapshot.images, snapshot.options);
    } catch (cause) { setError(core.normalizeError(cause).message); } finally { setSubmitting(false); }
  };
  const imagesAllowed = core.engineAllowsImageInput(model.images, hasVisionReader);
  const isInlineOrca = entryBlock.reason === 'orcaImport' && platform !== 'macos' && !!onOrcaImport && !!onChooseFile;
  return <div className="model-download-detail" data-testid="community-detail"><div className="model-download-detail-body">
    <button type="button" className="model-download-back" onClick={onBack}><ArrowLeft size={16}/>{text('返回模型列表', 'Back to models')}</button>
    <div className="model-download-detail-heading"><CommunityBadge model={model} copy={copy}/><h3 tabIndex={-1}>{model.name}</h3><CommunitySource model={model} copy={copy}/><p>{copy.communityIntro}</p></div>
    {!entryBlock.downloadable && (entryBlock.reason === 'orcaImport' ? <p className="cat-note">{copy.orcaImport}</p> : <BlockNote reason={entryBlock.reason as keyof typeof copy.block} source={model.macBlockSource} copy={copy}/>)}
    <fieldset className="model-download-variants cat-variants" disabled={submitting}><legend>{text('1. 选择量化版本', '1. Choose a quantization')}</legend>
      <div className="model-download-variant-head" aria-hidden="true"><span>{text('量化', 'Quantization')}</span><span>{text('下载大小', 'Download size')}</span><span>{text('内存', 'Memory')}</span><span>{copy.colSpeed}</span></div>
      {model.quants.map(variant => {
        const details = model.quantInfo[variant]!;
        const state = core.communityQuantAvailability(model, variant, platform);
        const variantBackendGate = core.catalogQuantBackendGate(model.family, variant, gpus);
        const variantBackendBlocked = !!variantBackendGate && !variantBackendGate.ok;
        const row = core.estimatePerformance(model.family, variant, hardware);
        const rowBlocked = (!state.downloadable && state.reason !== 'orcaImport') || variantBackendBlocked;
        return <label key={variant} className={`model-download-variant${chosen === variant ? ' is-selected' : ''}${rowBlocked ? ' is-blocked' : ''}`} title={variantBackendBlocked ? text(`仅 ${variantBackendGate.backends.map(b => b === 'nvidia' ? 'NVIDIA' : 'AMD').join(' / ')}`, `${variantBackendGate.backends.map(b => b === 'nvidia' ? 'NVIDIA' : 'AMD').join(' / ')} only`) : state.downloadable || state.reason === 'orcaImport' ? undefined : copy.block[state.reason as keyof typeof copy.block]}>
          <span><Radio name="community-quant" value={variant} checked={chosen === variant} disabled={variantBackendBlocked} onChange={() => { if (!variantBackendBlocked) setQuant(variant); }}/><span>{variant}</span></span>
          <span>{details.downloadGB} GB</span>
          <span className="cat-variant-memory">{memoryLine(row, details.ramGB, machineMemoryGB, copy)}</span>
          <span><EstimateCell estimate={row} copy={copy}/></span>
        </label>;
      })}
    </fieldset>
    {entryBlock.downloadable && !availability.downloadable && availability.reason === 'macQuant' && <BlockNote reason="macQuant" copy={copy}/>}
    <MemoryNote estimate={estimate} memoryGB={machineMemoryGB} copy={copy}/>
    <p className="cat-note">{basisText(estimate, copy)}</p><p className="cat-note">{copy.estimateMethod}</p>
    {availability.downloadable && <div className="cat-preset">
      <div className="model-download-context-presets" role="group" aria-label={text('常用上下文', 'Common contexts')}>{CONTEXTS.map(value => <button key={value} type="button" className={context === value ? 'is-selected' : undefined} aria-pressed={context === value} onClick={() => setContext(value)}>{core.formatContextTokens(value, language)}</button>)}</div>
      {model.images && <label className="cat-images"><span>{text('图像支持', 'Images')}</span><Toggle ariaLabel={text('图像支持', 'Images')} checked={images && imagesAllowed} disabled={!imagesAllowed} onCheckedChange={setImages}/></label>}
      {model.images && !imagesAllowed && <p className="cat-note" data-testid="community-no-vision">{core.engineVisionTextOnly(language)}</p>}
    </div>}
    {model.family === 'qwen4' && <section className="model-download-info-panel" data-testid="community-qwen4-shape-panel"><ShapeEnginePanel language={language} desktop={desktop}/></section>}
    {availability.downloadable && <CommunityDisk model={model} quant={chosen} copy={copy}/>}
    <CommunityRisks model={model} copy={copy}/>
    {model.kind === 'control-vector' && <p className="cat-note">{copy.controlVectorNote}</p>}
    {model.images && availability.downloadable && model.family !== 'qwen4' && <p className="cat-note">{copy.projectorNote}</p>}
    {isInlineOrca && <div className="cat-orca-inline" data-testid="orca-import-section"><OrcaImportPanel language={language} desktop={desktop} runtime={runtime} busy={busy} options={options} onChooseFile={onChooseFile} onImport={onOrcaImport}/></div>}
  </div>{!isInlineOrca && <footer className="model-download-submit"><div><span>{text('已选择', 'Selected')}: <strong>{chosen} · {core.formatContextTokens(context, language)}</strong></span>
    {entryBlock.reason === 'orcaImport' && platform !== 'macos'
      ? <button type="button" className="primary" disabled>{copy.orcaOpen}</button>
      : !availability.downloadable
        ? <button type="button" className="primary" disabled>{text('这台电脑上不可用', 'Not available on this computer')}</button>
        : <button type="button" className="primary" disabled={!desktop || !runtime?.installDir || busy || submitting || !onCommunitySetup || !!gateMessage} onClick={() => void submit()}><Download size={18}/>{copy.downloadCommunity(info?.downloadGB ?? '—')}</button>}
    </div>{error && <p role="alert" className="model-download-error">{error}</p>}{!error && gateMessage && <p role="alert" className="model-download-error">{gateMessage}</p>}{availability.downloadable && <p>{copy.pipelineNote}</p>}</footer>}</div>;
}
