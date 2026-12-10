import type { DraftingMode, JsonObject, ServiceProfile } from '@strata-manager/core';
import * as core from '@strata-manager/core';
import { Segmented } from '../OfficialControls';
import { DraftingHelp } from './DraftingHelp';
import { Dflash2CustomPack } from './Dflash2CustomPack';
import { Dflash2Download } from './Dflash2Download';
import './startup-drafting.css';

const labels: Record<DraftingMode, [string, string]> = { auto: ['自动', 'Auto'], mtp: ['MTP', 'MTP'], dflash2: ['DFlash2', 'DFlash2'], off: ['关', 'Off'] };

interface Props {
  zh: boolean; config: JsonObject; disabled: boolean; showParameterNames: boolean;
  /** The engine version of this configuration's installation (BUILD.json), not the release; undefined while unknown. */
  engineVersion?: string | null;
  /** The upstream Strata release version of this installation (e.g. "0.2.26"); undefined while unknown. */
  releaseVersion?: string | null;
  /** Whether the engine serves DFlash2 (engine 0.1.56+, `core.engineServesDflash2`); otherwise DFlash2 stays hidden. */
  dflash2Served?: boolean | null;
  /** The managed configuration, for 「下载 DFlash2」; without it no download is offered. */
  profile?: ServiceProfile | null;
  /** Whether the host machine is macOS (Metal). */
  mac?: boolean;
  /** Detected GPUs from environmentInfo() or hardware probe. */
  gpus?: readonly (string | core.DraftingGpuHint)[] | null;
  /** Verified live drafter reported by core.runningDrafting(profileId); only set when verified === true. */
  actualDrafter?: 'dflash2' | 'mtp' | 'off' | null;
  onChange: (next: JsonObject) => void;
}

/** 预测（投机解码）: Auto / MTP / DFlash2 (engine 0.1.56+) / Off, written the way upstream reads it for this engine version. */
export function StartupDraftingControl({ zh, config, disabled, showParameterNames, engineVersion, releaseVersion, dflash2Served, profile, mac, gpus, actualDrafter, onChange }: Props) {
  const t = (cn: string, en: string) => (zh ? cn : en);
  const support = core.draftingSupport(engineVersion);
  const mode = core.draftingModeOf(config);
  const family = core.draftingFamilyOf(config);
  const isQwen4 = family === 'qwen4';
  const concurrency = core.draftingConcurrencyPolicy({ config, engineVersion, mac, gpus, dflash2Served });
  const backend = concurrency.backend;
  const qwen4NonNvidia = isQwen4 && (backend === 'hip' || backend === 'metal' || backend === 'sycl');
  const choices = core.draftingChoices(family, qwen4NonNvidia ? false : dflash2Served, mode);
  const locked = disabled || support === 'none';
  const args = Array.isArray(config.args) ? config.args.filter((arg): arg is string => typeof arg === 'string') : [];
  const served = dflash2Served === true && support === 'drafting' && (core.DRAFTING_FAMILIES as readonly string[]).includes(String(family)) && !qwen4NonNvidia;
  const mtpInstead = served && concurrency.blockedToMtp && (mode === 'auto' || mode === 'dflash2');
  const namedBatch = !isQwen4 && served && concurrency.runsNamedBatchDflash2 && mode === 'dflash2';
  const qwen4LoopBlocked = isQwen4 && mode === 'dflash2' && concurrency.reason === 'qwen4_loop';
  const concurrencyNote = (mtpInstead || namedBatch || qwen4LoopBlocked) ? core.draftingConcurrencyNote(concurrency, zh) : null;
  const usesMtp = isQwen4 ? (mode === 'mtp' || mode === 'auto') : (mode === 'mtp' || (mode === 'auto' && (!served || concurrency.blockedToMtp)));
  // Qwen4 uses RadixArk/Qwen4-35B-A3B-Dflash2 (tap: block-input); Manager does not download Qwen4 packs yet,
  // and Dflash2CustomPack writes dflash2.pack without block-input tap, so both Qwen3.8 panels stay hidden for Qwen4.
  const offerDownload = !isQwen4 && served && !mtpInstead && (mode === 'auto' || mode === 'dflash2') && !!profile?.managed;
  const offerCustomPack = !isQwen4 && served && (mode === 'auto' || mode === 'dflash2');
  const hasQwen4MtpFile = typeof config.qwen4_mtp === 'string' && config.qwen4_mtp.trim().length > 0;
  const qwen4MtpModeOff = typeof config.qwen4_mtp_mode === 'string' && config.qwen4_mtp_mode.trim().toLowerCase() === 'off';
  const noDraftLayer = isQwen4
    ? (usesMtp && (!hasQwen4MtpFile || qwen4MtpModeOff))
    : (usesMtp && !args.some(arg => arg === '--mtp' || arg.startsWith('--mtp=')));
  const noDraftLayerNote = isQwen4
    ? (!hasQwen4MtpFile
      ? t('未配置 Qwen4 的 MTP 草稿文件（qwen4_mtp），自动 / MTP 实际不会加载 MTP 草稿层。', 'No Qwen4 MTP draft file (qwen4_mtp) is configured, so Auto / MTP will not load an MTP draft layer.')
      : t('当前配置的 qwen4_mtp_mode 为 off，自动 / MTP 实际不会加载 MTP 草稿层。', 'qwen4_mtp_mode is set to off in this configuration, so Auto / MTP will not load an MTP draft layer.'))
    : t('当前配置没有 MTP 草稿层（--mtp），自动 / MTP 实际不会启用预测。', 'This configuration has no MTP draft layer (--mtp), so Auto / MTP will not actually draft.');
  const modeLabel = zh ? labels[mode][0] : labels[mode][1];
  const actualLabel = actualDrafter ? (zh ? labels[actualDrafter][0] : labels[actualDrafter][1]) : null;
  // Always-visible status stays one short line; the "check the start log" caveat lives in the hover.
  const statusLine = actualLabel
    ? t(`已请求：${modeLabel}；引擎实际：${actualLabel}`, `Requested: ${modeLabel}; engine actual: ${actualLabel}`)
    : mode === 'dflash2'
      ? t('已请求：DFlash2', 'Requested: DFlash2')
      : null;
  const statusHelp = !actualLabel && mode === 'dflash2'
    ? t('已请求：DFlash2（以启动后引擎实际参数与日志为准）', 'Requested: DFlash2 (check actual engine arguments and start log after launch)')
    : null;
  const qwen4OffConflict = isQwen4 && mode === 'dflash2' && (config.mtp === false || qwen4MtpModeOff);
  const qwen4OffConflictFields = config.mtp === false && qwen4MtpModeOff
    ? t('mtp: false 与 qwen4_mtp_mode: "off"', 'mtp: false and qwen4_mtp_mode: "off"')
    : config.mtp === false ? 'mtp: false' : 'qwen4_mtp_mode: "off"';
  const nonNvidiaLabel = backend === 'hip' ? t('AMD（HIP）', 'AMD (HIP)') : backend === 'metal' ? t('Apple（Metal）', 'Apple (Metal)') : t('Intel（SYCL）', 'Intel (SYCL)');
  const showQwen4Dflash2Note = isQwen4 && (dflash2Served === true || mode === 'dflash2');
  const title = t('预测（投机解码）', 'Drafting (speculative decoding)');
  const note = support === 'drafting'
    ? (isQwen4
      ? t('写入 "drafting"；选自动 / MTP / DFlash2 时会清除旧的 "mtp": false 与 "qwen4_mtp_mode": "off"。保存并重启后生效。', 'Writes "drafting"; choosing Auto / MTP / DFlash2 clears stale "mtp": false and "qwen4_mtp_mode": "off". Applies after save and restart.')
      : t(`写入 "drafting"；关闭时 Strata 启动会去掉 --mtp / --spec-min-p / --batch-mtp。保存并重启后生效。`, `Writes "drafting"; Off makes Strata drop --mtp / --spec-min-p / --batch-mtp at start. Applies after save and restart.`))
    : support === 'mtpSwitch' ? t(`引擎 ${engineVersion} 只认旧开关：关闭写入 "mtp": false，自动 / MTP 不写字段。保存并重启后生效。`, `Engine ${engineVersion} reads only the older switch: Off writes "mtp": false; Auto / MTP write no field. Applies after save and restart.`)
    : support === 'none' ? t(`引擎 ${engineVersion} 不支持关闭预测，需要引擎 0.1.46 或更新版本。`, `Engine ${engineVersion} cannot turn drafting off; it needs engine 0.1.46 or newer.`)
    : t('未识别引擎版本：关闭会同时写入 "drafting": "off" 与 "mtp": false，新旧引擎都会读取。保存并重启后生效。', 'Engine version unknown: Off writes both "drafting": "off" and "mtp": false so any engine reads it. Applies after save and restart.');
  const modeExplanation = isQwen4
    ? (served && backend === 'unknown'
      ? t('自动：Qwen4 默认使用 MTP（显存不足的 Ultra 档使用无草稿），不会自动选用 DFlash2；“关”仅用主模型逐词生成。当前未识别显卡类型，无法确认是否可用 DFlash2。', 'Auto: Qwen4 defaults to MTP (or plain decoding on Ultra builds when VRAM is short) and does not pick DFlash2 automatically; Off uses the main model only. GPU vendor/backend is unknown, so DFlash2 availability is unconfirmed.')
      : t('自动：Qwen4 默认使用 MTP（显存不足的 Ultra 档使用无草稿），不会自动选用 DFlash2；“关”仅用主模型逐词生成。', 'Auto: Qwen4 defaults to MTP (or plain decoding on Ultra builds when VRAM is short) and does not pick DFlash2 automatically; Off uses the main model only.'))
    : served
      ? t('自动：单个请求按显卡与模型量化自动选择 DFlash2 或 MTP（使用 DFlash2 需先点「下载 DFlash2」，启动时不会自动下载，未下载或显卡默认 MTP 时用 MTP），多个请求自动用 MTP；手选 DFlash2 在支持显卡上可保留多并发；“关”只用主模型逐词生成。', 'Auto: for a single request, picks DFlash2 or MTP by GPU and quantization (DFlash2 needs “Download DFlash2” first; a start never downloads it and runs MTP when undownloaded or on MTP-default cards), and uses MTP for multiple requests; choosing DFlash2 explicitly keeps concurrent slots on supported GPUs; Off generates with the main model only.')
      : t('MTP 用草稿层一次预测多个词再由主模型校验，通常更快；“自动”按显卡与模型选择，“关”只用主模型逐词生成，便于对比或排查。', 'MTP drafts several tokens with a small layer and the main model checks them, usually faster. Auto picks by card and model; Off generates token by token with the main model only, for comparisons or troubleshooting.');
  const qwen4Dflash2Explanation = !showQwen4Dflash2Note ? null : qwen4NonNvidia
    ? t(`当前检测为 ${nonNvidiaLabel}，不提供 Qwen4 的 DFlash2 选项。Qwen4 使用独立的 DFlash2 pack（RadixArk/Qwen4-35B-A3B-Dflash2），并非 Qwen3.8 的 DFlash2 pack。仅 NVIDIA 算力 7.5 及以上；以启动日志或引擎实际参数为准。`, `${nonNvidiaLabel} detected; Qwen4 DFlash2 is not offered on this backend. Qwen4 uses its own DFlash2 pack (RadixArk/Qwen4-35B-A3B-Dflash2), separate from the Qwen3.8 pack. NVIDIA compute capability 7.5 or newer only; check the start log or the engine's actual arguments.`)
    : t('Qwen4 的 DFlash2 使用独立草稿 pack（RadixArk/Qwen4-35B-A3B-Dflash2），并非 Qwen3.8 的 DFlash2 pack；Manager 暂不提供该 pack 的下载，需由上游 Strata 准备。仅 NVIDIA 算力 7.5 及以上；以启动日志或引擎实际参数为准。', "Qwen4 DFlash2 uses its own draft pack (RadixArk/Qwen4-35B-A3B-Dflash2), not the Qwen3.8 DFlash2 pack; Manager does not download this pack yet—prepare it with upstream Strata. NVIDIA compute capability 7.5 or newer only; check the start log or the engine's actual arguments.");
  const offConflictExplanation = qwen4OffConflict
    ? t(`当前配置仍带有草稿层关闭标记（${qwen4OffConflictFields}），上游不会启用 DFlash2；重新点选「DFlash2」或保存前移除该标记即可清除。`, `This configuration still has a draft-layer off flag (${qwen4OffConflictFields}), so upstream will not use DFlash2; re-selecting DFlash2 or removing that flag clears it.`)
    : null;
  const showNoDraftLayer = noDraftLayer && support !== 'none';
  const noDraftLayerShort = isQwen4
    ? (!hasQwen4MtpFile
      ? t('未配置 qwen4_mtp：自动 / MTP 不会加载 MTP 草稿层', 'qwen4_mtp not set: Auto / MTP loads no MTP draft layer')
      : t('qwen4_mtp_mode 为 off：自动 / MTP 不会加载 MTP 草稿层', 'qwen4_mtp_mode is off: Auto / MTP loads no MTP draft layer'))
    : t('缺少 --mtp 草稿层：自动 / MTP 不会启用预测', 'No --mtp draft layer: Auto / MTP will not draft');
  const noneShort = t(`引擎 ${engineVersion} 无预测开关（需 0.1.46+）`, `Engine ${engineVersion} has no drafting switch (needs 0.1.46+)`);
  // Everything long goes into the single ⓘ hover, in the order it used to be shown; warnings keep their full wording here.
  const help = [modeExplanation, qwen4Dflash2Explanation, statusHelp, offConflictExplanation, note, showNoDraftLayer ? noDraftLayerNote : null].filter((part): part is string => !!part).join('\n');
  return <section className="startup-tuning-group startup-drafting" aria-label={title} data-testid="startup-drafting">
    <div className="startup-drafting-row">
      <span className="startup-drafting-title"><strong>{title}</strong>{showParameterNames && <code>{support === 'mtpSwitch' ? 'mtp' : 'drafting'}</code>}<DraftingHelp testId="startup-drafting-help" label={t('预测说明', 'About drafting')} text={help}/></span>
      <Segmented ariaLabel={title} value={mode} onValueChange={value => { if (!locked) onChange(core.applyDrafting(config, value as DraftingMode, engineVersion)); }}
        options={choices.map(value => ({ value, label: zh ? labels[value][0] : labels[value][1], disabled: locked || (value === 'dflash2' && support !== 'drafting') }))}/>
    </div>
    {statusLine && <p className="startup-drafting-hint" role="status" data-testid="startup-drafting-status">{statusLine}</p>}
    {showQwen4Dflash2Note && qwen4NonNvidia && <p className="startup-drafting-hint" role="status" data-testid="startup-drafting-qwen4-dflash2">{t(`${nonNvidiaLabel}：Qwen4 无 DFlash2 选项`, `${nonNvidiaLabel}: no Qwen4 DFlash2 option`)}</p>}
    {qwen4OffConflict && <p className="startup-drafting-hint" role="status" data-testid="startup-drafting-off-conflict">{t(`配置带有关闭标记（${qwen4OffConflictFields}），DFlash2 不会生效`, `Config has an off flag (${qwen4OffConflictFields}); DFlash2 will not take effect`)}</p>}
    {concurrencyNote && <p className="startup-drafting-hint" role="status" data-testid="drafting-dflash2-parallel">{concurrencyNote}</p>}
    {offerDownload && profile && <Dflash2Download zh={zh} profile={profile} disabled={disabled}/>}
    {offerCustomPack && <Dflash2CustomPack zh={zh} config={config} engineVersion={engineVersion} releaseVersion={releaseVersion} disabled={disabled} onChange={onChange}/>}
    {support === 'none' && <p className="startup-drafting-hint" role="status" data-support={support} data-testid="startup-drafting-unsupported">{noneShort}</p>}
    {showNoDraftLayer && <p className="startup-drafting-hint" role="status" data-testid="startup-drafting-no-layer">{noDraftLayerShort}</p>}
  </section>;
}
