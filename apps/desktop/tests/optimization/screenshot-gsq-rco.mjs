// Screenshots for Qwen4-35B-A3B GSQ-RCO builds in the real ModelDownloadPage component:
//   (a) Qwen4 build list with the three GSQ-RCO builds (Strata 0.2.29, strata-q4-lite 0.1.76, NVIDIA GPU)
//   (b) Selecting GSQ-RCO-IQ2_S when strata-q4-lite is 0.1.75.1 (< 0.1.76): prepare button disabled + reason
//   (c) Intel-only GPU: the three GSQ-RCO builds greyed out/disabled by the backend filter + bilingual reason
// Output directory: STRATA_SCREENSHOT_DIR (default output/playwright/gsq-rco).
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { dirname, resolve } from 'node:path';
import { mkdir } from 'node:fs/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';

const fixture = dirname(fileURLToPath(import.meta.url));
const root = resolve(fixture, '../../../..');
const requireDesktop = createRequire(resolve(root, 'apps/desktop/package.json'));
const { createServer } = await import(pathToFileURL(requireDesktop.resolve('vite')).href);
const { default: react } = await import(pathToFileURL(requireDesktop.resolve('@vitejs/plugin-react')).href);
const { chromium } = await import(pathToFileURL(process.env.STRATA_PLAYWRIGHT_MODULE || requireDesktop.resolve('playwright')).href);

const port = 18782;
const server = await createServer({
  configFile: false,
  root: fixture,
  plugins: [react()],
  server: { host: '127.0.0.1', port, strictPort: true, fs: { allow: [root] } },
  clearScreen: false,
  logLevel: 'warn',
});
const output = process.env.STRATA_SCREENSHOT_DIR || resolve(root, 'output/playwright/gsq-rco');
await mkdir(output, { recursive: true });
await server.listen();

const failures = [];
let browser;
try {
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.STRATA_BROWSER_EXECUTABLE || undefined,
  });

  for (const language of ['zh-CN', 'en']) {
    const zh = language === 'zh-CN';
    const lang = zh ? 'zh' : 'en';

    const openCase = async scenario => {
      const page = await browser.newPage({ viewport: { width: 1280, height: 1120 }, deviceScaleFactor: 2, colorScheme: 'light' });
      page.on('pageerror', error => failures.push(`${lang}/${scenario}: ${error.message}`));
      page.on('console', message => {
        if (message.type() === 'error') failures.push(`${lang}/${scenario}: ${message.text()}`);
      });
      const qs = [`case=${scenario}`, zh ? '' : 'en'].filter(Boolean).join('&');
      await page.goto(`http://127.0.0.1:${port}/gsq-rco-preview.html?${qs}`);
      await page.locator('[data-testid="model-download-page"]').waitFor();
      await page.locator('button.model-download-model', { hasText: 'Qwen4-35B-A3B' }).click();
      await page.locator('[data-testid="qwen4-panel"]').waitFor();
      await page.waitForTimeout(250);
      return page;
    };

    // (a) List containing all 9 Qwen4 builds including the three GSQ-RCO builds, selecting GSQ-RCO-IQ2_S.
    {
      const page = await openCase('list');
      const quantCount = await page.locator('label.model-download-variant[data-quant]').count();
      assert.equal(quantCount, 9, `${lang}/list: expected 9 Qwen4 builds`);
      await page.locator('label.model-download-variant[data-quant="GSQ-RCO-IQ2_S"]').click();
      await page.waitForTimeout(200);
      assert.equal(await page.locator('[data-testid="model-download-prepare-btn"]').isDisabled(), false);
      if (!zh) {
        const bodyText = await page.locator('.model-download-detail').innerText();
        assert.doesNotMatch(bodyText, /[\u4e00-\u9fff]/, 'en/list must not contain CJK characters');
      }
      await page.locator('.model-download-browser').screenshot({ path: resolve(output, `${lang}-a-qwen4-gsq-list.png`) });
      await page.close();
    }

    // (b) GSQ-RCO-IQ2_S selected with strata-q4-lite 0.1.75.1 (< 0.1.76): install button disabled + reason.
    {
      const page = await openCase('too-old');
      await page.locator('label.model-download-variant[data-quant="GSQ-RCO-IQ2_S"]').click();
      await page.waitForTimeout(200);
      const btn = page.locator('[data-testid="model-download-prepare-btn"]');
      assert.equal(await btn.isDisabled(), true, `${lang}/too-old: prepare button must be disabled`);
      const gateErr = await page.locator('[data-testid="shape-engine-gate-error"]').innerText();
      assert.match(gateErr, /0\.1\.75\.1/);
      assert.match(gateErr, /0\.1\.76/);
      if (!zh) {
        const bodyText = await page.locator('.model-download-detail').innerText();
        assert.doesNotMatch(bodyText, /[\u4e00-\u9fff]/, 'en/too-old must not contain CJK characters');
      }
      await page.locator('.model-download-detail').screenshot({ path: resolve(output, `${lang}-b-gsq-engine-too-old.png`) });
      await page.close();
    }

    // (c) Intel-only GPU: the three GSQ-RCO builds greyed out/disabled with bilingual backend block note.
    {
      const page = await openCase('intel');
      for (const q of ['GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S']) {
        const row = page.locator(`label.model-download-variant[data-quant="${q}"]`);
        assert.equal(await row.getAttribute('data-backend-blocked'), 'true', `${lang}/intel: ${q} must be backend-blocked`);
      }
      const noteText = await page.locator('[data-testid="quant-backend-blocked-note"]').innerText();
      assert.match(noteText, /GSQ-RCO-IQ2_S/);
      assert.match(noteText, /NVIDIA \/ AMD/);
      if (!zh) {
        const bodyText = await page.locator('.model-download-detail').innerText();
        assert.doesNotMatch(bodyText, /[\u4e00-\u9fff]/, 'en/intel must not contain CJK characters');
      }
      await page.locator('.model-download-detail').screenshot({ path: resolve(output, `${lang}-c-gsq-intel-blocked.png`) });
      await page.close();
    }

    console.log(`${lang}: OK`);
  }

  assert.deepEqual(failures, []);
  console.log(`screenshots written to ${output}`);
} finally {
  await browser?.close();
  await server.close();
}
