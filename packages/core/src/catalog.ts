/** Snapshot of official setup.py MODELS / FAMILIES / OWN_PATH_FAMILIES.
 * Checked against Niko1221/Strata v0.2.11 (docs/MODELS.md, setup.py MODELS / OWN_PATH_FAMILIES).
 * Qwen4-35B-A3B 自 Strata 0.2.26 发布，来源 strata_control/qwen4_family.py + qwen4_fit.py。
 * Ling-3.2-Air 自 Strata 0.2.25 发布，来源 strata_control/ling32_family.py + data/ling32-sources.json。
 * NemoChonk-Nano-95B-A7B 自 Strata 0.2.35 发布，来源 strata_control/nemochonk_family.py + nemochonk_fit.py + data/nemochonk-sources.json。
 * Meta Muse-Glimmer 1.5 30B 自 Strata 0.2.38 发布，来源 strata_control/glimmer_family.py + glimmer_fit.py + data/glimmer-sources.json。
 * Runtime versions can differ; qwen36 needs >= 0.1.45; Unsloth v3.1 needs >= 0.1.57; UD-Q5/Q6 need >= 0.1.44; qwen4 needs >= 0.1.74 (strata-q4-lite; GSQ-RCO builds need >= 0.1.76 and Strata 0.2.29). */
export const UPSTREAM_REVISION = 'c3b3f5035506f3e966f1b4b7b188aeaabae92f1d';
export type CatalogFamily = 'qwen' | 'swift' | 'coder' | 'unsloth' | 'qwen36' | 'deepseek41' | 'nvfp4' | 'qwen4' | 'ling32' | 'nemochonk' | 'glimmer';
export type CatalogQuantBackend = 'nvidia' | 'amd';
/** Official catalog families currently marked experimental in Manager (shown on older Strata releases with an update gate and badge). */
export const EXPERIMENTAL_CATALOG_FAMILIES: readonly CatalogFamily[] = [];
export const isExperimentalCatalogFamily = (family: string): boolean =>
  (EXPERIMENTAL_CATALOG_FAMILIES as readonly string[]).includes(family);
export interface CatalogQuantInfo {
  downloadGB: number;
  ramGB: number;
  experimental?: boolean;
  nvidiaOnly?: boolean;
  visionUntested?: boolean;
  /** Minimum Strata engine for this quant (semver), from setup.py MODELS[*].engine. */
  minEngine?: string;
  /** Never the automatic pick (dsv41_fit.recommend never returns it); shown with 「仅手动选择」. */
  manualOnly?: boolean;
  /** Perplexity loss against the full model (dsv41_fit ISTA_SETS[*].ppl), shown as quality. */
  qualityLoss?: string;
  /** GB of routed experts (dsv41_fit ISTA_SETS[*].experts_gb): all of them fit in RAM at experts + 9 GB. */
  expertsGB?: number;
  /** Strata release (setup.py PRODUCT_VERSION) whose installer first takes this quant; hidden for an older or unknown release. */
  minRelease?: string;
  /** What upstream says of the quality when it has no measured perplexity (dsv41_fit ISTA_SETS[*].quality, release notes). */
  qualityNote?: { zh: string; en: string };
  /** setup.py MODELS[*].prepare_gb: GB the one-time conversion on this PC writes (NVFP4-QAD, tools/nvfp4_local_pack.py prepare). */
  prepareGB?: number;
  /** Extra disk written on this PC beyond the download (GB = 10^9 bytes), from upstream qwen4_family.GGUF_QUANTS[*].extra_gb (trunk view + iq_pack + MTP runtime). */
  extraDiskGB?: number;
  /** GPU backends whose engine kernels support this quant (e.g. Qwen4 GSQ-RCO in Strata 0.2.29: NVIDIA / AMD only). */
  backends?: readonly CatalogQuantBackend[];
}
export interface CatalogShapeEngine {
  /** Upstream shape directory name under `<components>/shapes/<shape>`, e.g. `q4_lite`. */
  shape: string;
  /** User-facing component label, e.g. `strata-q4-lite`. */
  label: string;
}

export interface CatalogModel {
  id: string;
  family: CatalogFamily;
  name: string;
  quants: string[];
  images: boolean;
  source: string;
  snapshotDate: string;
  /** Minimum Strata engine version that can install/run this family (semver). */
  minEngine?: string;
  /** Shape engine component that owns this family's `minEngine` gate instead of the main `strata-engine`. */
  shapeEngine?: CatalogShapeEngine;
  /** Minimum Strata release (setup.py PRODUCT_VERSION, not the engine build) that ships this family's installer. */
  minRelease?: string;
  /** Fixed launch context (the installer accepts no other); the download page shows no context choice. */
  fixedContext?: number;
  /** Preferred default context when the family is not locked to `fixedContext` (defaults to 32768 when omitted). */
  defaultContext?: number;
  /**
   * From this Strata release on, `fixedContext` is only the default: the installer takes the family's own context
   * choices (DeepSeek: deepseek41-context, 8K to 1M). Older or unknown releases keep the fixed context.
   */
  contextChoicesRelease?: string;
  quantInfo: Record<string, CatalogQuantInfo>;
}

const source = `https://github.com/Niko1221/Strata/blob/${UPSTREAM_REVISION}/setup.py`;
const DEEPSEEK41_SOURCE = 'https://github.com/Niko1221/Strata/blob/v0.2.9/setup.py';
const QWEN4_SOURCE = 'https://github.com/Niko1221/Strata/blob/v0.2.29/terminal/strata_control/qwen4_family.py';
const LING32_SOURCE = 'https://github.com/Niko1221/Strata/blob/v0.2.27/terminal/strata_control/ling32_family.py';
const NEMOCHONK_SOURCE = 'https://github.com/Niko1221/Strata/blob/v0.2.36/terminal/strata_control/nemochonk_family.py';
const GLIMMER_SOURCE = 'https://github.com/Niko1221/Strata/blob/v0.2.38/terminal/strata_control/glimmer_family.py';
const snapshotDate = '2026-11-05';
export const MODEL_CATALOG: CatalogModel[] = [
  { id: 'qwen', family: 'qwen', name: 'Qwen3.8-Flash-Next', quants: ['Q2_0', 'IQ2_XS', 'IQ3_XXS', 'IQ3_S'], images: true, source, snapshotDate,
    quantInfo: { Q2_0: { downloadGB: 66.4, ramGB: 48 }, IQ2_XS: { downloadGB: 68, ramGB: 48 }, IQ3_XXS: { downloadGB: 75.8, ramGB: 60 }, IQ3_S: { downloadGB: 83.6, ramGB: 62 } } },
  { id: 'swift', family: 'swift', name: 'Swift 1.5', quants: ['IQ2_XS', 'IQ3_XXS', 'IQ3_S'], images: true, source, snapshotDate,
    quantInfo: { IQ2_XS: { downloadGB: 68, ramGB: 48 }, IQ3_XXS: { downloadGB: 75.8, ramGB: 60 }, IQ3_S: { downloadGB: 83.6, ramGB: 62 } } },
  { id: 'coder', family: 'coder', name: 'Qwen3.8-Flash-Next Coder', quants: ['IQ1_M'], images: true, source, snapshotDate,
    quantInfo: { IQ1_M: { downloadGB: 58.4, ramGB: 32 } } },
  // Unsloth: setup.py MODELS — download_gb / ram_gb. Dynamic v3.1 (engine 0.1.57, Strata 0.2.11): seven new sets;
  // UD-IQ4_XS-v31 is a new catalog name (Hub files still named UD-IQ4_XS, four shards); old UD-IQ4_XS stays three shards.
  // Vision on for all (setup vision: True). UD-Q4_K_XL historical Manager flags kept.
  { id: 'unsloth', family: 'unsloth', name: 'Qwen3.8-Flash-Next (Unsloth)', quants: [
      'UD-IQ1_M', 'UD-Q2_0', 'UD-IQ2_XS', 'UD-Q2_K_XL', 'UD-IQ3_XXS', 'UD-Q3_K_XL', 'UD-IQ4_XS-v31',
      'UD-IQ4_XS', 'UD-Q4_K_XL', 'UD-Q5_K_XL', 'UD-Q6_K_XL', 'Q8_0',
    ], images: true, source, snapshotDate,
    quantInfo: {
      'UD-IQ1_M': { downloadGB: 68.0, ramGB: 48, minEngine: '0.1.57' },
      'UD-Q2_0': { downloadGB: 70.5, ramGB: 48, minEngine: '0.1.57' },
      'UD-IQ2_XS': { downloadGB: 75.8, ramGB: 48, minEngine: '0.1.57' },
      'UD-Q2_K_XL': { downloadGB: 79.6, ramGB: 48, minEngine: '0.1.57' },
      'UD-IQ3_XXS': { downloadGB: 83.6, ramGB: 48, minEngine: '0.1.57' },
      'UD-Q3_K_XL': { downloadGB: 89.5, ramGB: 48, minEngine: '0.1.57' },
      'UD-IQ4_XS-v31': { downloadGB: 93.7, ramGB: 48, minEngine: '0.1.57' },
      'UD-IQ4_XS': { downloadGB: 93.7, ramGB: 48 },
      'UD-Q4_K_XL': { downloadGB: 111.3, ramGB: 48, experimental: true, nvidiaOnly: true, visionUntested: true },
      'UD-Q5_K_XL': { downloadGB: 158.3, ramGB: 108, minEngine: '0.1.44' },
      'UD-Q6_K_XL': { downloadGB: 169.2, ramGB: 118, minEngine: '0.1.44' },
      Q8_0: { downloadGB: 188.2, ramGB: 136, minEngine: '0.1.38' },
    } },
  // OWN_PATH_FAMILIES qwen36: Unsloth MTP GGUFs, single file, no pack/MTP draft fetch.
  // Sizes: QWEN36_FILES bytes / 1e9; RAM: OWN_PATH_FAMILIES.models[*].ram_gb; engine MIN_ENGINE (0,1,45).
  { id: 'qwen36', family: 'qwen36', name: 'Qwen3.6-35B-A3B', quants: ['UD-Q4_K_XL', 'UD-Q6_K_XL', 'Q8_0'], images: true, source, snapshotDate, minEngine: '0.1.45',
    quantInfo: { 'UD-Q4_K_XL': { downloadGB: 22.9, ramGB: 32 }, 'UD-Q6_K_XL': { downloadGB: 32.6, ramGB: 44 }, Q8_0: { downloadGB: 37.8, ramGB: 52 } } },
  // Strata v0.2.5+ setup.py --family deepseek41 (IST-DAS sets) and strata_control/dsv41_fit.py ISTA_SETS, checked at v0.2.6.
  // downloadGB: four shards + the shared Engram table, meta and DSpark drafter (downloaded once for every set) / 1e9.
  // ramGB: ISTA_SETS[*].ram_ok_gb (below it the experts are read from the SSD: slow, still allowed). Text only.
  // Context: 8K on 0.2.5/0.2.6; Strata 0.2.7 (dsv41_context.py) takes 8K to 1M, 8K stays the default.
  // Strata 0.2.9 (#4814): Unsloth's UD-IQ1_S / UD-IQ1_M (setup.py DSV41_UD_FILES, dsv41_fit ISTA_SETS["UD-IQ1_*"]): shards 1-4 + the
  // shared Engram and DSpark (their shard 5 is the Engram; no metadata shard of their own). recommend() never returns them.
  { id: 'deepseek41', family: 'deepseek41', name: 'DeepSeek-V4.1-Flash', quants: ['IST-DAS-2.00bpw', 'IST-DAS-1.75bpw', 'IST-DAS-2.25bpw', 'UD-IQ1_S', 'UD-IQ1_M'], images: false,
    source: DEEPSEEK41_SOURCE, snapshotDate: '2026-10-26', minRelease: '0.2.5', fixedContext: 8192, contextChoicesRelease: '0.2.7',
    quantInfo: {
      'IST-DAS-2.00bpw': { downloadGB: 256.8, ramGB: 40, expertsGB: 132.07, qualityLoss: '+15.5%' },
      'IST-DAS-1.75bpw': { downloadGB: 239.3, ramGB: 34, expertsGB: 114.56, qualityLoss: '+21%' },
      'IST-DAS-2.25bpw': { downloadGB: 273.8, ramGB: 44, expertsGB: 149.06, qualityLoss: '+7.3%', manualOnly: true },
      'UD-IQ1_S': { downloadGB: 241.0, ramGB: 36, expertsGB: 115.23, manualOnly: true, minRelease: '0.2.9',
        qualityNote: { zh: 'Unsloth 最小的动态量化，与 IST-DAS 1.75 bpw 同等大小；上游未测困惑度，任务测试 61 项答对 53 项（IST-DAS 2.25 为 56 项），尚未在 Windows 和 Strix Halo 上测试。', en: 'Unsloth\'s smallest dynamic quant, the size of IST-DAS 1.75 bpw; upstream has not measured its perplexity; 53 of 61 test tasks right (IST-DAS 2.25: 56); not yet tested on Windows or Strix Halo.' } },
      'UD-IQ1_M': { downloadGB: 258.4, ramGB: 40, expertsGB: 132.21, manualOnly: true, minRelease: '0.2.9',
        qualityNote: { zh: 'Unsloth 的下一档动态量化，与 IST-DAS 2.00 bpw 同等大小；上游未测困惑度，任务测试 61 项答对 53 项（IST-DAS 2.25 为 56 项），尚未在 Windows 和 Strix Halo 上测试。', en: 'Unsloth\'s next dynamic quant, the size of IST-DAS 2.00 bpw; upstream has not measured its perplexity; 53 of 61 test tasks right (IST-DAS 2.25: 56); not yet tested on Windows or Strix Halo.' } },
    } },
  // setup.py FAMILIES nvfp4 (ready: True) + MODELS NVFP4 / NVFP4-NVIDIA / NVFP4-QAD. Ready-made packs, downloaded as the pinned
  // NVFP4_REPOS file lists (not GGUF shards); NVFP4-QAD is NVIDIA's FP4-Local checkpoint, converted once on this PC
  // (prepare "fp4-local", ~20-40 min, prepare_gb 110). NVIDIA only: setup's menu leaves it out on AMD/Intel (menu_families).
  // ramGB: ram_gb (every expert in RAM; below it setup keeps the most-used ones, --resident-budget-gib). Vision: True.
  { id: 'nvfp4', family: 'nvfp4', name: 'Qwen3.8-Flash-Next (NVFP4)', quants: ['NVFP4', 'NVFP4-NVIDIA', 'NVFP4-QAD'], images: true, source, snapshotDate: '2026-11-07', minEngine: '0.1.44',
    quantInfo: {
      NVFP4: { downloadGB: 128.0, ramGB: 80, nvidiaOnly: true, minEngine: '0.1.44',
        qualityNote: { zh: '三个 NVFP4 版本里质量最好（Strata 用 GPTQ 转换）。RTX 50 有 FP4 张量核心，其它 NVIDIA 卡按 8-bit 精度运行。', en: 'Best quality of the three NVFP4 versions (GPTQ). RTX 50 has FP4 tensor cores; other NVIDIA cards run it at 8-bit precision.' } },
      'NVFP4-NVIDIA': { downloadGB: 128.0, ramGB: 80, nvidiaOnly: true, minEngine: '0.1.44',
        qualityNote: { zh: 'NVIDIA 官方 NVFP4 checkpoint 的转换版，大小和速度与 NVFP4 相同。', en: "NVIDIA's own NVFP4 checkpoint, converted; the same size and speed as NVFP4." } },
      'NVFP4-QAD': { downloadGB: 102.2, ramGB: 80, nvidiaOnly: true, minEngine: '0.1.45', prepareGB: 110,
        qualityNote: { zh: 'NVIDIA 为 FP4 训练的版本（FP4-Local），短提示略快。', en: "NVIDIA's FP4-trained checkpoint (FP4-Local), slightly faster on short prompts." } },
    } },
  // Strata 0.2.26+ Qwen4-35B-A3B (upstream --family qwen4-35b-a3b; checked against v0.2.29 tag c9eea967 terminal/strata_control/qwen4_family.py + qwen4_fit.py + terminal/setup.py).
  // Engine: component strata-q4-lite (0.1.74+ for .strata / Unsloth UD tiers; 0.1.76+ for GSQ-RCO builds per ENGINE_FEATURE_MIN["gsq_rco"]).
  // App release floor: 0.2.26+ for family; 0.2.29+ for GSQ-RCO builds per APP_FEATURE_MIN["gsq_rco"]. Vision is off in Manager.
  // GSQ-RCO builds (ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF @ 57c1c9fe6aeb68330d48cbe970f17e514896ba88, files at repo root):
  //   shared PLE Q8_0 shard2: Qwen4-35B-A3B-UD-Q6_K_XL-00002-of-00002.gguf (21_760_487_616 B, sha256 537fac733dd303202d4d13e517fd27eb0726b4e6452a45ae6540fa5db067ba0e)
  //   shared mmproj: mmproj-BF16.gguf (902_822_144 B, sha256 db3ccef727493272bd338ca87a3e186caaf5fe442118de1c561f7e07ac15a70e)
  //   upstream run_env (STRATA_SPEC_COST=1 on GSQ-RCO-IQ2_S and GSQ-RCO-IQ3_S; none on GSQ-RCO-IQ3_XXS) is written by upstream setup.py at install time, not by Manager.
  //   upstream ple_extra BF16 (Qwen4-35B-A3B-ngram-BF16.gguf, 40.96 GB) is not downloaded by Strata and not counted here.
  //   v0.2.29 backends=("cuda", "hip"): NVIDIA / AMD only (Intel SYCL and Metal have no kernels in 0.2.29).
  // downloadGB (GB = 10^9 bytes):
  //   .strata = BUILD_BYTES + PLE Q4 (11.520 GB) + MTP (0.375 GB) + Vision (0.893 GB) (Loop 0.147 GB excluded by default)
  //   UD GGUF = GGUF_QUANTS[*].shard1 + shard2 PLE IQ4_NL (11.520 GB) + mmproj-BF16.gguf (0.903 GB)
  //   GSQ-RCO = GGUF_QUANTS[*].shard1 + shard2 PLE Q8_0 (21.760 GB) + mmproj-BF16.gguf (0.903 GB)
  // ramGB (upstream setup.py MODELS[*].ram_gb):
  //   .strata = ceil(qwen4_fit.disk_gb(build, "Q4", False, False, False)) = ceil((BUILD_BYTES + PLE_Q4) / 1e9)
  //   GGUF    = ceil((GGUF_QUANTS[*].shard1 + GGUF_PLE_SHARDS[ple]) / 1e9)
  // extraDiskGB (upstream qwen4_family.GGUF_QUANTS[*].extra_gb): trunk view + iq_pack + MTP runtime written on disk beyond the download.
  { id: 'qwen4', family: 'qwen4', name: 'Qwen4-35B-A3B',
    quants: ['Compact', 'Balanced', 'Ultra', 'UD-Q4_K_XL', 'UD-IQ4_XS', 'UD-IQ3_XXS', 'GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S'],
    images: false, source: QWEN4_SOURCE, snapshotDate: '2026-12-10', minRelease: '0.2.26', minEngine: '0.1.74',
    shapeEngine: { shape: 'q4_lite', label: 'strata-q4-lite' },
    quantInfo: {
      Compact: {
        // (11_489_329_152 + 11_520_226_288 + 375_226_368 + 893_190_144) / 1e9 = 24.278; ceil((11_489_329_152 + 11_520_226_288) / 1e9) = 24
        downloadGB: 24.28, ramGB: 24, minEngine: '0.1.74',
        qualityNote: {
          zh: 'Strata 官方 .strata 最小档（11.49 GB + 配套 PLE Q4 / MTP / Vision)，上游三档中最小；Intel Arc 目前只能用 Unsloth UD GGUF。来源：strata_control/qwen4_family.py。',
          en: 'Smallest official .strata build (11.49 GB + PLE Q4 / MTP / Vision), the smallest of upstream\'s three tiers; Intel Arc currently only runs the Unsloth UD GGUF builds. Source: strata_control/qwen4_family.py.',
        },
      },
      Balanced: {
        // (22_636_199_936 + 11_520_226_288 + 375_226_368 + 893_190_144) / 1e9 = 35.425; ceil((22_636_199_936 + 11_520_226_288) / 1e9) = 35
        downloadGB: 35.42, ramGB: 35, minEngine: '0.1.74',
        qualityNote: {
          zh: 'Strata 官方 .strata 中档（22.64 GB + 配套 PLE Q4 / MTP / Vision)，上游三档中的中档；Intel Arc 目前只能用 Unsloth UD GGUF。来源：strata_control/qwen4_family.py。',
          en: 'Middle official .strata build (22.64 GB + PLE Q4 / MTP / Vision), the middle of upstream\'s three tiers; Intel Arc currently only runs the Unsloth UD GGUF builds. Source: strata_control/qwen4_family.py.',
        },
      },
      Ultra: {
        // (28_078_309_376 + 11_520_226_288 + 375_226_368 + 893_190_144) / 1e9 = 40.867; ceil((28_078_309_376 + 11_520_226_288) / 1e9) = 40
        downloadGB: 40.87, ramGB: 40, minEngine: '0.1.74',
        qualityNote: {
          zh: 'Strata 官方 .strata 最高质量档（28.08 GB + 配套 PLE Q4 / MTP / Vision)，上游三档中的最高质量档；Intel Arc 目前只能用 Unsloth UD GGUF。来源：strata_control/qwen4_family.py。',
          en: 'Highest-quality official .strata build (28.08 GB + PLE Q4 / MTP / Vision), the highest-quality of upstream\'s three tiers; Intel Arc currently only runs the Unsloth UD GGUF builds. Source: strata_control/qwen4_family.py.',
        },
      },
      'UD-Q4_K_XL': {
        // (24_719_106_144 + 11_520_258_240 + 902_822_144) / 1e9 = 37.142; ceil((24_719_106_144 + 11_520_258_240) / 1e9) = 37; extra_gb = 27.0
        downloadGB: 37.14, ramGB: 37, extraDiskGB: 27.0,
        qualityNote: {
          zh: 'Unsloth 默认动态量化 GGUF（24.72 GB + 共用 PLE 11.52 GB + mmproj 0.90 GB），安装时另写约 27 GB（trunk view + iq_pack + MTP 运行时）；Intel Arc 目前只能用 UD GGUF 档。来源：strata_control/qwen4_family.py GGUF_QUANTS。',
          en: 'Default Unsloth dynamic GGUF (24.72 GB + shared PLE 11.52 GB + mmproj 0.90 GB); install writes ~27 GB extra (trunk view + iq_pack + MTP runtime). Intel Arc currently only runs the UD GGUF builds. Source: strata_control/qwen4_family.py GGUF_QUANTS.',
        },
      },
      'UD-IQ4_XS': {
        // (20_516_282_464 + 11_520_258_240 + 902_822_144) / 1e9 = 32.939; ceil((20_516_282_464 + 11_520_258_240) / 1e9) = 33; extra_gb = 23.0
        downloadGB: 32.94, ramGB: 33, extraDiskGB: 23.0,
        qualityNote: {
          zh: 'Unsloth 动态量化 GGUF（20.52 GB + 共用 PLE 11.52 GB + mmproj 0.90 GB），更快、可完整放入 24 GB 显卡，安装时另写约 23 GB；Intel Arc 目前只能用 UD GGUF 档。来源：strata_control/qwen4_family.py GGUF_QUANTS。',
          en: 'Unsloth dynamic GGUF (20.52 GB + shared PLE 11.52 GB + mmproj 0.90 GB), faster and fits fully on a 24 GB GPU; install writes ~23 GB extra. Intel Arc currently only runs the UD GGUF builds. Source: strata_control/qwen4_family.py GGUF_QUANTS.',
        },
      },
      'UD-IQ3_XXS': {
        // (17_214_963_808 + 11_520_258_240 + 902_822_144) / 1e9 = 29.638; ceil((17_214_963_808 + 11_520_258_240) / 1e9) = 29; extra_gb = 19.5
        downloadGB: 29.64, ramGB: 29, extraDiskGB: 19.5,
        qualityNote: {
          zh: 'Unsloth 最小动态量化 GGUF（17.21 GB + 共用 PLE 11.52 GB + mmproj 0.90 GB），面向 12–16 GB 显卡，安装时另写约 19.5 GB；Intel Arc 目前只能用 UD GGUF 档。来源：strata_control/qwen4_family.py GGUF_QUANTS。',
          en: 'Smallest Unsloth dynamic GGUF (17.21 GB + shared PLE 11.52 GB + mmproj 0.90 GB), for 12–16 GB GPUs; install writes ~19.5 GB extra. Intel Arc currently only runs the UD GGUF builds. Source: strata_control/qwen4_family.py GGUF_QUANTS.',
        },
      },
      'GSQ-RCO-IQ2_S': {
        // repo: ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF @ 57c1c9fe6aeb68330d48cbe970f17e514896ba88 (root)
        // shard1: Qwen4-35B-A3B-GSQ-RCO-IQ2_S-00001-of-00002.gguf (13_386_391_840 B, sha256 d7d93422aa6c6dc9b98aec2e641f4d623c01345e51a7252056694c794e09af11)
        // (13_386_391_840 + 21_760_487_616 + 902_822_144) / 1e9 = 36.0497016 -> 36.05; ceil((13_386_391_840 + 21_760_487_616) / 1e9) = 36
        // extra_gb = 15.5; vram_min_gib = 14.0; upstream run_env STRATA_SPEC_COST=1 (written by upstream setup, not Manager)
        downloadGB: 36.05, ramGB: 36, extraDiskGB: 15.5, minEngine: '0.1.76', minRelease: '0.2.29', backends: ['nvidia', 'amd'],
        qualityNote: {
          zh: 'ISTA-DASLab 的 GSQ-RCO GGUF，2.75 bits/权重，文件内自带草稿层（MTP）；下载 36.05 GB = 主文件 13.39 GB + 共用 PLE 表 21.76 GB + mmproj 0.90 GB；安装时另写约 15.5 GB；完整放入显存约需 14 GB 显存；仅 NVIDIA / AMD；需要 strata-q4-lite 0.1.76 与 Strata 0.2.29；上游标注为社区支持。来源：strata_control/qwen4_family.py GGUF_QUANTS。',
          en: 'ISTA-DASLab GSQ-RCO GGUF, 2.75 bits/weight, with built-in draft layer (MTP); 36.05 GB download = 13.39 GB primary file + 21.76 GB shared PLE table + 0.90 GB mmproj; install writes ~15.5 GB extra; ~14 GB VRAM to hold the trunk on GPU; NVIDIA / AMD only; requires strata-q4-lite 0.1.76 and Strata 0.2.29; marked community-supported upstream. Source: strata_control/qwen4_family.py GGUF_QUANTS.',
        },
      },
      'GSQ-RCO-IQ3_XXS': {
        // repo: ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF @ 57c1c9fe6aeb68330d48cbe970f17e514896ba88 (root)
        // shard1: Qwen4-35B-A3B-GSQ-RCO-IQ3_XXS-00001-of-00002.gguf (15_537_914_144 B, sha256 6c9edd5ee7913f23bb57160408b0f9c7acf9d92354b84dcaba7bdbc0a0e5b033)
        // (15_537_914_144 + 21_760_487_616 + 902_822_144) / 1e9 = 38.201223904 -> 38.20; ceil((15_537_914_144 + 21_760_487_616) / 1e9) = 38
        // extra_gb = 17.5; vram_min_gib = 16.0; no upstream run_env
        downloadGB: 38.2, ramGB: 38, extraDiskGB: 17.5, minEngine: '0.1.76', minRelease: '0.2.29', backends: ['nvidia', 'amd'],
        qualityNote: {
          zh: 'ISTA-DASLab 的 GSQ-RCO GGUF，3.25 bits/权重，文件内自带草稿层（MTP）；下载 38.20 GB = 主文件 15.54 GB + 共用 PLE 表 21.76 GB + mmproj 0.90 GB；安装时另写约 17.5 GB；完整放入显存约需 16 GB 显存；仅 NVIDIA / AMD；需要 strata-q4-lite 0.1.76 与 Strata 0.2.29；上游标注为社区支持。来源：strata_control/qwen4_family.py GGUF_QUANTS。',
          en: 'ISTA-DASLab GSQ-RCO GGUF, 3.25 bits/weight, with built-in draft layer (MTP); 38.20 GB download = 15.54 GB primary file + 21.76 GB shared PLE table + 0.90 GB mmproj; install writes ~17.5 GB extra; ~16 GB VRAM to hold the trunk on GPU; NVIDIA / AMD only; requires strata-q4-lite 0.1.76 and Strata 0.2.29; marked community-supported upstream. Source: strata_control/qwen4_family.py GGUF_QUANTS.',
        },
      },
      'GSQ-RCO-IQ3_S': {
        // repo: ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF @ 57c1c9fe6aeb68330d48cbe970f17e514896ba88 (root)
        // shard1: Qwen4-35B-A3B-GSQ-RCO-IQ3_S-00001-of-00002.gguf (16_613_949_728 B, sha256 4177fa7433d4f4d98a079d2520ae85316151ed883b2a2f2fd1ab05d18c2d73c6)
        // (16_613_949_728 + 21_760_487_616 + 902_822_144) / 1e9 = 39.277259488 -> 39.28; ceil((16_613_949_728 + 21_760_487_616) / 1e9) = 39
        // extra_gb = 19.5 (upstream estimate scaled from IQ3_XXS); vram_min_gib = 18.0 (upstream estimate); upstream run_env STRATA_SPEC_COST=1 (written by upstream setup, not Manager)
        downloadGB: 39.28, ramGB: 39, extraDiskGB: 19.5, minEngine: '0.1.76', minRelease: '0.2.29', backends: ['nvidia', 'amd'],
        qualityNote: {
          zh: 'ISTA-DASLab 的 GSQ-RCO GGUF，3.50 bits/权重，文件内自带草稿层（MTP）；下载 39.28 GB = 主文件 16.61 GB + 共用 PLE 表 21.76 GB + mmproj 0.90 GB；安装时另写约 19.5 GB（上游估算）；完整放入显存约需 18 GB 显存（上游估算）；仅 NVIDIA / AMD；需要 strata-q4-lite 0.1.76 与 Strata 0.2.29；上游标注为社区支持。来源：strata_control/qwen4_family.py GGUF_QUANTS。',
          en: 'ISTA-DASLab GSQ-RCO GGUF, 3.50 bits/weight, with built-in draft layer (MTP); 39.28 GB download = 16.61 GB primary file + 21.76 GB shared PLE table + 0.90 GB mmproj; install writes ~19.5 GB extra (upstream estimate); ~18 GB VRAM to hold the trunk on GPU (upstream estimate); NVIDIA / AMD only; requires strata-q4-lite 0.1.76 and Strata 0.2.29; marked community-supported upstream. Source: strata_control/qwen4_family.py GGUF_QUANTS.',
        },
      },
    } },
  // Strata 0.2.25+ inclusionAI Ling-3.2-Air (upstream --family ling-3.2-air; checked against v0.2.27 strata_control/ling32_family.py + data/ling32-sources.json).
  // HF repo: strata-engine/Ling-3.2-Air-Strata (ref sha d19a803a0d8edcc790151d26cad558a73b6dc556, note only).
  // Engine: component strata-ling32 (shape "ling32", 0.1.73), installed by upstream setup; no minEngine set here.
  // Mac: hidden in Manager (macCatalogFamilyAllowed keeps qwen/unsloth only) because Manager's Mac flow pins engine 0.1.47 and does not install shape engines; upstream Metal engine recommends >= 120 GiB memory (METAL_MIN_RAM_GIB=120.0).
  // Vision: off in Manager (images: false; upstream passes --vision FILE in args instead of config.vision); download set counts model + MTP only (excludes Vision 869,351,424 B).
  // downloadGB (GB = 10^9 bytes): (86_845_456_384 + 990_724_096) / 1e9 = 87.83618048 -> 87.84.
  // ramGB: 16 from upstream setup.py LING32_FAMILIES models.SQ-96.ram_gb.
  // Split-join disk peak: 131_942_612_992 + 990_724_096 = 132_933_337_088 B (~132.93 GB, ~133 GB free needed during download/join; handled in disk_ling32.rs and Ling32Panel).
  { id: 'ling32', family: 'ling32', name: 'Ling-3.2-Air',
    quants: ['SQ-96'],
    images: false, source: LING32_SOURCE, snapshotDate: '2026-12-05', minRelease: '0.2.25', defaultContext: 131072,
    quantInfo: {
      'SQ-96': {
        // (86_845_456_384 + 990_724_096) / 1e9 = 87.83618048 -> 87.84; ramGB = 16 from upstream setup.py LING32_FAMILIES models.SQ-96.ram_gb
        downloadGB: 87.84, ramGB: 16,
        qualityNote: {
          zh: 'Strata 官方 .strata（86.85 GB + 配套 MTP 0.99 GB，104B 总参数 / 7.4B 激活）；放不进显存/内存的部分会放进 RAM 或从 SSD 读取，速度会慢。来源：strata_control/ling32_family.py。',
          en: 'Official .strata build (86.85 GB + companion MTP 0.99 GB, 104B total / 7.4B active); whatever does not fit in VRAM/memory spills to RAM or streams from SSD, which is slower. Source: strata_control/ling32_family.py.',
        },
      },
    } },
  // Strata 0.2.35+ NemoChonk-Nano-95B-A7B (upstream --family nemochonk; checked against v0.2.36 strata_control/nemochonk_family.py + nemochonk_fit.py + data/nemochonk-sources.json).
  // HF repo: strata-engine/NemoChonk-Nano-95B-A7B-Preview-Strata (ref sha d3b310494081437ae27c6617e733d733ce43a098, note only).
  // Engine: component strata-nemochonk (shape "nemochonk"), installed by upstream setup; no minEngine set here.
  // Mac: hidden in Manager (macCatalogFamilyAllowed keeps qwen/unsloth only) because Manager's Mac flow pins engine 0.1.47 and does not install shape engines, even though upstream ships a Mac engine for NemoChonk.
  // Vision & DMTP5: off/excluded in Manager's default download set (images: false; excludes DMTP5 1,075,544,064 B and Vision 1,742,110,720 B).
  // Required tokenizer files (TOKENIZER_NEEDED): tekken.json (33,528,416) + tokenizer.json (22,176,222) + chat_template.jinja (3,117) + generation_config.json (168) = 55,707,923 B.
  // downloadGB (GB = 10^9 bytes):
  //   Ultra:   (50_699_124_736 + 55_707_923) / 1e9 = 50.754832659 -> 50.75
  //   Compact: (38_153_666_560 + 55_707_923) / 1e9 = 38.209374483 -> 38.21
  // ramGB: 16 from upstream nemochonk_fit.MIN_RAM_GIB.
  { id: 'nemochonk', family: 'nemochonk', name: 'NemoChonk-Nano-95B-A7B',
    quants: ['Ultra', 'Compact'],
    images: false, source: NEMOCHONK_SOURCE, snapshotDate: '2026-12-21', minRelease: '0.2.35', defaultContext: 131072,
    quantInfo: {
      Ultra: {
        // (50_699_124_736 + 55_707_923) / 1e9 = 50.754832659 -> 50.75; ramGB = 16 from upstream nemochonk_fit.MIN_RAM_GIB
        downloadGB: 50.75, ramGB: 16,
        qualityNote: {
          zh: 'Strata 官方 .strata Ultra 档（50.70 GB + 必需分词器 0.06 GB，95B 总参数 / 7B 激活 MoE）；放不进显存的专家会溢到 RAM 或从 SSD 读取，速度会慢。来源：strata_control/nemochonk_family.py。',
          en: 'Official .strata Ultra build (50.70 GB + required tokenizer 0.06 GB, 95B total / 7B active MoE); experts that do not fit spill to RAM or stream from SSD and are slower. Source: strata_control/nemochonk_family.py.',
        },
      },
      Compact: {
        // (38_153_666_560 + 55_707_923) / 1e9 = 38.209374483 -> 38.21; ramGB = 16 from upstream nemochonk_fit.MIN_RAM_GIB
        downloadGB: 38.21, ramGB: 16,
        qualityNote: {
          zh: 'Strata 官方 .strata Compact 档（38.15 GB + 必需分词器 0.06 GB，95B 总参数 / 7B 激活 MoE）；放不进显存的专家会溢到 RAM 或从 SSD 读取，速度会慢。来源：strata_control/nemochonk_family.py。',
          en: 'Official .strata Compact build (38.15 GB + required tokenizer 0.06 GB, 95B total / 7B active MoE); experts that do not fit spill to RAM or stream from SSD and are slower. Source: strata_control/nemochonk_family.py.',
        },
      },
    } },
  // Strata 0.2.38+ Meta Muse-Glimmer 1.5 30B (upstream --family glimmer; checked against v0.2.38 strata_control/glimmer_family.py + glimmer_fit.py + data/glimmer-sources.json).
  // Repos: ISTA-DASLab/Muse-Glimmer-1.5-30B-GSQ-RCO-GGUF @ 50d3ef7c9a9df569ab7ada95cb9bd816bb9279e1,
  //        unsloth/Muse-Glimmer-1.5-30B-GGUF @ 3fd47b689ebdc2e160b537717cae869a85e1811a,
  //        meta-models/Muse-Glimmer-1.5-30B-GGUF @ 916bf4e6737f6e99751310a7d4c569f21da516aa.
  // Engine: component strata-glimmer (shape "glimmer"), installed by upstream setup; no minEngine set here.
  // Mac: hidden in Manager (macCatalogFamilyAllowed keeps qwen/unsloth only) because Manager's Mac flow pins engine 0.1.47 and does not install shape engines.
  // Vision: off in Manager (images: false; excludes mmproj-Muse-Glimmer-1.5-30B-Q8_0.gguf 2,055,298,080 B).
  // Default DFlash-2 draft companion included: dflash-Muse-Glimmer-1.5-30B-Q4_K.gguf (1,645,665,280 B).
  // ramGB: 16 from upstream glimmer_fit.MIN_RAM_GIB.
  { id: 'glimmer', family: 'glimmer', name: 'Meta Muse-Glimmer 1.5 30B',
    quants: [
      'GSQ-RCO-IQ2_XS', 'GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S',
      'NVFP4', 'UD-Q4_K_XL', 'UD-IQ4_XS', 'UD-Q5_K_XL', 'UD-Q6_K_XL', 'Q8_0', 'BF16',
      'INT4-Q4_K',
    ],
    images: false, source: GLIMMER_SOURCE, snapshotDate: '2026-12-22', minRelease: '0.2.38', defaultContext: 131072,
    quantInfo: {
      'GSQ-RCO-IQ2_XS': {
        // (10_989_277_440 + 1_645_665_280) / 1e9 = 12.63494272 -> 12.63
        downloadGB: 12.63, ramGB: 16,
        qualityNote: {
          zh: 'ISTA-DASLab GSQ-RCO IQ2_XS（2.50 bpw，主权重 10.99 GB + DFlash-2 草稿 1.65 GB），可完整放入 12 GB 显卡。来源：strata_control/glimmer_family.py。',
          en: 'ISTA-DASLab GSQ-RCO IQ2_XS (2.50 bpw, 10.99 GB weights + 1.65 GB DFlash-2 draft); fits cleanly on 12 GB GPUs. Source: strata_control/glimmer_family.py.',
        },
      },
      'GSQ-RCO-IQ2_S': {
        // (11_805_729_024 + 1_645_665_280) / 1e9 = 13.451394304 -> 13.45
        downloadGB: 13.45, ramGB: 16,
        qualityNote: {
          zh: 'ISTA-DASLab GSQ-RCO IQ2_S（2.75 bpw，主权重 11.81 GB + DFlash-2 草稿 1.65 GB），面向 12–16 GB 显卡。来源：strata_control/glimmer_family.py。',
          en: 'ISTA-DASLab GSQ-RCO IQ2_S (2.75 bpw, 11.81 GB weights + 1.65 GB DFlash-2 draft); compact higher-precision build for 12–16 GB GPUs. Source: strata_control/glimmer_family.py.',
        },
      },
      'GSQ-RCO-IQ3_XXS': {
        // (12_627_774_976 + 1_645_665_280) / 1e9 = 14.273440256 -> 14.27
        downloadGB: 14.27, ramGB: 16,
        qualityNote: {
          zh: 'ISTA-DASLab GSQ-RCO IQ3_XXS（3.00 bpw，主权重 12.63 GB + DFlash-2 草稿 1.65 GB），16 GB 显卡可全 GPU + DFlash-2。来源：strata_control/glimmer_family.py。',
          en: 'ISTA-DASLab GSQ-RCO IQ3_XXS (3.00 bpw, 12.63 GB weights + 1.65 GB DFlash-2 draft); full GPU + DFlash-2 on 16 GB GPUs. Source: strata_control/glimmer_family.py.',
        },
      },
      'GSQ-RCO-IQ3_S': {
        // (13_442_362_880 + 1_645_665_280) / 1e9 = 15.08802816 -> 15.09
        downloadGB: 15.09, ramGB: 16,
        qualityNote: {
          zh: 'ISTA-DASLab GSQ-RCO IQ3_S（3.24 bpw，主权重 13.44 GB + DFlash-2 草稿 1.65 GB），16–24 GB 显卡推荐默认档。来源：strata_control/glimmer_family.py。',
          en: 'ISTA-DASLab GSQ-RCO IQ3_S (3.24 bpw, 13.44 GB weights + 1.65 GB DFlash-2 draft); recommended all-round build for 16–24 GB GPUs. Source: strata_control/glimmer_family.py.',
        },
      },
      NVFP4: {
        // (16_358_746_144 + 1_645_665_280) / 1e9 = 18.004411424 -> 18.0
        downloadGB: 18.0, ramGB: 16, nvidiaOnly: true,
        qualityNote: {
          zh: 'Unsloth NVFP4（主权重 16.36 GB + DFlash-2 草稿 1.65 GB），Blackwell 原生 FP4 张量核心加速；仅 NVIDIA 显卡。来源：strata_control/glimmer_family.py。',
          en: 'Unsloth NVFP4 (16.36 GB weights + 1.65 GB DFlash-2 draft), Blackwell native FP4 Tensor Core pack; NVIDIA GPUs only. Source: strata_control/glimmer_family.py.',
        },
      },
      'UD-Q4_K_XL': {
        // (15_686_273_120 + 1_645_665_280) / 1e9 = 17.3319384 -> 17.33
        downloadGB: 17.33, ramGB: 16,
        qualityNote: {
          zh: 'Unsloth 动态量化 UD-Q4_K_XL（主权重 15.69 GB + DFlash-2 草稿 1.65 GB），面向 20–24 GB 显卡。来源：strata_control/glimmer_family.py。',
          en: 'Unsloth Dynamic Q4_K_XL (15.69 GB weights + 1.65 GB DFlash-2 draft) for 20–24 GB GPUs. Source: strata_control/glimmer_family.py.',
        },
      },
      'UD-IQ4_XS': {
        // (15_678_766_368 + 1_645_665_280) / 1e9 = 17.324431648 -> 17.32
        downloadGB: 17.32, ramGB: 16,
        qualityNote: {
          zh: 'Unsloth 动态量化 UD-IQ4_XS（主权重 15.68 GB + DFlash-2 草稿 1.65 GB），紧凑 4-bit，面向 16–24 GB 显卡。来源：strata_control/glimmer_family.py。',
          en: 'Unsloth Dynamic IQ4_XS (15.68 GB weights + 1.65 GB DFlash-2 draft), compact 4-bit build for 16–24 GB GPUs. Source: strata_control/glimmer_family.py.',
        },
      },
      'UD-Q5_K_XL': {
        // (21_777_060_128 + 1_645_665_280) / 1e9 = 23.422725408 -> 23.42
        downloadGB: 23.42, ramGB: 16,
        qualityNote: {
          zh: 'Unsloth 动态量化 UD-Q5_K_XL（主权重 21.78 GB + DFlash-2 草稿 1.65 GB），面向 24–32 GB 显卡。来源：strata_control/glimmer_family.py。',
          en: 'Unsloth Dynamic Q5_K_XL (21.78 GB weights + 1.65 GB DFlash-2 draft) for 24–32 GB GPUs. Source: strata_control/glimmer_family.py.',
        },
      },
      'UD-Q6_K_XL': {
        // (26_245_435_936 + 1_645_665_280) / 1e9 = 27.891101216 -> 27.89
        downloadGB: 27.89, ramGB: 16,
        qualityNote: {
          zh: 'Unsloth 动态量化 UD-Q6_K_XL（主权重 26.25 GB + DFlash-2 草稿 1.65 GB），接近无损，面向 32 GB+ 显卡。来源：strata_control/glimmer_family.py。',
          en: 'Unsloth Dynamic Q6_K_XL (26.25 GB weights + 1.65 GB DFlash-2 draft), near-lossless 6-bit build for 32 GB+ GPUs. Source: strata_control/glimmer_family.py.',
        },
      },
      Q8_0: {
        // (29_612_982_336 + 1_645_665_280) / 1e9 = 31.258647616 -> 31.26
        downloadGB: 31.26, ramGB: 16,
        qualityNote: {
          zh: 'Unsloth Q8_0（主权重 29.61 GB + DFlash-2 草稿 1.65 GB），8-bit 参考档，面向 32 GB+ / 大内存平台。来源：strata_control/glimmer_family.py。',
          en: 'Unsloth Q8_0 (29.61 GB weights + 1.65 GB DFlash-2 draft), 8-bit reference-tier quant for 32 GB+ / UMA systems. Source: strata_control/glimmer_family.py.',
        },
      },
      BF16: {
        // (55_725_521_120 + 1_645_665_280) / 1e9 = 57.3711864 -> 57.37
        downloadGB: 57.37, ramGB: 16,
        qualityNote: {
          zh: 'Unsloth BF16（主权重 55.73 GB + DFlash-2 草稿 1.65 GB），完整 bfloat16 权重，面向 64–128 GB 统一内存或多卡平台。来源：strata_control/glimmer_family.py。',
          en: 'Unsloth BF16 (55.73 GB weights + 1.65 GB DFlash-2 draft), full bfloat16 weights for 64–128 GB UMA / multi-GPU rigs. Source: strata_control/glimmer_family.py.',
        },
      },
      'INT4-Q4_K': {
        // (15_686_273_440 + 1_645_665_280) / 1e9 = 17.33193872 -> 17.33
        downloadGB: 17.33, ramGB: 16,
        qualityNote: {
          zh: 'Meta 官方 QAD INT4-Q4_K（主权重 15.69 GB + DFlash-2 草稿 1.65 GB），Meta 官方量化 GGUF 发布。来源：strata_control/glimmer_family.py。',
          en: 'Meta official QAD INT4-Q4_K (15.69 GB weights + 1.65 GB DFlash-2 draft), official Meta quantized GGUF release. Source: strata_control/glimmer_family.py.',
        },
      },
    } },
];

/**
 * Disk an NVFP4 install adds (GB = 10^9 bytes), as runtime-core's disk_nvfp4::plan reserves it before the disk preflight
 * answers: the pinned files, the NVFP4-QAD conversion output (prepare_gb) and its PyTorch packages, setup's MTP draft
 * layer, the picture reader, and setup's 2 GB working room.
 */
export function nvfp4DiskNeedGB(quant: string, images = false): { totalGB: number; downloadGB: number; prepareGB: number } | undefined {
  const info = MODEL_CATALOG.find(model => model.family === 'nvfp4')?.quantInfo[quant];
  if (!info) return undefined;
  const prepareGB = info.prepareGB ?? 0;
  const totalGB = info.downloadGB + prepareGB + (prepareGB ? 4 : 8) + (images ? 0.9 : 0) + 2;
  return { totalGB, downloadGB: info.downloadGB, prepareGB };
}

/** Qwen3.6-35B-A3B run configs (setup.py OWN_PATH_FAMILIES: arch "qwen35moe"). */
export function isQwen36Config(config: { arch?: unknown } | null | undefined): boolean {
  return !!config && config.arch === 'qwen35moe';
}

/** setup.py DISK_HEADROOM_GB for deepseek41: setup warns below download + 6 GB; Manager requires it. */
export const DEEPSEEK41_DISK_HEADROOM_GB = 6;
/** Engine build that first accepts `--experts` (the speed choice). */
export const DEEPSEEK41_EXPERTS_MIN_ENGINE = '0.1.50';

/** Whether `have` is at least `want` (dotted numbers; a missing or unparsable version is not). */
export function versionAtLeast(have: string | null | undefined, want: string): boolean {
  if (!have) return false;
  const parts = (v: string) => v.trim().replace(/^v/i, '').split(/[.\-+_]/).filter(Boolean);
  const left = parts(have), right = parts(want);
  for (let i = 0; i < Math.max(left.length, right.length); i++) {
    const x = left[i], y = right[i];
    if (x === undefined) return false;
    if (y === undefined) return true;
    const nx = /^\d+$/.test(x) ? Number(x) : NaN, ny = /^\d+$/.test(y) ? Number(y) : NaN;
    if (!Number.isNaN(nx) && !Number.isNaN(ny)) {
      if (nx !== ny) return nx > ny;
      continue;
    }
    if (x !== y) return x > y;
  }
  return true;
}

/** A catalog model with only the quants this Strata release's installer takes (quantInfo minRelease; all of them when no runtime is chosen). */
export function catalogQuantsForRelease<T extends CatalogModel>(model: T, releaseVersion?: string | null, runtimeChosen = true): T {
  if (!runtimeChosen) return model;
  const quants = model.quants.filter(quant => {
    const need = model.quantInfo[quant]?.minRelease;
    return !need || versionAtLeast(releaseVersion, need);
  });
  return quants.length === model.quants.length ? model : { ...model, quants };
}

/** Strata release gate for a family (minRelease): null when none; ok=false when the release is unknown or older. */
export function catalogReleaseGate(family: string, releaseVersion?: string | null): { minRelease: string; ok: boolean } | null {
  const model = MODEL_CATALOG.find(entry => entry.family === family);
  if (!model?.minRelease) return null;
  return { minRelease: model.minRelease, ok: versionAtLeast(releaseVersion, model.minRelease) };
}

/** Disk a full deepseek41 set download needs, in GB (download + headroom), when nothing is on disk yet. */
export function deepseek41DiskNeedGB(quant: string): number | null {
  const info = MODEL_CATALOG.find(entry => entry.family === 'deepseek41')?.quantInfo[quant];
  return info ? Math.round((info.downloadGB + DEEPSEEK41_DISK_HEADROOM_GB) * 10) / 10 : null;
}

/** dsv41_fit.recommend(): 1.75 below 40 GiB of RAM, or when only 1.75 fits the free disk (GB, 10^9 bytes); otherwise 2.00. 2.25 is never automatic. */
export function recommendDeepseek41(ramGB?: number | null, diskFreeGB?: number | null): string {
  const need = (quant: string) => deepseek41DiskNeedGB(quant)!;
  if (ramGB != null && ramGB < 40) return 'IST-DAS-1.75bpw';
  if (diskFreeGB != null && diskFreeGB < need('IST-DAS-2.00bpw') && diskFreeGB >= need('IST-DAS-1.75bpw')) return 'IST-DAS-1.75bpw';
  return 'IST-DAS-2.00bpw';
}

/**
 * dsv41_fit RAM class, the one judgment the catalog card, the quantization table and the download panel share
 * (desktop quantFitState): fits (all experts + 9 GiB cached), tight (ram_ok_gb: the most-used experts cached, the rest
 * read from the model files), spills (most experts read from the SSD, slow but allowed). RAM is GiB, as setup.py's
 * ram_gb() measures it (2**30) and compares with these numbers. dsv41_fit subtracts the experts a card holds first; the
 * catalog does not know the card split, so it counts them all (never more optimistic than setup).
 */
export function deepseek41MemoryClass(quant: string, ramGB?: number | null): 'fits' | 'tight' | 'spills' | 'unknown' {
  const info = MODEL_CATALOG.find(entry => entry.family === 'deepseek41')?.quantInfo[quant];
  if (!info?.expertsGB || ramGB == null || !Number.isFinite(ramGB)) return 'unknown';
  if (ramGB >= info.expertsGB + 9) return 'fits';
  return ramGB >= info.ramGB ? 'tight' : 'spills';
}

/** dsv41_fit no_card: none of the GPU lines is an NVIDIA or AMD card (null when no GPU lines are known). */
export function deepseek41HasCard(gpus?: readonly string[] | null): boolean | null {
  if (!gpus?.length) return null;
  return gpus.some(line => /nvidia|geforce|rtx|quadro|tesla|radeon|amd/i.test(line));
}

/** The DeepSeek engine build in a config's `exe` (engine-dsv41/<version>-<platform>/…), or null. */
export function deepseek41EngineVersion(exe: unknown): string | null {
  if (typeof exe !== 'string') return null;
  return /(?:^|[\\/])engine-dsv41[\\/](\d+(?:\.\d+)+)-[^\\/]+[\\/]/i.exec(exe)?.[1] ?? null;
}

/** Whether family+quant is in the verified catalog. */
export function isCatalogCombination(family: string, quant: string): boolean {
  const model = MODEL_CATALOG.find(entry => entry.family === family);
  return !!model?.quants.includes(quant);
}

export type ShapeEngineGate =
  | {
      shape: string;
      label: string;
      minEngine: string;
      currentVersion: string;
      ok: true;
    }
  | {
      shape: string;
      label: string;
      minEngine: string;
      currentVersion?: string;
      ok: false;
      reason: 'missing' | 'too-old';
    };

/**
 * Shape engine gate for families backed by a separate shape engine (e.g. `qwen4` -> `strata-q4-lite`).
 * Returns `null` for non-shape families or when no `minEngine` is declared.
 */
export function catalogShapeEngineGate(
  family: string,
  quant: string,
  shapeEngineVersion?: string | null,
): ShapeEngineGate | null {
  const model = MODEL_CATALOG.find(entry => entry.family === family);
  if (!model?.shapeEngine) return null;
  const minEngine = model.quantInfo[quant]?.minEngine ?? model.minEngine;
  if (!minEngine) return null;
  const { shape, label } = model.shapeEngine;
  const version = shapeEngineVersion?.trim() || undefined;
  if (!version) return { shape, label, minEngine, ok: false, reason: 'missing' };
  if (versionAtLeast(version, minEngine)) {
    return { shape, label, minEngine, currentVersion: version, ok: true };
  }
  return { shape, label, minEngine, currentVersion: version, ok: false, reason: 'too-old' };
}

/** Engine gate for a family: null when none; ok=false when runtime is missing or too old. */
export function catalogEngineGate(family: string, runtimeVersion?: string | null): { minEngine: string; ok: boolean } | null {
  const model = MODEL_CATALOG.find(entry => entry.family === family);
  if (!model?.minEngine) return null;
  return { minEngine: model.minEngine, ok: versionAtLeast(runtimeVersion, model.minEngine) };
}

/** Engine gate for a catalog quant: null when none; ok=false when runtime is missing or too old. */
export function catalogQuantEngineGate(family: string, quant: string, runtimeVersion?: string | null): { minEngine: string; ok: boolean } | null {
  const model = MODEL_CATALOG.find(entry => entry.family === family);
  const minEngine = model?.quantInfo[quant]?.minEngine;
  if (!minEngine) return null;
  return { minEngine, ok: versionAtLeast(runtimeVersion, minEngine) };
}

export interface QuantBackendGate {
  backends: readonly CatalogQuantBackend[];
  ok: boolean;
}

const GPU_BACKEND_PATTERNS: Record<CatalogQuantBackend, RegExp> = {
  nvidia: /nvidia|geforce|rtx|quadro|tesla|\bgb10\b/i,
  amd: /amd|radeon|\brx\s?\d/i,
};

/**
 * Whether any known GPU line matches at least one allowed backend.
 * Mirrors `nvidiaCardPossible`: unknown/empty GPU list is allowed (let upstream setup decide);
 * mixed GPUs (e.g. Intel + NVIDIA) are allowed when any line matches.
 */
export function quantBackendPossible(
  backends: readonly CatalogQuantBackend[] | undefined,
  gpus?: readonly string[] | null,
): boolean {
  if (!backends?.length) return true;
  const lines = (gpus ?? []).map(line => line.trim()).filter(Boolean);
  if (!lines.length) return true;
  return lines.some(line => backends.some(backend => GPU_BACKEND_PATTERNS[backend].test(line)));
}

/** GPU backend gate for a catalog quant: null when the quant has no backend restriction. */
export function catalogQuantBackendGate(
  family: string,
  quant: string,
  gpus?: readonly string[] | null,
): QuantBackendGate | null {
  const model = MODEL_CATALOG.find(entry => entry.family === family);
  const backends = model?.quantInfo[quant]?.backends;
  if (!backends?.length) return null;
  return { backends, ok: quantBackendPossible(backends, gpus) };
}

/** Whether a model's context is locked to `fixedContext` on this Strata release (no `contextChoicesRelease`, or an older/unknown release). */
export function catalogContextLocked(model: CatalogModel, releaseVersion?: string | null): boolean {
  return !!model.fixedContext && !(model.contextChoicesRelease && versionAtLeast(releaseVersion, model.contextChoicesRelease));
}
