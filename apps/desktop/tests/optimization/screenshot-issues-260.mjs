// #260 screenshots: typing into a value of the full engine argument list. The real panel, the real Dropdown, real focus;
// the configuration is the in-memory fixture (nothing is started or written). zh + en, before / after typing.
// STRATA_SCREENSHOT_DIR picks the output folder (default output/playwright/issues-260).
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { dirname, resolve } from 'node:path';
import { mkdir } from 'node:fs/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';

const fixture = dirname(fileURLToPath(import.meta.url)), root = resolve(fixture, '../../../..');
const requireDesktop = createRequire(resolve(root, 'apps/desktop/package.json'));
const { createServer } = await import(pathToFileURL(requireDesktop.resolve('vite')).href);
const { default: react } = await import(pathToFileURL(requireDesktop.resolve('@vitejs/plugin-react')).href);
const { chromium } = await import(pathToFileURL(process.env.STRATA_PLAYWRIGHT_MODULE || requireDesktop.resolve('playwright')).href);
const port = 18778;
const server = await createServer({ configFile: false, root: fixture, plugins: [react()], server: { host: '127.0.0.1', port, strictPort: true, fs: { allow: [root] } }, clearScreen: false, logLevel: 'warn' });
const output = process.env.STRATA_SCREENSHOT_DIR || resolve(root, 'output/playwright/issues-260');
await mkdir(output, { recursive: true }); await server.listen();
const failures = [];
let browser;
/** Rows as they are listed: stable key, parameter name, values, which row holds the focus. */
const screenRows = page => page.evaluate(() => [...document.querySelectorAll('.startup-argument-row')].map(row => ({
  key: row.dataset.argKey, name: row.dataset.argName,
  values: [...row.querySelectorAll('.startup-argument-operands input')].map(input => input.value),
  focused: row.contains(document.activeElement),
})));
try {
  browser = await chromium.launch({ headless: true, executablePath: process.env.STRATA_BROWSER_EXECUTABLE || undefined });
  for (const language of ['zh-CN', 'en']) {
    const zh = language === 'zh-CN', lang = zh ? 'zh' : 'en';
    const page = await browser.newPage({ viewport: { width: 1000, height: 760 }, deviceScaleFactor: 2, colorScheme: 'light' });
    page.on('pageerror', error => failures.push(`${lang}: ${error.message}`));
    page.on('console', message => { if (message.type() === 'error') failures.push(`${lang}: ${message.text()}`); });
    await page.goto(`http://127.0.0.1:${port}/issues-260-node.html?${[zh ? '' : 'en'].filter(Boolean).join('&')}`);
    // The full argument list is a <details>; open it like a user would.
    await page.locator('details.startup-arguments summary').click();
    await page.locator('.startup-argument-list').waitFor();
    await page.getByRole('combobox', { name: zh ? '参数名称 5' : 'Argument 5', exact: true }).waitFor();
    const panel = page.locator('details.startup-arguments');
    const before = await screenRows(page);
    assert.deepEqual(before.map(row => row.key), ['flag:--model', 'flag:--max-context', 'flag:--kv', 'flag:--pcie-frac', 'flag:--control-vector', 'flag:--pool-workers']);
    await panel.screenshot({ path: resolve(output, `260b-${lang}-before.png`) });

    const typeInto = async (flag, ariaLabel, key, type, fromStart = false) => {
      const box = page.getByRole('combobox', { name: ariaLabel, exact: true });
      await box.click();
      if (fromStart) await box.evaluate(input => input.setSelectionRange(0, 0));
      else await page.keyboard.press('End');
      await page.keyboard.type(type);
      // After each keystroke the panel re-reads the edited configuration: focus, caret and text stay in this box.
      await page.waitForTimeout(200);
      const state = await page.evaluate(() => {
        const input = document.activeElement;
        const row = input?.closest('.startup-argument-row');
        return { name: row?.dataset.argName, key: row?.dataset.argKey, value: input?.value, caret: input?.selectionStart, focused: !!input?.matches(':focus') };
      });
      // Built from this row's own value: a typed character lands where the caret was, never inside a neighbour's.
      assert.deepEqual(state, { name: flag, key: `flag:${flag}`, value: fromStart ? `${type}${key}` : `${key}${type}`, caret: fromStart ? type.length : key.length + type.length, focused: true }, `${lang} focus while typing into ${flag}`);
    };
    // --pool-workers (value "6"): append "4". --control-vector (value "vectors\\style.gguf"): type "2" in front of it.
    // Neither edit lands on a neighbour, and neither loses the caret.
    await typeInto('--pool-workers', zh ? '--pool-workers 值 1' : '--pool-workers value 1', '6', '4');
    await typeInto('--control-vector', zh ? '--control-vector 值 1' : '--control-vector value 1', 'vectors\\style.gguf', '2', true);
    // The name box keeps its caret while another edit re-reads the rows: put the caret in --pcie-frac's name and wait.
    const nameBox = page.getByRole('combobox', { name: zh ? '参数名称 4' : 'Argument 4', exact: true });
    await nameBox.click();
    await page.keyboard.press('End');
    await page.waitForTimeout(200);
    const nameState = await page.evaluate(() => { const input = document.activeElement; return { label: input?.getAttribute('aria-label'), caret: input?.selectionStart, value: input?.value }; });
    assert.deepEqual(nameState, { label: zh ? '参数名称 4' : 'Argument 4', caret: '--pcie-frac'.length, value: '--pcie-frac' }, `${lang} name box caret`);
    await page.keyboard.press('Escape');
    // Leave the caret in the box just edited, after the text.
    const vectorBox = page.getByRole('combobox', { name: zh ? '--control-vector 值 1' : '--control-vector value 1', exact: true });
    await vectorBox.click();
    // Caret after the "2" typed in front: the box keeps its own text and caret position.
    await vectorBox.evaluate(input => input.setSelectionRange(1, 1));
    await page.waitForTimeout(200);
    // The values on screen, by parameter name: only the two typed boxes changed.
    const after = await screenRows(page);
    const byName = Object.fromEntries(after.map(row => [row.name, row.values]));
    assert.deepEqual(byName, {
      '--model': ['models\\Qwen3.8-Flash-Next-IQ3_S-00001-of-00002.gguf'], '--max-context': ['163840'], '--kv': ['int8'], '--pcie-frac': ['0.4'],
      '--control-vector': ['2vectors\\style.gguf'], '--pool-workers': ['64'],
    });
    // Each parameter still has one row of its own (the rows are read in the effective order, so the edited ones are now
    // listed after `args`), and the caret is in the box just typed in.
    assert.deepEqual(after.map(row => row.key).sort(), before.map(row => row.key).sort());
    assert.deepEqual(after.map(row => row.key), ['flag:--model', 'flag:--max-context', 'flag:--kv', 'flag:--pcie-frac', 'flag:--pool-workers', 'flag:--control-vector']);
    assert.deepEqual(after.filter(row => row.focused).map(row => row.key), ['flag:--control-vector']);
    // The panel holds both edits as unsaved changes (it writes on save); the write path is covered by the core tests.
    assert.match(await page.locator('.startup-save-bar [role=status]').innerText(), zh ? /有未保存的改动/ : /Unsaved changes/);
    await panel.scrollIntoViewIfNeeded();
    await page.evaluate(() => [...document.querySelectorAll('.startup-argument-row')].find(row => row.dataset.argName === '--control-vector')?.scrollIntoView({ block: 'center' }));
    await panel.screenshot({ path: resolve(output, `260b-${lang}-after.png`) });
    console.log(`${lang}: OK`, JSON.stringify({ before: before.map(row => `${row.key}=${row.values.join(',')}`), after: after.map(row => `${row.key}=${row.values.join(',')}`) }));
    await page.close();
  }
  assert.deepEqual(failures, []);
  console.log(`screenshots written to ${output}`);
} finally { await browser?.close(); await server.close(); }
