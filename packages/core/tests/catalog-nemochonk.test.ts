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

describe('nemochonk catalog', () => {
  it('lists NemoChonk-Nano-95B-A7B Ultra and Compact with Strata 0.2.35 release gate and no minEngine floor', () => {
    const model = MODEL_CATALOG.find(entry => entry.family === 'nemochonk')!;
    expect(model).toBeDefined();
    expect(model.id).toBe('nemochonk');
    expect(model.name).toBe('NemoChonk-Nano-95B-A7B');
    expect(model.quants).toEqual(['Ultra', 'Compact']);
    expect(model.minRelease).toBe('0.2.35');
    expect(model.minEngine).toBeUndefined();
    expect(model.defaultContext).toBe(131072);
    expect(model.images).toBe(false);
    expect(model.snapshotDate).toBe('2026-12-21');
    expect(model.source).toBe(
      'https://github.com/Niko1221/Strata/blob/v0.2.36/terminal/strata_control/nemochonk_family.py',
    );

    // Ultra: (50,699,124,736 + 55,707,923) / 1e9 = 50.754832659 -> 50.75; ramGB = 16 from nemochonk_fit.MIN_RAM_GIB.
    expect(model.quantInfo.Ultra).toMatchObject({
      downloadGB: 50.75,
      ramGB: 16,
    });
    expect(model.quantInfo.Ultra?.experimental).toBeUndefined();
    expect(model.quantInfo.Ultra?.extraDiskGB).toBeUndefined();
    expect(model.quantInfo.Ultra?.qualityNote?.zh).toBeTruthy();
    expect(model.quantInfo.Ultra?.qualityNote?.en).toBeTruthy();

    // Compact: (38,153,666,560 + 55,707,923) / 1e9 = 38.209374483 -> 38.21; ramGB = 16 from nemochonk_fit.MIN_RAM_GIB.
    expect(model.quantInfo.Compact).toMatchObject({
      downloadGB: 38.21,
      ramGB: 16,
    });
    expect(model.quantInfo.Compact?.experimental).toBeUndefined();
    expect(model.quantInfo.Compact?.extraDiskGB).toBeUndefined();
    expect(model.quantInfo.Compact?.qualityNote?.zh).toBeTruthy();
    expect(model.quantInfo.Compact?.qualityNote?.en).toBeTruthy();

    expect(SETUP_FAMILY_QUANTS.nemochonk).toEqual(['Ultra', 'Compact']);
    expect(isCatalogCombination('nemochonk', 'Ultra')).toBe(true);
    expect(isCatalogCombination('nemochonk', 'Compact')).toBe(true);
    expect(setupSupports('nemochonk', 'Ultra')).toBe(true);
    expect(setupSupports('nemochonk', 'Compact')).toBe(true);
    expect(isCatalogCombination('nemochonk', 'SQ-96')).toBe(false);
    expect(setupSupports('nemochonk', 'SQ-96')).toBe(false);

    expect(EXPERIMENTAL_CATALOG_FAMILIES).not.toContain('nemochonk');
    expect(isExperimentalCatalogFamily('nemochonk')).toBe(false);
  });

  it('closes the release gate at 0.2.34 and opens it at 0.2.35+', () => {
    expect(catalogReleaseGate('nemochonk', '0.2.34')).toEqual({ minRelease: '0.2.35', ok: false });
    expect(catalogReleaseGate('nemochonk', undefined)).toEqual({ minRelease: '0.2.35', ok: false });
    expect(catalogReleaseGate('nemochonk', '0.2.35')).toEqual({ minRelease: '0.2.35', ok: true });
    expect(catalogReleaseGate('nemochonk', 'v0.2.36')?.ok).toBe(true);
    expect(catalogEngineGate('nemochonk', '0.1.73')).toBeNull();
    expect(modelMinEngineOf({ model_name: 'nemochonk-ultra', arch: 'nemochonk' })).toBeNull();
    expect(modelMinEngineOf({ model_name: 'nemochonk-compact', arch: 'nemochonk' })).toBeNull();
  });

  it('is hidden on Mac, refuses images in download snapshots, maps CLI family, and returns unmeasured performance', () => {
    expect(macCatalogFamilyAllowed('nemochonk')).toBe(false);
    expect(officialFamilyBlock('nemochonk', 'macos')).toBe('macFamily');
    expect(filterCatalogForPlatform(MODEL_CATALOG, 'macos').some(entry => entry.family === 'nemochonk')).toBe(false);
    expect(filterCatalogForPlatform(MODEL_CATALOG, 'windows').some(entry => entry.family === 'nemochonk')).toBe(true);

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
      snapshotModelDownloadRequest(profile, { model: 'nemochonk', quant: 'Ultra', context: 131072, images: false }, {}).quant,
    ).toBe('Ultra');
    expect(
      snapshotModelDownloadRequest(profile, { model: 'nemochonk', quant: 'Compact', context: 131072, images: false }, {}).quant,
    ).toBe('Compact');
    expect(() =>
      snapshotModelDownloadRequest(profile, { model: 'nemochonk', quant: 'Ultra', context: 131072, images: true }, {}),
    ).toThrow();

    const cmd = localModelCommand(
      { family: 'nemochonk', quant: 'Ultra', readiness: 'ready', origin: 'official', source: 'official' } as unknown as LocalGgufGroup,
      { ggufDirectory: '/models/nemochonk' },
      undefined,
      131072,
      false,
      false,
    );
    expect(cmd).toContain('--family nemochonk');
    expect(cmd).toContain('--model Ultra');

    expect(
      estimatePerformance('nemochonk', 'Ultra', { platform: 'windows', memoryGB: 64, vramGB: 24, gpuVendor: 'nvidia' }),
    ).toEqual({ mode: 'unknown', basis: 'none', extrapolated: false });
    expect(
      estimatePerformance('nemochonk', 'Compact', { platform: 'macos', memoryGB: 128 }),
    ).toEqual({ mode: 'macUnsupported', basis: 'none', extrapolated: false });
  });
});
