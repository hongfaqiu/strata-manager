import { describe, expect, it } from 'vitest';
import {
  MODEL_CATALOG,
  catalogEngineGate,
  catalogReleaseGate,
  filterCatalogForPlatform,
  isCatalogCombination,
  macCatalogFamilyAllowed,
  setupSupports,
  snapshotModelDownloadRequest,
} from '../src';
import type { ServiceProfile } from '../src';

describe('qwen4 catalog', () => {
  it('lists the six Qwen4-35B-A3B builds with Strata 0.2.26 release gate and 0.1.74 engine floor', () => {
    const model = MODEL_CATALOG.find(entry => entry.family === 'qwen4')!;
    expect(model.id).toBe('qwen4');
    expect(model.name).toBe('Qwen4-35B-A3B');
    expect(model.quants).toEqual([
      'Compact',
      'Balanced',
      'Ultra',
      'UD-Q4_K_XL',
      'UD-IQ4_XS',
      'UD-IQ3_XXS',
    ]);
    expect(model.minRelease).toBe('0.2.26');
    expect(model.minEngine).toBe('0.1.74');
    expect(model.images).toBe(false);

    // .strata builds: model + PLE Q4 (11.52 GB) + MTP (0.375 GB) + Vision (0.893 GB)
    expect(model.quantInfo.Compact).toMatchObject({ downloadGB: 24.28, ramGB: 24, experimental: true, minEngine: '0.1.74' });
    expect(model.quantInfo.Balanced).toMatchObject({ downloadGB: 35.42, ramGB: 35, experimental: true, minEngine: '0.1.74' });
    expect(model.quantInfo.Ultra).toMatchObject({ downloadGB: 40.87, ramGB: 40, experimental: true, minEngine: '0.1.74' });

    // Unsloth GGUF builds: shard1 + shard2 (11.52 GB) + mmproj (0.90 GB), plus extraDiskGB
    expect(model.quantInfo['UD-Q4_K_XL']).toMatchObject({ downloadGB: 37.14, ramGB: 37, extraDiskGB: 27.0, experimental: true });
    expect(model.quantInfo['UD-IQ4_XS']).toMatchObject({ downloadGB: 32.94, ramGB: 33, extraDiskGB: 23.0, experimental: true });
    expect(model.quantInfo['UD-IQ3_XXS']).toMatchObject({ downloadGB: 29.64, ramGB: 29, extraDiskGB: 19.5, experimental: true });

    for (const quant of model.quants) {
      expect(isCatalogCombination('qwen4', quant)).toBe(true);
      expect(setupSupports('qwen4', quant)).toBe(true);
      expect(model.quantInfo[quant]?.qualityNote?.zh).toBeTruthy();
      expect(model.quantInfo[quant]?.qualityNote?.en).toBeTruthy();
    }
    expect(isCatalogCombination('qwen4', 'IQ3_S')).toBe(false);
    expect(setupSupports('qwen4', 'IQ3_S')).toBe(false);
  });

  it('closes the release gate at 0.2.25 and opens it at 0.2.26+', () => {
    expect(catalogReleaseGate('qwen4', '0.2.25')).toEqual({ minRelease: '0.2.26', ok: false });
    expect(catalogReleaseGate('qwen4', undefined)).toEqual({ minRelease: '0.2.26', ok: false });
    expect(catalogReleaseGate('qwen4', '0.2.26')).toEqual({ minRelease: '0.2.26', ok: true });
    expect(catalogReleaseGate('qwen4', 'v0.2.27')?.ok).toBe(true);
    expect(catalogEngineGate('qwen4', '0.1.73')?.ok).toBe(false);
    expect(catalogEngineGate('qwen4', '0.1.74')?.ok).toBe(true);
  });

  it('is hidden on Mac and refuses images in download snapshots', () => {
    expect(macCatalogFamilyAllowed('qwen4')).toBe(false);
    expect(filterCatalogForPlatform(MODEL_CATALOG, 'macos').some(entry => entry.family === 'qwen4')).toBe(false);
    expect(filterCatalogForPlatform(MODEL_CATALOG, 'windows').some(entry => entry.family === 'qwen4')).toBe(true);

    const profile = {
      id: 'p',
      name: 'S',
      managed: true,
      installDir: '/s',
      pythonPath: '/s/.venv/bin/python',
      configPath: '/s/c.json',
      baseUrl: 'http://127.0.0.1:8000',
    } as unknown as ServiceProfile;
    expect(snapshotModelDownloadRequest(profile, { model: 'qwen4', quant: 'Compact', context: 32768, images: false }, {}).quant).toBe('Compact');
    expect(() => snapshotModelDownloadRequest(profile, { model: 'qwen4', quant: 'Compact', context: 32768, images: true }, {})).toThrow();
  });
});
