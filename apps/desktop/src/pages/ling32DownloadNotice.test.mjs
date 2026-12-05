import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const page = readFileSync(new URL('./ModelDownloadPage.tsx', import.meta.url), 'utf8');
const catalogCopy = readFileSync(new URL('../catalog/catalogCopy.ts', import.meta.url), 'utf8');
const catalogUi = readFileSync(new URL('../catalog/catalogUi.tsx', import.meta.url), 'utf8');

test('Ling-3.2-Air download card shows the bilingual experimental disclaimer, 133 GB join peak, and 0.2.25+ release gate', () => {
  assert.ok(
    page.includes('实验性：Manager 尚未在真机上验证本模型的完整安装与启动流程，安装由上游 Strata 完成。'),
    'missing exact Chinese experimental notice',
  );
  assert.ok(
    page.includes('Experimental: Manager has not verified the full install and launch flow for this model on real hardware; installation is done by upstream Strata.'),
    'missing exact English experimental notice',
  );
  assert.match(page, /data-testid="ling32-panel"/);
  assert.match(page, /data-testid="ling32-experimental-notice"/);
  assert.match(page, /data-testid=\{`\$\{model\.family\}-list-badge`\}/);
  assert.match(page, /isExperimentalCatalogFamily\(model\.family\)/);
  assert.ok(page.includes('约 133 GB'), 'missing Chinese 133 GB join-peak disk notice');
  assert.ok(page.includes('about 133 GB'), 'missing English 133 GB join-peak disk notice');
  assert.ok(page.includes('需要 Strata 0.2.25+'), 'missing Chinese 0.2.25+ release notice');
  assert.ok(page.includes('Requires Strata 0.2.25+'), 'missing English 0.2.25+ release notice');
  assert.ok(catalogCopy.includes('macLing32:'), 'missing Mac unavailable copy for Ling-3.2-Air');
  assert.match(catalogUi, /data-testid="mac-ling32-unavailable"/);
});
