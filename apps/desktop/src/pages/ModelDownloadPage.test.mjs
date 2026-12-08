import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import vm from 'node:vm';
import ts from 'typescript';
import * as catalog from '../../../../packages/core/src/catalog.ts';

function loadTs(relPath, deps = {}) {
  const source = ts.transpileModule(
    readFileSync(new URL(relPath, import.meta.url), 'utf8'),
    { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 } },
  ).outputText;
  const module = { exports: {} };
  vm.runInNewContext(source, { module, exports: module.exports, require: name => deps[name] ?? {} });
  return module.exports;
}

const officialSetup = loadTs('../../../../packages/core/src/official-setup.ts');
const modelDownload = loadTs('../../../../packages/core/src/model-download.ts', { './catalog': catalog, './official-setup': officialSetup });
const setupDisk = loadTs('../../../../packages/core/src/setup-disk.ts');

const jsx = (type, props) => ({ type, props: props ?? {} });
const nodes = tree => !tree || typeof tree !== 'object' ? [] : [tree, ...[tree.props?.children].flat(Infinity).flatMap(nodes)];
const textOf = tree => tree == null ? '' : typeof tree !== 'object' ? String(tree) : [tree.props?.children].flat(Infinity).map(textOf).join(' ');
const byTestId = (tree, id) => nodes(tree).find(node => node.props?.['data-testid'] === id);

const pageSource = ts.transpileModule(
  readFileSync(new URL('./ModelDownloadPage.tsx', import.meta.url), 'utf8'),
  { compilerOptions: { module: ts.ModuleKind.CommonJS, jsx: ts.JsxEmit.ReactJSX, target: ts.ScriptTarget.ES2022 } },
).outputText;

const cardSource = ts.transpileModule(
  readFileSync(new URL('./DownloadedModelsCard.tsx', import.meta.url), 'utf8'),
  { compilerOptions: { module: ts.ModuleKind.CommonJS, jsx: ts.JsxEmit.ReactJSX, target: ts.ScriptTarget.ES2022 } },
).outputText;

const setupDiskSource = ts.transpileModule(
  readFileSync(new URL('./SetupDiskStatus.tsx', import.meta.url), 'utf8'),
  { compilerOptions: { module: ts.ModuleKind.CommonJS, jsx: ts.JsxEmit.ReactJSX, target: ts.ScriptTarget.ES2022 } },
).outputText;

const runtimeFixture = {
  id: 'rt-1',
  name: 'Strata',
  baseUrl: 'http://127.0.0.1:8080',
  managed: true,
  installDir: 'D:\\Strata',
  configPath: 'D:\\Strata\\strata.json',
};

const readyDisk = {
  status: 'ready',
  dataDirectory: 'D:\\Strata\\data',
  modelDirectory: 'D:\\Strata\\models',
  modelDownloadBytesEstimate: 20e9,
  reusableModelBytes: 0,
  additionalBytesEstimate: 25e9,
  estimate: true,
  volumes: [{ directory: 'D:\\Strata\\data', mountPoint: 'D:\\', availableBytes: 200e9, requiredAdditionalBytesEstimate: 25e9 }],
  reason: 'ok',
  source: 'fixture',
};

function makePageFixture({ defaultsQuery, diskQuery, downloadedModels = [] } = {}) {
  const slots = [];
  const effects = [];
  const refs = [];
  let stateCursor = 0;
  let refCursor = 0;
  let rafCallbacks = [];
  const module = { exports: {} };
  const iconStub = new Proxy({}, { get: (_, prop) => String(prop) });
  const coreStub = {
    ...catalog,
    ...modelDownload,
    ...setupDisk,
    runtimePackagePlatform: () => 'windows',
    filterCatalogForPlatform: items => items,
    officialFamilyBlock: () => undefined,
    platformQuants: quants => [...quants],
    visionReaderOfInstall: () => true,
    engineAllowsImageInput: (modelImages) => modelImages,
    engineVisionTextOnly: () => 'text-only',
    estimatePerformance: () => null,
    formatContextTokens: value => `${Math.round(value / 1024)}K`,
    isExtendedContext: value => value > 262144,
    normalizeError: cause => ({ message: cause instanceof Error ? cause.message : String(cause) }),
    loadStore: async () => null,
    saveStore: async () => undefined,
    setupDiskPreflight: async () => readyDisk,
    listLocalModels: async () => [],
    localRuntimeInstallation: async () => ({ result: null, detectedRuntimes: [] }),
    inspectModel: async () => ({}),
    localModelBaseName: group => group.name,
  };
  const baseDefaults = {
    data: modelDownload.defaultModelDownloadDefaults(),
    isPending: false,
    isError: false,
    isSuccess: true,
    error: null,
    refetch: () => {},
  };
  const baseDisk = {
    data: readyDisk,
    isPending: false,
    isError: false,
    isSuccess: true,
    error: null,
    dataUpdatedAt: 1000,
    refetch: () => {},
  };
  vm.runInNewContext(pageSource, {
    module,
    exports: module.exports,
    Date,
    Math,
    JSON,
    Map,
    Number,
    Object,
    Array,
    String,
    Promise,
    requestAnimationFrame: fn => { rafCallbacks.push(fn); return rafCallbacks.length; },
    cancelAnimationFrame: () => {},
    window: { setInterval: () => 1, clearInterval: () => {}, matchMedia: () => ({ matches: false }) },
    navigator: { userAgent: 'Windows' },
    require: name => {
      if (name.endsWith('.css')) return {};
      if (name === 'react') {
        return {
          useState: initial => {
            const index = stateCursor++;
            if (!(index in slots)) slots[index] = typeof initial === 'function' ? initial() : initial;
            return [slots[index], next => { slots[index] = typeof next === 'function' ? next(slots[index]) : next; }];
          },
          useEffect: fn => { effects.push(fn); },
          useRef: initial => {
            const index = refCursor++;
            if (!(index in refs)) refs[index] = { current: initial };
            return refs[index];
          },
        };
      }
      if (name === 'react/jsx-runtime') return { jsx, jsxs: jsx, Fragment: 'Fragment' };
      if (name === 'lucide-react') return iconStub;
      if (name === '@strata-manager/core') return coreStub;
      if (name === '@tanstack/react-query') {
        return {
          useQueryClient: () => ({ setQueryData: () => {}, invalidateQueries: () => Promise.resolve() }),
          useQuery: options => {
            const key = options.queryKey?.[0];
            if (key === 'model-download-defaults') return { ...baseDefaults, ...defaultsQuery };
            if (key === 'setupDisk') return { ...baseDisk, ...diskQuery };
            if (key === 'localModels') return { data: [], isPending: false, isError: false, isFetching: false, dataUpdatedAt: 1000, refetch: () => {} };
            return { data: undefined, isPending: false, isError: false, isFetching: false, refetch: () => {} };
          },
        };
      }
      if (name === '../OfficialControls') return { NumberField: 'NumberField', Radio: 'Radio', Toggle: 'Toggle', Segmented: 'Segmented' };
      if (name === './Deepseek41ContextPreset') return { Deepseek41ContextPreset: 'Deepseek41ContextPreset' };
      if (name === './ModelInspectPanel') return { ModelInspectPanel: 'ModelInspectPanel' };
      if (name === './ModelDownloadSettingsDialog') return { ModelDownloadSettingsDialog: 'ModelDownloadSettingsDialog' };
      if (name === './StorageLocation') return { ModelLocationStrip: 'ModelLocationStrip' };
      if (name === './ResourceAssessmentPanel') return { ResourceAssessmentPanel: 'ResourceAssessmentPanel' };
      if (name === './ContextExtensionNotice') return { ContextExtensionNotice: 'ContextExtensionNotice' };
      if (name === './OrcaImportPanel') return { OrcaImportPanel: 'OrcaImportPanel' };
      if (name === './ShapeEnginePanel') return { ShapeEnginePanel: 'ShapeEnginePanel' };
      if (name === './ExistingModelPanel') return { ExistingModelPanel: 'ExistingModelPanel' };
      if (name === './existingModelCopy') return { existingModelCopy: lang => ({ title: lang === 'zh-CN' ? '使用已有模型' : 'Use an existing model' }) };
      if (name === './orcaCopy') return { orcaCopy: { 'zh-CN': { title: 'ORCA', badge: 'b' }, en: { title: 'ORCA', badge: 'b' } } };
      if (name === './D2Visuals') return { D2DotAxis: 'D2DotAxis' };
      if (name === './catalogLive') {
        return {
          quantLive: () => ({ fit: 'fits', local: false, downloading: false, failed: false }),
          rowLive: () => ({ fit: 'fits', local: false, downloading: false, failed: false }),
          useCatalogNews: () => ({}),
          useChangedRows: () => new Set(),
        };
      }
      if (name === './DownloadedModelsCard') {
        return {
          DownloadedModelsCard: 'DownloadedModelsCard',
          ModelSourceChoice: 'ModelSourceChoice',
          onboardCopy: () => ({ onDisk: '本机已有', useDirect: '直接使用', noRedownload: '不用重新下载' }),
        };
      }
      if (name === './downloadedModels') {
        return {
          useDownloadedModels: () => ({ data: downloadedModels }),
          unusedDownloaded: models => models,
        };
      }
      if (name === './CommunityModelDetail') return { CommunityModelDetail: 'CommunityModelDetail' };
      if (name === '../catalog/catalogCopy') return { catalogCopy: () => ({ scopeLabel: 's', scopeOfficial: 'o', scopeCommunity: 'c', discovery: {}, refresh: 'r', communityIntro: '', colSpeed: 'speed', macUnavailableHeading: '', unavailableHeading: '' }) };
      if (name === '../catalog/catalogUi') return { basisText: () => '', catalogHardware: () => ({}), MacBlockNotes: 'MacBlockNotes', CommunityBadge: 'CommunityBadge', EstimateCell: 'EstimateCell', MemoryNote: 'MemoryNote', useCommunityModels: () => ({ models: [], state: 'idle', refresh: () => {} }) };
      return {};
    },
  });

  const defaultProps = {
    language: 'zh-CN',
    desktop: true,
    fallbackRuntime: runtimeFixture,
    runtimes: [runtimeFixture],
    runtimeVersions: [{ installDir: runtimeFixture.installDir, runtimeVersion: '0.2.30', releaseVersion: '0.2.30' }],
    detectedRuntimes: [],
    windows: true,
    busy: false,
    tasks: [],
    machineMemoryGB: 64,
    platform: 'windows',
    onRuntimeChange: () => {},
    onChooseDirectory: async () => null,
    onChooseFile: async () => null,
    onPrepare: async () => {},
    onLocalSetup: async () => undefined,
    onImportConfig: async () => {},
    onTasks: () => {},
    onEnvironment: () => {},
  };

  return {
    exports: module.exports,
    refs,
    render(overrideProps = {}) {
      stateCursor = 0;
      refCursor = 0;
      effects.length = 0;
      return module.exports.ModelDownloadPage({ ...defaultProps, ...overrideProps });
    },
    flushEffects() {
      for (const fn of effects.splice(0)) fn();
      for (const fn of rafCallbacks.splice(0)) fn();
    },
  };
}

test('ModelDownloadPage footer shows actionable bilingual blocked reasons and only shows ready text when truly ready', () => {
  const readyZh = /下载 → 打包 → 生成配置/;
  const readyEn = /Download → pack → create configuration/;

  const scenarios = [
    {
      name: 'not desktop',
      props: { desktop: false },
      zh: /需要桌面后台执行模型准备/,
      en: /Preparing models requires the desktop backend/,
      kind: 'no-desktop',
      role: 'status',
    },
    {
      name: 'defaults pending',
      defaultsQuery: { isPending: true, isSuccess: false, data: undefined },
      zh: /公共配置读取中/,
      en: /Loading shared settings/,
      kind: 'defaults-pending',
      role: 'status',
    },
    {
      name: 'defaults error',
      defaultsQuery: { isPending: false, isError: true, isSuccess: false, data: undefined, error: new Error('corrupt json') },
      zh: /公共配置读取失败，请打开「模型下载配置」检查后保存/,
      en: /Shared settings could not be read/,
      kind: 'defaults-error',
      role: 'alert',
    },
    {
      name: 'no runtime selected',
      props: { fallbackRuntime: undefined, runtimes: [], runtimeVersions: [] },
      zh: /尚未选择运行环境，请点「选择运行环境」或「安装运行环境」/,
      en: /No runtime selected yet/,
      kind: 'no-runtime',
      role: 'alert',
    },
    {
      name: 'busy operation in progress',
      props: { busy: true },
      zh: /请等待当前操作完成/,
      en: /Wait for the current operation/,
      kind: 'busy',
      role: 'status',
    },
    {
      name: 'disk pending',
      diskQuery: { isPending: true, isSuccess: false, data: undefined },
      zh: /正在检查磁盘空间/,
      en: /Checking disk space/,
      kind: 'disk-pending',
      role: 'status',
    },
    {
      name: 'disk query error includes normalized message',
      diskQuery: { isPending: false, isError: true, isSuccess: false, data: undefined, error: new Error('EACCES: access denied') },
      zh: /磁盘空间检查失败：EACCES: access denied/,
      en: /Disk space check failed: EACCES: access denied/,
      kind: 'disk-error',
      role: 'alert',
    },
    {
      name: 'disk insufficient shows structured localized reason in zh and en',
      diskQuery: {
        data: {
          ...readyDisk,
          status: 'insufficient',
          reason: 'D:\\ 可用 12.00 GB，预计还需 40.00 GB。',
          reasonCodes: ['insufficient'],
          reasonDetails: [{ kind: 'insufficientVolume', volume: 'D:\\', availableBytes: 12e9, requiredBytes: 40e9 }],
        },
      },
      zh: /磁盘空间不足：D:\\ 可用 12\.00 GB，预计还需 40\.00 GB。/,
      en: /Insufficient disk space: D:\\ has 12\.00 GB free, 40\.00 GB more needed\./,
      enNoCjk: true,
      kind: 'disk-insufficient',
      role: 'alert',
    },
    {
      name: 'disk unknown shows structured localized reason in zh and en',
      diskQuery: {
        data: {
          ...readyDisk,
          status: 'unknown',
          reason: '无法读取目标磁盘容量；可能未挂载或当前用户无权限',
          reasonCodes: ['unreadable'],
          reasonDetails: [{ kind: 'unreadableVolume', directory: 'D:\\Strata\\data', cause: 'permissionDenied', errno: 13 }],
        },
      },
      zh: /无法核验磁盘空间：无法读取目标磁盘容量（D:\\Strata\\data，权限不足，错误码 13）。/,
      en: /Unable to verify disk space: Could not read free space on D:\\Strata\\data \(permission denied, errno 13\)\./,
      enNoCjk: true,
      kind: 'disk-unknown',
      role: 'alert',
    },
    {
      name: 'disk unknown falls back to legacy reason when structured fields are absent',
      diskQuery: { data: { ...readyDisk, status: 'unknown', reason: 'legacy backend reason' } },
      zh: /无法核验磁盘空间：legacy backend reason/,
      en: /Unable to verify disk space: legacy backend reason/,
      kind: 'disk-unknown',
      role: 'alert',
    },
  ];

  for (const scenario of scenarios) {
    for (const language of ['zh-CN', 'en']) {
      const ui = makePageFixture({ defaultsQuery: scenario.defaultsQuery, diskQuery: scenario.diskQuery });
      const tree = ui.render({ ...scenario.props, language });
      const btn = byTestId(tree, 'model-download-prepare-btn');
      const status = byTestId(tree, 'model-download-prepare-status');
      assert.equal(btn.props.disabled, true, `${scenario.name} (${language}): prepare button must be disabled`);
      assert.equal(status.props['data-reason'], scenario.kind, `${scenario.name} (${language}): expected reason kind`);
      assert.equal(status.props.role, scenario.role, `${scenario.name} (${language}): expected ARIA role`);
      const footerText = textOf(status);
      assert.match(footerText, language === 'zh-CN' ? scenario.zh : scenario.en, `${scenario.name} (${language}): footer reason text`);
      if (language === 'en' && scenario.enNoCjk) {
        assert.doesNotMatch(footerText, /[\u4e00-\u9fff]/, `${scenario.name} (en): must not contain CJK characters`);
      }
      assert.doesNotMatch(footerText, readyZh, `${scenario.name} (${language}): must not show zh ready text while disabled`);
      assert.doesNotMatch(footerText, readyEn, `${scenario.name} (${language}): must not show en ready text while disabled`);
    }
  }

  // Ready state: button enabled and ready copy appears in both languages.
  for (const [language, expected] of [['zh-CN', readyZh], ['en', readyEn]]) {
    const ui = makePageFixture();
    const tree = ui.render({ language });
    const btn = byTestId(tree, 'model-download-prepare-btn');
    const status = byTestId(tree, 'model-download-prepare-status');
    assert.equal(btn.props.disabled, false, `ready (${language}): prepare button must be enabled`);
    assert.equal(status.props['data-reason'], 'ready');
    assert.match(textOf(status), expected);
  }
});

test('resolveModelDownloadPrepareStatus respects priority order and covers release/engine/settings/context gates', () => {
  const { resolveModelDownloadPrepareStatus } = makePageFixture().exports;
  const base = {
    language: 'zh-CN',
    desktop: true,
    defaultsPending: false,
    defaultsError: false,
    defaultsSuccess: true,
    hasRuntime: true,
    releaseBlocked: false,
    engineBlocked: false,
    busy: false,
    submitting: false,
    settingsOpen: false,
    contextValid: true,
    diskPending: false,
    diskError: false,
    disk: readyDisk,
  };
  // Priority: defaultsError beats no-runtime, busy, diskError.
  assert.equal(resolveModelDownloadPrepareStatus({ ...base, defaultsError: true, defaultsSuccess: false, hasRuntime: false, busy: true, diskError: true }).kind, 'defaults-error');
  // Priority: releaseBlocked beats engineBlocked and busy.
  assert.equal(resolveModelDownloadPrepareStatus({ ...base, releaseBlocked: true, engineBlocked: true, busy: true }).kind, 'release-blocked');
  assert.match(resolveModelDownloadPrepareStatus({ ...base, releaseBlocked: true, language: 'zh-CN' }).message, /Strata 版本不足/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, releaseBlocked: true, language: 'en' }).message, /Strata release too old/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, engineBlocked: true, language: 'zh-CN' }).message, /引擎版本不足/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, engineBlocked: true, language: 'en' }).message, /Engine too old/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, settingsOpen: true, language: 'zh-CN' }).message, /请先关闭「模型下载配置」对话框/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, settingsOpen: true, language: 'en' }).message, /Close the "Download settings" dialog first/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, contextValid: false, language: 'zh-CN' }).message, /512–1,048,576/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, contextValid: false, language: 'en' }).message, /512 and 1,048,576/);
});

test('clicking header 使用已有模型 switches away from online catalog, shows notice, and scrolls + focuses existing section', () => {
  for (const [language, expectedNotice] of [['zh-CN', /已切到「使用已有模型」/], ['en', /Switched to "Use an existing model"/]]) {
    const ui = makePageFixture();
    let tree = ui.render({ language });
    assert.ok(nodes(tree).some(n => n.props?.className === 'model-download-browser'), 'starts on online catalog');
    assert.equal(byTestId(tree, 'existing-model-section'), undefined);

    const shortcut = byTestId(tree, 'existing-model-shortcut');
    shortcut.props.onClick();
    tree = ui.render({ language });

    assert.equal(nodes(tree).some(n => n.props?.className === 'model-download-browser'), false, 'online catalog hidden after switching');
    const existingSection = byTestId(tree, 'existing-model-section');
    assert.ok(existingSection, 'existing-model-section rendered');
    assert.equal(existingSection.props.tabIndex, -1, 'existing-model-section is focusable');
    const notice = byTestId(tree, 'existing-model-switch-notice');
    assert.ok(notice, 'switch notice rendered');
    assert.match(textOf(notice), expectedNotice);

    let scrolled = 0;
    let focused = 0;
    existingSection.props.ref.current = {
      scrollIntoView: () => { scrolled += 1; },
      focus: () => { focused += 1; },
    };
    ui.flushEffects();
    assert.equal(scrolled, 1);
    assert.equal(focused, 1);

    // Clicking again while already in 'existing' still scrolls and focuses.
    byTestId(tree, 'existing-model-shortcut').props.onClick();
    tree = ui.render({ language });
    ui.flushEffects();
    assert.equal(scrolled, 2);
    assert.equal(focused, 2);
  }
});

test('DownloadedModelsCard displays a visible bilingual reason when disabled and hides it when enabled', () => {
  const module = { exports: {} };
  vm.runInNewContext(cardSource, {
    module,
    exports: module.exports,
    require: name => {
      if (name.endsWith('.css')) return {};
      if (name === 'react') return { useId: () => 'dl-hint-id' };
      if (name === 'react/jsx-runtime') return { jsx, jsxs: jsx };
      if (name === 'lucide-react') return new Proxy({}, { get: (_, prop) => String(prop) });
      if (name === '@strata-manager/core') return { localModelBaseName: group => group.name };
      return {};
    },
  });
  const models = [{
    directory: 'D:\\Strata\\Models\\qwen4',
    root: 'D:\\Strata\\Models',
    group: { id: 'g1', name: 'Qwen4-35B-A3B', quant: 'Q4_K_M', totalBytes: 22e9 },
  }];
  for (const [language, expected] of [['zh-CN', /当前有操作进行中，完成后可加入/], ['en', /An operation is in progress; finish it to add/]]) {
    const disabledTree = module.exports.DownloadedModelsCard({ language, models, disabled: true, onUse: () => {} });
    const hint = byTestId(disabledTree, 'downloaded-models-disabled-hint');
    assert.ok(hint, `${language}: disabled hint must be rendered`);
    assert.match(textOf(hint), expected);
    const addBtn = byTestId(disabledTree, 'downloaded-models-add');
    assert.equal(addBtn.props.disabled, true);
    assert.equal(addBtn.props['aria-describedby'], 'dl-hint-id');
    assert.match(addBtn.props.title, expected);

    const enabledTree = module.exports.DownloadedModelsCard({ language, models, disabled: false, onUse: () => {} });
    assert.equal(byTestId(enabledTree, 'downloaded-models-disabled-hint'), undefined);
    assert.equal(byTestId(enabledTree, 'downloaded-models-add').props.disabled, false);
  }
});

test('SetupDiskStatus localizes structured disk reasons in zh and en and falls back to legacy reason', () => {
  const renderWithLang = (language, data) => {
    const module = { exports: {} };
    vm.runInNewContext(setupDiskSource, {
      module,
      exports: module.exports,
      require: name => {
        if (name.endsWith('.css')) return {};
        if (name === 'react/jsx-runtime') return { jsx, jsxs: jsx, Fragment: 'Fragment' };
        if (name === 'lucide-react') return new Proxy({}, { get: (_, prop) => String(prop) });
        if (name === 'react-i18next') return { useTranslation: () => ({ t: key => key, i18n: { language } }) };
        if (name === '@strata-manager/core') return setupDisk;
        return {};
      },
    });
    return module.exports.SetupDiskStatus({ data, pending: false, onRefresh: () => {} });
  };
  for (const [status, reason] of [['unknown', 'mount point unreadable'], ['insufficient', 'D:\\ 可用 5 GB，还需 40 GB']]) {
    const tree = renderWithLang('zh-CN', { ...readyDisk, status, reason });
    const alert = nodes(tree).find(node => node.props?.role === 'alert');
    assert.ok(alert, `${status}: alert must exist`);
    assert.match(textOf(alert), new RegExp(reason.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
  }
  const enTree = renderWithLang('en', {
    ...readyDisk,
    status: 'insufficient',
    reason: 'D:\\ 可用 18.20 GB，预计还需 40.50 GB。',
    reasonCodes: ['insufficient'],
    reasonDetails: [{ kind: 'insufficientVolume', volume: 'D:\\', availableBytes: 18.2e9, requiredBytes: 40.5e9 }],
  });
  const enAlert = nodes(enTree).find(node => node.props?.role === 'alert');
  assert.ok(enAlert);
  assert.match(textOf(enAlert), /D:\\ has 18\.20 GB free, 40\.50 GB more needed\./);
  assert.doesNotMatch(textOf(enAlert), /[\u4e00-\u9fff]/);
});

const shapePanelSource = ts.transpileModule(
  readFileSync(new URL('./ShapeEnginePanel.tsx', import.meta.url), 'utf8'),
  { compilerOptions: { module: ts.ModuleKind.CommonJS, jsx: ts.JsxEmit.ReactJSX, target: ts.ScriptTarget.ES2022 } },
).outputText;

const runtimeDownload = loadTs('../../../../packages/core/src/runtime-download.ts', { './bridge': {} });
const shapeEngineCore = loadTs('../../../../packages/core/src/shape-engine.ts', { './runtime-download': runtimeDownload });

test('ShapeEnginePanel renders all 4 states in zh-CN and en with zero CJK characters in English', () => {
  const renderPanel = (language, statusData) => {
    const slots = [];
    let cursor = 0;
    const module = { exports: {} };
    vm.runInNewContext(shapePanelSource, {
      module,
      exports: module.exports,
      require: name => {
        if (name.endsWith('.css')) return {};
        if (name === 'react') {
          return {
            useState: initial => {
              const i = cursor++;
              if (!(i in slots)) slots[i] = typeof initial === 'function' ? initial() : initial;
              return [slots[i], next => { slots[i] = typeof next === 'function' ? next(slots[i]) : next; }];
            },
            useEffect: () => {},
          };
        }
        if (name === 'react/jsx-runtime') return { jsx, jsxs: jsx, Fragment: 'Fragment' };
        if (name === 'lucide-react') return new Proxy({}, { get: (_, prop) => String(prop) });
        if (name === '@tanstack/react-query') {
          return {
            useQueryClient: () => ({ invalidateQueries: () => Promise.resolve() }),
            useQuery: () => ({ data: statusData, isPending: false, isError: false, error: null, refetch: () => Promise.resolve() }),
          };
        }
        if (name === '../OfficialControls') return { Dropdown: 'Dropdown' };
        if (name === '@strata-manager/core') {
          return {
            ...shapeEngineCore,
            normalizeError: cause => ({ message: cause instanceof Error ? cause.message : String(cause) }),
            shapeEngineStatus: async () => statusData,
            installShapeEngine: async () => ({ id: 't', kind: 'install-shape-engine', state: 'running', message: '', startedAt: 1 }),
            cancelTask: async () => undefined,
          };
        }
        return {};
      },
    });
    return module.exports.ShapeEnginePanel({ language, desktop: true });
  };

  const variants = [
    {
      assetName: 'strata-q4-lite-0.1.77-windows-x86_64-cuda-cuda13.tar.gz',
      version: '0.1.77',
      platform: 'windows-x86_64',
      backend: 'cuda',
      variant: 'cuda13',
      size: 694_765_674,
      archs: ['sm_86', 'sm_120'],
      nvidiaMinDriver: '580.65',
      recommended: true,
      compatible: true,
    },
  ];

  // 1. Not installed & downloadable
  for (const lang of ['zh-CN', 'en']) {
    const tree = renderPanel(lang, { shape: 'q4_lite', componentId: 'strata-q4-lite', platform: 'windows-x86_64', available: true, variants });
    const btn = byTestId(tree, 'shape-engine-install-btn');
    assert.ok(btn, `${lang}: install button must be shown`);
    const allText = textOf(tree);
    assert.match(allText, lang === 'zh-CN' ? /下载并安装 strata-q4-lite/ : /Download & install strata-q4-lite/);
    if (lang === 'en') assert.doesNotMatch(allText, /[\u4e00-\u9fff]/);
  }

  // 2. Downloading with progress
  for (const lang of ['zh-CN', 'en']) {
    const tree = renderPanel(lang, {
      shape: 'q4_lite',
      componentId: 'strata-q4-lite',
      platform: 'windows-x86_64',
      available: true,
      variants,
      task: { id: 't1', kind: 'install-shape-engine', state: 'running', message: '下载进度：256.0 MB / 694.8 MB（37%）', startedAt: 1 },
    });
    const bar = byTestId(tree, 'shape-engine-progress');
    assert.ok(bar, `${lang}: progress bar must be shown`);
    assert.equal(bar.props['aria-valuenow'], 37);
    assert.equal(byTestId(tree, 'shape-engine-install-btn'), undefined);
    const allText = textOf(tree);
    if (lang === 'en') assert.doesNotMatch(allText, /[\u4e00-\u9fff]/);
  }

  // 3. Installed & usable (download button hidden)
  for (const lang of ['zh-CN', 'en']) {
    const tree = renderPanel(lang, {
      shape: 'q4_lite',
      componentId: 'strata-q4-lite',
      platform: 'macos-arm64',
      installedVersion: '0.1.77',
      installedBackend: 'metal',
      available: true,
      variants,
    });
    assert.equal(byTestId(tree, 'shape-engine-install-btn'), undefined, `${lang}: download button must be hidden when installed`);
    const badge = byTestId(tree, 'shape-engine-installed-badge');
    assert.ok(badge);
    assert.match(textOf(badge), lang === 'zh-CN' ? /已安装 strata-q4-lite 0\.1\.77/ : /Installed strata-q4-lite 0\.1\.77/);
    if (lang === 'en') assert.doesNotMatch(textOf(tree), /[\u4e00-\u9fff]/);
  }

  // 4. Feed has no package for this platform -> upstream guidance, download button hidden
  for (const lang of ['zh-CN', 'en']) {
    const tree = renderPanel(lang, {
      shape: 'q4_lite',
      componentId: 'strata-q4-lite',
      platform: 'freebsd-x86_64',
      available: false,
      variants: [],
      unavailableReason: '此平台（freebsd-x86_64）暂无 strata-q4-lite 官方包 / No official strata-q4-lite package for this platform (freebsd-x86_64)',
    });
    assert.equal(byTestId(tree, 'shape-engine-install-btn'), undefined, `${lang}: download button must be hidden when unavailable`);
    const guidance = byTestId(tree, 'shape-engine-upstream-guidance');
    assert.ok(guidance);
    assert.match(textOf(guidance), lang === 'zh-CN' ? /去上游安装/ : /Install from upstream Strata/);
    if (lang === 'en') assert.doesNotMatch(textOf(tree), /[\u4e00-\u9fff]/);
  }
});
