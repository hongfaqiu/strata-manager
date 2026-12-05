import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const page = readFileSync(new URL('./ModelDownloadPage.tsx', import.meta.url), 'utf8');

test('Qwen4 download card shows the exact bilingual experimental disclaimer and release gate', () => {
  assert.ok(
    page.includes('实验性：Manager 尚未在真机上验证本模型的完整安装与启动流程，安装由上游 Strata 完成。'),
    'missing exact Chinese experimental notice',
  );
  assert.ok(
    page.includes('Experimental: Manager has not verified the full install and launch flow for this model on real hardware; installation is done by upstream Strata.'),
    'missing exact English experimental notice',
  );
  assert.match(page, /catalogReleaseGate\(entry\.family, runtimeRelease\)/);
  assert.match(page, /releaseBlocked/);
  assert.match(page, /data-testid="release-gate-error"/);
});
