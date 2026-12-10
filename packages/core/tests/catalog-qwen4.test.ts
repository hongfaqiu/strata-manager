import { describe, expect, it } from 'vitest';
import {
  MODEL_CATALOG,
  catalogEngineGate,
  catalogQuantBackendGate,
  catalogQuantsForRelease,
  catalogReleaseGate,
  catalogShapeEngineGate,
  filterCatalogForPlatform,
  isCatalogCombination,
  macCatalogFamilyAllowed,
  officialFamilyBlock,
  quantBackendPossible,
  setupSupports,
  snapshotModelDownloadRequest,
} from '../src';
import type { ServiceProfile } from '../src';

describe('qwen4 catalog', () => {
  it('lists the nine Qwen4-35B-A3B builds with Strata 0.2.26/0.2.29 release gates and 0.1.74/0.1.76 engine floors', () => {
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
      'GSQ-RCO-IQ2_S',
      'GSQ-RCO-IQ3_XXS',
      'GSQ-RCO-IQ3_S',
    ]);
    expect(model.minRelease).toBe('0.2.26');
    expect(model.minEngine).toBe('0.1.74');
    expect(model.shapeEngine).toEqual({ shape: 'q4_lite', label: 'strata-q4-lite' });
    expect(model.images).toBe(false);

    // .strata builds: model + PLE Q4 (11.52 GB) + MTP (0.375 GB) + Vision (0.893 GB)
    expect(model.quantInfo.Compact).toMatchObject({ downloadGB: 24.28, ramGB: 24, experimental: true, minEngine: '0.1.74' });
    expect(model.quantInfo.Balanced).toMatchObject({ downloadGB: 35.42, ramGB: 35, experimental: true, minEngine: '0.1.74' });
    expect(model.quantInfo.Ultra).toMatchObject({ downloadGB: 40.87, ramGB: 40, experimental: true, minEngine: '0.1.74' });

    // Unsloth GGUF builds: shard1 + shard2 PLE IQ4_NL (11.52 GB) + mmproj (0.90 GB), plus extraDiskGB
    expect(model.quantInfo['UD-Q4_K_XL']).toMatchObject({ downloadGB: 37.14, ramGB: 37, extraDiskGB: 27.0, experimental: true });
    expect(model.quantInfo['UD-IQ4_XS']).toMatchObject({ downloadGB: 32.94, ramGB: 33, extraDiskGB: 23.0, experimental: true });
    expect(model.quantInfo['UD-IQ3_XXS']).toMatchObject({ downloadGB: 29.64, ramGB: 29, extraDiskGB: 19.5, experimental: true });

    // ISTA-DASLab GSQ-RCO GGUF builds (Strata 0.2.29 / engine 0.1.76, NVIDIA + AMD only):
    // shard1 + shared PLE Q8_0 shard2 (21_760_487_616 B) + mmproj-BF16.gguf (902_822_144 B)
    expect(model.quantInfo['GSQ-RCO-IQ2_S']).toMatchObject({
      downloadGB: 36.05,
      ramGB: 36,
      extraDiskGB: 15.5,
      experimental: true,
      minEngine: '0.1.76',
      minRelease: '0.2.29',
      backends: ['nvidia', 'amd'],
    });
    expect(model.quantInfo['GSQ-RCO-IQ3_XXS']).toMatchObject({
      downloadGB: 38.2,
      ramGB: 38,
      extraDiskGB: 17.5,
      experimental: true,
      minEngine: '0.1.76',
      minRelease: '0.2.29',
      backends: ['nvidia', 'amd'],
    });
    expect(model.quantInfo['GSQ-RCO-IQ3_S']).toMatchObject({
      downloadGB: 39.28,
      ramGB: 39,
      extraDiskGB: 19.5,
      experimental: true,
      minEngine: '0.1.76',
      minRelease: '0.2.29',
      backends: ['nvidia', 'amd'],
    });

    for (const quant of model.quants) {
      expect(isCatalogCombination('qwen4', quant)).toBe(true);
      expect(setupSupports('qwen4', quant)).toBe(true);
      expect(model.quantInfo[quant]?.qualityNote?.zh).toBeTruthy();
      expect(model.quantInfo[quant]?.qualityNote?.en).toBeTruthy();
      expect(model.quantInfo[quant]?.qualityNote?.en).not.toMatch(/[\u4e00-\u9fff]/);
    }
    for (const quant of ['GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S'] as const) {
      const note = model.quantInfo[quant]!.qualityNote!;
      expect(note.zh).not.toMatch(/最快|最好|推荐|更快|更高质量/);
      expect(note.en).not.toMatch(/\bfastest\b|\bbest\b|\brecommended\b|\bfaster\b|\bhigher quality\b/i);
    }
    expect(model.quantInfo['GSQ-RCO-IQ3_S']?.qualityNote?.zh).toContain('上游估算');
    expect(model.quantInfo['GSQ-RCO-IQ3_S']?.qualityNote?.en).toContain('upstream estimate');

    // Bare IQ3_S (without GSQ-RCO- prefix) is NOT a Qwen4 quant.
    expect(isCatalogCombination('qwen4', 'IQ3_S')).toBe(false);
    expect(setupSupports('qwen4', 'IQ3_S')).toBe(false);
  });

  it('pins GSQ-RCO upstream v0.2.29 file sizes, sha256 digests, revision, and GB formulas', () => {
    const model = MODEL_CATALOG.find(entry => entry.family === 'qwen4')!;
    const upstreamPin = {
      repo: 'ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF',
      revision: '57c1c9fe6aeb68330d48cbe970f17e514896ba88',
      shard2: {
        name: 'Qwen4-35B-A3B-UD-Q6_K_XL-00002-of-00002.gguf',
        bytes: 21_760_487_616,
        sha256: '537fac733dd303202d4d13e517fd27eb0726b4e6452a45ae6540fa5db067ba0e',
      },
      mmproj: {
        name: 'mmproj-BF16.gguf',
        bytes: 902_822_144,
        sha256: 'db3ccef727493272bd338ca87a3e186caaf5fe442118de1c561f7e07ac15a70e',
      },
      quants: [
        {
          quant: 'GSQ-RCO-IQ2_S',
          file: 'Qwen4-35B-A3B-GSQ-RCO-IQ2_S-00001-of-00002.gguf',
          bytes: 13_386_391_840,
          sha256: 'd7d93422aa6c6dc9b98aec2e641f4d623c01345e51a7252056694c794e09af11',
          extraDiskGB: 15.5,
        },
        {
          quant: 'GSQ-RCO-IQ3_XXS',
          file: 'Qwen4-35B-A3B-GSQ-RCO-IQ3_XXS-00001-of-00002.gguf',
          bytes: 15_537_914_144,
          sha256: '6c9edd5ee7913f23bb57160408b0f9c7acf9d92354b84dcaba7bdbc0a0e5b033',
          extraDiskGB: 17.5,
        },
        {
          quant: 'GSQ-RCO-IQ3_S',
          file: 'Qwen4-35B-A3B-GSQ-RCO-IQ3_S-00001-of-00002.gguf',
          bytes: 16_613_949_728,
          sha256: '4177fa7433d4f4d98a079d2520ae85316151ed883b2a2f2fd1ab05d18c2d73c6',
          extraDiskGB: 19.5,
        },
      ],
    } as const;

    expect(upstreamPin.revision).toMatch(/^[0-9a-f]{40}$/);
    expect(upstreamPin.shard2.sha256).toMatch(/^[0-9a-f]{64}$/);
    expect(upstreamPin.mmproj.sha256).toMatch(/^[0-9a-f]{64}$/);
    for (const row of upstreamPin.quants) {
      expect(row.sha256).toMatch(/^[0-9a-f]{64}$/);
      expect(row.file).toBe(`Qwen4-35B-A3B-${row.quant}-00001-of-00002.gguf`);
      const expectedDownloadGB = Number(((row.bytes + upstreamPin.shard2.bytes + upstreamPin.mmproj.bytes) / 1e9).toFixed(2));
      const expectedRamGB = Math.ceil((row.bytes + upstreamPin.shard2.bytes) / 1e9);
      const info = model.quantInfo[row.quant]!;
      expect(info.downloadGB).toBe(expectedDownloadGB);
      expect(info.ramGB).toBe(expectedRamGB);
      expect(info.extraDiskGB).toBe(row.extraDiskGB);
    }
  });

  it('closes the release gate at 0.2.25 and opens it at 0.2.26+', () => {
    expect(catalogReleaseGate('qwen4', '0.2.25')).toEqual({ minRelease: '0.2.26', ok: false });
    expect(catalogReleaseGate('qwen4', undefined)).toEqual({ minRelease: '0.2.26', ok: false });
    expect(catalogReleaseGate('qwen4', '0.2.26')).toEqual({ minRelease: '0.2.26', ok: true });
    expect(catalogReleaseGate('qwen4', 'v0.2.27')?.ok).toBe(true);
    expect(catalogEngineGate('qwen4', '0.1.73')?.ok).toBe(false);
    expect(catalogEngineGate('qwen4', '0.1.74')?.ok).toBe(true);
  });

  it('evaluates catalogShapeEngineGate for missing, too-old, and satisfied versions', () => {
    // Missing shape engine (undefined, null, empty/whitespace)
    expect(catalogShapeEngineGate('qwen4', 'Compact', undefined)).toEqual({
      shape: 'q4_lite',
      label: 'strata-q4-lite',
      minEngine: '0.1.74',
      ok: false,
      reason: 'missing',
    });
    expect(catalogShapeEngineGate('qwen4', 'UD-Q4_K_XL', null)).toEqual({
      shape: 'q4_lite',
      label: 'strata-q4-lite',
      minEngine: '0.1.74',
      ok: false,
      reason: 'missing',
    });
    expect(catalogShapeEngineGate('qwen4', 'Compact', '   ')).toEqual({
      shape: 'q4_lite',
      label: 'strata-q4-lite',
      minEngine: '0.1.74',
      ok: false,
      reason: 'missing',
    });

    // Installed but too old
    expect(catalogShapeEngineGate('qwen4', 'Compact', '0.1.73')).toEqual({
      shape: 'q4_lite',
      label: 'strata-q4-lite',
      minEngine: '0.1.74',
      currentVersion: '0.1.73',
      ok: false,
      reason: 'too-old',
    });
    expect(catalogShapeEngineGate('qwen4', 'UD-IQ4_XS', '0.1.73.9')).toEqual({
      shape: 'q4_lite',
      label: 'strata-q4-lite',
      minEngine: '0.1.74',
      currentVersion: '0.1.73.9',
      ok: false,
      reason: 'too-old',
    });

    // Installed and satisfies 0.1.74+ (including 4-part version like 0.1.75.1)
    expect(catalogShapeEngineGate('qwen4', 'Compact', '0.1.74')).toEqual({
      shape: 'q4_lite',
      label: 'strata-q4-lite',
      minEngine: '0.1.74',
      currentVersion: '0.1.74',
      ok: true,
    });
    expect(catalogShapeEngineGate('qwen4', 'Compact', '0.1.75.1')).toEqual({
      shape: 'q4_lite',
      label: 'strata-q4-lite',
      minEngine: '0.1.74',
      currentVersion: '0.1.75.1',
      ok: true,
    });
    expect(catalogShapeEngineGate('qwen4', 'UD-Q4_K_XL', 'v0.1.75.1')).toEqual({
      shape: 'q4_lite',
      label: 'strata-q4-lite',
      minEngine: '0.1.74',
      currentVersion: 'v0.1.75.1',
      ok: true,
    });

    // GSQ-RCO builds require strata-q4-lite >= 0.1.76 (missing / too-old / ok)
    for (const quant of ['GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S'] as const) {
      expect(catalogShapeEngineGate('qwen4', quant, undefined)).toEqual({
        shape: 'q4_lite',
        label: 'strata-q4-lite',
        minEngine: '0.1.76',
        ok: false,
        reason: 'missing',
      });
      expect(catalogShapeEngineGate('qwen4', quant, '0.1.75.1')).toEqual({
        shape: 'q4_lite',
        label: 'strata-q4-lite',
        minEngine: '0.1.76',
        currentVersion: '0.1.75.1',
        ok: false,
        reason: 'too-old',
      });
      expect(catalogShapeEngineGate('qwen4', quant, '0.1.76')).toEqual({
        shape: 'q4_lite',
        label: 'strata-q4-lite',
        minEngine: '0.1.76',
        currentVersion: '0.1.76',
        ok: true,
      });
      expect(catalogShapeEngineGate('qwen4', quant, 'v0.1.77')).toEqual({
        shape: 'q4_lite',
        label: 'strata-q4-lite',
        minEngine: '0.1.76',
        currentVersion: 'v0.1.77',
        ok: true,
      });
    }

    // Non-shape families (including ling32 without minEngine) return null
    expect(catalogShapeEngineGate('qwen', 'IQ3_S', '0.1.73')).toBeNull();
    expect(catalogShapeEngineGate('unsloth', 'UD-IQ1_M', '0.1.56')).toBeNull();
    expect(catalogShapeEngineGate('deepseek41', 'IST-DAS-2.00bpw', '0.1.73')).toBeNull();
    expect(catalogShapeEngineGate('nvfp4', 'NVFP4', '0.1.44')).toBeNull();
    expect(catalogShapeEngineGate('ling32', 'SQ-96', '0.1.73')).toBeNull();
  });

  it('hides GSQ-RCO builds before Strata 0.2.29 and exposes them at 0.2.29+', () => {
    const model = MODEL_CATALOG.find(entry => entry.family === 'qwen4')!;
    const gsqQuants = ['GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S'];

    const on0228 = catalogQuantsForRelease(model, '0.2.28', true);
    for (const quant of gsqQuants) expect(on0228.quants).not.toContain(quant);
    expect(on0228.quants).toEqual(['Compact', 'Balanced', 'Ultra', 'UD-Q4_K_XL', 'UD-IQ4_XS', 'UD-IQ3_XXS']);

    const onUnknown = catalogQuantsForRelease(model, undefined, true);
    for (const quant of gsqQuants) expect(onUnknown.quants).not.toContain(quant);

    const on0229 = catalogQuantsForRelease(model, '0.2.29', true);
    for (const quant of gsqQuants) expect(on0229.quants).toContain(quant);
    expect(on0229.quants).toHaveLength(9);

    const onNoRuntime = catalogQuantsForRelease(model, undefined, false);
    expect(onNoRuntime.quants).toHaveLength(9);
  });

  it('filters GSQ-RCO builds to NVIDIA / AMD GPUs while allowing unknown and mixed setups', () => {
    const gsqQuants = ['GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S'] as const;
    for (const quant of gsqQuants) {
      // NVIDIA allowed
      expect(catalogQuantBackendGate('qwen4', quant, ['NVIDIA GeForce RTX 5090, 581.15, 32607 MiB'])).toEqual({
        backends: ['nvidia', 'amd'],
        ok: true,
      });
      // AMD allowed
      expect(catalogQuantBackendGate('qwen4', quant, ['AMD Radeon AI PRO R9700'])).toEqual({
        backends: ['nvidia', 'amd'],
        ok: true,
      });
      expect(catalogQuantBackendGate('qwen4', quant, ['Radeon RX 9070 XT'])).toEqual({
        backends: ['nvidia', 'amd'],
        ok: true,
      });
      // Intel-only blocked
      expect(catalogQuantBackendGate('qwen4', quant, ['Intel(R) Arc(TM) A770'])).toEqual({
        backends: ['nvidia', 'amd'],
        ok: false,
      });
      expect(catalogQuantBackendGate('qwen4', quant, ['Intel(R) UHD Graphics 770'])).toEqual({
        backends: ['nvidia', 'amd'],
        ok: false,
      });
      // Unknown / empty GPU lines allowed
      expect(catalogQuantBackendGate('qwen4', quant, undefined)).toEqual({ backends: ['nvidia', 'amd'], ok: true });
      expect(catalogQuantBackendGate('qwen4', quant, [])).toEqual({ backends: ['nvidia', 'amd'], ok: true });
      expect(catalogQuantBackendGate('qwen4', quant, ['   '])).toEqual({ backends: ['nvidia', 'amd'], ok: true });
      // Mixed Intel + NVIDIA or Intel + AMD allowed
      expect(catalogQuantBackendGate('qwen4', quant, ['Intel(R) UHD Graphics 770', 'NVIDIA GeForce RTX 4090'])).toEqual({
        backends: ['nvidia', 'amd'],
        ok: true,
      });
      expect(catalogQuantBackendGate('qwen4', quant, ['Intel(R) Arc(TM) Graphics', 'AMD Radeon RX 7900 XTX'])).toEqual({
        backends: ['nvidia', 'amd'],
        ok: true,
      });
    }

    // Existing six Qwen4 builds have no per-quant backend gate
    for (const quant of ['Compact', 'Balanced', 'Ultra', 'UD-Q4_K_XL', 'UD-IQ4_XS', 'UD-IQ3_XXS']) {
      expect(catalogQuantBackendGate('qwen4', quant, ['Intel(R) Arc(TM) A770'])).toBeNull();
    }
    expect(quantBackendPossible(undefined, ['Intel(R) Arc(TM) A770'])).toBe(true);
    // officialFamilyBlock stays untouched for qwen4 on PC and Mac
    expect(officialFamilyBlock('qwen4', 'windows', ['Intel(R) Arc(TM) A770'])).toBeUndefined();
    expect(officialFamilyBlock('qwen4', 'macos')).toBe('macFamily');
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
    expect(snapshotModelDownloadRequest(profile, { model: 'qwen4', quant: 'GSQ-RCO-IQ2_S', context: 32768, images: false }, {}, '0.2.29').quant).toBe('GSQ-RCO-IQ2_S');
    expect(() => snapshotModelDownloadRequest(profile, { model: 'qwen4', quant: 'Compact', context: 32768, images: true }, {})).toThrow();
    expect(() => snapshotModelDownloadRequest(profile, { model: 'qwen4', quant: 'GSQ-RCO-IQ3_S', context: 32768, images: true }, {}, '0.2.29')).toThrow();
  });
});
