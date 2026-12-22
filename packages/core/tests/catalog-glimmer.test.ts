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
  type LocalGgufGroup,
  type ServiceProfile,
} from '../src/index';

const EXPECTED_QUANTS = [
  'GSQ-RCO-IQ2_XS',
  'GSQ-RCO-IQ2_S',
  'GSQ-RCO-IQ3_XXS',
  'GSQ-RCO-IQ3_S',
  'NVFP4',
  'UD-Q4_K_XL',
  'UD-IQ4_XS',
  'UD-Q5_K_XL',
  'UD-Q6_K_XL',
  'Q8_0',
  'BF16',
  'INT4-Q4_K',
];

describe('glimmer catalog', () => {
  it('registers Meta Muse-Glimmer 1.5 30B with all 12 official builds and exact sizes', () => {
    const model = MODEL_CATALOG.find(entry => entry.family === 'glimmer')!;
    expect(model).toBeDefined();
    expect(model.id).toBe('glimmer');
    expect(model.name).toBe('Meta Muse-Glimmer 1.5 30B');
    expect(model.quants).toEqual(EXPECTED_QUANTS);
    expect(model.minRelease).toBe('0.2.38');
    expect(model.minEngine).toBeUndefined();
    expect(model.defaultContext).toBe(131072);
    expect(model.images).toBe(false);
    expect(model.source).toBe(
      'https://github.com/Niko1221/Strata/blob/v0.2.38/terminal/strata_control/glimmer_family.py',
    );

    const expectedSizes: Record<string, number> = {
      'GSQ-RCO-IQ2_XS': 12.63,
      'GSQ-RCO-IQ2_S': 13.45,
      'GSQ-RCO-IQ3_XXS': 14.27,
      'GSQ-RCO-IQ3_S': 15.09,
      NVFP4: 18.0,
      'UD-Q4_K_XL': 17.33,
      'UD-IQ4_XS': 17.32,
      'UD-Q5_K_XL': 23.42,
      'UD-Q6_K_XL': 27.89,
      Q8_0: 31.26,
      BF16: 57.37,
      'INT4-Q4_K': 17.33,
    };

    for (const quant of EXPECTED_QUANTS) {
      expect(model.quantInfo[quant]).toMatchObject({
        downloadGB: expectedSizes[quant],
        ramGB: 16,
      });
      expect(model.quantInfo[quant]?.qualityNote?.zh).toBeTruthy();
      expect(model.quantInfo[quant]?.qualityNote?.en).toBeTruthy();
      expect(isCatalogCombination('glimmer', quant)).toBe(true);
      expect(setupSupports('glimmer', quant)).toBe(true);
    }
    expect(model.quantInfo.NVFP4?.nvidiaOnly).toBe(true);
    expect(SETUP_FAMILY_QUANTS.glimmer).toEqual(EXPECTED_QUANTS);
    expect(isCatalogCombination('glimmer', 'Ultra')).toBe(false);
    expect(setupSupports('glimmer', 'Ultra')).toBe(false);
    expect(EXPERIMENTAL_CATALOG_FAMILIES).not.toContain('glimmer');
    expect(isExperimentalCatalogFamily('glimmer')).toBe(false);
  });

  it('closes the release gate at 0.2.37 and opens it at 0.2.38+', () => {
    expect(catalogReleaseGate('glimmer', '0.2.37')).toEqual({ minRelease: '0.2.38', ok: false });
    expect(catalogReleaseGate('glimmer', undefined)).toEqual({ minRelease: '0.2.38', ok: false });
    expect(catalogReleaseGate('glimmer', '0.2.38')).toEqual({ minRelease: '0.2.38', ok: true });
    expect(catalogReleaseGate('glimmer', 'v0.2.39')?.ok).toBe(true);
    expect(catalogEngineGate('glimmer', '0.1.73')).toBeNull();
    expect(modelMinEngineOf({ model_name: 'glimmer-gsq-rco-iq3_s', arch: 'muse-glimmer' })).toBeNull();
    expect(modelMinEngineOf({ model_name: 'Muse-Glimmer-1.5-30B-Q8_0.gguf' })).toBeNull();
  });

  it('is hidden on Mac, refuses images in download snapshots, maps CLI family, and returns unmeasured performance', () => {
    expect(macCatalogFamilyAllowed('glimmer')).toBe(false);
    expect(officialFamilyBlock('glimmer', 'macos')).toBe('macFamily');
    expect(filterCatalogForPlatform(MODEL_CATALOG, 'macos').some(entry => entry.family === 'glimmer')).toBe(false);
    expect(filterCatalogForPlatform(MODEL_CATALOG, 'windows').some(entry => entry.family === 'glimmer')).toBe(true);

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
      snapshotModelDownloadRequest(profile, { model: 'glimmer', quant: 'GSQ-RCO-IQ3_S', context: 131072, images: false }, {}).quant,
    ).toBe('GSQ-RCO-IQ3_S');
    expect(() =>
      snapshotModelDownloadRequest(profile, { model: 'glimmer', quant: 'GSQ-RCO-IQ3_S', context: 131072, images: true }, {}),
    ).toThrow();

    const cmd = localModelCommand(
      { family: 'glimmer', quant: 'INT4-Q4_K', readiness: 'ready', origin: 'official', source: 'official' } as unknown as LocalGgufGroup,
      { ggufDirectory: '/models/glimmer' },
      undefined,
      131072,
      false,
      false,
    );
    expect(cmd).toContain('--family glimmer');
    expect(cmd).toContain('--model INT4-Q4_K');

    expect(
      estimatePerformance('glimmer', 'GSQ-RCO-IQ3_S', { platform: 'windows', memoryGB: 64, vramGB: 24, gpuVendor: 'nvidia' }),
    ).toEqual({ mode: 'unknown', basis: 'none', extrapolated: false });
    expect(
      estimatePerformance('glimmer', 'GSQ-RCO-IQ3_S', { platform: 'macos', memoryGB: 128 }),
    ).toEqual({ mode: 'macUnsupported', basis: 'none', extrapolated: false });
  });
});
