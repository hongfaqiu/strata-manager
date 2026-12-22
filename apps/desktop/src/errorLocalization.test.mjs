import assert from 'node:assert/strict';
import test from 'node:test';
import { localizeRuntimeError } from './errorLocalization.ts';

test('splits bilingual "zh / en" errors by active language', () => {
  const raw = 'Ling-3.2-Air 暂不支持在 Manager 内启用图像 / Ling-3.2-Air does not support enabling images in Manager yet';
  assert.equal(localizeRuntimeError(raw, 'zh-CN'), 'Ling-3.2-Air 暂不支持在 Manager 内启用图像');
  assert.equal(localizeRuntimeError(raw, 'zh-TW'), 'Ling-3.2-Air 暂不支持在 Manager 内启用图像');
  assert.equal(localizeRuntimeError(raw, 'en'), 'Ling-3.2-Air does not support enabling images in Manager yet');
  assert.equal(localizeRuntimeError(raw, 'it'), 'Ling-3.2-Air does not support enabling images in Manager yet');
});

test('translates common pure-Chinese backend and core errors to CJK-free English', () => {
  const samples = [
    '此操作需要 Strata Manager 桌面应用',
    '本机服务尚未由后台接管，请先完成模型准备',
    '模型/量化组合不被已核对的官方安装器支持',
    '安装参数无效；请使用已支持的 family / quant 和 512–1048576 context',
    '请求超过 30 秒',
    '更新失败: 引擎在所选运行环境目录之外；为保留配置请更新该引擎所属运行环境',
    'DeepSeek-V4.1-Flash 需要 Strata 0.2.5 或更新版本（当前：未知）；请先更新 Strata',
    '配置不是有效的 JSON',
  ];
  for (const sample of samples) {
    const en = localizeRuntimeError(sample, 'en');
    assert.doesNotMatch(en, /[\u3400-\u9fff]/, `should have no CJK for: ${sample} -> ${en}`);
    assert.ok(en.trim().length > 0);
  }
  assert.equal(localizeRuntimeError('测试已取消', 'zh-CN'), '测试已取消');
});

test('passes already-English messages through unchanged', () => {
  const msg = 'HTTP 500: internal server error';
  assert.equal(localizeRuntimeError(msg, 'en'), msg);
  assert.equal(localizeRuntimeError(msg, 'zh-CN'), msg);
});
