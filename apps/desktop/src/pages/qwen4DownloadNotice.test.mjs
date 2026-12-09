import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const page = readFileSync(new URL('./ModelDownloadPage.tsx', import.meta.url), 'utf8');

test('Qwen4 download card shows the updated bilingual experimental notice, ShapeEnginePanel, and release gate', () => {
  assert.ok(
    page.includes('实验性：Manager 尚未在真机上验证本模型的完整安装与启动流程；Manager 现可直接下载并安装 strata-q4-lite 形状引擎。'),
    'missing updated Chinese experimental notice',
  );
  assert.ok(
    page.includes('Experimental: Manager has not verified the full install and launch flow for this model on real hardware; Manager can now download and install the strata-q4-lite shape engine.'),
    'missing updated English experimental notice',
  );
  assert.match(page, /<ShapeEnginePanel\s+language=\{language\}\s+desktop=\{desktop\}\/>/);
  assert.match(page, /catalogReleaseGate\(entry\.family, runtimeRelease\)/);
  assert.match(page, /releaseBlocked/);
  assert.match(page, /data-testid="release-gate-error"/);
});
