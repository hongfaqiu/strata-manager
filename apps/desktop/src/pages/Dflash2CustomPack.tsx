import { useEffect, useRef, useState } from 'react';
import { FolderOpen, LoaderCircle, X } from 'lucide-react';
import type { JsonObject } from '@strata-manager/core';
import * as core from '@strata-manager/core';
import { DraftingHelp } from './DraftingHelp';

export interface Dflash2CustomPackProps {
  zh: boolean;
  config: JsonObject;
  engineVersion?: string | null;
  releaseVersion?: string | null;
  disabled: boolean;
  onChange: (next: JsonObject) => void;
}

/**
 * 「使用自己的 DFlash2 pack 文件」: lets the user pick a local DF2P v1 `.pack` file, validates its header and index
 * bounds via the Rust backend without hashing or reading tensor bytes, and writes `dflash2.pack` + `drafting: "dflash2"`
 * into the unsaved configuration draft (takes effect after save and restart).
 */
export function Dflash2CustomPack({
  zh,
  config,
  engineVersion,
  releaseVersion,
  disabled,
  onChange,
}: Dflash2CustomPackProps) {
  const t = (cn: string, en: string) => (zh ? cn : en);
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState('');
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => { mounted.current = false; };
  }, []);

  const currentPack = core.customDflash2PackOf(config);
  const supported = core.releaseSupportsCustomDflash2Pack(releaseVersion);
  const controlsDisabled = disabled || !supported || checking;

  const choose = async () => {
    if (controlsDisabled) return;
    setError('');
    setChecking(true);
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({
        title: t('选择 DFlash2 pack 文件', 'Choose a DFlash2 pack file'),
        multiple: false,
        directory: false,
        defaultPath: currentPack || undefined,
        filters: [{ name: 'DFlash2 pack', extensions: ['pack'] }],
      });
      if (!mounted.current || typeof selected !== 'string' || !selected.trim()) return;
      const check = await core.checkDflash2Pack(selected);
      if (!mounted.current) return;
      if (!check.ok || !check.path) {
        setError(
          core.customDflash2PackErrorMessage(check, zh)
          ?? t('DFlash2 pack 文件校验失败。', 'Failed to validate the DFlash2 pack file.'),
        );
        return;
      }
      const next = core.applyCustomDflash2Pack(config, check.path, engineVersion);
      if (next === config) {
        setError(t('当前引擎版本不支持 DFlash2 配置。', 'The current engine version does not support DFlash2 configuration.'));
        return;
      }
      onChange(next);
    } catch (failure) {
      if (mounted.current) setError(core.normalizeError(failure).message);
    } finally {
      if (mounted.current) setChecking(false);
    }
  };

  const clear = () => {
    if (controlsDisabled) return;
    setError('');
    onChange(core.clearCustomDflash2Pack(config));
  };

  return (
    <div className="dflash2-custom-pack" data-testid="dflash2-custom-pack">
      <div className="dflash2-custom-pack-row">
        <div className="dflash2-custom-pack-copy">
          <strong className="dflash2-custom-pack-title">
            {t('使用自己的 DFlash2 pack 文件', 'Use your own DFlash2 pack file')}
            <DraftingHelp
              testId="dflash2-custom-pack-help"
              label={t('自带 pack 说明', 'About your own pack')}
              text={t(
                '使用你自己提供的 DFlash2 草稿文件，不保证与所选主模型兼容。',
                'Use a DFlash2 draft file you provide yourself; compatibility with the selected main model is not guaranteed.',
              )}
            />
          </strong>
        </div>
        <button
          type="button"
          data-testid="dflash2-custom-pack-choose"
          disabled={controlsDisabled}
          onClick={() => void choose()}
        >
          {checking ? <LoaderCircle size={14} className="spin" /> : <FolderOpen size={14} />}
          {t('选择 .pack 文件…', 'Choose .pack file…')}
        </button>
      </div>
      {!supported && (
        <p className="startup-drafting-hint" role="status" data-testid="dflash2-custom-pack-upgrade">
          {t('需要更新上游 Strata 到 0.2.26 或更新版本', 'Requires updating upstream Strata to 0.2.26 or newer')}
        </p>
      )}
      {currentPack && (
        <div className="dflash2-custom-pack-current" data-testid="dflash2-custom-pack-current">
          <code data-testid="dflash2-custom-pack-path" data-tooltip={currentPack}>{currentPack}</code>
          <button
            type="button"
            data-testid="dflash2-custom-pack-clear"
            disabled={controlsDisabled}
            onClick={clear}
          >
            <X size={14} />
            {t('清除自带 pack', 'Clear own pack')}
          </button>
        </div>
      )}
      {error && (
        <p className="runtime-config-error" role="alert" data-testid="dflash2-custom-pack-error">
          {error}
        </p>
      )}
    </div>
  );
}
