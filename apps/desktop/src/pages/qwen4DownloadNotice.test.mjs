import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const page = readFileSync(new URL('./ModelDownloadPage.tsx', import.meta.url), 'utf8');

test('Qwen4 download card shows ShapeEnginePanel and release gate without experimental labeling', () => {
  assert.doesNotMatch(page, /实验性：Manager 尚未在真机上验证/);
  assert.doesNotMatch(page, /Experimental: Manager has not verified/);
  assert.match(page, /data-testid="qwen4-panel"/);
  assert.match(page, /<ShapeEnginePanel\s+language=\{language\}\s+desktop=\{desktop\}\/>/);
  assert.match(page, /catalogReleaseGate\(entry\.family, runtimeRelease\)/);
  assert.match(page, /releaseBlocked/);
  assert.match(page, /data-testid="release-gate-error"/);
});
