import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const page = readFileSync(new URL('./ModelDownloadPage.tsx', import.meta.url), 'utf8');
const catalogCopy = readFileSync(new URL('../catalog/catalogCopy.ts', import.meta.url), 'utf8');
const catalogUi = readFileSync(new URL('../catalog/catalogUi.tsx', import.meta.url), 'utf8');

test('Ling-3.2-Air download card shows 133 GB join peak and 0.2.25+ release gate without experimental labeling', () => {
  assert.doesNotMatch(page, /ling32-experimental-notice/);
  assert.doesNotMatch(page, /实验性：Manager 尚未在真机上验证/);
  assert.doesNotMatch(page, /Experimental: Manager has not verified/);
  assert.match(page, /data-testid="ling32-panel"/);
  assert.match(page, /data-testid=\{`\$\{model\.family\}-list-badge`\}/);
  assert.match(page, /isExperimentalCatalogFamily\(model\.family\)/);
  assert.ok(page.includes('约 133 GB'), 'missing Chinese 133 GB join-peak disk notice');
  assert.ok(page.includes('about 133 GB'), 'missing English 133 GB join-peak disk notice');
  assert.ok(page.includes('需要 Strata 0.2.25+'), 'missing Chinese 0.2.25+ release notice');
  assert.ok(page.includes('Requires Strata 0.2.25+'), 'missing English 0.2.25+ release notice');
  assert.ok(catalogCopy.includes('macLing32:'), 'missing Mac unavailable copy for Ling-3.2-Air');
  assert.match(catalogUi, /data-testid="mac-ling32-unavailable"/);
});
