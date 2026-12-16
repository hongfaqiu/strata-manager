import { describe, expect, it } from 'vitest';
import {
  BUILTIN_COMMUNITY_MODELS, MAC_SETUP_QUANTS, SUPPORTED_QUANTS, communityAvailability, communityFromTree, communityModelName,
  communityDiskEstimate, communityQuantAvailability, communitySetupRequest, inferFamily, platformQuants, isKnownRepo, mergeCommunityModels, officialFamilyBlock, quantOfStem, setupSupports,
} from '../src/community-catalog';
import { snapshotCommunityDownloadRequest } from '../src/model-download';
import type { HfTreeEntry } from '../src/community-catalog';

const sha = (n: number) => n.toString(16).padStart(64, '0');
const REV = 'a'.repeat(40);
const GB = 1_000_000_000;

describe('built-in community entries', () => {
  it('pins a 40-hex revision and hashes every shard of every quant', () => {
    for (const model of BUILTIN_COMMUNITY_MODELS) {
      expect(model.revision).toMatch(/^[0-9a-f]{40}$/);
      expect(model.risks.length).toBeGreaterThan(0);
      for (const quant of model.quants) {
        expect(SUPPORTED_QUANTS as readonly string[]).toContain(quant);
        if (model.kind === 'orca') continue;
        expect(setupSupports(model.family, quant)).toBe(true);
        const files = model.quantInfo[quant]!.files;
        expect(files.length).toBeGreaterThan(0);
        for (const file of files) { expect(file.sha256).toMatch(/^[0-9a-f]{64}$/); expect(file.size).toBeGreaterThan(0); }
      }
    }
  });
  it('lists SC117 with all four GSQ-RCO quants and the documented risks', () => {
    const sc117 = BUILTIN_COMMUNITY_MODELS.find(model => model.id === 'sc117-abliterated')!;
    expect(sc117.quants).toEqual(['Q2_0', 'IQ2_XS', 'IQ3_XXS', 'IQ3_S']);
    expect(sc117.risks).toEqual(expect.arrayContaining(['mtpNotAbliterated', 'agentPersistence']));
    expect(sc117.quantInfo.Q2_0!.files.map(file => file.path)).toEqual([
      'Q2_0/Qwen3.8-Flash-Next-GSQ-RCO-abliterated-Q2_0-00001-of-00002.gguf',
      'Q2_0/Qwen3.8-Flash-Next-GSQ-RCO-abliterated-Q2_0-00002-of-00002.gguf',
    ]);
  });
  it('blocks OrcaRouter and the control vector on Mac with a reason, but not on Windows', () => {
    const orca = BUILTIN_COMMUNITY_MODELS.find(model => model.kind === 'orca')!;
    const alesha = BUILTIN_COMMUNITY_MODELS.find(model => model.kind === 'control-vector')!;
    expect(communityAvailability(orca, 'macos')).toMatchObject({ downloadable: false, reason: 'macGemv' });
    expect(communityAvailability(alesha, 'macos')).toMatchObject({ downloadable: false, reason: 'macControlVector' });
    expect(communityAvailability(orca, 'windows')).toMatchObject({ downloadable: false, reason: 'orcaImport' });
    expect(communityAvailability(alesha, 'windows').downloadable).toBe(true);
    expect(() => communitySetupRequest(orca, 'IQ3_XXS')).toThrow(/ORCA/);
  });
  it('limits Mac quants to what the Mac installer accepts', () => {
    const sc117 = BUILTIN_COMMUNITY_MODELS.find(model => model.id === 'sc117-abliterated')!;
    expect(communityQuantAvailability(sc117, 'IQ2_XS', 'macos')).toMatchObject({ downloadable: false, reason: 'macQuant' });
    expect(communityQuantAvailability(sc117, 'Q2_0', 'macos').downloadable).toBe(true);
    expect(communityQuantAvailability(sc117, 'IQ2_XS', 'windows').downloadable).toBe(true);
    expect(MAC_SETUP_QUANTS).not.toContain('IQ2_XS');
    // setup.py mac_control_setup takes only --family qwen: discovered Unsloth builds are listed but not installable on a Mac.
    const unsloth = { ...sc117, family: 'unsloth', quants: ['UD-Q4_K_XL'] };
    expect(communityQuantAvailability(unsloth, 'UD-Q4_K_XL', 'macos')).toMatchObject({ downloadable: false, reason: 'macQuant' });
    expect(platformQuants(['Q2_0', 'IQ2_XS', 'UD-IQ4_XS', 'UD-Q4_K_XL', 'Q8_0'], 'macos')).toEqual(['Q2_0', 'UD-Q4_K_XL']);
    expect(platformQuants(['Q2_0', 'IQ2_XS'], 'windows')).toEqual(['Q2_0', 'IQ2_XS']);
  });
  it('builds a setup request without a projector (setup uses the official one) and names the config', () => {
    const sc117 = BUILTIN_COMMUNITY_MODELS.find(model => model.id === 'sc117-abliterated')!;
    const request = communitySetupRequest(sc117, 'IQ3_S');
    expect(request).toMatchObject({ slug: sc117.slug, family: 'qwen', quant: 'IQ3_S', revision: sc117.revision });
    expect(request).not.toHaveProperty('mmproj');
    expect(communityModelName(sc117.slug, 'IQ3_S')).toBe(`community-${sc117.slug}-iq3_s`);
  });
  it('greys official Swift / Coder / Qwen3.6 out on Mac only', () => {
    for (const family of ['swift', 'coder', 'qwen36']) expect(officialFamilyBlock(family, 'macos')).toBe('macFamily');
    expect(officialFamilyBlock('qwen', 'macos')).toBeUndefined();
    // setup.py mac_control_setup takes only --family qwen (MAC.md: Unsloth needs the ./setup.sh repack).
    expect(officialFamilyBlock('unsloth', 'macos')).toBe('macInstaller');
    expect(officialFamilyBlock('unsloth', 'windows')).toBeUndefined();
    expect(officialFamilyBlock('swift', 'windows')).toBeUndefined();
  });
});

describe('community disk estimate', () => {
  it('counts official-identical shards as reusable and keeps the separate pack and MTP', () => {
    const alesha = BUILTIN_COMMUNITY_MODELS.find(model => model.id === 'alesha-pro-cvec')!;
    const sc117 = BUILTIN_COMMUNITY_MODELS.find(model => model.id === 'sc117-abliterated')!;
    const a = communityDiskEstimate(alesha, 'IQ3_XXS');
    expect(a.filesGB).toBeCloseTo(75.8, 0);
    expect(a.officialGB).toBeCloseTo(75.8, 0);          // both shards are ISTA's own bytes
    expect(a).toMatchObject({ packGB: 2, mtpGB: 8, bestGB: 2 });
    expect(a.worstGB).toBe(86);
    const s = communityDiskEstimate(sc117, 'Q2_0');
    expect(s.officialGB).toBeCloseTo(28.8, 1);           // only the shared n-gram shard 2
    expect(s.packGB).toBe(40);
    expect(s.bestGB).toBeLessThan(s.worstGB);
  });
});

describe('discovery parsing', () => {
  it('reads quants and families like setup.py / local_model.rs', () => {
    expect(quantOfStem('Qwen3.8-Flash-Next-GSQ-RCO-abliterated-IQ3_XXS')).toBe('IQ3_XXS');
    expect(quantOfStem('Qwen3.8-Flash-Next-UD-Q4_K_XL')).toBe('UD-Q4_K_XL');
    expect(quantOfStem('README')).toBeUndefined();
    expect(inferFamily('Qwen3.8-Flash-Next-GSQ-RCO-abliterated-Q2_0', 'Q2_0')).toBe('qwen');
    expect(inferFamily('Qwen3.8-Flash-Next-Swift-GSQ-RCO-IQ3_S', 'IQ3_S')).toBe('swift');
    expect(inferFamily('Qwen3.8-Flash-Next-UD-Q5_K_XL', 'UD-Q5_K_XL')).toBe('unsloth');
    expect(inferFamily('Qwen3.8-Flash-Next-abliterated-Q2_0', 'Q2_0')).toBeUndefined();   // not GSQ-RCO
    expect(inferFamily('Llama-GSQ-RCO-Q2_0', 'Q2_0')).toBeUndefined();
  });

  const shard = (dir: string, stem: string, i: number, n: number, size: number, oid = sha(i + n * 10)): HfTreeEntry =>
    ({ path: `${dir}/${stem}-0000${i}-of-0000${n}.gguf`, size, lfs: { oid, size } });

  it('returns one entry per family with complete hashed sets, judging size per set (Unsloth headers are tiny)', () => {
    const tree: HfTreeEntry[] = [
      shard('Q2_0', 'Qwen3.8-Flash-Next-GSQ-RCO-abliterated-Q2_0', 1, 2, 17 * GB),
      shard('Q2_0', 'Qwen3.8-Flash-Next-GSQ-RCO-abliterated-Q2_0', 2, 2, 28 * GB),
      shard('IQ3_S', 'Qwen3.8-Flash-Next-GSQ-RCO-abliterated-IQ3_S', 1, 2, 30 * GB),   // shard 2 missing
      shard('unsloth-UD-Q4_K_XL', 'Qwen3.8-Flash-Next-UD-Q4_K_XL', 1, 3, 10_900_000),
      shard('unsloth-UD-Q4_K_XL', 'Qwen3.8-Flash-Next-UD-Q4_K_XL', 2, 3, 49 * GB),
      shard('unsloth-UD-Q4_K_XL', 'Qwen3.8-Flash-Next-UD-Q4_K_XL', 3, 3, 40 * GB),
      { path: 'mmproj-Qwen3.8-Flash-Next-BF16.gguf', size: 900_000_000, lfs: { oid: sha(9), size: 900_000_000 } },
      { path: 'README.md', size: 10 },
    ];
    const entries = communityFromTree({ id: 'someone/Flash-Next-abliterated-GGUF', sha: REV, downloads: 5 }, tree);
    expect(entries.map(entry => [entry.family, entry.quants])).toEqual([['qwen', ['Q2_0']], ['unsloth', ['UD-Q4_K_XL']]]);
    expect(entries[0]).toMatchObject({ id: 'hf:someone/Flash-Next-abliterated-GGUF@qwen', name: 'someone · Flash-Next-abliterated', source: 'discovered', images: true, revision: REV });
    expect(entries[0]!.risks).toEqual(expect.arrayContaining(['unverified', 'noGuardrails']));
    expect(entries[1]!.slug.endsWith('-unsloth')).toBe(true);
    expect(entries[1]!.quantInfo['UD-Q4_K_XL']!.files).toHaveLength(3);
  });
  it('skips pruned repos, unhashed files, unpinned revisions and unsupported quants', () => {
    const good = [shard('Q2_0', 'Qwen3.8-Flash-Next-GSQ-RCO-Q2_0', 1, 1, 40 * GB)];
    expect(communityFromTree({ id: 'x/Flash-Next-REAP-288-GGUF', sha: REV }, good)).toEqual([]);
    expect(communityFromTree({ id: 'x/y', sha: 'main' }, good)).toEqual([]);
    expect(communityFromTree({ id: 'x/y', sha: REV }, [{ path: 'Qwen3.8-Flash-Next-GSQ-RCO-Q2_0.gguf', size: 40 * GB }])).toEqual([]);
    expect(communityFromTree({ id: 'x/y', sha: REV }, [shard('Q4_K_M', 'Qwen3.8-Flash-Next-GSQ-RCO-Q4_K_M', 1, 1, 40 * GB)])).toEqual([]);
    expect(communityFromTree({ id: 'x/y', sha: REV }, [shard('Q2_0', 'Qwen3.8-Flash-Next-GSQ-RCO-Q2_0', 1, 1, 200_000_000)])).toEqual([]);
    expect(communityFromTree({ id: 'x/y', sha: REV }, good)).toHaveLength(1);
  });
  it('merges built-ins first, drops official makers, and keeps only qwen/unsloth on Mac', () => {
    const qwen = communityFromTree({ id: 'a/q', sha: REV, downloads: 1 }, [shard('Q2_0', 'Qwen3.8-Flash-Next-GSQ-RCO-Q2_0', 1, 1, 40 * GB)])[0]!;
    const swift = communityFromTree({ id: 'b/s', sha: REV, downloads: 9 }, [shard('IQ3_S', 'Qwen3.8-Flash-Next-Swift-GSQ-RCO-IQ3_S', 1, 1, 60 * GB)])[0]!;
    const official = { ...qwen, id: 'hf:unsloth/x@qwen', repo: 'unsloth/x' };
    expect(isKnownRepo('ISTA-DASLab/anything')).toBe(true);
    const windows = mergeCommunityModels([qwen, swift, official], 'windows');
    expect(windows.slice(0, BUILTIN_COMMUNITY_MODELS.length).every(model => model.source === 'builtin')).toBe(true);
    expect(windows.slice(BUILTIN_COMMUNITY_MODELS.length).map(model => model.repo)).toEqual(['b/s', 'a/q']);
    expect(mergeCommunityModels([qwen, swift], 'macos').filter(model => model.source === 'discovered').map(model => model.repo)).toEqual(['a/q']);
  });
});

describe('Unsloth Dynamic v3.1 quant names', () => {
  it('parses UD-IQ4_XS-v31 from a stem and keeps UD-IQ4_XS distinct', () => {
    expect(quantOfStem('Qwen3.8-Flash-Next-UD-IQ4_XS-v31')).toBe('UD-IQ4_XS-v31');
    expect(quantOfStem('Qwen3.8-Flash-Next-UD-IQ4_XS')).toBe('UD-IQ4_XS');
    expect(quantOfStem('Qwen3.8-Flash-Next-UD-IQ1_M')).toBe('UD-IQ1_M');
    expect(setupSupports('unsloth', 'UD-IQ1_M')).toBe(true);
    expect(setupSupports('unsloth', 'UD-IQ4_XS-v31')).toBe(true);
  });
});

describe('Qwen4, Qwen3.6 and Gyro community discovery + setup', () => {
  const shard = (dir: string, stem: string, i: number, n: number, size: number, oid = sha(i + n * 10)): HfTreeEntry =>
    ({ path: dir ? `${dir}/${stem}-0000${i}-of-0000${n}.gguf` : `${stem}-0000${i}-of-0000${n}.gguf`, size, lfs: { oid, size } });

  it('discovers 2-shard Qwen4 UD and GSQ-RCO models, preserves mmproj, and ignores LoRA / single-file / pruned / MTP artifacts', () => {
    expect(quantOfStem('Qwen4-35B-A3B-GSQ-RCO-abliterated-IQ3_S')).toBe('GSQ-RCO-IQ3_S');
    expect(inferFamily('Qwen4-35B-A3B-abliterated-UD-Q4_K_XL', 'UD-Q4_K_XL')).toBe('qwen4');
    expect(inferFamily('Qwen4-35B-A3B-GSQ-RCO-abliterated-IQ3_S', 'GSQ-RCO-IQ3_S')).toBe('qwen4');
    expect(inferFamily('Qwen4-Next-80B-A3B-UD-Q4_K_XL', 'UD-Q4_K_XL')).toBeUndefined();

    const pleOid = '419b93856e79a6f2338160d98d3b6b75042c57786af92c3010405b7b808dc4b4';
    const tree: HfTreeEntry[] = [
      { path: 'Qwen4-35B-A3B-abliterated-P3-LoRA-r2-F16.gguf', size: 70_000_000, lfs: { oid: sha(1), size: 70_000_000 } },
      { path: 'Qwen4-35B-A3B-Uncensored-Q4_K_M.gguf', size: 36 * GB, lfs: { oid: sha(2), size: 36 * GB } },
      { path: 'mtp-Qwen4-35B-A3B-BF16.gguf', size: 3.7 * GB, lfs: { oid: sha(3), size: 3.7 * GB } },
      { path: 'Qwen4-35B-A3B-abliterated-UD-Q4_K_XL.gguf', size: 36 * GB, lfs: { oid: sha(4), size: 36 * GB } }, // single file ignored for qwen4
      shard('UD-Q4_K_XL', 'Qwen4-35B-A3B-abliterated-UD-Q4_K_XL', 1, 2, 24.7 * GB, sha(5)),
      shard('UD-Q4_K_XL', 'Qwen4-35B-A3B-abliterated-UD-Q4_K_XL', 2, 2, 11_520_258_240, pleOid),
      shard('', 'Qwen4-35B-A3B-GSQ-RCO-abliterated-IQ3_S', 1, 2, 16.6 * GB, sha(6)),
      shard('', 'Qwen4-35B-A3B-GSQ-RCO-abliterated-IQ3_S', 2, 2, 21.7 * GB, sha(7)),
      { path: 'mmproj-Qwen4-35B-A3B-BF16.gguf', size: 902_822_144, lfs: { oid: sha(8), size: 902_822_144 } },
    ];
    const entries = communityFromTree({ id: 'SC117/Qwen4-35B-A3B-abliterated-UD-GGUF', sha: REV, downloads: 5000 }, tree);
    expect(entries).toHaveLength(1);
    const qwen4 = entries[0]!;
    expect(qwen4.family).toBe('qwen4');
    expect(qwen4.name).toBe('SC117 · abliterated-UD · Qwen4-35B');
    expect(qwen4.quants).toEqual(['UD-Q4_K_XL', 'GSQ-RCO-IQ3_S']);
    expect(qwen4.images).toBe(true);
    expect(qwen4.mmproj?.path).toBe('mmproj-Qwen4-35B-A3B-BF16.gguf');

    const req = communitySetupRequest(qwen4, 'UD-Q4_K_XL');
    expect(req.mmproj?.path).toBe('mmproj-Qwen4-35B-A3B-BF16.gguf');
    const disk = communityDiskEstimate(qwen4, 'UD-Q4_K_XL');
    expect(disk.packGB).toBe(27);
    expect(disk.mtpGB).toBe(0);
    expect(disk.officialGB).toBeCloseTo(11.5, 1);

    const profile = { id: 'rt1', name: 'local', baseUrl: 'http://127.0.0.1:8080', installDir: 'C:\\Strata', pythonPath: 'C:\\Strata\\python.exe', configPath: 'C:\\Strata\\strata.json', managed: true as const };
    const snap = snapshotCommunityDownloadRequest(profile, qwen4, 'GSQ-RCO-IQ3_S', 131072, true, {});
    expect(snap).toMatchObject({ model: 'qwen4', quant: 'GSQ-RCO-IQ3_S', context: 131072, images: true });
    expect(() => snapshotCommunityDownloadRequest(profile, qwen4, 'UD-Q4_K_M', 32768, false, {})).toThrow();
  });

  it('discovers single-file Qwen3.6-35B-A3B and Gyro abliterated builds while keeping official Gyro excluded', () => {
    expect(isKnownRepo('agentionai/Qwen3.8-Flash-Next-Gyro-GGUF')).toBe(true);
    expect(isKnownRepo('agentionai/Qwen3.8-Flash-Next-Gyro-abliterated-Huihui-GGUF')).toBe(false);
    expect(isKnownRepo('strata-engine/Qwen4-35B-A3B-Strata')).toBe(true);

    const q36 = communityFromTree({ id: 'someone/Qwen3.6-35B-A3B-abliterated-GGUF', sha: REV }, [
      { path: 'Qwen3.6-35B-A3B-abliterated-UD-Q4_K_XL.gguf', size: 22 * GB, lfs: { oid: sha(11), size: 22 * GB } },
      { path: 'Qwen3.6-35B-A3B-abliterated-Q8_0.gguf', size: 37 * GB, lfs: { oid: sha(12), size: 37 * GB } },
      { path: 'mmproj-F16.gguf', size: 900_000_000, lfs: { oid: sha(13), size: 900_000_000 } },
    ]);
    expect(q36).toHaveLength(1);
    expect(q36[0]).toMatchObject({ family: 'qwen36', name: 'someone · abliterated · Qwen3.6-35B', quants: ['UD-Q4_K_XL', 'Q8_0'], images: true });
    expect(communityDiskEstimate(q36[0]!, 'UD-Q4_K_XL')).toMatchObject({ packGB: 0, mtpGB: 0 });
    expect(communitySetupRequest(q36[0]!, 'UD-Q4_K_XL')).not.toHaveProperty('mmproj');

    const gyro = communityFromTree({ id: 'agentionai/Qwen3.8-Flash-Next-Gyro-abliterated-Huihui-GGUF', sha: REV }, [
      { path: 'Qwen3.8-Flash-Next-Gyro-S-abliterated-TQ1_0-noPLE.gguf', size: 29 * GB, lfs: { oid: sha(21), size: 29 * GB } },
      { path: 'Qwen3.8-Flash-Next-Gyro-S-abliterated-TQ1_0.gguf', size: 58 * GB, lfs: { oid: sha(22), size: 58 * GB } },
      { path: 'Qwen3.8-Flash-Next-Gyro-M-abliterated-TQ2_0.gguf', size: 92 * GB, lfs: { oid: sha(23), size: 92 * GB } },
    ]);
    expect(gyro).toHaveLength(1);
    expect(gyro[0]).toMatchObject({ family: 'gyro', name: 'agentionai · Gyro-abliterated-Huihui · Gyro', quants: ['TQ1_0', 'TQ2_0'] });
  });

  it('rejects PLE-only repos, discovers mid-stem Qwen4 GSQ-RCO + cross-repo PLE, Qwen4 .strata tiers, and Ornith-1.5 with conditional noGuardrails', () => {
    expect(communityFromTree({ id: 'Delgon/Qwen3.8-Flash-Next-PLE-GGUF', sha: REV }, [
      { path: 'Qwen3.8-Flash-Next-PLE-Q8_0.gguf', size: 54 * GB, lfs: { oid: sha(30), size: 54 * GB } },
    ])).toEqual([]);

    expect(quantOfStem('Qwen4-35B-A3B-GSQ-RCO-IQ2_S-abliterated')).toBe('GSQ-RCO-IQ2_S');
    expect(quantOfStem('Qwen4-35B-A3B-GSQ-RCO-IQ3_XXS-Strata')).toBe('GSQ-RCO-IQ3_XXS');

    const sc117Gsq = communityFromTree({ id: 'SC117/Qwen4-35B-A3B-abliterated-GSQ-RCO-GGUF', sha: REV }, [
      { path: 'Qwen4-35B-A3B-GSQ-RCO-IQ2_S-abliterated-00001-of-00002.gguf', size: 13.4 * GB, lfs: { oid: sha(31), size: 13.4 * GB } },
      { path: 'Qwen4-35B-A3B-GSQ-RCO-IQ3_XXS-abliterated-00001-of-00002.gguf', size: 15.5 * GB, lfs: { oid: sha(32), size: 15.5 * GB } },
    ]);
    expect(sc117Gsq).toHaveLength(1);
    expect(sc117Gsq[0]!.quants).toEqual(['GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS']);
    expect(sc117Gsq[0]!.quantInfo['GSQ-RCO-IQ2_S']!.files[1]).toMatchObject({
      repo: 'unsloth/Qwen4-35B-A3B-GGUF',
      sha256: '537fac733dd303202d4d13e517fd27eb0726b4e6452a45ae6540fa5db067ba0e',
    });

    const aleshaGsq = communityFromTree({ id: 'alesha-pro/Qwen4-35B-A3B-GSQ-RCO-Uncensored-GGUF', sha: REV }, [
      { path: 'Qwen4-35B-A3B-GSQ-RCO-IQ3_XXS-00001-of-00002.gguf', size: 15.5 * GB, lfs: { oid: sha(33), size: 15.5 * GB } },
      { path: 'ngram/Qwen4-35B-A3B-ngram-IQ4_NL.gguf', size: 11_520_258_240, lfs: { oid: '419b93856e79a6f2338160d98d3b6b75042c57786af92c3010405b7b808dc4b4', size: 11_520_258_240 } },
    ]);
    expect(aleshaGsq).toHaveLength(1);
    expect(aleshaGsq[0]!.quantInfo['GSQ-RCO-IQ3_XXS']!.files[1]).toMatchObject({
      path: 'ngram/Qwen4-35B-A3B-ngram-IQ4_NL.gguf',
    });

    const q4Strata = communityFromTree({ id: 'SC117/Qwen4-35B-A3B-abliterated-Strata', sha: REV }, [
      { path: 'Qwen4-35B-A3B-Compact-abliterated.strata', size: 11_489_329_152, lfs: { oid: sha(40), size: 11_489_329_152 } },
      { path: 'Qwen4-35B-A3B-Balanced-abliterated.strata', size: 22_636_199_936, lfs: { oid: sha(41), size: 22_636_199_936 } },
      { path: 'Qwen4-35B-A3B-PLE-Q4.gguf', size: 11_520_226_288, lfs: { oid: '2d98fe1c307fa80497dfc5e10ac47afddee0154a210f420431fe51831cda2c60', size: 11_520_226_288 } },
      { path: 'Qwen4-35B-A3B-MTP-ptq-e45bb9529f2e.strata', size: 375_226_368, lfs: { oid: '33251c4b0d37c7f1daae070c85d27636310a097a7353f5595f6e9114a4632248', size: 375_226_368 } },
      { path: 'Qwen4-35B-A3B-Vision.strata', size: 893_190_144, lfs: { oid: '950cf1924f70cc7022d77a8608e2530441c877c4668095571392ded39f2005b0', size: 893_190_144 } },
      { path: 'tokenizer/tokenizer.json', size: 13_305_274, lfs: { oid: 'acfb8b5f1aefe5b6705cb33f4bd82e0525efcd6c26658f26a15397696983262e', size: 13_305_274 } },
    ]);
    expect(q4Strata).toHaveLength(1);
    expect(q4Strata[0]).toMatchObject({
      family: 'qwen4',
      name: 'SC117 · abliterated-Strata · Qwen4-35B',
      quants: ['Compact', 'Balanced'],
      images: true,
    });
    expect(q4Strata[0]!.risks).toEqual(['unverified', 'noGuardrails']);
    expect(communityDiskEstimate(q4Strata[0]!, 'Compact')).toMatchObject({ packGB: 0, mtpGB: 0 });
    expect(communityDiskEstimate(q4Strata[0]!, 'Compact').officialGB).toBeGreaterThan(12);
    expect(q4Strata[0]!.quantInfo.Balanced!.files.map(f => f.path)).toEqual([
      'Qwen4-35B-A3B-Balanced-abliterated.strata',
      'Qwen4-35B-A3B-PLE-Q4.gguf',
      'Qwen4-35B-A3B-MTP-ptq-e45bb9529f2e.strata',
      'tokenizer/tokenizer.json',
      'tokenizer/tokenizer_config.json',
      'tokenizer/chat_template.jinja',
      'tokenizer/generation_config.json',
    ]);
    // A repo carrying only tokenizer.json (the #290 case): the other three official files are
    // filled in per file from Qwen's repo, at the tokenizer/ paths of the official repo.
    const q4TokFallback = communityFromTree({ id: 'SC117/Qwen4-35B-A3B-abliterated-Strata', sha: REV }, [
      { path: 'Qwen4-35B-A3B-Balanced-abliterated.strata', size: 22_636_199_936, lfs: { oid: sha(41), size: 22_636_199_936 } },
      { path: 'Qwen4-35B-A3B-PLE-Q4.gguf', size: 11_520_226_288, lfs: { oid: '2d98fe1c307fa80497dfc5e10ac47afddee0154a210f420431fe51831cda2c60', size: 11_520_226_288 } },
      { path: 'tokenizer.json', size: 13_305_274, lfs: { oid: 'acfb8b5f1aefe5b6705cb33f4bd82e0525efcd6c26658f26a15397696983262e', size: 13_305_274 } },
    ]);
    expect(q4TokFallback).toHaveLength(1);
    expect(q4TokFallback[0]!.quantInfo.Balanced!.files.map(f => f.path)).toEqual([
      'Qwen4-35B-A3B-Balanced-abliterated.strata',
      'Qwen4-35B-A3B-PLE-Q4.gguf',
      'tokenizer.json',
      'tokenizer/tokenizer_config.json',
      'tokenizer/chat_template.jinja',
      'tokenizer/generation_config.json',
    ]);
    for (const file of q4TokFallback[0]!.quantInfo.Balanced!.files.slice(3)) {
      expect(file).toMatchObject({ repo: 'Qwen/Qwen4-35B-A3B', revision: 'e45bb9529f2e6c3f4c2c91984926a3e1619f296d' });
      expect(file.sha256).toMatch(/^[0-9a-f]{64}$/);
    }
    // A repo carrying all four keeps its own files (no official stand-ins).
    const q4TokRepo = communityFromTree({ id: 'someone/Qwen4-35B-A3B-Strata', sha: REV }, [
      { path: 'Qwen4-35B-A3B-Balanced-abliterated.strata', size: 22_636_199_936, lfs: { oid: sha(41), size: 22_636_199_936 } },
      { path: 'Qwen4-35B-A3B-PLE-Q4.gguf', size: 11_520_226_288, lfs: { oid: '2d98fe1c307fa80497dfc5e10ac47afddee0154a210f420431fe51831cda2c60', size: 11_520_226_288 } },
      { path: 'tokenizer/tokenizer.json', size: 13_305_274, lfs: { oid: 'acfb8b5f1aefe5b6705cb33f4bd82e0525efcd6c26658f26a15397696983262e', size: 13_305_274 } },
      { path: 'tokenizer/tokenizer_config.json', size: 8_645, lfs: { oid: '316eca8075beddb07a7b31357de252d0a208b9e550d44ec723459e46c8dafda9', size: 8_645 } },
      { path: 'tokenizer/chat_template.jinja', size: 11_897, lfs: { oid: '33d8fe1cbc49b3320af4afe54b00b9cb14dbf26745e2284fa601bbf46eb958e0', size: 11_897 } },
      { path: 'tokenizer/generation_config.json', size: 201, lfs: { oid: 'fd7aeda4b1c5c23c80381ab32a06bde66a1da9a0266a3ae75eff7395c83a09fc', size: 201 } },
    ]);
    expect(q4TokRepo).toHaveLength(1);
    const repoTok = q4TokRepo[0]!.quantInfo.Balanced!.files.slice(2);
    expect(repoTok.map(f => f.path)).toEqual([
      'tokenizer/tokenizer.json', 'tokenizer/tokenizer_config.json', 'tokenizer/chat_template.jinja', 'tokenizer/generation_config.json',
    ]);
    expect(repoTok.every(f => !f.repo)).toBe(true);

    const ornithNeutral = communityFromTree({ id: 'ornith-ai/Ornith-1.5-35B-A3B-GGUF', sha: REV }, [
      { path: 'Ornith-1.5-35B-Q4_K_M.gguf', size: 21.7 * GB, lfs: { oid: sha(50), size: 21.7 * GB } },
      { path: 'Ornith-1.5-35B-Q8_0.gguf', size: 37.8 * GB, lfs: { oid: sha(51), size: 37.8 * GB } },
      { path: 'mmproj-Ornith-1.5-35B-BF16.gguf', size: 902_822_240, lfs: { oid: sha(52), size: 902_822_240 } },
    ]);
    expect(ornithNeutral).toHaveLength(1);
    expect(ornithNeutral[0]).toMatchObject({
      family: 'ornith',
      name: 'ornith-ai · Ornith-1.5',
      quants: ['Q4_K_M', 'Q8_0'],
      images: true,
      risks: ['unverified'],
    });
    expect(communityDiskEstimate(ornithNeutral[0]!, 'Q4_K_M')).toMatchObject({ packGB: 0, mtpGB: 0 });
  });
});
