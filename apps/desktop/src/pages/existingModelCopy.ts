import { legacyLanguage, type AppLanguage } from '@strata-manager/core';

/** 「使用已有模型」(#75) copy. Feature copy is zh-CN/en; other interface languages use English. */
export interface ExistingModelCopy {
  title: string; intro: string; files: string; chooseFolder: string; chooseFile: string; noPath: string; rescan: string; scanning: string;
  noGgufs: string; quantLegend: string; variants: (n: number) => string; shards: (n: number) => string;
  kind: Record<'official' | 'renamed' | 'orca' | 'unsupported' | 'unknown', string>;
  usable: string; checkFirst: string; unusable: string; shardState: Record<'ok' | 'missing' | 'unreadable' | 'notGguf' | 'tooSmall', string>;
  /** A renamed copy is packed in its own folder and registered under its own name (upstream #5052). */
  renamedApart: string; mtpLinked: string;
  mtpTitle: string; mtpHint: string; mtpAuto: string; mtpChosen: string; mtpChoose: string; mtpClear: string; mtpNone: string; mtpChecking: string; mtpFound: (gb: string) => string; mtpMapped: string; mtpSetupMap: (dir: string) => string; mtpOrcaMap: string;
  context: string; orcaContext: string; images: string; imagesKept: string; textOnly: string; checks: string; checking: string; disk: string; diskReady: string; diskNeed: (gb: string) => string; diskUnknown: string; diskLow: string;
  engine: (min: string, current: string) => string; shapeEngineTooOld: (label: string, current: string, min: string) => string; shapeEngineMissing: (label: string, model: string) => string; command: string; commandHint: string; start: string; starting: string; footnote: string; orcaFootnote: string;
  needRuntime: string; needDesktop: string; chooseVariant: string; started: string;
}

const zh: ExistingModelCopy = {
  title: '使用已有模型', intro: '选择已下载的 GGUF 文件夹或其中一个分片，确认量化版本后原地使用，不再重复下载。',
  files: '模型文件', chooseFolder: '选择文件夹…', chooseFile: '选择 GGUF 文件…', noPath: '尚未选择', rescan: '重新扫描', scanning: '正在扫描 GGUF 文件…',
  noGgufs: '这个位置没有找到 GGUF 模型文件（mmproj 视觉文件不计入）。请选择存放模型分片的文件夹。',
  quantLegend: '选择模型与量化版本', variants: n => `${n} 个量化版本`, shards: n => `${n} 个分片`,
  kind: { official: '官方文件', renamed: '文件名不同', orca: 'OrcaRouter 去审查', unsupported: '引擎不支持', unknown: '无法识别' },
  usable: '可用', checkFirst: '可用 · 请确认', unusable: '不可用',
  shardState: { ok: '正常', missing: '缺失', unreadable: '无法读取', notGguf: '不是 GGUF 文件', tooSmall: '不完整' },
  renamedApart: '单独打包并登记为新配置，不复用、不覆盖已装的同量化模型。', mtpLinked: '将链接到此模型自己的数据目录',
  mtpTitle: 'MTP 草稿层（可选）', mtpHint: '已有 rt/experts.bin 时选择其文件夹，可省去约 5 GB 下载；不选则由安装器自动准备。', mtpAuto: '自动准备', mtpChosen: '已选择',
  mtpChoose: '选择 MTP 文件夹…', mtpClear: '清除', mtpNone: '未选择，安装器会自动查找或下载', mtpChecking: '正在检查 MTP…', mtpFound: gb => `找到 experts.bin（${gb} GB）`,
  mtpMapped: '将以 --data-dir 指向其所在数据目录',
  mtpSetupMap: dir => `上游 setup.py 没有 --mtp 安装参数；它在数据目录的 mtp/rt 中查找 MTP，因此将以 --data-dir ${dir} 运行。`,
  mtpOrcaMap: '将写入配置并以引擎参数 --mtp 使用。',
  context: '上下文长度', orcaContext: '上下文固定为 32K（ORCA.md）', images: '图像支持', imagesKept: '沿用当前配置', textOnly: '此模型只支持文本',
  checks: '使用前检查', checking: '正在检查…', disk: '磁盘', diskReady: '空间足够（模型权重不再下载）', diskNeed: gb => `还需约 ${gb} GB（打包、MTP、运行环境）`, diskUnknown: '磁盘空间尚未核验', diskLow: '磁盘空间不足',
  engine: (min, current) => `此模型需要引擎 ${min} 或更新（当前：${current}）。请先更新 Strata。`,
  shapeEngineTooOld: (label, current, min) => `已安装的 ${label} 为 ${current}，需要 ${min} 或更新；请在上游 Strata 应用或官方终端更新该引擎后重试。`,
  shapeEngineMissing: (label, model) => `尚未在本机找到 ${label} 引擎；请先在上游 Strata 应用或官方终端安装或启动一次 ${model}（会下载该引擎），再回到 Manager 重试。`,
  command: '等效命令', commandHint: 'Manager 会以这些参数运行官方安装器（另加 --yes --setup --no-start）。',
  start: '使用已有模型', starting: '正在检查并提交…', footnote: '检查 → 打包 → 生成配置，完成后在“我的模型”启用。原文件不会被移动或修改。',
  orcaFootnote: '按 ORCA.md 打包并生成 strata-orca-iq3_xxs.json；仅文本，原文件不会被移动或修改。',
  needRuntime: '请先准备或选择一个 Strata 运行环境，再使用已有模型。', needDesktop: '需要桌面版后台才能读取本机文件。', chooseVariant: '请选择一个可用的量化版本。', started: '已提交，进度见下载任务。',
};

const en: ExistingModelCopy = {
  title: 'Use an existing model', intro: 'Choose a folder of downloaded GGUF files (or one shard), confirm the quantization, and use them in place without downloading again.',
  files: 'Model files', chooseFolder: 'Choose folder…', chooseFile: 'Choose GGUF file…', noPath: 'Nothing chosen', rescan: 'Rescan', scanning: 'Scanning GGUF files…',
  noGgufs: 'No GGUF model files were found here (mmproj vision files are ignored). Choose the folder that holds the model shards.',
  quantLegend: 'Choose the model and quantization', variants: n => `${n} ${n === 1 ? 'quantization' : 'quantizations'}`, shards: n => `${n} ${n === 1 ? 'shard' : 'shards'}`,
  kind: { official: 'Official files', renamed: 'Different file name', orca: 'OrcaRouter uncensored', unsupported: 'Not supported by the engine', unknown: 'Not recognized' },
  usable: 'Usable', checkFirst: 'Usable · confirm', unusable: 'Unavailable',
  shardState: { ok: 'OK', missing: 'Missing', unreadable: 'Unreadable', notGguf: 'Not a GGUF file', tooSmall: 'Incomplete' },
  renamedApart: 'Packed and registered as its own configuration; an installed model of the same size is neither reused nor replaced.', mtpLinked: 'Linked into this model\'s own data folder',
  mtpTitle: 'MTP draft layer (optional)', mtpHint: 'Have rt/experts.bin already? Choose its folder to skip the ~5 GB download. Otherwise the installer prepares it.', mtpAuto: 'Automatic', mtpChosen: 'Chosen',
  mtpChoose: 'Choose MTP folder…', mtpClear: 'Clear', mtpNone: 'Not chosen; the installer finds or downloads it', mtpChecking: 'Checking MTP…', mtpFound: gb => `Found experts.bin (${gb} GB)`,
  mtpMapped: 'Will run with --data-dir pointing at its data folder',
  mtpSetupMap: dir => `Upstream setup.py has no --mtp setup flag; it looks for MTP under the data folder's mtp/rt, so setup runs with --data-dir ${dir}.`,
  mtpOrcaMap: 'Written to the configuration and passed to the engine as --mtp.',
  context: 'Context length', orcaContext: 'Context is fixed at 32K (ORCA.md)', images: 'Image support', imagesKept: 'Kept from the current configuration', textOnly: 'This model is text only',
  checks: 'Checks', checking: 'Checking…', disk: 'Disk', diskReady: 'Enough space (weights are not downloaded again)', diskNeed: gb => `About ${gb} GB more needed (pack, MTP, runtime)`, diskUnknown: 'Disk space is unverified', diskLow: 'Insufficient disk space',
  engine: (min, current) => `This model needs engine ${min} or newer (current: ${current}). Update Strata first.`,
  shapeEngineTooOld: (label, current, min) => `Installed ${label} is ${current}, which is older than the required ${min}; update this engine in the upstream Strata app or official terminal and retry.`,
  shapeEngineMissing: (label, model) => `Could not find the ${label} engine on this machine; install or launch ${model} once in the upstream Strata app or official terminal (which downloads this engine), then return to Manager and retry.`,
  command: 'Equivalent command', commandHint: 'Manager runs the official installer with these arguments (plus --yes --setup --no-start).',
  start: 'Use existing model', starting: 'Checking and submitting…', footnote: 'Check → pack → create configuration. Enable it from My models when ready. Your files are never moved or changed.',
  orcaFootnote: 'Packed per ORCA.md into strata-orca-iq3_xxs.json; text only. Your files are never moved or changed.',
  needRuntime: 'Prepare or choose a Strata runtime first, then use an existing model.', needDesktop: 'Reading local files requires the desktop backend.', chooseVariant: 'Choose a usable quantization.', started: 'Submitted. See Download tasks for progress.',
};

export const existingModelCopy = (language: AppLanguage): ExistingModelCopy => legacyLanguage(language) === 'zh-CN' ? zh : en;
