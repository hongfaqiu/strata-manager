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
  const shapeMissing = { shape: 'q4_lite', label: 'strata-q4-lite', minEngine: '0.1.74', ok: false, reason: 'missing' };
  const shapeTooOld = { shape: 'q4_lite', label: 'strata-q4-lite', minEngine: '0.1.74', currentVersion: '0.1.73', ok: false, reason: 'too-old' };
  assert.equal(resolveModelDownloadPrepareStatus({ ...base, releaseBlocked: true, shapeEngineGate: shapeMissing }).kind, 'release-blocked');
  assert.equal(resolveModelDownloadPrepareStatus({ ...base, shapeEngineGate: shapeMissing, busy: true }).kind, 'shape-engine-missing');
  assert.equal(resolveModelDownloadPrepareStatus({ ...base, shapeEngineGate: shapeTooOld, busy: true }).kind, 'shape-engine-too-old');
  assert.match(resolveModelDownloadPrepareStatus({ ...base, shapeEngineGate: shapeMissing, language: 'zh-CN' }).message, /strata-q4-lite/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, shapeEngineGate: shapeMissing, language: 'en' }).message, /strata-q4-lite/);
  assert.doesNotMatch(resolveModelDownloadPrepareStatus({ ...base, shapeEngineGate: shapeMissing, language: 'en' }).message, /[\u4e00-\u9fff]/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, shapeEngineGate: shapeTooOld, language: 'zh-CN' }).message, /strata-q4-lite/);
  assert.match(resolveModelDownloadPrepareStatus({ ...base, shapeEngineGate: shapeTooOld, language: 'en' }).message, /strata-q4-lite/);
  assert.doesNotMatch(resolveModelDownloadPrepareStatus({ ...base, shapeEngineGate: shapeTooOld, language: 'en' }).message, /[\u4e00-\u9fff]/);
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

test('Qwen4 download page uses strata-q4-lite shape engine gate instead of main engine gate (missing / too-old / satisfied)', () => {
  const selectQwen4 = (ui, props) => {
    let tree = ui.render(props);
    const qwen4Btn = nodes(tree).find(node => node.type === 'button' && textOf(node).includes('Qwen4-35B-A3B'));
    assert.ok(qwen4Btn, 'Qwen4 row must be rendered in catalog');
    qwen4Btn.props.onClick();
    return ui.render(props);
  };

  // Main engine is 0.1.73 (below 0.1.74), release is 0.2.27 (satisfies 0.2.26+).
  const baseRuntime = {
    installDir: runtimeFixture.installDir,
    runtimeVersion: '0.1.73',
    releaseVersion: '0.2.27',
  };

  // 1. Missing strata-q4-lite -> blocked with shape-engine-missing, never "更新 Strata".
  for (const language of ['zh-CN', 'en']) {
    const ui = makePageFixture();
    const tree = selectQwen4(ui, { language, runtimeVersions: [{ ...baseRuntime, shapeEngineVersions: {} }] });
    assert.equal(byTestId(tree, 'model-download-prepare-btn').props.disabled, true);
    assert.equal(byTestId(tree, 'engine-gate-error'), undefined, 'main engine gate must not show for Qwen4');
    const status = byTestId(tree, 'model-download-prepare-status');
    assert.equal(status.props['data-reason'], 'shape-engine-missing');
    const gateErr = byTestId(tree, 'shape-engine-gate-error');
    assert.ok(gateErr, `${language}: shape-engine-gate-error must render`);
    const errText = textOf(gateErr);
    if (language === 'zh-CN') {
      assert.match(errText, /尚未在本机找到 strata-q4-lite 引擎/);
      assert.match(errText, /上游 Strata 应用或官方终端/);
      assert.doesNotMatch(errText, /更新 Strata/);
    } else {
      assert.match(errText, /Could not find the strata-q4-lite engine/);
      assert.match(errText, /upstream Strata app or official terminal/);
      assert.doesNotMatch(errText, /Update Strata/);
      assert.doesNotMatch(errText, /[\u4e00-\u9fff]/);
      assert.doesNotMatch(textOf(status), /[\u4e00-\u9fff]/);
    }
  }

  // 2. Installed strata-q4-lite 0.1.73 (too old) -> blocked with shape-engine-too-old, never "更新 Strata".
  for (const language of ['zh-CN', 'en']) {
    const ui = makePageFixture();
    const tree = selectQwen4(ui, { language, runtimeVersions: [{ ...baseRuntime, shapeEngineVersions: { q4_lite: '0.1.73' } }] });
    assert.equal(byTestId(tree, 'model-download-prepare-btn').props.disabled, true);
    assert.equal(byTestId(tree, 'engine-gate-error'), undefined, 'main engine gate must not show for Qwen4');
    const status = byTestId(tree, 'model-download-prepare-status');
    assert.equal(status.props['data-reason'], 'shape-engine-too-old');
    const gateErr = byTestId(tree, 'shape-engine-gate-error');
    assert.ok(gateErr, `${language}: shape-engine-gate-error must render`);
    const errText = textOf(gateErr);
    if (language === 'zh-CN') {
      assert.match(errText, /已安装的 strata-q4-lite 为 0\.1\.73，需要 0\.1\.74 或更新/);
      assert.match(errText, /上游 Strata 应用或官方终端/);
      assert.doesNotMatch(errText, /更新 Strata/);
    } else {
      assert.match(errText, /Installed strata-q4-lite is 0\.1\.73/);
      assert.match(errText, /0\.1\.74/);
      assert.doesNotMatch(errText, /Update Strata/);
      assert.doesNotMatch(errText, /[\u4e00-\u9fff]/);
      assert.doesNotMatch(textOf(status), /[\u4e00-\u9fff]/);
    }
  }

  // 3. Installed strata-q4-lite 0.1.75.1 while main engine is still 0.1.73 -> NOT blocked, neutral variant warning.
  for (const language of ['zh-CN', 'en']) {
    const ui = makePageFixture();
    const tree = selectQwen4(ui, { language, runtimeVersions: [{ ...baseRuntime, shapeEngineVersions: { q4_lite: '0.1.75.1' } }] });
    assert.equal(byTestId(tree, 'model-download-prepare-btn').props.disabled, false, `${language}: prepare button must be enabled when strata-q4-lite 0.1.75.1 is installed`);
    assert.equal(byTestId(tree, 'shape-engine-gate-error'), undefined);
    assert.equal(byTestId(tree, 'engine-gate-error'), undefined);
    assert.equal(byTestId(tree, 'model-download-prepare-status').props['data-reason'], 'ready');
    const warning = byTestId(tree, 'model-download-variant-warning');
    assert.ok(warning, `${language}: variant warning must render`);
    const warnText = textOf(warning);
    if (language === 'zh-CN') {
      assert.match(warnText, /需要 shape 引擎 strata-q4-lite 0\.1\.74\+（已安装：0\.1\.75\.1）/);
      assert.doesNotMatch(warnText, /需要引擎 0\.1\.74\+/);
    } else {
      assert.match(warnText, /Needs shape engine strata-q4-lite 0\.1\.74\+ \(installed: 0\.1\.75\.1\)/);
      assert.doesNotMatch(warnText, /Needs engine 0\.1\.74\+/);
      assert.doesNotMatch(warnText, /[\u4e00-\u9fff]/);
    }
  }
});

test('existingModelCopy provides bilingual shape engine messages without claiming Update Strata', () => {
  const languages = loadTs('../../../../packages/core/src/languages.ts');
  const { existingModelCopy } = loadTs('./existingModelCopy.ts', { '@strata-manager/core': languages });
  const zh = existingModelCopy('zh-CN');
  const en = existingModelCopy('en');

  const zhMissing = zh.shapeEngineMissing('strata-q4-lite', 'Qwen4');
  assert.match(zhMissing, /尚未在本机找到 strata-q4-lite 引擎/);
  assert.doesNotMatch(zhMissing, /更新 Strata/);

  const zhOld = zh.shapeEngineTooOld('strata-q4-lite', '0.1.73', '0.1.74');
  assert.match(zhOld, /已安装的 strata-q4-lite 为 0\.1\.73，需要 0\.1\.74 或更新/);
  assert.doesNotMatch(zhOld, /更新 Strata/);

  const enMissing = en.shapeEngineMissing('strata-q4-lite', 'Qwen4');
  assert.match(enMissing, /Could not find the strata-q4-lite engine/);
  assert.doesNotMatch(enMissing, /Update Strata/);
  assert.doesNotMatch(enMissing, /[\u4e00-\u9fff]/);

  const enOld = en.shapeEngineTooOld('strata-q4-lite', '0.1.73', '0.1.74');
  assert.match(enOld, /Installed strata-q4-lite is 0\.1\.73/);
  assert.doesNotMatch(enOld, /Update Strata/);
  assert.doesNotMatch(enOld, /[\u4e00-\u9fff]/);

  // Non-shape engine copy stays untouched.
  assert.match(zh.engine('0.1.45', '0.1.44'), /此模型需要引擎 0\.1\.45 或更新（当前：0\.1\.44）。请先更新 Strata。/);
  assert.match(en.engine('0.1.45', '0.1.44'), /This model needs engine 0\.1\.45 or newer \(current: 0\.1\.44\)\. Update Strata first\./);
});

test('existingModelEngineGates: shape families gate on the shape engine, other families keep the main engine gate (#273)', () => {
  const catalog = loadTs('../../../../packages/core/src/catalog.ts');
  const languages = loadTs('../../../../packages/core/src/languages.ts');
  const source = ts.transpileModule(
    readFileSync(new URL('./ExistingModelPanel.tsx', import.meta.url), 'utf8'),
    { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, jsx: ts.JsxEmit.ReactJSX } },
  ).outputText;
  const loaded = { exports: {} };
  vm.runInNewContext(source, { module: loaded, exports: loaded.exports, require: name => ({ '@strata-manager/core': { ...catalog, ...languages }, '@tanstack/react-query': { useQuery: () => ({}) }, react: { useEffect: () => {}, useMemo: value => value(), useRef: value => ({ current: value }), useState: value => [typeof value === 'function' ? value() : value, () => {}] }, '../OfficialControls': {}, './existing-model.css': {} })[name] ?? {} });
  const { existingModelEngineGates } = loaded.exports;
  // Qwen4: missing shape engine never reports "main engine too old" (the #273 deadlock).
  const missing = existingModelEngineGates('qwen4', 'Compact', 'setup', '0.1.73', {});
  assert.equal(missing.engineBlocked, false);
  assert.equal(missing.engineGate, null);
  assert.equal(missing.shapeEngineBlocked, true);
  assert.equal(missing.shapeEngineGate.reason, 'missing');

  // Qwen4: installed 0.1.75.1 with main engine still 0.1.73 is allowed.
  const ok = existingModelEngineGates('qwen4', 'Compact', 'setup', '0.1.73', { q4_lite: '0.1.75.1' });
  assert.equal(ok.shapeEngineBlocked, false);
  assert.equal(ok.engineBlocked, false);

  // Qwen4: installed shape engine too old is blocked as such.
  const low = existingModelEngineGates('qwen4', 'Compact', 'setup', '0.1.73', { q4_lite: '0.1.73' });
  assert.equal(low.shapeEngineBlocked, true);
  assert.equal(low.shapeEngineGate.reason, 'too-old');

  // Non-shape families keep the main engine gate unchanged.
  const qwen = existingModelEngineGates('qwen', 'Q4_K_XL', 'setup', '0.1.73', { q4_lite: '0.1.75.1' });
  assert.equal(qwen.shapeEngineGate, null);
  assert.equal(qwen.engineBlocked, false);
  const unslothOld = existingModelEngineGates('unsloth', 'UD-IQ1_M', 'setup', '0.1.56', {});
  assert.equal(unslothOld.engineBlocked, true);
  assert.equal(unslothOld.engineGate.minEngine, '0.1.57');

  // Nothing is gated until a local setup action runs.
  const idle = existingModelEngineGates('qwen4', 'Compact', 'blocked', '0.1.73', {});
  assert.equal(idle.shapeEngineGate, null);
  assert.equal(idle.engineGate, null);
});

test('Qwen4 GSQ-RCO builds enforce 0.2.29 release filter, 0.1.76 strata-q4-lite gate, and NVIDIA/AMD backend filter in zh and en', () => {
  const gsqQuants = ['GSQ-RCO-IQ2_S', 'GSQ-RCO-IQ3_XXS', 'GSQ-RCO-IQ3_S'];
  const selectQwen4 = (ui, props) => {
    let tree = ui.render(props);
    const qwen4Btn = nodes(tree).find(node => node.type === 'button' && textOf(node).includes('Qwen4-35B-A3B'));
    assert.ok(qwen4Btn, 'Qwen4 row must be rendered in catalog');
    qwen4Btn.props.onClick();
    return ui.render(props);
  };
  const variantLabels = tree => nodes(tree).filter(node => node.type === 'label' && node.props?.['data-quant']);

  // 1. Release 0.2.28 hides the three GSQ-RCO builds; 0.2.29 shows all nine.
  {
    const uiOld = makePageFixture();
    const treeOld = selectQwen4(uiOld, {
      language: 'zh-CN',
      gpus: ['NVIDIA GeForce RTX 5090, 581.15, 32607 MiB'],
      runtimeVersions: [{ installDir: runtimeFixture.installDir, runtimeVersion: '0.1.76', releaseVersion: '0.2.28', shapeEngineVersions: { q4_lite: '0.1.76' } }],
    });
    const quantsOld = variantLabels(treeOld).map(n => n.props['data-quant']);
    assert.equal(quantsOld.length, 6);
    for (const q of gsqQuants) assert.ok(!quantsOld.includes(q), `0.2.28 must hide ${q}`);

    const uiNew = makePageFixture();
    const treeNew = selectQwen4(uiNew, {
      language: 'zh-CN',
      gpus: ['NVIDIA GeForce RTX 5090, 581.15, 32607 MiB'],
      runtimeVersions: [{ installDir: runtimeFixture.installDir, runtimeVersion: '0.1.76', releaseVersion: '0.2.29', shapeEngineVersions: { q4_lite: '0.1.76' } }],
    });
    const quantsNew = variantLabels(treeNew).map(n => n.props['data-quant']);
    assert.equal(quantsNew.length, 9);
    for (const q of gsqQuants) assert.ok(quantsNew.includes(q), `0.2.29 must list ${q}`);
  }

  // 2. Selecting GSQ-RCO-IQ2_S with strata-q4-lite 0.1.75.1 disables prepare with shape-engine-too-old (needs 0.1.76); 0.1.76 enables it.
  for (const language of ['zh-CN', 'en']) {
    const ui = makePageFixture();
    const baseProps = {
      language,
      gpus: ['NVIDIA GeForce RTX 5090, 581.15, 32607 MiB'],
      runtimeVersions: [{ installDir: runtimeFixture.installDir, runtimeVersion: '0.1.75.1', releaseVersion: '0.2.29', shapeEngineVersions: { q4_lite: '0.1.75.1' } }],
    };
    let tree = selectQwen4(ui, baseProps);
    const gsqRadio = nodes(tree).find(node => node.type === 'Radio' && node.props?.value === 'GSQ-RCO-IQ2_S');
    assert.ok(gsqRadio, `${language}: GSQ-RCO-IQ2_S radio must exist`);
    assert.equal(gsqRadio.props.disabled, false);
    gsqRadio.props.onChange();
    tree = ui.render(baseProps);

    assert.equal(byTestId(tree, 'model-download-prepare-btn').props.disabled, true);
    assert.equal(byTestId(tree, 'model-download-prepare-status').props['data-reason'], 'shape-engine-too-old');
    const gateErr = byTestId(tree, 'shape-engine-gate-error');
    assert.ok(gateErr);
    const errText = textOf(gateErr);
    assert.match(errText, /0\.1\.75\.1/);
    assert.match(errText, /0\.1\.76/);
    if (language === 'en') {
      assert.doesNotMatch(errText, /[\u4e00-\u9fff]/);
      assert.doesNotMatch(textOf(byTestId(tree, 'model-download-prepare-status')), /[\u4e00-\u9fff]/);
    }

    // Upgrading strata-q4-lite to 0.1.76 unlocks the same selection.
    const okTree = ui.render({
      ...baseProps,
      runtimeVersions: [{ installDir: runtimeFixture.installDir, runtimeVersion: '0.1.75.1', releaseVersion: '0.2.29', shapeEngineVersions: { q4_lite: '0.1.76' } }],
    });
    assert.equal(byTestId(okTree, 'model-download-prepare-btn').props.disabled, false);
    assert.equal(byTestId(okTree, 'model-download-prepare-status').props['data-reason'], 'ready');
    assert.equal(byTestId(okTree, 'shape-engine-gate-error'), undefined);
  }

  // 3. Intel-only GPU greys out and disables the three GSQ-RCO rows with a bilingual reason (zero CJK in English).
  for (const language of ['zh-CN', 'en']) {
    const ui = makePageFixture();
    const tree = selectQwen4(ui, {
      language,
      gpus: ['Intel(R) Arc(TM) A770'],
      runtimeVersions: [{ installDir: runtimeFixture.installDir, runtimeVersion: '0.1.76', releaseVersion: '0.2.29', shapeEngineVersions: { q4_lite: '0.1.76' } }],
    });
    const labels = variantLabels(tree);
    for (const label of labels) {
      const q = label.props['data-quant'];
      const isGsq = gsqQuants.includes(q);
      const radio = nodes(label).find(node => node.type === 'Radio');
      if (isGsq) {
        assert.equal(label.props['data-backend-blocked'], 'true', `${language}: ${q} must be backend-blocked on Intel`);
        assert.equal(label.props['aria-disabled'], true);
        assert.match(label.props.className, /\bis-blocked\b/);
        assert.equal(radio.props.disabled, true);
        const badge = byTestId(label, `quant-backend-blocked-badge-${q}`);
        assert.ok(badge, `${language}: ${q} must show backend badge`);
        if (language === 'en') assert.doesNotMatch(textOf(badge), /[\u4e00-\u9fff]/);
      } else {
        assert.equal(label.props['data-backend-blocked'], undefined, `${language}: ${q} must remain enabled on Intel`);
        assert.equal(radio.props.disabled, false);
      }
    }
    const note = byTestId(tree, 'quant-backend-blocked-note');
    assert.ok(note, `${language}: backend block note must render on Intel-only GPU`);
    const noteText = textOf(note);
    for (const q of gsqQuants) assert.ok(noteText.includes(q), `${language}: note should name ${q}`);
    if (language === 'zh-CN') {
      assert.match(noteText, /NVIDIA \/ AMD/);
    } else {
      assert.match(noteText, /NVIDIA \/ AMD/);
      assert.doesNotMatch(noteText, /[\u4e00-\u9fff]/);
    }
  }

  // 4. NVIDIA, AMD, unknown/empty, and mixed GPUs do NOT block GSQ-RCO rows.
  for (const gpus of [
    ['NVIDIA GeForce RTX 5090, 581.15, 32607 MiB'],
    ['AMD Radeon AI PRO R9700'],
    [],
    undefined,
    ['Intel(R) UHD Graphics 770', 'NVIDIA GeForce RTX 4090'],
  ]) {
    const ui = makePageFixture();
    const tree = selectQwen4(ui, {
      language: 'en',
      gpus,
      runtimeVersions: [{ installDir: runtimeFixture.installDir, runtimeVersion: '0.1.76', releaseVersion: '0.2.29', shapeEngineVersions: { q4_lite: '0.1.76' } }],
    });
    assert.equal(byTestId(tree, 'quant-backend-blocked-note'), undefined);
    for (const q of gsqQuants) {
      const label = variantLabels(tree).find(n => n.props['data-quant'] === q);
      assert.ok(label);
      assert.equal(label.props['data-backend-blocked'], undefined);
    }
  }

  // 5. resolveModelDownloadPrepareStatus handles backendBlocked in both languages without CJK in English.
  const { resolveModelDownloadPrepareStatus } = makePageFixture().exports;
  const base = {
    desktop: true,
    defaultsPending: false,
    defaultsError: false,
    defaultsSuccess: true,
    hasRuntime: true,
    releaseBlocked: false,
    backendBlocked: true,
    engineBlocked: false,
    busy: false,
    submitting: false,
    settingsOpen: false,
    contextValid: true,
    diskPending: false,
    diskError: false,
    disk: readyDisk,
  };
  const zhBlocked = resolveModelDownloadPrepareStatus({ ...base, language: 'zh-CN' });
  const enBlocked = resolveModelDownloadPrepareStatus({ ...base, language: 'en' });
  assert.equal(zhBlocked.kind, 'backend-blocked');
  assert.equal(enBlocked.kind, 'backend-blocked');
  assert.doesNotMatch(enBlocked.message, /[\u4e00-\u9fff]/);
});
