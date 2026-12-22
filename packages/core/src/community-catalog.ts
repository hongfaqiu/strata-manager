/**
 * Community (third-party) model entries for the 「选择模型」 list: the built-in, pinned entries plus the
 * ones discovered from the Hugging Face API. Community entries are never the default recommendation.
 *
 * Built-in sizes and SHA-256 are the Hugging Face LFS values at the pinned revisions (API, 2026-10-21).
 * Everything here is pure (no IO) so it stays testable; the native `hf_models_api` call and the store
 * cache live in community-discovery.ts.
 */
import { MODEL_CATALOG } from './catalog';
import { macCatalogFamilyAllowed } from './local-runtime-package';
import type { RuntimePackagePlatform } from './local-runtime-package';

/** setup.py MODELS / local_model.rs SUPPORTED_QUANTS: the quantizations the engine has kernels for. */
export const SUPPORTED_QUANTS = [
  'Q2_0', 'IQ2_XS', 'IQ3_XXS', 'IQ3_S', 'IQ1_M',
  'Q4_K_M', 'Q5_K_M', 'Q6_K',
  'UD-IQ1_M', 'UD-Q2_0', 'UD-IQ2_XS', 'UD-Q2_K_XL', 'UD-IQ3_XXS', 'UD-Q3_K_XL', 'UD-IQ4_XS-v31',
  'UD-IQ4_XS', 'UD-Q4_K_XL', 'UD-Q5_K_XL', 'UD-Q6_K_XL', 'UD-Q8_K_XL', 'Q8_0',
  'GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S',
  'TQ1_0', 'TQ2_0',
] as const;
/** local_model.rs setup_supports: (family, quant) pairs the official installer accepts. */
export const SETUP_FAMILY_QUANTS: Record<string, readonly string[]> = {
  qwen: ['Q2_0', 'IQ2_XS', 'IQ3_XXS', 'IQ3_S'],
  swift: ['IQ2_XS', 'IQ3_XXS', 'IQ3_S'],
  coder: ['IQ1_M'],
  unsloth: [
    'UD-IQ1_M', 'UD-Q2_0', 'UD-IQ2_XS', 'UD-Q2_K_XL', 'UD-IQ3_XXS', 'UD-Q3_K_XL', 'UD-IQ4_XS-v31',
    'UD-IQ4_XS', 'UD-Q4_K_XL', 'UD-Q5_K_XL', 'UD-Q6_K_XL', 'Q8_0',
  ],
  qwen36: ['UD-Q4_K_XL', 'UD-Q6_K_XL', 'Q8_0'],
  ornith: ['Q4_K_M', 'Q5_K_M', 'Q6_K', 'Q8_0'],
  gyro: ['TQ1_0', 'TQ2_0'],
  // Ready-made NVFP4 packs (NVFP4_REPOS file lists, not GGUF shards): installed only from the official catalog.
  nvfp4: ['NVFP4', 'NVFP4-NVIDIA', 'NVFP4-QAD'],
  // Qwen4-35B-A3B (Strata 0.2.26+, upstream --family qwen4-35b-a3b): .strata builds + Unsloth UD GGUFs + ISTA-DASLab GSQ-RCO GGUFs (0.2.29+).
  qwen4: ['Compact', 'Balanced', 'Ultra', 'UD-Q4_K_XL', 'UD-IQ4_XS', 'UD-IQ3_XXS', 'UD-Q5_K_XL', 'UD-Q6_K_XL', 'UD-Q8_K_XL', 'GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S'],
  // inclusionAI Ling-3.2-Air (Strata 0.2.25+, upstream --family ling-3.2-air): SQ-96 .strata + MTP.
  ling32: ['SQ-96'],
  // NemoChonk-Nano-95B-A7B (Strata 0.2.35+, upstream --family nemochonk): Ultra / Compact .strata.
  nemochonk: ['Ultra', 'Compact'],
  // Meta Muse-Glimmer 1.5 30B (Strata 0.2.38+, upstream --family glimmer): 12 official GGUF builds + DFlash-2 draft.
  glimmer: [
    'GSQ-RCO-IQ2_XS', 'GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S',
    'NVFP4', 'UD-Q4_K_XL', 'UD-IQ4_XS', 'UD-Q5_K_XL', 'UD-Q6_K_XL', 'Q8_0', 'BF16',
    'INT4-Q4_K',
  ],
};
export const setupSupports = (family: string, quant: string) => !!SETUP_FAMILY_QUANTS[family]?.includes(quant);

export interface CommunityFile { path: string; size: number; sha256?: string; repo?: string; revision?: string }
export interface CommunityQuant { files: CommunityFile[]; downloadGB: number; ramGB: number }
/** gsq-rco: weights baked; control-vector: official weights + a refusal-direction vector; orca: ORCA.md import. */
export type CommunityKind = 'gsq-rco' | 'control-vector' | 'orca';
export type CommunityRisk = 'mtpNotAbliterated' | 'agentPersistence' | 'noGuardrails' | 'unverified' | 'textOnly' | 'orcaRam' | 'controlVectorMac';
export type CommunityMacBlock = 'macGemv' | 'macControlVector' | 'macFamily';
export interface CommunityModel {
  id: string;
  /** Lowercase [a-z0-9-] slug; the registered config is community-<slug>-<quant>. */
  slug: string;
  name: string;
  repo: string;
  revision: string;
  /** setup.py --family the files are installed as. */
  family: string;
  kind: CommunityKind;
  images: boolean;
  quants: string[];
  quantInfo: Record<string, CommunityQuant>;
  mmproj?: CommunityFile;
  controlVector?: CommunityFile;
  risks: CommunityRisk[];
  /** Why the entry cannot be used on a Mac (Metal engine); undefined = usable. */
  macBlock?: CommunityMacBlock;
  /** Upstream evidence for the Mac note. */
  macBlockSource?: string;
  source: 'builtin' | 'discovered';
  downloads?: number;
  likes?: number;
  updatedAt?: string;
}

const GB = 1e9;
const gb = (bytes: number) => Math.round(bytes / GB * 10) / 10;
const officialRam = (family: string, quant: string) => MODEL_CATALOG.find(m => m.family === family)?.quantInfo[quant]?.ramGB;
const quantEntry = (files: CommunityFile[], family: string, quant: string): CommunityQuant => {
  const bytes = files.reduce((sum, file) => sum + file.size, 0);
  const ramGB = officialRam(family, quant)
    ?? (family === 'qwen4'
      ? Math.ceil(bytes / GB) + 2
      : family === 'ornith' || family === 'qwen36'
        ? Math.ceil(bytes / GB)
        : Math.ceil(files[0]!.size / GB + 10));
  return { files, downloadGB: gb(bytes), ramGB };
};
/** The n-gram table shard 2 is byte-identical across GSQ-RCO sizes (and to ISTA-DASLab's). */
const NGRAM = { size: 28_800_138_432, sha256: '316b46f3a2dbd68c900f43136ab9449f9dcc3725dfd8c794847c204bc161e113' };
const sc117 = (quant: string, size: number, sha256: string) => quantEntry([
  { path: `${quant}/Qwen3.8-Flash-Next-GSQ-RCO-abliterated-${quant}-00001-of-00002.gguf`, size, sha256 },
  { path: `${quant}/Qwen3.8-Flash-Next-GSQ-RCO-abliterated-${quant}-00002-of-00002.gguf`, ...NGRAM },
], 'qwen', quant);
const alesha = (quant: string, size: number, sha256: string) => quantEntry([
  { path: `${quant}/Qwen3.8-Flash-Next-GSQ-RCO-${quant}-00001-of-00002.gguf`, size, sha256 },
  { path: `${quant}/Qwen3.8-Flash-Next-GSQ-RCO-${quant}-00002-of-00002.gguf`, ...NGRAM },
], 'qwen', quant);

export const UPSTREAM_GEMV_SOURCE = 'https://github.com/Niko1221/Strata/pull/2931';
/** MAC.md: the app offers Q2_0 / IQ3_XXS / IQ3_S; Unsloth's many-shard files need ./setup.sh's repack for now. */
export const UPSTREAM_MAC_APP_SOURCE = 'https://github.com/Niko1221/Strata/blob/main/docs/MAC.md#the-desktop-app-and-strata-launch-on-a-mac';
/** MODELS.md "NVFP4 (NVIDIA cards)": the three NVFP4 versions run on NVIDIA cards only. */
export const NVFP4_SOURCE = 'https://github.com/Niko1221/Strata/blob/main/MODELS.md#nvfp4';
export const UPSTREAM_MAC_LIMITS_SOURCE = 'https://github.com/Niko1221/Strata/blob/main/docs/MAC.md#limits-this-version';

export const BUILTIN_COMMUNITY_MODELS: CommunityModel[] = [
  {
    id: 'sc117-abliterated', slug: 'sc117-abliterated', name: 'SC117 abliterated', repo: 'SC117/Qwen3.8-Flash-Next-GSQ-RCO-abliterated-GGUF',
    revision: 'eec4e10a2c29b440a2ae85591fa11569ce752963', family: 'qwen', kind: 'gsq-rco', images: true,
    quants: ['Q2_0', 'IQ2_XS', 'IQ3_XXS', 'IQ3_S'],
    quantInfo: {
      Q2_0: sc117('Q2_0', 38_021_379_872, '1620faf21c845524cbe38dcbbaf850b8d155c2299df05d8b7bfb43b642c4647e'),
      IQ2_XS: sc117('IQ2_XS', 39_665_015_072, '4acc3ebb5050d20117bdc77fc39200e709dfe2b2367f3522c95b9112a30aff81'),
      IQ3_XXS: sc117('IQ3_XXS', 47_342_144_896, '03b11926b41a3d7f7a008882b1bc7a6330a3c9c43d3cad4598d31dc73042fdc5'),
      IQ3_S: sc117('IQ3_S', 55_063_448_064, '40f369eca301ec6ea318dbb671b3132c26a2f0b89aa5458a7051b33215ee296c'),
    },
    mmproj: { path: 'mmproj-Qwen3.8-Flash-Next-BF16.gguf', size: 907_542_944, sha256: '2e788f8c511d8093c7b43cb87b2fd7e14228340318057f8fb20c86df2efe2355' },
    risks: ['noGuardrails', 'mtpNotAbliterated', 'agentPersistence'], source: 'builtin', downloads: 1_950_149, likes: 332,
  },
  {
    id: 'alesha-pro-cvec', slug: 'alesha-pro-cvec', name: 'alesha-pro refusal vector', repo: 'alesha-pro/Qwen3.8-Flash-Next-abliterated-GSQ-RCO-Strata-GGUF',
    revision: 'd4af3be5701549435e0770d625f79dd2def1358f', family: 'qwen', kind: 'control-vector', images: true,
    quants: ['Q2_0', 'IQ2_XS', 'IQ3_XXS', 'IQ3_S'],
    quantInfo: {
      Q2_0: alesha('Q2_0', 37_623_740_192, '69820c02ec7d0b45ef2ebb19d6620299db749fe2aded7f39f93c6b88b199b720'),
      IQ2_XS: alesha('IQ2_XS', 39_225_954_592, '92cee27ae5bbadcd732416a0f7a7f0acc092399dbbe8f5a5efa707c2ec0a49d7'),
      IQ3_XXS: alesha('IQ3_XXS', 47_039_860_096, '219ea929900dfa9ef091f3aa473fdba6874b65fcb36526d7d851ac9e95856d15'),
      IQ3_S: alesha('IQ3_S', 54_817_524_224, '4c1eb2ceb4915e1192f4f386021897bde56a97f40a0bb78bb86465e0f7d2aca3'),
    },
    mmproj: { path: 'mmproj-Qwen3.8-Flash-Next-BF16.gguf', size: 907_543_008, sha256: 'b1a82259702816a5330d7bd7607cd9676b11780e79ff7348c21103ff3ce49bd0' },
    controlVector: { path: 'Huihui-Qwen3.8-Flash-Next-refusal-direction-r.gguf', size: 483_520, sha256: '59f9ae8b4372107ae79044278a4406bdfe8f8861fe599aa5848515f0d072be38' },
    risks: ['noGuardrails', 'controlVectorMac'], macBlock: 'macControlVector', macBlockSource: UPSTREAM_MAC_LIMITS_SOURCE,
    source: 'builtin', downloads: 207_818, likes: 164,
  },
  {
    id: 'orcarouter-iq3xxs', slug: 'orcarouter', name: 'OrcaRouter Uncensored', repo: 'orcarouter/Qwen3.8-Flash-Next-Uncensored-GGUF',
    revision: 'd366e279688c1f2fd6e75e2f98475d38db534f1d', family: 'orca', kind: 'orca', images: false,
    quants: ['IQ3_XXS'],
    quantInfo: { IQ3_XXS: { files: [
      { path: 'Qwen3.8-Flash-Next-Uncensored-IQ3_XXS-00001-of-00002.gguf', size: 44_637_691_008 },
      { path: 'Qwen3.8-Flash-Next-Uncensored-IQ3_XXS-00002-of-00002.gguf', size: 40_564_977_024 },
    ], downloadGB: 85.2, ramGB: 54 } },
    risks: ['noGuardrails', 'textOnly', 'orcaRam'], macBlock: 'macGemv', macBlockSource: UPSTREAM_GEMV_SOURCE,
    source: 'builtin', downloads: 869_081, likes: 1002,
  },
];

export const isCommunityFamily = (family: string) => family.startsWith('community:');
export const communityFamily = (id: string) => `community:${id}`;
export const communityIdOf = (family: string) => isCommunityFamily(family) ? family.slice('community:'.length) : undefined;
export const communityModelName = (slug: string, quant: string) => `community-${slug}-${quant.toLowerCase()}`;

export interface CommunityAvailability { downloadable: boolean; reason?: CommunityMacBlock | 'orcaImport' }
/** Mac (Metal engine) blocks and the ORCA.md entry (imported, not downloaded through this list). */
export function communityAvailability(model: CommunityModel, platform: RuntimePackagePlatform): CommunityAvailability {
  if (platform === 'macos') {
    if (model.macBlock) return { downloadable: false, reason: model.macBlock };
    if (!macCatalogFamilyAllowed(model.family)) return { downloadable: false, reason: 'macFamily' };
  }
  if (model.kind === 'orca') return { downloadable: false, reason: 'orcaImport' };
  return { downloadable: true };
}

/** strata_control/mac_fit.py MAC_MODELS: the sizes upstream lists for a Mac (Qwen GSQ-RCO and Unsloth UD repacks). */
export const MAC_SETUP_QUANTS = ['Q2_0', 'IQ3_XXS', 'IQ3_S', 'UD-Q4_K_XL', 'UD-Q5_K_XL', 'UD-Q6_K_XL'];
/** setup.py mac_control_setup: the Mac installer the app drives takes only `--family qwen` at these sizes. */
export const MAC_INSTALLER_QUANTS = ['Q2_0', 'IQ3_XXS', 'IQ3_S'];
/** The official variants offered on this platform (a Mac shows only the MAC_SETUP_QUANTS sizes). */
export function platformQuants(quants: readonly string[], platform: RuntimePackagePlatform): string[] {
  return platform === 'macos' ? quants.filter(quant => MAC_SETUP_QUANTS.includes(quant)) : [...quants];
}
/** One quant of an entry: the entry's own block first, then what the Mac installer accepts (qwen, three sizes). */
export function communityQuantAvailability(model: CommunityModel, quant: string, platform: RuntimePackagePlatform): { downloadable: boolean; reason?: CommunityAvailability['reason'] | 'macQuant' } {
  const entry = communityAvailability(model, platform);
  if (!entry.downloadable) return entry;
  if (platform === 'macos' && (model.family !== 'qwen' || !MAC_INSTALLER_QUANTS.includes(quant))) return { downloadable: false, reason: 'macQuant' };
  return entry;
}

/** SHA-256 of official shards (setup.py ISTA_FILES & qwen4_family.GGUF_PLE_SHARDS / FILES): a community file with one of these is byte-identical. */
const QWEN4_PLE_IQ4_SHA = '419b93856e79a6f2338160d98d3b6b75042c57786af92c3010405b7b808dc4b4';
const QWEN4_PLE_Q5_1_SHA = '936673997e4764f046df6db5b59875c26b2b7cd0dfeb4e369458b02bb9c2f25e';
const QWEN4_PLE_Q8_SHARD2_SHA = '537fac733dd303202d4d13e517fd27eb0726b4e6452a45ae6540fa5db067ba0e';
const QWEN4_PLE_Q4_SHA = '2d98fe1c307fa80497dfc5e10ac47afddee0154a210f420431fe51831cda2c60';
const QWEN4_MTP_STRATA_SHA = '33251c4b0d37c7f1daae070c85d27636310a097a7353f5595f6e9114a4632248';
const QWEN4_VISION_STRATA_SHA = '950cf1924f70cc7022d77a8608e2530441c877c4668095571392ded39f2005b0';
/** The four Hugging Face tokenizer files of Qwen4-35B-A3B (upstream `qwen4_family.TOKENIZER_FILES` at
 * Strata v0.2.31; Qwen/Qwen4-35B-A3B rev e45bb9529f2e6c3f4c2c91984926a3e1619f296d): setup.py's
 * `qwen4_tokenizer_raw` needs all four (pin size + SHA-256) to convert the runtime tokenizer, and
 * `tokenizer.json` has no bundled fallback. A community repo carrying fewer is completed per file
 * from the official ones below (#290). */
const QWEN4_TOKENIZER_FILES: Record<string, { size: number; sha256: string }> = {
  'tokenizer.json': { size: 13_305_274, sha256: 'acfb8b5f1aefe5b6705cb33f4bd82e0525efcd6c26658f26a15397696983262e' },
  'tokenizer_config.json': { size: 8_645, sha256: '316eca8075beddb07a7b31357de252d0a208b9e550d44ec723459e46c8dafda9' },
  'chat_template.jinja': { size: 11_897, sha256: '33d8fe1cbc49b3320af4afe54b00b9cb14dbf26745e2284fa601bbf46eb958e0' },
  'generation_config.json': { size: 201, sha256: 'fd7aeda4b1c5c23c80381ab32a06bde66a1da9a0266a3ae75eff7395c83a09fc' },
};
const qwen4TokenizerPin = (name: string) => QWEN4_TOKENIZER_FILES[name.toLowerCase()];
const OFFICIAL_QWEN4_PLE_Q8_SHARD2: CommunityFile = {
  repo: 'unsloth/Qwen4-35B-A3B-GGUF',
  revision: '85a51187d937d87d799be9a10fa30732ee31432c',
  path: 'UD-Q6_K_XL/Qwen4-35B-A3B-UD-Q6_K_XL-00002-of-00002.gguf',
  size: 21_760_487_616,
  sha256: QWEN4_PLE_Q8_SHARD2_SHA,
};
const OFFICIAL_QWEN4_TOKENIZER_FILES: CommunityFile[] = Object.entries(QWEN4_TOKENIZER_FILES).map(([path, pin]) => ({
  repo: 'Qwen/Qwen4-35B-A3B',
  revision: 'e45bb9529f2e6c3f4c2c91984926a3e1619f296d',
  path: `tokenizer/${path}`,
  size: pin.size,
  sha256: pin.sha256,
}));

export const OFFICIAL_SHARD_SHA256 = new Set([
  '69820c02ec7d0b45ef2ebb19d6620299db749fe2aded7f39f93c6b88b199b720', '92cee27ae5bbadcd732416a0f7a7f0acc092399dbbe8f5a5efa707c2ec0a49d7',
  '219ea929900dfa9ef091f3aa473fdba6874b65fcb36526d7d851ac9e95856d15', '4c1eb2ceb4915e1192f4f386021897bde56a97f40a0bb78bb86465e0f7d2aca3',
  '316b46f3a2dbd68c900f43136ab9449f9dcc3725dfd8c794847c204bc161e113',
  QWEN4_PLE_IQ4_SHA,
  QWEN4_PLE_Q5_1_SHA,
  QWEN4_PLE_Q8_SHARD2_SHA,
  QWEN4_PLE_Q4_SHA,
  'd40e5a44c5859d1a9c215c219feb1108d212898f8f3b74565703e3147d7bbf56',
  QWEN4_MTP_STRATA_SHA,
  QWEN4_VISION_STRATA_SHA,
  'db3ccef727493272bd338ca87a3e186caaf5fe442118de1c561f7e07ac15a70e',
  ...Object.values(QWEN4_TOKENIZER_FILES).map(pin => pin.sha256),
]);
const QWEN4_PACK_GB: Record<string, number> = {
  Compact: 0, Balanced: 0, Ultra: 0,
  'UD-IQ3_XXS': 20, 'UD-IQ4_XS': 23, 'UD-Q4_K_XL': 27, 'UD-Q5_K_XL': 30, 'UD-Q6_K_XL': 33, 'UD-Q8_K_XL': 45,
  'GSQ-RCO-IQ2_S': 16, 'GSQ-RCO-IQ3_XXS': 18, 'GSQ-RCO-IQ3_S': 20,
};
export interface CommunityDiskEstimate {
  /** All files of the size (GB, decimal). */
  filesGB: number;
  /** Of those, files byte-identical to an official shard: hard-linked from an official download when present (0 extra). */
  officialGB: number;
  /** The separate pack setup builds in the community folder (runtime-core community_model.rs prepare). */
  packGB: number;
  /** MTP draft layer, only when no data folder has it yet (setup reuses it). */
  mtpGB: number;
  /** Extra disk with no official files on this PC, and with them (official shards reused). */
  worstGB: number;
  bestGB: number;
}
/** Disk the community install adds next to the official one (its own data folder): the same figures the native disk plan uses. */
export function communityDiskEstimate(model: CommunityModel, quant: string): CommunityDiskEstimate {
  const info = model.quantInfo[quant];
  const files = [...(info?.files ?? []), ...(model.family === 'qwen4' && model.mmproj ? [model.mmproj] : []), ...(model.controlVector ? [model.controlVector] : [])];
  const gb = (bytes: number) => Math.round(bytes / 1e8) / 10;
  const filesGB = gb(files.reduce((sum, file) => sum + file.size, 0));
  const officialGB = gb(files.filter(file => file.sha256 && OFFICIAL_SHARD_SHA256.has(file.sha256)).reduce((sum, file) => sum + file.size, 0));
  const packGB = model.family === 'qwen4'
    ? (QWEN4_PACK_GB[quant] ?? 25)
    : model.family === 'qwen36' || model.family === 'ornith'
      ? 0
      : model.family === 'qwen' && quant === 'Q2_0' ? 40 : 2;
  const mtpGB = model.family === 'qwen4' || model.family === 'qwen36' || model.family === 'ornith' ? 0 : 8;
  return { filesGB, officialGB, packGB, mtpGB, worstGB: Math.round(filesGB + packGB + mtpGB), bestGB: Math.round(filesGB - officialGB + packGB) };
}

/** setup.py menu_families: the NVFP4 packs are NVIDIA only. False when the GPU lines are known and none is an NVIDIA card. */
export function nvidiaCardPossible(gpus?: readonly string[] | null): boolean {
  if (!gpus?.length) return true;
  return gpus.some(line => /nvidia|geforce|rtx|quadro|tesla|\bgb10\b/i.test(line));
}

/** Why an official family is unavailable here: Metal engine scope (docs/MAC.md), or NVFP4 without an NVIDIA card (setup.py menu_families). */
export function officialFamilyBlock(family: string, platform: RuntimePackagePlatform, gpus?: readonly string[] | null): 'macFamily' | 'macInstaller' | 'nvidiaOnly' | undefined {
  if (platform !== 'macos') return family === 'nvfp4' && !nvidiaCardPossible(gpus) ? 'nvidiaOnly' : undefined;
  if (!macCatalogFamilyAllowed(family)) return 'macFamily';
  // setup.py mac_control_setup (the installer the app drives on a Mac) accepts only `--family qwen`.
  return family === 'unsloth' ? 'macInstaller' : undefined;
}

export interface CommunitySetupRequest {
  slug: string; repo: string; revision: string; family: string; quant: string;
  files: CommunityFile[]; mmproj?: CommunityFile; controlVector?: CommunityFile;
}
/** The native run_community_setup request for one entry + quant. Non-Qwen4 families use Strata's official projector. */
export function communitySetupRequest(model: CommunityModel, quant: string): CommunitySetupRequest {
  const info = model.quantInfo[quant];
  if (!info) throw new Error(`${model.name} has no ${quant}`);
  if (model.kind === 'orca') throw new Error('OrcaRouter uses the ORCA.md import');
  return {
    slug: model.slug, repo: model.repo, revision: model.revision, family: model.family, quant,
    files: info.files.map(file => ({ ...file })),
    ...(model.family === 'qwen4' && model.mmproj ? { mmproj: { ...model.mmproj } } : {}),
    ...(model.controlVector ? { controlVector: { ...model.controlVector } } : {}),
  };
}

// ---- Discovery parsing (pure) ------------------------------------------------------------------
const SHARD = /-(\d{5})-of-(\d{5})\.gguf$/i;
const REPO = /^[A-Za-z0-9][A-Za-z0-9._-]{0,95}\/[A-Za-z0-9][A-Za-z0-9._-]{0,95}$/;
const REVISION = /^[0-9a-f]{40}$/;
const SHA = /^[0-9a-f]{64}$/;
export const isRepoId = (repo: string) => REPO.test(repo) && !repo.includes('..');
export const isRevision = (revision: string) => REVISION.test(revision);

/** setup.py GGUF_QUANT / local_model.rs quant_of on a file stem (Unsloth's UD- prefix included).
 * Catalog name UD-IQ4_XS-v31 ends with -v31; Hub file stems stay UD-IQ4_XS (distinguished by shard count). */
const GSQ_QWEN4_QUANTS = new Set(['IQ2_S', 'IQ3_XXS', 'IQ3_S']);
export function quantOfStem(stem: string): string | undefined {
  const lower = stem.toLowerCase();
  const tokens = stem.split('-');
  if (lower.includes('qwen4') && lower.includes('35b-a3b') && lower.includes('gsq-rco')) {
    for (let i = 0; i <= tokens.length - 3; i++) {
      if (tokens[i]!.toLowerCase() === 'gsq' && tokens[i + 1]!.toLowerCase() === 'rco') {
        const q = tokens[i + 2]!.toUpperCase();
        if (GSQ_QWEN4_QUANTS.has(q)) return `GSQ-RCO-${q}`;
      }
    }
  }
  let last = tokens[tokens.length - 1] ?? '';
  let v31 = false;
  if (/^v\d+$/i.test(last) && tokens.length >= 2) {
    v31 = last.toLowerCase() === 'v31';
    last = tokens[tokens.length - 2] ?? '';
  }
  if (!/^([IT]?Q\d+(_[A-Za-z0-9]+)*|BF16|F16|F32)$/i.test(last)) return undefined;
  const udIndex = tokens.length - (v31 ? 3 : 2);
  const ud = udIndex >= 0 && tokens[udIndex]!.toUpperCase() === 'UD';
  const baseUpper = last.toUpperCase();
  if (!ud && !v31 && lower.includes('qwen4') && lower.includes('35b-a3b') && lower.includes('gsq-rco') && GSQ_QWEN4_QUANTS.has(baseUpper)) {
    return `GSQ-RCO-${baseUpper}`;
  }
  const base = `${ud ? 'UD-' : ''}${baseUpper}`;
  return v31 ? `${base}-v31` : base;
}
/** local_model.rs inferred_family, restricted to layouts Strata's installer reads in place. */
export function inferFamily(stem: string, quant: string): string | undefined {
  const lower = stem.toLowerCase();
  if (/(?:^|[-_])ple(?:[-_]|$)/.test(lower)) return undefined;
  const family = quant === 'TQ1_0' || quant === 'TQ2_0'
    ? 'gyro'
    : lower.includes('ornith-1.5') && lower.includes('35b')
      ? 'ornith'
      : lower.includes('qwen4') && lower.includes('35b-a3b')
        ? 'qwen4'
        : lower.includes('qwen3.6')
          ? 'qwen36'
          : lower.includes('swift')
            ? 'swift'
            : quant === 'IQ1_M'
              ? 'coder'
              : quant.startsWith('UD-') || quant === 'Q8_0'
                ? 'unsloth'
                : 'qwen';
  if (!setupSupports(family, quant)) return undefined;
  // GSQ-RCO families need ISTA-DASLab's two-shard layout (shard 2 = the n-gram table); Unsloth's need its UD files.
  if ((family === 'qwen' || family === 'swift' || family === 'coder') && !/gsq-rco/i.test(stem)) return undefined;
  if (family === 'gyro' && !lower.includes('-gyro')) return undefined;
  if (family === 'qwen4' && !(quant.startsWith('UD-') || quant.startsWith('GSQ-RCO-'))) return undefined;
  if (family === 'qwen36' && !lower.includes('35b-a3b')) return undefined;
  if (!['qwen36', 'qwen4', 'ornith'].includes(family) && !lower.includes('flash-next')) return undefined;
  return family;
}

export interface HfTreeEntry { path: string; size?: number; lfs?: { oid?: string; size?: number } }
export interface HfModelInfo { id: string; sha?: string; downloads?: number; likes?: number; lastModified?: string; tags?: string[] }
/** "owner · rest" without the base-model prefix and the -GGUF suffix: rows stay on one line. */
const displayName = (repo: string, label = '') => {
  const [owner, name] = repo.split('/') as [string, string];
  const short = name
    .replace(/^(Huihui-)?(?:Qwen3\.8-Flash-Next|Qwen4-35B-A3B|Qwen3\.6-35B-A3B|Ornith-1\.5-35B(?:-A3B)?)-?/i, '')
    .replace(/[-_]?GGUF$/i, '')
    .replace(/^-+|-+$/g, '');
  if (!short) return label ? `${owner}${label}` : `${owner} · ${name}`;
  return `${owner} · ${short}${label}`;
};
const slugOf = (repo: string) => repo.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 48).replace(/-+$/, '') || 'model';

/** Names that say the weights were pruned or distilled: Strata's pack layout expects all 512 experts per layer. */
const ALTERED = /reap|prun|distill/i;
const AUXILIARY_GGUF = /(?:^|\/)(?:mtp[-_]|.*(?:lora|dflash|patch-|engram|ngram))|(?:^|[-_/])ple(?:[-_.]|$)/i;
const UNCENSORED_REPO = /uncensored|abliterat|heretic|unbound|dealign|no[-_]?refusal/i;

const COMMUNITY_FAMILY_LABEL: Record<string, string> = {
  qwen: '',
  unsloth: ' · Unsloth UD',
  qwen4: ' · Qwen4-35B',
  qwen36: ' · Qwen3.6-35B',
  ornith: ' · Ornith-1.5',
  gyro: ' · Gyro',
};

const plePriority = (sha: string, path: string): number => {
  if (sha === QWEN4_PLE_Q8_SHARD2_SHA) return 5;
  if (sha === QWEN4_PLE_Q5_1_SHA) return 4;
  if (sha === QWEN4_PLE_IQ4_SHA) return 3;
  const lower = path.toLowerCase();
  if (lower.includes('ngram-q8_0')) return 2;
  if (lower.includes('ngram-iq4_nl')) return 1;
  return 0;
};

/**
 * One repository's tree → one community entry per Strata family with every complete, runnable quantization.
 * Rules: complete GGUF or Qwen4 `.strata` build, quant in SUPPORTED_QUANTS and accepted for the inferred family,
 * every shard/companion verified with SHA-256, at least 1 GB in total, and no pruned/distilled/PLE-only naming.
 */
export function communityFromTree(info: HfModelInfo, tree: HfTreeEntry[]): CommunityModel[] {
  if (!isRepoId(info.id) || !info.sha || !isRevision(info.sha) || ALTERED.test(info.id)) return [];
  const safeTree = tree.filter(entry => !entry.path.split('/').some(part => part === '..' || part === '.'));
  const files = safeTree.filter(entry => entry.path.toLowerCase().endsWith('.gguf'));
  const groups = new Map<string, { family: string; quant: string; total: number; shards: Map<number, CommunityFile> }>();
  let vision = false;
  let mmprojFile: CommunityFile | undefined;
  let qwen4RepoPle: { file: CommunityFile; score: number } | undefined;
  let qwen4PleQ4: CommunityFile | undefined;
  let qwen4MtpStrata: { file: CommunityFile; score: number } | undefined;
  let qwen4VisionStrata: CommunityFile | undefined;
  const qwen4TokenizerFiles = new Map<string, CommunityFile>();
  const qwen4StrataTiers = new Map<string, CommunityFile>();

  for (const entry of safeTree) {
    const size = entry.lfs?.size ?? entry.size ?? 0;
    const sha = entry.lfs?.oid && SHA.test(entry.lfs.oid) ? entry.lfs.oid : undefined;
    const lowerPath = entry.path.toLowerCase();
    const name = entry.path.split('/').pop()!;
    const lowerName = name.toLowerCase();

    const tokenizerPin = qwen4TokenizerPin(lowerName);
    if (tokenizerPin && (lowerPath === lowerName || lowerPath === `tokenizer/${lowerName}`) && sha === tokenizerPin.sha256 && size === tokenizerPin.size) {
      qwen4TokenizerFiles.set(lowerName, { path: entry.path, size, sha256: sha });
      continue;
    }
    if (lowerName.endsWith('.gguf') && sha) {
      if (lowerName === 'qwen4-35b-a3b-ple-q4.gguf' && size >= 10e9) {
        qwen4PleQ4 = { path: entry.path, size, sha256: sha };
      }
      if (/^qwen4-35b-a3b-(?:ngram-.*|.*-00002-of-00002)\.gguf$/i.test(lowerName) && size >= 10e9) {
        const score = plePriority(sha, entry.path);
        if (score > 0 && (!qwen4RepoPle || score > qwen4RepoPle.score)) {
          qwen4RepoPle = { file: { path: entry.path, size, sha256: sha }, score };
        }
      }
    }
    if (lowerName.endsWith('.strata') && sha && !ALTERED.test(entry.path)) {
      if (lowerName.includes('vision') && size >= 100e6 && !qwen4VisionStrata) {
        qwen4VisionStrata = { path: entry.path, size, sha256: sha };
        continue;
      }
      if (lowerName.includes('mtp') && size >= 100e6 && size <= 2e9) {
        const score = sha === QWEN4_MTP_STRATA_SHA ? 3 : lowerName.includes('-ptq-') ? 2 : 1;
        if (!qwen4MtpStrata || score > qwen4MtpStrata.score) {
          qwen4MtpStrata = { file: { path: entry.path, size, sha256: sha }, score };
        }
        continue;
      }
      if (lowerName.includes('qwen4') && lowerName.includes('35b-a3b') && !lowerName.includes('loop') && size >= 5e9) {
        const tierMatch = lowerName.match(/(?:^|[-_])(compact|balanced|ultra)(?:[-_.]|$)/i);
        if (tierMatch) {
          const tier = tierMatch[1]![0]!.toUpperCase() + tierMatch[1]!.slice(1).toLowerCase();
          if (!qwen4StrataTiers.has(tier)) qwen4StrataTiers.set(tier, { path: entry.path, size, sha256: sha });
        }
      }
    }
  }

  for (const entry of files) {
    const size = entry.lfs?.size ?? entry.size ?? 0;
    const sha = entry.lfs?.oid && SHA.test(entry.lfs.oid) ? entry.lfs.oid : undefined;
    const name = entry.path.split('/').pop()!;
    if (/^mmproj/i.test(name)) {
      vision = true;
      if (sha && size > 0 && (!mmprojFile || /bf16/i.test(name))) mmprojFile = { path: entry.path, size, sha256: sha };
      continue;
    }
    if (ALTERED.test(entry.path) || AUXILIARY_GGUF.test(entry.path)) continue;
    const shard = name.match(SHARD);
    const stem = shard ? name.slice(0, shard.index) : name.replace(/\.gguf$/i, '');
    const quant = quantOfStem(stem);
    if (!quant || !(SUPPORTED_QUANTS as readonly string[]).includes(quant)) continue;
    const family = inferFamily(stem, quant);
    if (!family) continue;
    const total = shard ? Number(shard[2]) : 1;
    if (family === 'qwen4' && total !== 2) continue;
    if ((family === 'qwen36' || family === 'gyro' || family === 'ornith') && total !== 1) continue;
    const key = `${entry.path.slice(0, entry.path.length - name.length)}${stem}`;
    const group = groups.get(key) ?? { family, quant, total, shards: new Map() };
    group.shards.set(shard ? Number(shard[1]) : 1, { path: entry.path, size, ...(sha ? { sha256: sha } : {}) });
    groups.set(key, group);
  }
  const byFamily = new Map<string, Record<string, CommunityQuant>>();
  for (const group of groups.values()) {
    if (group.family === 'qwen4' && group.quant.startsWith('GSQ-RCO-') && group.total === 2 && group.shards.size === 1 && group.shards.has(1)) {
      group.shards.set(2, qwen4RepoPle?.file ?? OFFICIAL_QWEN4_PLE_Q8_SHARD2);
    }
    if (group.shards.size !== group.total || group.total > 8) continue;
    const ordered = [...group.shards.entries()].sort((a, b) => a[0] - b[0]).map(([, file]) => file);
    if (ordered.some(file => !file.sha256) || ordered.reduce((sum, file) => sum + file.size, 0) < 1e9) continue;
    const quantInfo = byFamily.get(group.family) ?? {};
    if (quantInfo[group.quant]) continue;   // the first complete set of a quant wins
    quantInfo[group.quant] = quantEntry(ordered, group.family, group.quant);
    byFamily.set(group.family, quantInfo);
  }
  if (qwen4StrataTiers.size > 0 && qwen4PleQ4) {
    const quantInfo = byFamily.get('qwen4') ?? {};
    for (const tier of ['Compact', 'Balanced', 'Ultra']) {
      const tierFile = qwen4StrataTiers.get(tier);
      if (!tierFile || quantInfo[tier]) continue;
      const ordered = [
        tierFile,
        qwen4PleQ4,
        ...(qwen4MtpStrata ? [qwen4MtpStrata.file] : []),
        // setup.py converts the runtime tokenizer from all four HF files (#290): a repo carrying
        // fewer is completed per file from the official ones, keeping the file it has.
        ...Object.keys(QWEN4_TOKENIZER_FILES).map(name =>
          qwen4TokenizerFiles.get(name) ?? OFFICIAL_QWEN4_TOKENIZER_FILES.find(file => file.path === `tokenizer/${name}`)!),
      ];
      quantInfo[tier] = quantEntry(ordered, 'qwen4', tier);
    }
    if (Object.keys(quantInfo).length > 0) byFamily.set('qwen4', quantInfo);
  }
  const entries: CommunityModel[] = [];
  const risks: CommunityRisk[] = UNCENSORED_REPO.test(info.id) ? ['unverified', 'noGuardrails'] : ['unverified'];
  for (const [family, quantInfo] of byFamily) {
    const quants = (SETUP_FAMILY_QUANTS[family] ?? []).filter(quant => quantInfo[quant]);
    if (!quants.length) continue;
    const suffix = family === 'qwen' ? '' : `-${family}`;
    const slug = `${slugOf(info.id).slice(0, 48 - suffix.length).replace(/-+$/, '')}${suffix}`;
    const label = COMMUNITY_FAMILY_LABEL[family] ?? ` · ${family[0]!.toUpperCase()}${family.slice(1)}`;
    const isQwen4Strata = family === 'qwen4' && quants.every(q => q === 'Compact' || q === 'Balanced' || q === 'Ultra');
    const chosenMmproj = family === 'qwen4' ? (isQwen4Strata ? qwen4VisionStrata : mmprojFile) : undefined;
    const images = family === 'qwen4' ? !!chosenMmproj : vision && family !== 'coder';
    entries.push({
      id: `hf:${info.id}@${family}`, slug, name: displayName(info.id, label), repo: info.id, revision: info.sha, family, kind: 'gsq-rco',
      images, ...(chosenMmproj ? { mmproj: chosenMmproj } : {}),
      quants, quantInfo, risks,
      source: 'discovered', downloads: info.downloads, likes: info.likes, updatedAt: info.lastModified,
    });
  }
  return entries;
}

/** Repositories the list already covers (official makers and the built-in entries) are not rediscovered. */
export const OFFICIAL_REPO_OWNERS = ['ISTA-DASLab', 'ukisai', 'unsloth', 'Qwen', 'nvidia', 'strata-engine', 'Maximilian228'];
export const OFFICIAL_REPOS = ['agentionai/Qwen3.8-Flash-Next-Gyro-GGUF'];
export function isKnownRepo(repo: string): boolean {
  const owner = repo.split('/')[0]!.toLowerCase();
  const lowerRepo = repo.toLowerCase();
  return OFFICIAL_REPO_OWNERS.some(item => item.toLowerCase() === owner)
    || OFFICIAL_REPOS.some(item => item.toLowerCase() === lowerRepo)
    || BUILTIN_COMMUNITY_MODELS.some(model => model.repo.toLowerCase() === lowerRepo);
}

/** Built-ins first, then discovered entries by downloads; Mac keeps only qwen/unsloth families. */
export function mergeCommunityModels(discovered: CommunityModel[], platform: RuntimePackagePlatform): CommunityModel[] {
  const extra = discovered.filter(model => !isKnownRepo(model.repo)).sort((a, b) => (b.downloads ?? 0) - (a.downloads ?? 0));
  const all = [...BUILTIN_COMMUNITY_MODELS, ...extra];
  return platform === 'macos' ? all.filter(model => model.source === 'builtin' || macCatalogFamilyAllowed(model.family)) : all;
}
