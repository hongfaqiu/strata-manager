import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import vm from 'node:vm';
import ts from 'typescript';

const jsx = (type, props) => ({ type, props: props ?? {} });
const nodes = tree => !tree || typeof tree !== 'object' ? [] : [tree, ...[tree.props?.children].flat(Infinity).flatMap(nodes)];
const text = tree => nodes(tree).flatMap(node => [node.props.children].flat(Infinity)).filter(child => typeof child === 'string' || typeof child === 'number').join('');
const hover = tree => nodes(tree).filter(node => node.type === DraftingHelp).map(node => node.props.text).join('\n');
const all = tree => `${text(tree)}\n${hover(tree)}`;
const compile = file => ts.transpileModule(readFileSync(new URL(file, import.meta.url), 'utf8'), { compilerOptions: { module: ts.ModuleKind.CommonJS, jsx: ts.JsxEmit.ReactJSX, target: ts.ScriptTarget.ES2022 } }).outputText;
const drafting = { exports: {} };
vm.runInNewContext(compile('../../../../packages/core/src/drafting.ts'), { module: drafting, exports: drafting.exports, require: () => ({}) });
const Segmented = props => jsx('segmented', props);
const Dflash2Download = props => jsx('dflash2-download', props);
const DraftingHelp = props => jsx('drafting-help', props);
const Dflash2CustomPack = props => jsx('dflash2-custom-pack', props);
const control = { exports: {} };
vm.runInNewContext(compile('./StartupDraftingControl.tsx'), { module: control, exports: control.exports, require: name => ({ '@strata-manager/core': drafting.exports, '../OfficialControls': { Segmented }, './Dflash2Download': { Dflash2Download }, './Dflash2CustomPack': { Dflash2CustomPack }, './DraftingHelp': { DraftingHelp }, 'react/jsx-runtime': { jsx, jsxs: jsx } })[name] ?? {} });
const { StartupDraftingControl } = control.exports;
const render = (config, extra = {}) => { const changes = []; const tree = StartupDraftingControl({ zh: true, config, disabled: false, showParameterNames: false, onChange: next => changes.push(JSON.parse(JSON.stringify(next))), ...extra }); return { tree, changes, segmented: nodes(tree).find(node => node.type === Segmented) }; };
const mtpArgs = { args: ['--native', 'm.gguf', '--mtp', 'D:\\data\\mtp\\rt', '--spec'] };

test('offers Auto / MTP / Off; DFlash2 stays hidden without a capability', () => {
  const { segmented, tree } = render(mtpArgs, { engineVersion: '0.1.51' });
  assert.deepEqual([...segmented.props.options.map(o => o.label)], ['自动', 'MTP', '关']);
  assert.equal(segmented.props.value, 'auto');
  assert.match(text(tree), /预测（投机解码）/);
  const en = render(mtpArgs, { zh: false, engineVersion: '0.1.51' });
  assert.deepEqual([...en.segmented.props.options.map(o => o.label)], ['Auto', 'MTP', 'Off']);
  assert.match(text(en.tree), /Drafting \(speculative decoding\)/);
  const served = render({ ...mtpArgs, model_name: 'qwen3.8-flash-next-iq3_s' }, { engineVersion: '0.1.51', dflash2Served: true });
  assert.deepEqual([...served.segmented.props.options.map(o => o.value)], ['auto', 'mtp', 'dflash2', 'off']);
});

test('0.1.48+ writes drafting; 0.1.47 writes mtp:false only for Off', () => {
  const modern = render({ ...mtpArgs, mtp: false }, { engineVersion: '0.1.48' });
  assert.equal(modern.segmented.props.value, 'off');
  modern.segmented.props.onValueChange('mtp');
  assert.deepEqual(modern.changes[0], { ...mtpArgs, drafting: 'mtp' });
  const legacy = render(mtpArgs, { engineVersion: '0.1.47' });
  legacy.segmented.props.onValueChange('off');
  legacy.segmented.props.onValueChange('auto');
  assert.deepEqual(legacy.changes, [{ ...mtpArgs, mtp: false }, mtpArgs]);
  assert.match(hover(legacy.tree), /"mtp": false/);
});

test('engines older than 0.1.46 lock the toggle with a note; no draft layer is pointed out', () => {
  const old = render(mtpArgs, { engineVersion: '0.1.45' });
  assert.ok(old.segmented.props.options.every(o => o.disabled));
  old.segmented.props.onValueChange('off');
  assert.equal(old.changes.length, 0);
  assert.match(hover(old.tree), /0\.1\.46/);
  assert.match(text(old.tree), /0\.1\.46\+/, 'the short unsupported line stays visible');
  const noLayer = render({ args: ['--native', 'm.gguf'] }, { engineVersion: '0.1.51' });
  assert.match(text(noLayer.tree), /缺少 --mtp 草稿层：自动 \/ MTP 不会启用预测/, 'the warning stays visible, in short form');
  assert.match(hover(noLayer.tree), /没有 MTP 草稿层/);
});

test('engine 0.1.56 offers DFlash2 and says it moves to MTP for 2+ concurrent requests', () => {
  const qwen = { ...mtpArgs, model_name: 'qwen3.8-flash-next-iq3_s' };
  assert.equal(drafting.exports.engineServesDflash2('0.1.56'), true);
  assert.equal(drafting.exports.engineServesDflash2('0.1.55'), false);
  assert.equal(drafting.exports.engineServesDflash2(null), null);
  const single = render(qwen, { engineVersion: '0.1.56', dflash2Served: true });
  assert.deepEqual([...single.segmented.props.options.map(o => o.label)], ['自动', 'MTP', 'DFlash2', '关']);
  assert.match(hover(single.tree), /单个请求按显卡与模型量化自动选择 DFlash2 或 MTP/);
  assert.doesNotMatch(text(single.tree), /单个请求按显卡/, 'the long Auto explanation is not always visible');
  assert.doesNotMatch(all(single.tree), /改用 MTP/);
  const several = render({ ...qwen, parallel: 4 }, { engineVersion: '0.1.56', dflash2Served: true });
  assert.match(text(several.tree), /并发 4 个请求：DFlash2 一次只服务一个请求，将改用 MTP/);
  const batch = render({ ...qwen, args: [...qwen.args, '--batch=2'], drafting: 'dflash2' }, { zh: false, engineVersion: '0.1.56', dflash2Served: true });
  assert.match(text(batch.tree), /2 concurrent requests: DFlash2 serves one request at a time/);
  assert.doesNotMatch(all(render({ ...qwen, parallel: 4, drafting: 'mtp' }, { engineVersion: '0.1.56', dflash2Served: true }).tree), /改用 MTP/);
  // Auto on one request needs no --mtp layer once DFlash2 is served.
  assert.doesNotMatch(all(render({ args: ['--native', 'm.gguf'], model_name: 'qwen3.8-flash-next-iq3_s' }, { engineVersion: '0.1.56', dflash2Served: true }).tree), /没有 MTP 草稿层/);
});

test('a managed Qwen3.8 offers 「下载 DFlash2」; a start never downloads it (no first-start wording)', () => {
  const qwen = { ...mtpArgs, model_name: 'qwen3.8-flash-next-unsloth-ud-q4_k_xl' };
  const profile = { id: 'p', managed: true, configPath: '/c.json' };
  const download = tree => nodes(tree).find(node => node.type === Dflash2Download);
  const single = render(qwen, { engineVersion: '0.1.56', dflash2Served: true, profile });
  assert.equal(download(single.tree)?.props.profile, profile);
  assert.match(hover(single.tree), /需先点「下载 DFlash2」，启动时不会自动下载/);
  assert.doesNotMatch(all(single.tree), /首次下载/);
  assert.doesNotMatch(all(render(qwen, { zh: false, engineVersion: '0.1.56', dflash2Served: true, profile }).tree), /on first start/);
  assert.equal(download(render({ ...qwen, parallel: 2 }, { engineVersion: '0.1.56', dflash2Served: true, profile }).tree), undefined, 'MTP runs for 2+ requests under Auto');
  assert.equal(download(render({ ...qwen, drafting: 'mtp' }, { engineVersion: '0.1.56', dflash2Served: true, profile }).tree), undefined);
  assert.equal(download(render(qwen, { engineVersion: '0.1.56', dflash2Served: true, profile: { ...profile, managed: false } }).tree), undefined, 'a connected external service has no runtime to run fetch in');
  assert.equal(download(render(qwen, { engineVersion: '0.1.55', dflash2Served: false, profile }).tree), undefined);

  // Engine 0.1.57+: hand-selected DFlash2 on non-Metal keeps concurrent slots and still offers download; Metal falls back to MTP.
  const named57 = render({ ...qwen, parallel: 4, drafting: 'dflash2', backend: 'cuda' }, { engineVersion: '0.1.57', dflash2Served: true, profile });
  assert.equal(download(named57.tree)?.props.profile, profile, 'named DFlash2 on 0.1.57+ CUDA keeps download available with parallel=4');
  assert.match(text(named57.tree), /已手动选择 DFlash2，引擎将为每个并发槽启用 DFlash2 草稿/);

  const metalNamed57 = render({ ...qwen, parallel: 2, drafting: 'dflash2' }, { engineVersion: '0.1.58', dflash2Served: true, profile, mac: true });
  assert.equal(download(metalNamed57.tree), undefined, 'Metal still falls back to MTP for 2+ requests');
  assert.match(text(metalNamed57.tree), /Mac（Metal）引擎不支持多并发 DFlash2，将改用 MTP/);

  // Unknown backend (even with 'rx' in directory path) conservatively warns that 2+ requests fall back to MTP.
  const unknownNamed57 = render({ ...qwen, parallel: 2, drafting: 'dflash2', exe: 'D:\\rx_workspace\\strata\\engine.exe' }, { engineVersion: '0.1.58', dflash2Served: true, profile });
  assert.equal(download(unknownNamed57.tree), undefined, 'Unknown backend conservatively treats 2+ requests as falling back to MTP');
  assert.match(text(unknownNamed57.tree), /并发 2 个请求：DFlash2 一次只服务一个请求，将改用 MTP/);
});

test('offers custom DFlash2 pack section whenever served and mode is auto or dflash2, without requiring managed profile', () => {
  const qwen = { ...mtpArgs, model_name: 'qwen3.8-flash-next-iq3_s' };
  const customPack = tree => nodes(tree).find(node => node.type === Dflash2CustomPack);

  // Unmanaged / external profile still gets the custom pack section
  const unmanaged = render(qwen, { engineVersion: '0.1.58', releaseVersion: '0.2.26', dflash2Served: true, profile: { id: 'p', managed: false, configPath: '/c.json' } });
  assert.ok(customPack(unmanaged.tree), 'visible for unmanaged profile in auto mode');
  assert.equal(customPack(unmanaged.tree).props.releaseVersion, '0.2.26');

  // Also visible in explicit dflash2 mode even without a profile prop
  const named = render({ ...qwen, drafting: 'dflash2' }, { engineVersion: '0.1.58', releaseVersion: '0.2.26', dflash2Served: true });
  assert.ok(customPack(named.tree), 'visible in dflash2 mode');

  // Hidden in mtp / off modes and when not served
  assert.equal(customPack(render({ ...qwen, drafting: 'mtp' }, { engineVersion: '0.1.58', releaseVersion: '0.2.26', dflash2Served: true }).tree), undefined);
  assert.equal(customPack(render({ ...qwen, drafting: 'off' }, { engineVersion: '0.1.58', releaseVersion: '0.2.26', dflash2Served: true }).tree), undefined);
  assert.equal(customPack(render(qwen, { engineVersion: '0.1.55', releaseVersion: '0.2.26', dflash2Served: false }).tree), undefined);
  assert.equal(customPack(render({ ...mtpArgs, model_name: 'qwen3.8-flash-next-coder-iq1_m' }, { engineVersion: '0.1.58', releaseVersion: '0.2.26', dflash2Served: true }).tree), undefined);
});

test('Dflash2CustomPack enforces Strata 0.2.26+ gate, exact copy, and clear action', () => {
  const renderCustom = (props) => {
    const states = [];
    let stateIndex = 0;
    const hooks = {
      useState: initial => {
        const idx = stateIndex++;
        if (!(idx in states)) states[idx] = typeof initial === 'function' ? initial() : initial;
        return [states[idx], value => { states[idx] = typeof value === 'function' ? value(states[idx]) : value; }];
      },
      useRef: initial => ({ current: initial }),
      useEffect: () => {},
    };
    const mod = { exports: {} };
    const dummyIcon = name => p => jsx(name, p);
    vm.runInNewContext(compile('./Dflash2CustomPack.tsx'), {
      module: mod,
      exports: mod.exports,
      require: name => ({
        react: hooks,
        'lucide-react': { FolderOpen: dummyIcon('folder'), LoaderCircle: dummyIcon('loader'), X: dummyIcon('x') },
        '@strata-manager/core': { ...drafting.exports, normalizeError: e => ({ message: String(e?.message ?? e) }) },
        './DraftingHelp': { DraftingHelp },
        'react/jsx-runtime': { jsx, jsxs: jsx },
      })[name] ?? {},
    });
    const changes = [];
    const tree = mod.exports.Dflash2CustomPack({
      zh: true,
      config: { args: [], drafting: 'auto' },
      engineVersion: '0.1.58',
      releaseVersion: '0.2.26',
      disabled: false,
      onChange: next => changes.push(JSON.parse(JSON.stringify(next))),
      ...props,
    });
    return { tree, changes };
  };

  // Exact zh / en copy and no third-party URLs
  const zhView = renderCustom({});
  const zhText = text(zhView.tree);
  assert.match(zhText, /使用自己的 DFlash2 pack 文件/);
  assert.doesNotMatch(zhText, /不保证与所选主模型兼容/, 'the long note is folded into the ⓘ hover');
  assert.match(hover(zhView.tree), /使用你自己提供的 DFlash2 草稿文件，不保证与所选主模型兼容。/);
  assert.equal(nodes(zhView.tree).find(n => n.type === DraftingHelp).props.label, '自带 pack 说明');
  assert.match(zhText, /选择 \.pack 文件…/);
  assert.doesNotMatch(all(zhView.tree), /https?:\/\//);
  assert.equal(nodes(zhView.tree).find(n => n.props['data-testid'] === 'dflash2-custom-pack-choose').props.disabled, false);
  assert.equal(nodes(zhView.tree).find(n => n.props['data-testid'] === 'dflash2-custom-pack-upgrade'), undefined);

  const enView = renderCustom({ zh: false });
  const enText = text(enView.tree);
  assert.match(enText, /Use your own DFlash2 pack file/);
  assert.match(hover(enView.tree), /Use a DFlash2 draft file you provide yourself; compatibility with the selected main model is not guaranteed\./);
  assert.doesNotMatch(all(enView.tree), /[\u4e00-\u9fff]/);
  assert.match(enText, /Choose \.pack file…/);

  // Release < 0.2.26 or unknown disables controls and shows upgrade prompt
  for (const rel of ['0.2.25', null, undefined]) {
    const gated = renderCustom({ releaseVersion: rel });
    assert.equal(nodes(gated.tree).find(n => n.props['data-testid'] === 'dflash2-custom-pack-choose').props.disabled, true);
    assert.match(text(gated.tree), /需要更新上游 Strata 到 0\.2\.26 或更新版本/);
    const gatedEn = renderCustom({ zh: false, releaseVersion: rel });
    assert.match(text(gatedEn.tree), /Requires updating upstream Strata to 0\.2\.26 or newer/);
  }

  // Configured pack shows current path and Clear button removes pack without changing drafting
  const configured = renderCustom({ config: { args: [], drafting: 'dflash2', dflash2: { pack: '/models/my.pack' } } });
  assert.match(text(configured.tree), /\/models\/my\.pack/);
  const clearBtn = nodes(configured.tree).find(n => n.props['data-testid'] === 'dflash2-custom-pack-clear');
  assert.ok(clearBtn);
  assert.equal(clearBtn.props.disabled, false);
  clearBtn.props.onClick();
  assert.deepEqual(configured.changes, [{ args: [], drafting: 'dflash2' }]);
});

test('Dflash2CustomPack validates chosen .pack via Rust check and updates config only when valid', async () => {
  const runChooseScenario = async ({ selected, checkResult, engineVersion = '0.1.58', zh = true }) => {
    const states = [];
    let stateIndex = 0;
    const refs = [];
    let refIndex = 0;
    const hooks = {
      useState: initial => {
        const idx = stateIndex++;
        if (!(idx in states)) states[idx] = typeof initial === 'function' ? initial() : initial;
        return [states[idx], value => { states[idx] = typeof value === 'function' ? value(states[idx]) : value; }];
      },
      useRef: initial => {
        const idx = refIndex++;
        if (!(idx in refs)) refs[idx] = { current: initial };
        return refs[idx];
      },
      useEffect: () => {},
    };
    const dialogCalls = [];
    const checkCalls = [];
    const mod = { exports: {} };
    const dummyIcon = name => p => jsx(name, p);
    vm.runInNewContext(compile('./Dflash2CustomPack.tsx'), {
      module: mod,
      exports: mod.exports,
      require: name => ({
        react: hooks,
        'lucide-react': { FolderOpen: dummyIcon('folder'), LoaderCircle: dummyIcon('loader'), X: dummyIcon('x') },
        './DraftingHelp': { DraftingHelp },
        '@tauri-apps/plugin-dialog': { open: async opts => { dialogCalls.push(opts); return selected; } },
        '@strata-manager/core': {
          ...drafting.exports,
          checkDflash2Pack: async p => { checkCalls.push(p); return checkResult; },
          normalizeError: e => ({ message: String(e?.message ?? e) }),
        },
        'react/jsx-runtime': { jsx, jsxs: jsx },
      })[name] ?? {},
    });
    const changes = [];
    const props = {
      zh,
      config: { args: [], drafting: 'auto', draft_model: '/old/stale.pack', dflash2: { tap: 'block-input' } },
      engineVersion,
      releaseVersion: '0.2.26',
      disabled: false,
      onChange: next => changes.push(JSON.parse(JSON.stringify(next))),
    };
    const renderTree = () => {
      stateIndex = 0;
      refIndex = 0;
      return mod.exports.Dflash2CustomPack(props);
    };
    const tree1 = renderTree();
    const chooseBtn = nodes(tree1).find(n => n.props['data-testid'] === 'dflash2-custom-pack-choose');
    chooseBtn.props.onClick();
    await new Promise(resolve => setImmediate(resolve));
    await new Promise(resolve => setImmediate(resolve));
    const tree2 = renderTree();
    return { tree: tree2, changes, dialogCalls, checkCalls };
  };

  // Valid pack: calls open with pack filter, validates, applies dflash2.pack + drafting:'dflash2' and drops draft_model
  const valid = await runChooseScenario({
    selected: '/raw/my.pack',
    checkResult: { ok: true, path: '/canonical/my.pack', bytes: 2_000_000 },
  });
  assert.deepEqual(JSON.parse(JSON.stringify(valid.dialogCalls[0].filters)), [{ name: 'DFlash2 pack', extensions: ['pack'] }]);
  assert.deepEqual(valid.checkCalls, ['/raw/my.pack']);
  assert.deepEqual(valid.changes, [{
    args: [],
    drafting: 'dflash2',
    dflash2: { tap: 'block-input', pack: '/canonical/my.pack' },
  }]);
  assert.equal(nodes(valid.tree).find(n => n.props['data-testid'] === 'dflash2-custom-pack-error'), undefined);

  // Invalid pack: shows inline error and leaves config untouched
  const invalid = await runChooseScenario({
    selected: '/raw/bad.pack',
    checkResult: { ok: false, error: 'badMagic' },
    zh: false,
  });
  assert.equal(invalid.changes.length, 0);
  const errNode = nodes(invalid.tree).find(n => n.props['data-testid'] === 'dflash2-custom-pack-error');
  assert.ok(errNode);
  assert.match(text(errNode), /DF2P/);
});

test('Qwen4: no false MTP warning when qwen4_mtp is present; factual notice when missing or off', () => {
  const q4WithMtp = {
    model_name: 'qwen4-35b-a3b-compact',
    exe: 'component:strata-q4-lite/strata-q4-lite',
    args: ['--model', '/m/Qwen4-35B-A3B-Compact.strata'],
    qwen4_mtp: '/m/Qwen4-35B-A3B-MTP.strata',
    qwen4_mtp_mode: 'auto',
    drafting: 'mtp',
  };
  const okZh = render(q4WithMtp, {
    engineVersion: '0.1.58',
    dflash2Served: true,
    gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }],
  });
  assert.doesNotMatch(all(okZh.tree), /没有 MTP 草稿层|缺少 --mtp|未配置 Qwen4 的 MTP|未配置 qwen4_mtp/);
  const okEn = render(q4WithMtp, {
    zh: false,
    engineVersion: '0.1.58',
    dflash2Served: true,
    gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }],
  });
  assert.doesNotMatch(all(okEn.tree), /no MTP draft layer|No Qwen4 MTP draft file|qwen4_mtp not set/i);
  assert.doesNotMatch(all(okEn.tree), /[\u4e00-\u9fff]/);

  // Missing qwen4_mtp -> factual hint
  const noMtp = {
    model_name: 'qwen4-35b-a3b-compact',
    exe: 'component:strata-q4-lite/strata-q4-lite',
    args: ['--model', '/m/Qwen4-35B-A3B-Compact.strata'],
    drafting: 'mtp',
  };
  const missingZh = render(noMtp, { engineVersion: '0.1.58', dflash2Served: true });
  const noLayerNode = nodes(missingZh.tree).find(n => n.props['data-testid'] === 'startup-drafting-no-layer');
  assert.ok(noLayerNode);
  assert.match(text(noLayerNode), /^未配置 qwen4_mtp：自动 \/ MTP 不会加载 MTP 草稿层$/);
  assert.match(hover(missingZh.tree), /未配置 Qwen4 的 MTP 草稿文件（qwen4_mtp）/);
  assert.doesNotMatch(all(missingZh.tree), /没有 MTP 草稿层|--mtp/);
  const missingEn = render(noMtp, { zh: false, engineVersion: '0.1.58', dflash2Served: true });
  assert.match(text(missingEn.tree), /qwen4_mtp not set: Auto \/ MTP loads no MTP draft layer/);
  assert.match(hover(missingEn.tree), /No Qwen4 MTP draft file \(qwen4_mtp\) is configured/);
  assert.doesNotMatch(all(missingEn.tree), /[\u4e00-\u9fff]/);

  // qwen4_mtp present but qwen4_mtp_mode === 'off'
  const modeOffZh = render({ ...q4WithMtp, qwen4_mtp_mode: 'off' }, { engineVersion: '0.1.58', dflash2Served: true });
  assert.match(text(modeOffZh.tree), /qwen4_mtp_mode 为 off：自动 \/ MTP 不会加载 MTP 草稿层/);
  assert.match(hover(modeOffZh.tree), /当前配置的 qwen4_mtp_mode 为 off/);
});

test('Qwen4 DFlash2 gating by GPU (NVIDIA / AMD / Intel / Apple / unknown), factual copy, no Qwen3.8 download/custom pack', () => {
  const q4 = {
    model_name: 'qwen4-35b-a3b-ud-q4_k_xl',
    exe: 'component:strata-q4-lite',
    args: ['--native', '/m/trunk40.gguf'],
    qwen4_mtp: '/m/mtp-rt',
    drafting: 'auto',
  };
  const profile = { id: 'p4', managed: true, configPath: '/q4.json' };
  const download = tree => nodes(tree).find(node => node.type === Dflash2Download);
  const customPack = tree => nodes(tree).find(node => node.type === Dflash2CustomPack);

  // NVIDIA: DFlash2 offered, factual threshold copy + RadixArk pack name, NO Qwen3.8 download or custom pack, NO performance claims
  const nvZh = render(q4, {
    engineVersion: '0.1.58',
    releaseVersion: '0.2.29',
    dflash2Served: true,
    profile,
    gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }],
  });
  assert.deepEqual([...nvZh.segmented.props.options.map(o => o.value)], ['auto', 'mtp', 'dflash2', 'off']);
  assert.equal(download(nvZh.tree), undefined);
  assert.equal(customPack(nvZh.tree), undefined);
  assert.match(hover(nvZh.tree), /仅 NVIDIA 算力 7\.5 及以上；以启动日志或引擎实际参数为准/);
  assert.match(hover(nvZh.tree), /RadixArk\/Qwen4-35B-A3B-Dflash2/);
  assert.match(hover(nvZh.tree), /并非 Qwen3\.8 的 DFlash2 pack/);
  assert.doesNotMatch(text(nvZh.tree), /RadixArk|算力 7\.5|并非 Qwen3\.8/, 'threshold and pack notes are not always visible');
  assert.doesNotMatch(all(nvZh.tree), /更快|推荐|已启用 DFlash2/);
  const help = nodes(nvZh.tree).find(n => n.type === DraftingHelp);
  assert.ok(help, 'an info button exists');
  assert.equal(help.props.label, '预测说明');
  assert.match(hover(nvZh.tree), /自动：Qwen4 默认使用 MTP/);

  const nvEn = render(q4, {
    zh: false,
    engineVersion: '0.1.58',
    releaseVersion: '0.2.29',
    dflash2Served: true,
    profile,
    gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }],
  });
  assert.match(hover(nvEn.tree), /NVIDIA compute capability 7\.5 or newer only; check the start log or the engine's actual arguments\./);
  assert.match(hover(nvEn.tree), /RadixArk\/Qwen4-35B-A3B-Dflash2/);
  assert.equal(nodes(nvEn.tree).find(n => n.type === DraftingHelp).props.label, 'About drafting');
  assert.doesNotMatch(all(nvEn.tree), /[\u4e00-\u9fff]/);
  assert.doesNotMatch(all(nvEn.tree), /\bfaster\b|\brecommended\b|DFlash2 enabled/i);

  // AMD, Intel, Apple: DFlash2 not offered when not already selected, shows unavailable reason
  for (const extra of [
    { gpus: [{ name: 'AMD Radeon RX 7900 XTX', vendor: 'amd' }] },
    { gpus: [{ name: 'Intel(R) Arc(TM) A770 Graphics', vendor: 'intel' }] },
    { mac: true, gpus: [{ name: 'Apple M4 Max', vendor: 'apple' }] },
  ]) {
    const viewZh = render(q4, { engineVersion: '0.1.58', dflash2Served: true, profile, ...extra });
    assert.deepEqual([...viewZh.segmented.props.options.map(o => o.value)], ['auto', 'mtp', 'off']);
    assert.equal(download(viewZh.tree), undefined);
    assert.equal(customPack(viewZh.tree), undefined);
    assert.match(hover(viewZh.tree), /仅 NVIDIA 算力 7\.5 及以上；以启动日志或引擎实际参数为准/);
    assert.match(text(viewZh.tree), /：Qwen4 无 DFlash2 选项$/, 'short always-visible unavailable line');
    assert.doesNotMatch(text(viewZh.tree), /算力 7\.5/);

    const viewEn = render(q4, { zh: false, engineVersion: '0.1.58', dflash2Served: true, profile, ...extra });
    assert.deepEqual([...viewEn.segmented.props.options.map(o => o.value)], ['auto', 'mtp', 'off']);
    assert.match(hover(viewEn.tree), /NVIDIA compute capability 7\.5 or newer only; check the start log or the engine's actual arguments\./);
    assert.match(text(viewEn.tree), /: no Qwen4 DFlash2 option$/);
    assert.doesNotMatch(text(viewEn.tree), /compute capability/);
    assert.doesNotMatch(all(viewEn.tree), /[\u4e00-\u9fff]/);
  }

  // Unknown GPU: DFlash2 still offered, does NOT claim supported
  const unkZh = render(q4, { engineVersion: '0.1.58', dflash2Served: true, profile });
  assert.deepEqual([...unkZh.segmented.props.options.map(o => o.value)], ['auto', 'mtp', 'dflash2', 'off']);
  assert.doesNotMatch(all(unkZh.tree), /支持显卡|已支持/);
  assert.match(hover(unkZh.tree), /仅 NVIDIA 算力 7\.5 及以上；以启动日志或引擎实际参数为准/);

  const unkEn = render(q4, { zh: false, engineVersion: '0.1.58', dflash2Served: true, profile });
  assert.deepEqual([...unkEn.segmented.props.options.map(o => o.value)], ['auto', 'mtp', 'dflash2', 'off']);
  assert.doesNotMatch(all(unkEn.tree), /supported GPUs|is supported/i);
  assert.doesNotMatch(all(unkEn.tree), /[\u4e00-\u9fff]/);
});

test('displays Requested (not enabled) for DFlash2 and verified actualDrafter when provided', () => {
  const q4Df2 = {
    model_name: 'qwen4-35b-a3b-compact',
    exe: 'component:strata-q4-lite/strata-q4-lite',
    args: ['--model', '/m/Qwen4-35B-A3B-Compact.strata'],
    qwen4_mtp: '/m/Qwen4-35B-A3B-MTP.strata',
    drafting: 'dflash2',
  };
  const reqZh = render(q4Df2, {
    engineVersion: '0.1.58',
    dflash2Served: true,
    gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }],
  });
  assert.match(text(reqZh.tree), /^.*已请求：DFlash2$/);
  assert.doesNotMatch(text(reqZh.tree), /以启动后引擎实际参数/, 'the caveat moved into the hover');
  assert.match(hover(reqZh.tree), /已请求：DFlash2（以启动后引擎实际参数与日志为准）/);
  assert.doesNotMatch(all(reqZh.tree), /已启用 DFlash2/);

  const reqEn = render(q4Df2, {
    zh: false,
    engineVersion: '0.1.58',
    dflash2Served: true,
    gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }],
  });
  assert.match(text(reqEn.tree), /Requested: DFlash2$/);
  assert.match(hover(reqEn.tree), /Requested: DFlash2 \(check actual engine arguments and start log after launch\)/);
  assert.doesNotMatch(all(reqEn.tree), /[\u4e00-\u9fff]/);

  // With verified actualDrafter = 'mtp'
  const liveZh = render(q4Df2, {
    engineVersion: '0.1.58',
    dflash2Served: true,
    gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }],
    actualDrafter: 'mtp',
  });
  assert.match(text(liveZh.tree), /已请求：DFlash2；引擎实际：MTP/);

  const liveEn = render(q4Df2, {
    zh: false,
    engineVersion: '0.1.58',
    dflash2Served: true,
    gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }],
    actualDrafter: 'mtp',
  });
  assert.match(text(liveEn.tree), /Requested: DFlash2; engine actual: MTP/);
  assert.doesNotMatch(all(liveEn.tree), /[\u4e00-\u9fff]/);
});

test('the Qwen3.8 original explanation moves verbatim into the hover; warnings stay visible but short', () => {
  const zhOld = render(mtpArgs, { engineVersion: '0.1.51' });
  assert.equal(hover(zhOld.tree).split('\n')[0], 'MTP 用草稿层一次预测多个词再由主模型校验，通常更快；“自动”按显卡与模型选择，“关”只用主模型逐词生成，便于对比或排查。');
  assert.doesNotMatch(text(zhOld.tree), /通常更快/);
  const enOld = render(mtpArgs, { zh: false, engineVersion: '0.1.51' });
  assert.equal(hover(enOld.tree).split('\n')[0], 'MTP drafts several tokens with a small layer and the main model checks them, usually faster. Auto picks by card and model; Off generates token by token with the main model only, for comparisons or troubleshooting.');
  assert.doesNotMatch(text(enOld.tree), /usually faster/);
  // Selected DFlash2 but the config still carries an off flag: short always-visible warning, full reason in the hover.
  const flagged = { model_name: 'qwen4-35b-a3b-compact', args: [], qwen4_mtp: '/m/mtp', qwen4_mtp_mode: 'off', mtp: false, drafting: 'dflash2' };
  const zh = render(flagged, { engineVersion: '0.1.58', dflash2Served: true, gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }] });
  const warn = nodes(zh.tree).find(n => n.props['data-testid'] === 'startup-drafting-off-conflict');
  assert.ok(warn);
  assert.equal(warn.props.role, 'status');
  assert.match(text(warn), /^配置带有关闭标记（mtp: false 与 qwen4_mtp_mode: "off"），DFlash2 不会生效$/);
  assert.match(hover(zh.tree), /上游不会启用 DFlash2；重新点选「DFlash2」或保存前移除该标记即可清除/);
  const en = render(flagged, { zh: false, engineVersion: '0.1.58', dflash2Served: true, gpus: [{ name: 'NVIDIA GeForce RTX 4090', vendor: 'nvidia' }] });
  assert.match(text(nodes(en.tree).find(n => n.props['data-testid'] === 'startup-drafting-off-conflict')), /^Config has an off flag \(mtp: false and qwen4_mtp_mode: "off"\); DFlash2 will not take effect$/);
  assert.match(hover(en.tree), /upstream will not use DFlash2/);
  assert.doesNotMatch(all(en.tree), /[\u4e00-\u9fff]/);
});

test('DraftingHelp is a named, focusable button whose text is exposed for hover, focus and assistive tech', () => {
  const mod = { exports: {} };
  vm.runInNewContext(compile('./DraftingHelp.tsx'), { module: mod, exports: mod.exports, require: name => ({ 'lucide-react': { CircleHelp: props => jsx('icon', props) }, 'react/jsx-runtime': { jsx, jsxs: jsx } })[name] ?? {} });
  const button = mod.exports.DraftingHelp({ label: 'About drafting', text: 'long text', testId: 'x' });
  assert.equal(button.type, 'button');
  assert.equal(button.props.type, 'button');
  assert.equal(button.props['aria-label'], 'About drafting');
  assert.equal(button.props['data-tooltip'], 'long text', 'TooltipLayer shows data-tooltip on hover and keyboard focus');
  assert.equal(button.props['aria-description'], 'long text');
  assert.notEqual(button.props.tabIndex, -1);
  assert.equal(button.props.disabled, undefined, 'never disabled, so it stays reachable even when the control is locked');
});
