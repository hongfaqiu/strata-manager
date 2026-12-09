import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import vm from 'node:vm';
import ts from 'typescript';

// Runs the real StartupArgumentValue (the value box of a full-argument-list row) with a minimal hook runtime and
// recordable Dropdowns (#260).
const jsx = (type, props) => ({ type, props: props === null ? null : { ...(props ?? {}) } });
const nodes = tree => !tree || typeof tree !== 'object' || Array.isArray(tree) ? [] : [tree, ...[tree.props?.children].flat(Infinity).flatMap(nodes)];
const compile = file => ts.transpileModule(readFileSync(new URL(file, import.meta.url), 'utf8'), { compilerOptions: { module: ts.ModuleKind.CommonJS, jsx: ts.JsxEmit.ReactJSX, target: ts.ScriptTarget.ES2022 } }).outputText;

// Hook slots per mounted component: React keeps them across renders, and so does this runtime. A component whose state
// is read during its render sees React's own behaviour — a `setState` inside an effect only shows on the NEXT render —
// and this runtime reproduces that: effects are applied after the tree they belong to was built.
let states = [], refs = [], stateIndex = 0, refIndex = 0, renderSlot = [];
const effects = [];
const hooks = {
  useState: initial => {
    const index = stateIndex++;
    if (!(index in states)) states[index] = typeof initial === 'function' ? initial() : initial;
    const slot = renderSlot[index];
    const setState = value => { states[index] = typeof value === 'function' ? value(states[index]) : value; };
    return [slot, setState];
  },
  // One ref per call site: the component mounts one value box per operand, in the same order every render.
  useRef: initial => {
    const index = refIndex++;
    if (!(index in refs)) refs[index] = { current: initial };
    return refs[index];
  },
  useLayoutEffect: effect => { effects.push(effect); },
  useEffect: () => {},
  // StatelessFunctionComponents (the real Dropdown) use useId; the id is never asserted here.
  useId: () => ':r0:',
};
const Dropdown = props => jsx('dropdown', props);

const mod = { exports: {} };
vm.runInNewContext(compile('./StartupArgumentValue.tsx'), {
  module: mod, exports: mod.exports, Object, Array, Set, Map, Math, Number, String, Boolean, JSON, Error,
  require: name => ({
    react: hooks,
    '@strata-manager/core': {},
    'lucide-react': new Proxy({}, { get: (_, prop) => props => jsx(String(prop), props) }),
    '../OfficialControls': { Dropdown },
    'react-i18next': { useTranslation: () => ({ t: key => key }) },
    'react/jsx-runtime': { jsx, jsxs: jsx, Fragment: 'fragment' },
  })[name] ?? {},
});

/** Render the value box; `rerender(value)` is another render with the configuration's current value. */
function render(value) {
  states = []; refs = []; stateIndex = 0; refIndex = 0; effects.length = 0;
  const written = [];
  const props = { ariaLabel: '--pool-workers value 1', disabled: false, options: [] };
  const renderWith = (current, text) => {
    stateIndex = 0; refIndex = 0; renderSlot = states;
    const tree = mod.exports.StartupArgumentValue({ ...props, value: current, text, onChange: next => written.push(next), onText: () => {} });
    for (const effect of effects.splice(0)) effect();
    return tree;
  };
  const view = { tree: renderWith(value, value), written };
  // `text` is what the panel passes as the box's initial text (its own kept text); default: the current value.
  view.rerender = (current, text = current) => { view.tree = renderWith(current, text); };
  return view;
}
const box = view => view.tree;

test('the value box shows what was typed while the row is being edited, keystroke by keystroke', () => {
  const view = render('4');
  assert.equal(box(view).props.editableDisplayValue, '4');
  // Typing "46" over "4": the box reports the complete text and reports it for its own parameter.
  box(view).props.onInputChange('46');
  view.rerender('46');
  assert.equal(box(view).props.editableDisplayValue, '46');
  assert.deepEqual(view.written, ['46']);
  box(view).props.onInputChange('460');
  view.rerender('460');
  assert.equal(box(view).props.editableDisplayValue, '460');
});

test('when the stored value is not what the box wrote (trimmed or clamped), the box adopts the stored value', () => {
  const view = render('0.4');
  box(view).props.onInputChange('0.5');
  // Until the next render the box is a pure function of its props; the render after the edit (the panel re-reads the
  // configuration on every keystroke) shows the typed text.
  view.rerender('0.5', '0.5');
  assert.equal(box(view).props.editableDisplayValue, '0.5');
  // The configuration normalised "0.5" to "0.50": the box shows what was stored, not the stale typed text.
  view.rerender('0.50', '0.5');
  assert.equal(box(view).props.editableDisplayValue, '0.5');
  // The effect that saw the stored value runs after that render; the box then shows what was stored.
  view.rerender('0.50', '0.5');
  assert.equal(box(view).props.editableDisplayValue, '0.50');
  // A value changed elsewhere (not typed here) is shown immediately too.
  view.rerender('0.60');
  view.rerender('0.60');
  assert.equal(box(view).props.editableDisplayValue, '0.60');
});
