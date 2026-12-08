import assert from 'node:assert/strict';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

const root = fileURLToPath(new URL('..', import.meta.url));
const server = await createServer({
  configFile: false,
  root,
  server: { middlewareMode: true },
  clearScreen: false,
  logLevel: 'error',
  optimizeDeps: { noDiscovery: true, include: [] },
});
test.after(() => server.close());

const React = await import('react');
const { renderToStaticMarkup } = await import('react-dom/server');
const { FLOATING_MONITOR_DEFAULTS, normalizeMetrics } = await server.ssrLoadModule('@strata-manager/core');
const { MonitoringPage } = await server.ssrLoadModule('/src/OfficialMonitoring.tsx');
const { FloatingMonitorContent } = await server.ssrLoadModule('/src/FloatingMonitorContent.tsx');
const { FloatingMonitorSettings } = await server.ssrLoadModule('/src/pages/FloatingMonitorSettings.tsx');

const baseMetrics = {
  live: { state: 'generating', tok_s: 52.4, prefill_tok_s_mean: 1100, running: 1, queued: 0 },
  hardware: {
    cpu: 36,
    gpu_util: 82,
    gpu_mem_used: 18 * 1073741824,
    gpu_mem_total: 24 * 1073741824,
    gpu_temp: 66,
    gpu_power: 240,
    gpu_power_limit: 350,
    ram_used: 32 * 1073741824,
    ram_total: 64 * 1073741824,
  },
  hardware_static: { cores: 16, threads: 32, gpu_name: 'RTX 4090' },
  history: {
    cpu: [20, 30, 36],
    ram_used: [28 * 1073741824, 30 * 1073741824, 32 * 1073741824],
    gpu_power: [200, 220, 240],
    total_power: [255, 280, 305],
  },
};

const renderMonitor = (raw, language) =>
  renderToStaticMarkup(
    React.createElement(MonitoringPage, {
      raw,
      language,
      showAll: false,
      onShowAll: () => {},
      sampledAt: 1700000000000,
    }),
  );

test('MonitoringPage displays total system power breakdown, RAM card and CPU card in zh-CN and en', () => {
  const raw = {
    ...baseMetrics,
    hardware: {
      ...baseMetrics.hardware,
      cpu_power: 65,
      total_power: 305,
      total_power_note: '整机功率 = GPU + CPU（Linux RAPL）',
    },
  };

  const zh = renderMonitor(raw, 'zh-CN');
  assert.match(zh, /id="mv-power">305<small>W<\/small>/);
  assert.match(zh, /id="ms-power">整机 · GPU 240 W \+ CPU 65 W<\/span>/);
  assert.match(zh, /内存占用/);
  assert.match(zh, /id="mv-ram">32\.0<small>\/ 64 GiB<\/small>/);
  assert.match(zh, /id="ms-ram">已用 50%<\/span>/);
  assert.match(zh, /id="sp-ram"[\s\S]*?<path class="line"[^>]*d="M0\.00,/);
  assert.match(zh, /id="mv-cpu">36<small>%<\/small>/);
  assert.match(zh, /id="ms-cpu">16 核心 · 32 线程 · CPU 65 W<\/span>/);
  assert.match(zh, /id="sp-cpu"[\s\S]*?<path class="line"[^>]*d="M0\.00,/);

  const en = renderMonitor(raw, 'en');
  assert.match(en, /id="mv-power">305<small>W<\/small>/);
  assert.match(en, /id="ms-power">Total · GPU 240 W \+ CPU 65 W<\/span>/);
  assert.match(en, /Memory/);
  assert.match(en, /id="mv-ram">32\.0<small>\/ 64 GiB<\/small>/);
  assert.match(en, /id="ms-ram">Used 50%<\/span>/);
});

test('MonitoringPage never disguises GPU power as total power when CPU power is unavailable', () => {
  const raw = {
    ...baseMetrics,
    hardware: {
      ...baseMetrics.hardware,
      cpu_power: null,
      total_power: null,
      total_power_note: 'CPU 功耗不可读（Linux 需放行 RAPL 计数器）',
    },
  };

  const zh = renderMonitor(raw, 'zh-CN');
  assert.match(zh, /id="mv-power">240<small>W<\/small>/);
  assert.match(zh, /id="ms-power">GPU 功耗（整机功率不可用：CPU 功耗不可读（Linux 需放行 RAPL 计数器）） · 上限 350 W<\/span>/);

  const en = renderMonitor(raw, 'en');
  assert.match(en, /id="mv-power">240<small>W<\/small>/);
  assert.match(
    en,
    /id="ms-power">GPU power \(Total power unavailable: CPU power unreadable \(Linux requires readable RAPL counters\)\) · limit 350 W<\/span>/,
  );
});

test('MonitoringPage explains total power unavailability when GPU power is also missing', () => {
  const noPower = {
    ...baseMetrics,
    hardware: {
      ...baseMetrics.hardware,
      gpu_power: null,
      gpu_power_limit: null,
      cpu_power: null,
      total_power: null,
      total_power_note: '缺少 GPU 功耗，且此平台无免权限 CPU 功耗接口',
    },
  };
  const zh = renderMonitor(noPower, 'zh-CN');
  assert.match(zh, /id="mv-power">–<\/span>/);
  assert.match(zh, /id="ms-power">整机功率不可用：缺少 GPU 功耗，且此平台无免权限 CPU 功耗接口<\/span>/);

  const en = renderMonitor(noPower, 'en');
  assert.match(en, /id="mv-power">–<\/span>/);
  assert.match(en, /id="ms-power">Total power unavailable: GPU power missing; No unprivileged CPU power API on this platform<\/span>/);

  const cpuOnly = {
    ...baseMetrics,
    hardware: {
      ...baseMetrics.hardware,
      gpu_power: null,
      gpu_power_limit: null,
      cpu_power: 58,
      total_power: null,
      total_power_note: '缺少 GPU 功耗，无法计算整机功率',
    },
  };
  const zhCpuOnly = renderMonitor(cpuOnly, 'zh-CN');
  assert.match(zhCpuOnly, /id="mv-power">–<\/span>/);
  assert.match(zhCpuOnly, /id="ms-power">整机功率不可用：缺少 GPU 功耗，无法计算整机功率 · CPU 58 W<\/span>/);
});

test('FloatingMonitorSettings lists totalPower as selectable and unchecked by default', () => {
  assert.ok(!FLOATING_MONITOR_DEFAULTS.metrics.includes('totalPower'));

  const zhHtml = renderToStaticMarkup(
    React.createElement(FloatingMonitorSettings, {
      preferences: FLOATING_MONITOR_DEFAULTS,
      desktop: true,
      language: 'zh-CN',
      onChange: () => {},
      onOpen: () => {},
    }),
  );
  assert.match(zhHtml, /aria-label="GPU 功耗"/);
  assert.match(zhHtml, /aria-label="整机功率"/);
  assert.doesNotMatch(zhHtml, /aria-label="整机功率"[^>]*checked=""/);

  const enHtml = renderToStaticMarkup(
    React.createElement(FloatingMonitorSettings, {
      preferences: FLOATING_MONITOR_DEFAULTS,
      desktop: true,
      language: 'en',
      onChange: () => {},
      onOpen: () => {},
    }),
  );
  assert.match(enHtml, /aria-label="GPU power"/);
  assert.match(enHtml, /aria-label="Total power"/);
  assert.doesNotMatch(enHtml, /aria-label="Total power"[^>]*checked=""/);
});

test('FloatingMonitorContent renders totalPower value when available and reason tooltip when unavailable', () => {
  const availableMetric = normalizeMetrics({
    live: { state: 'generating', tok_s: 50 },
    hardware: { gpu_power: 200, cpu_power: 60, total_power: 260, total_power_note: '整机功率 = GPU + CPU（Linux RAPL）' },
  });
  const htmlOk = renderToStaticMarkup(
    React.createElement(FloatingMonitorContent, {
      preferences: { ...FLOATING_MONITOR_DEFAULTS, metrics: ['power', 'totalPower'] },
      language: 'zh-CN',
      metric: availableMetric,
      history: [],
      status: '生成中',
    }),
  );
  assert.match(htmlOk, /data-metric="power"[\s\S]*?<strong>200<\/strong><small>W<\/small>/);
  assert.match(htmlOk, /data-metric="totalPower"[\s\S]*?<span class="floating-monitor-label">整机<\/span>[\s\S]*?<strong>260<\/strong><small>W<\/small>/);

  const unavailableMetric = normalizeMetrics({
    live: { state: 'generating', tok_s: 50 },
    hardware: { gpu_power: 200, total_power: null, total_power_note: '此平台无免权限 CPU 功耗接口' },
  });
  const htmlUnavailable = renderToStaticMarkup(
    React.createElement(FloatingMonitorContent, {
      preferences: { ...FLOATING_MONITOR_DEFAULTS, metrics: ['power', 'totalPower'] },
      language: 'en',
      metric: unavailableMetric,
      history: [],
      status: 'Generating',
    }),
  );
  assert.match(htmlUnavailable, /data-metric="totalPower"[^>]*title="Total power: — W \(No unprivileged CPU power API on this platform\)"/);
  assert.match(htmlUnavailable, /data-metric="totalPower"[\s\S]*?<strong>—<\/strong>/);
});
