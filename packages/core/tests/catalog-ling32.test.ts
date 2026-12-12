import { describe, expect, it } from 'vitest';
import {
  EXPERIMENTAL_CATALOG_FAMILIES,
  MODEL_CATALOG,
  SETUP_FAMILY_QUANTS,
  catalogEngineGate,
  catalogReleaseGate,
  estimatePerformance,
  filterCatalogForPlatform,
  isCatalogCombination,
  isExperimentalCatalogFamily,
  localModelCommand,
  macCatalogFamilyAllowed,
  modelMinEngineOf,
  officialFamilyBlock,
  setupSupports,
  snapshotModelDownloadRequest,
} from '../src';
import type { LocalGgufGroup, ServiceProfile } from '../src';

describe('ling32 catalog', () => {
  it('lists Ling-3.2-Air SQ-96 with Strata 0.2.25 release gate and no minEngine floor', () => {
    const model = MODEL_CATALOG.find(entry => entry.family === 'ling32')!;
    expect(model).toBeDefined();
    expect(model.id).toBe('ling32');
    expect(model.name).toBe('Ling-3.2-Air');
    expect(model.quants).toEqual(['SQ-96']);
    expect(model.minRelease).toBe('0.2.25');
    expect(model.minEngine).toBeUndefined();
    expect(model.images).toBe(false);
    expect(model.snapshotDate).toBe('2026-12-05');
    expect(model.source).toBe(
      'https://github.com/Niko1221/Strata/blob/v0.2.27/terminal/strata_control/ling32_family.py',
    );

    // (86,845,456,384 + 990,724,096) / 1e9 = 87.836... -> 87.84; ramGB = 16 from upstream LING32_FAMILIES.
    expect(model.quantInfo['SQ-96']).toMatchObject({
      downloadGB: 87.84,
      ramGB: 16,
    });
    expect(model.quantInfo['SQ-96']?.experimental).toBeUndefined();
    expect(model.quantInfo['SQ-96']?.extraDiskGB).toBeUndefined();
    expect(model.quantInfo['SQ-96']?.qualityNote?.zh).toBeTruthy();
    expect(model.quantInfo['SQ-96']?.qualityNote?.en).toBeTruthy();

    expect(SETUP_FAMILY_QUANTS.ling32).toEqual(['SQ-96']);
    expect(isCatalogCombination('ling32', 'SQ-96')).toBe(true);
    expect(setupSupports('ling32', 'SQ-96')).toBe(true);
    expect(isCatalogCombination('ling32', 'Compact')).toBe(false);
    expect(setupSupports('ling32', 'Compact')).toBe(false);

    expect(EXPERIMENTAL_CATALOG_FAMILIES).not.toContain('qwen4');
    expect(EXPERIMENTAL_CATALOG_FAMILIES).not.toContain('ling32');
    expect(isExperimentalCatalogFamily('ling32')).toBe(false);
    expect(isExperimentalCatalogFamily('qwen4')).toBe(false);
    expect(isExperimentalCatalogFamily('qwen')).toBe(false);
  });

  it('closes the release gate at 0.2.24 and opens it at 0.2.25+', () => {
    expect(catalogReleaseGate('ling32', '0.2.24')).toEqual({ minRelease: '0.2.25', ok: false });
    expect(catalogReleaseGate('ling32', undefined)).toEqual({ minRelease: '0.2.25', ok: false });
    expect(catalogReleaseGate('ling32', '0.2.25')).toEqual({ minRelease: '0.2.25', ok: true });
    expect(catalogReleaseGate('ling32', 'v0.2.27')?.ok).toBe(true);
    expect(catalogEngineGate('ling32', '0.1.73')).toBeNull();
    expect(modelMinEngineOf({ model_name: 'ling-3.2-air-sq-96', arch: 'ling32' })).toBeNull();
  });

  it('is hidden on Mac, refuses images in download snapshots, maps CLI family, and returns unmeasured performance', () => {
    expect(macCatalogFamilyAllowed('ling32')).toBe(false);
    expect(officialFamilyBlock('ling32', 'macos')).toBe('macFamily');
    expect(filterCatalogForPlatform(MODEL_CATALOG, 'macos').some(entry => entry.family === 'ling32')).toBe(false);
    expect(filterCatalogForPlatform(MODEL_CATALOG, 'windows').some(entry => entry.family === 'ling32')).toBe(true);

    const profile = {
      id: 'p',
      name: 'S',
      managed: true,
      installDir: '/s',
      pythonPath: '/s/.venv/bin/python',
      configPath: '/s/c.json',
      baseUrl: 'http://127.0.0.1:8000',
    } as unknown as ServiceProfile;
    expect(
      snapshotModelDownloadRequest(profile, { model: 'ling32', quant: 'SQ-96', context: 131072, images: false }, {}).quant,
    ).toBe('SQ-96');
    expect(() =>
      snapshotModelDownloadRequest(profile, { model: 'ling32', quant: 'SQ-96', context: 131072, images: true }, {}),
    ).toThrow();

    const cmd = localModelCommand(
      { family: 'ling32', quant: 'SQ-96', readiness: 'ready', origin: 'official', source: 'official' } as unknown as LocalGgufGroup,
      { ggufDirectory: '/models/ling' },
      undefined,
      131072,
      false,
      false,
    );
    expect(cmd).toContain('--family ling-3.2-air');
    expect(cmd).toContain('--model SQ-96');

    expect(
      estimatePerformance('ling32', 'SQ-96', { platform: 'windows', memoryGB: 64, vramGB: 24, gpuVendor: 'nvidia' }),
    ).toEqual({ mode: 'unknown', basis: 'none', extrapolated: false });
    expect(
      estimatePerformance('ling32', 'SQ-96', { platform: 'macos', memoryGB: 128 }),
    ).toEqual({ mode: 'macUnsupported', basis: 'none', extrapolated: false });
  });
});
