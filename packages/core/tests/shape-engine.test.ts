import { describe, expect, it } from 'vitest';
import {
  defaultShapeEngineVariant,
  formatShapeEngineBytes,
  formatShapeEngineVariantLabel,
  shapeEngineLocalizedMessage,
  shapeEnginePhase,
  shapeEngineProgress,
  type ShapeEngineStatus,
  type ShapeEngineVariant,
} from '../src/shape-engine';

const CJK = /[\u4e00-\u9fff]/;

const variant = (patch: Partial<ShapeEngineVariant> = {}): ShapeEngineVariant => ({
  assetName: 'strata-q4-lite-0.1.77-windows-x86_64-cuda-cuda13.tar.gz',
  version: '0.1.77',
  platform: 'windows-x86_64',
  backend: 'cuda',
  variant: 'cuda13',
  size: 694_765_674,
  recommended: true,
  compatible: true,
  ...patch,
});

const baseStatus = (patch: Partial<ShapeEngineStatus> = {}): ShapeEngineStatus => ({
  shape: 'q4_lite',
  componentId: 'strata-q4-lite',
  platform: 'windows-x86_64',
  available: true,
  variants: [variant()],
  ...patch,
});

describe('shape-engine helpers', () => {
  it('never defaults to a variant that does not fit this host', () => {
    const status = baseStatus({
      variants: [
        variant({ compatible: false, recommended: false, backend: 'sycl', variant: 'port', assetName: 'sycl-port.tar.gz' }),
        variant({ compatible: true, recommended: false, assetName: 'hip-rx9070.tar.gz', backend: 'hip', variant: 'rx9070' }),
      ],
    });
    expect(defaultShapeEngineVariant(status)?.assetName).toBe('hip-rx9070.tar.gz');
    expect(
      defaultShapeEngineVariant(
        baseStatus({ variants: [variant({ compatible: false, recommended: false, backend: 'sycl', variant: 'port' })] }),
      ),
    ).toBeUndefined();
  });

  it('resolves all four UI phases accurately', () => {
    expect(shapeEnginePhase(undefined)).toBe('idle');
    expect(shapeEnginePhase(baseStatus())).toBe('idle');
    expect(shapeEnginePhase(baseStatus({ installedVersion: '0.1.77' }))).toBe('installed');
    expect(
      shapeEnginePhase(
        baseStatus({
          task: {
            id: 't1',
            kind: 'install-shape-engine',
            state: 'running',
            message: '下载进度：10 MB / 100 MB（10%）',
            startedAt: 1,
          },
        }),
      ),
    ).toBe('running');
    expect(shapeEnginePhase(baseStatus({ available: false, variants: [] }))).toBe('unavailable');
    // A listed package that fits another chip / an older runtime is not installable here.
    expect(
      shapeEnginePhase(
        baseStatus({ variants: [variant({ compatible: false, recommended: false, backend: 'sycl', variant: 'port' })] }),
      ),
    ).toBe('unavailable');
    expect(
      shapeEnginePhase(
        baseStatus({
          task: { id: 't2', kind: 'install-shape-engine', state: 'failed', message: 'err', startedAt: 1 },
        }),
      ),
    ).toBe('failed');
  });

  it('extracts progress percentage from Chinese and English parentheses', () => {
    expect(shapeEngineProgress('下载进度：12.3 MB / 24.0 MB（51%）')).toBe(51);
    expect(shapeEngineProgress('Downloading (100%)')).toBe(100);
    expect(shapeEngineProgress('Checking feed…')).toBeUndefined();
  });

  it('picks recommended variant first and formats bilingual labels cleanly', () => {
    const c12 = variant({
      assetName: 'strata-q4-lite-0.1.77-windows-x86_64-cuda-cuda12.tar.gz',
      variant: 'cuda12',
      recommended: false,
      compatible: true,
    });
    const c13 = variant({ recommended: true });
    expect(defaultShapeEngineVariant(baseStatus({ variants: [c12, c13] }))?.assetName).toBe(c13.assetName);

    const enLabel = formatShapeEngineVariantLabel(c13, false);
    const zhLabel = formatShapeEngineVariantLabel(c13, true);
    expect(enLabel).toContain('NVIDIA CUDA · CUDA 13 · v0.1.77');
    expect(enLabel).toContain('(Recommended)');
    expect(CJK.test(enLabel)).toBe(false);
    expect(zhLabel).toContain('（推荐）');
    expect(formatShapeEngineBytes(2_943_456)).toBe('2.9 MB');
    expect(formatShapeEngineBytes(1_192_429_244)).toBe('1.19 GB');
  });

  it('guarantees zero Chinese characters in English localized backend messages', () => {
    const samples = [
      '正在下载 strata-q4-lite 0.1.77（2.9 MB）… / Downloading strata-q4-lite 0.1.77 (2.9 MB)…',
      '下载进度：1.5 MB / 2.9 MB（52%）',
      'SHA256 校验通过，共 2.9 MB',
      '官方下载内容的 SHA256 不符，已删除续传文件并拒绝解包或执行',
      '未知纯中文错误',
    ];
    for (const sample of samples) {
      const en = shapeEngineLocalizedMessage(sample, false, 'Fallback English message.');
      expect(CJK.test(en), `English must contain zero CJK: ${en}`).toBe(false);
      expect(en.length).toBeGreaterThan(0);
    }
    expect(shapeEngineLocalizedMessage(samples[0], true, 'fallback')).toContain('正在下载');
    expect(shapeEngineLocalizedMessage(samples[0], false, 'fallback')).toBe(
      'Downloading strata-q4-lite 0.1.77 (2.9 MB)…',
    );
  });
});
