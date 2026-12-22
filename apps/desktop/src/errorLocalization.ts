import type { AppLanguage } from '@strata-manager/core';

const CJK_RE = /[\u3400-\u9fff]/;

const EXACT_EN_MAP: Record<string, string> = {
  '此操作需要 Strata Manager 桌面应用': 'This action requires the Strata Manager desktop app.',
  '此操作需要 Strata Manager 桌面应用或无头服务': 'This action requires the Strata Manager desktop app or headless server.',
  '请先填写无头服务的访问令牌': 'Enter the headless server access token first.',
  '此服务已有一组测试正在执行': 'A benchmark is already running for this service.',
  '测试已取消': 'Benchmark cancelled.',
  '管理归属操作需要桌面应用': 'Ownership management requires the desktop app.',
  'MCP 自检需要桌面应用': 'MCP self-check requires the desktop app.',
  '不支持的 MCP 客户端': 'Unsupported MCP client.',
  '本机服务尚未由后台接管，请先完成模型准备': 'This local service is not managed by the background service yet. Finish model preparation first.',
  '该后台进程不是已登记的模型服务': 'This background process is not a registered model service.',
  '运行进程与本机安装登记不一致，未发送修改请求': 'The running process does not match the registered local installation. No change was sent.',
  '本机服务未在本后台运行，请先完成模型准备': 'This local service is not running under this background service. Finish model preparation first.',
  '安装参数无效；请使用已支持的 family / quant 和 512–1048576 context': 'Invalid install arguments. Use a supported family/quant and context between 512 and 1048576.',
  '模型/量化组合不被已核对的官方安装器支持': 'This model/quantization combination is not supported by the verified official installer.',
  '模型 family / quant 组合不被已核实的官方安装器支持': 'This model family/quantization combination is not supported by the verified official installer.',
  'context 必须为 512–1048576；实际容量由安装器检查内存和模型决定': 'Context must be between 512 and 1,048,576. Actual capacity is checked by the installer against memory and model limits.',
  'DeepSeek-V4.1-Flash 暂不支持图像': 'DeepSeek-V4.1-Flash does not support images yet.',
  '当前服务未确认支持此设置，请刷新服务能力或移除此设置': 'This service has not confirmed support for this setting. Refresh capabilities or remove it.',
  'JSON Schema 不是有效 JSON': 'JSON Schema is not valid JSON.',
  'JSON Schema 必须为对象': 'JSON Schema must be a JSON object.',
  'JSON Schema 嵌套过深': 'JSON Schema is nested too deeply.',
  'JSON Schema 数值必须有限': 'JSON Schema numbers must be finite.',
  '当前浏览器不可使用 IndexedDB': 'IndexedDB is unavailable in this browser.',
  '无法打开应用存储': 'Unable to open application storage.',
  '应用存储升级被其它窗口阻止': 'Application storage upgrade is blocked by another window.',
  '无法读取应用存储': 'Unable to read application storage.',
  '应用存储读取中断': 'Application storage read was interrupted.',
  '请选择场景套件或压力测试': 'Choose a scenario suite or stress test.',
  '测试提示词不能为空，且最多为 65,536 个字符': 'The benchmark prompt cannot be empty and must be at most 65,536 characters.',
  '测试轮数必须为 1–10 的整数': 'Benchmark rounds must be an integer between 1 and 10.',
  '最大输出 token 必须为 16–4096 的整数': 'Maximum output tokens must be an integer between 16 and 4,096.',
  '每项轮数必须为 1–10 的整数': 'Runs per item must be an integer between 1 and 10.',
  '选项必须为布尔值': 'Options must be boolean values.',
  '断点下载文件指向另一个目录；请核验该文件位置后重试': 'The partial download file points to another directory. Verify its location and retry.',
  '绑定模型 ID 无效': 'Invalid bound model ID.',
  '任务不存在或不属于绑定模型': 'The task does not exist or does not belong to the bound model.',
  '未知 MCP 工具': 'Unknown MCP tool.',
  '后台日志响应无效': 'Invalid background log response.',
  '日志数量必须为 1–500': 'Log count must be between 1 and 500.',
  '工具参数必须是 JSON 对象': 'Tool arguments must be a JSON object.',
  '后台可执行文件和数据目录必须为绝对路径': 'The background executable and data directory must be absolute paths.',
  '当前运行环境尚未完成安装': 'The runtime environment has not finished installing.',
  '请先停止服务': 'Stop the service first.',
  '服务正在处理请求，请稍后重试': 'The service is busy handling a request. Try again shortly.',
  '模型未就绪': 'The model is not ready yet.',
  '无法连接到服务': 'Unable to connect to the service.',
  '操作失败': 'Operation failed.',
};

const PATTERN_EN_MAP: readonly [RegExp, (m: RegExpMatchArray) => string][] = [
  [/^请求超过\s*([\d.]+)\s*秒$/, m => `Request timed out after ${m[1]} s.`],
  [/^无法连接(?:到)?\s*(.+)$/, m => `Unable to connect to ${m[1]}.`],
  [/^工具参数无效[:：]\s*(.+)$/, m => `Invalid tool arguments: ${m[1]}`],
  [/^DeepSeek-V4\.1-Flash 需要 Strata ([\d.]+) 或更新版本（当前：(.+?)）；请先更新 Strata$/, m => `DeepSeek-V4.1-Flash requires Strata ${m[1]} or newer (current: ${localizeZhToEn(m[2]!)}). Update Strata first.`],
  [/^DeepSeek-V4\.1-Flash 的 8K 以上上下文需要 Strata ([\d.]+) 或更新版本（当前：(.+?)）；请先更新 Strata，或使用 8K$/, m => `DeepSeek-V4.1-Flash contexts above 8K require Strata ${m[1]} or newer (current: ${localizeZhToEn(m[2]!)}). Update Strata first or use 8K.`],
  [/^Qwen3\.6-35B-A3B 需要引擎 ([\d.]+) 或更新版本（当前：(.+?)）；请先更新 Strata$/, m => `Qwen3.6-35B-A3B requires engine ${m[1]} or newer (current: ${localizeZhToEn(m[2]!)}). Update Strata first.`],
  [/^这个运行环境的官方安装器不支持显卡角色.*$/, () => 'This runtime installer does not support GPU roles (--gpu-roles requires Strata 0.2.2 or newer). Update the runtime first or select a specific GPU.'],
  [/^未找到\s*(.+)$/, m => `Not found: ${m[1]}`],
  [/^找不到\s*(.+)$/, m => `Not found: ${m[1]}`],
  [/^引擎在所选运行环境目录之外.*$/, () => 'The engine lies outside the selected runtime directory. Update the runtime that owns this engine to preserve its configuration.'],
  [/^无法识别当前\s*CUDA\/HIP\s*引擎.*$/, () => 'Unable to identify the current CUDA/HIP engine. Select an update package manually.'],
  [/^更新失败[:：]\s*(.+)$/, m => `Update failed: ${localizeZhToEn(m[1]!)}`],
  [/^启动失败[:：]\s*(.+)$/, m => `Start failed: ${localizeZhToEn(m[1]!)}`],
  [/^停止服务失败[:：]\s*(.+)$/, m => `Failed to stop the service: ${localizeZhToEn(m[1]!)}`],
  [/^操作失败[:：]\s*(.+)$/, m => `Operation failed: ${localizeZhToEn(m[1]!)}`],
  [/^请先停止(?:正在运行的)?(?:模型)?服务.*$/, () => 'Stop the running model service first, then try again.'],
  [/^配置不是有效的\s*JSON.*$/, () => 'The configuration is not valid JSON.'],
  [/^后台返回了无法识别的错误.*$/, () => 'The background service returned an unreadable error. Export diagnostics for details.'],
  [/^权限不足.*$/, () => 'Permission denied. Check file or folder permissions and try again.'],
  [/^.*(?:超时|timed out).*$/, () => 'The request timed out. Please retry.'],
  [/^.*(?:已取消|cancelled).*$/, () => 'The operation was cancelled.'],
];

const INLINE_TERM_MAP: readonly [RegExp, string][] = [
  [/未知\s*\/\s*unknown/gi, 'unknown'],
  [/未知/g, 'unknown'],
  [/未提供/g, 'not provided'],
  [/未检测到/g, 'not detected'],
  [/运行环境/g, 'runtime environment'],
  [/后台进程/g, 'background process'],
  [/模型文件/g, 'model files'],
  [/配置文件/g, 'configuration file'],
  [/安装目录/g, 'installation directory'],
  [/服务已停止/g, 'service stopped'],
  [/服务未运行/g, 'service is not running'],
  [/模型未就绪/g, 'model is not ready'],
  [/权限不足/g, 'permission denied'],
  [/未找到/g, 'not found'],
  [/操作失败/g, 'operation failed'],
  [/请求失败/g, 'request failed'],
  [/连接失败/g, 'connection failed'],
  [/超时/g, 'timed out'],
  [/已取消/g, 'cancelled'],
  [/引擎/g, 'engine'],
  [/请先更新\s*Strata/g, 'update Strata first'],
  [/请重试/g, 'please retry'],
];

/** Split a bilingual "<zh> / <en>" error string when both sides are clear and the right side has no CJK. */
function splitBilingual(raw: string): { zh: string; en: string } | null {
  const parts = raw.split(' / ');
  if (parts.length !== 2) return null;
  const [left = '', right = ''] = parts;
  const zh = left.trim(), en = right.trim();
  if (!zh || !en || !CJK_RE.test(zh) || CJK_RE.test(en)) return null;
  return { zh, en };
}

function localizeZhToEn(text: string): string {
  const trimmed = text.trim();
  if (!CJK_RE.test(trimmed)) return trimmed;
  const bilingual = splitBilingual(trimmed);
  if (bilingual) return bilingual.en;
  const exact = EXACT_EN_MAP[trimmed];
  if (exact) return exact;
  for (const [pattern, formatter] of PATTERN_EN_MAP) {
    const match = trimmed.match(pattern);
    if (match) return formatter(match);
  }
  // Preserve technical codes/paths in trailing parentheses or after a colon.
  const colonIdx = trimmed.search(/[:：]/);
  if (colonIdx > 0) {
    const head = trimmed.slice(0, colonIdx).trim();
    const tail = trimmed.slice(colonIdx + 1).trim();
    if (EXACT_EN_MAP[head]) {
      return `${EXACT_EN_MAP[head].replace(/\.$/, '')}: ${localizeZhToEn(tail)}`;
    }
  }
  let out = trimmed;
  for (const [re, replacement] of INLINE_TERM_MAP) {
    out = out.replace(re, replacement);
  }
  return out;
}

/**
 * Localizes runtime/backend error strings for the active UI language.
 * - Leaves non-CJK messages untouched.
 * - Splits bilingual `"<zh> / <en>"` strings to match the active language.
 * - Maps common pure-Chinese core/Rust errors to English for non-Chinese locales.
 */
export function localizeRuntimeError(raw: string, language: AppLanguage | string = 'en'): string {
  if (!raw || !CJK_RE.test(raw)) return raw;
  const isZh = language === 'zh-CN' || language === 'zh-TW';
  const bilingual = splitBilingual(raw);
  if (bilingual) return isZh ? bilingual.zh : bilingual.en;
  if (isZh) return raw;
  return localizeZhToEn(raw);
}
