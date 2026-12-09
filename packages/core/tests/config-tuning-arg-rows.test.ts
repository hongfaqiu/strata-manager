import { describe, expect, it } from 'vitest';
import {
  captureUserArgs, effectiveArgsOf, replaceStartupArgument, STARTUP_ENGINE_FLAGS, startupArgDisplayRows, startupArgFlagDraft,
  startupArgumentRowKey, startupArgumentRows, startupArgTokenKeys, startupEngineFlagsFor,
} from '../src/config-tuning';

/** The layered config the #260 reproduction starts from: upstream wrote `args`, the user edited part of it (`user_args`). */
const config = () => ({
  args: ['--model', 'Qwen3.8-Flash-Next-IQ3_S-00001-of-00002.gguf', '--max-context', '163840', '--kv', 'int8', '--pcie-frac', '0.4'],
  args_written: ['--model', 'Qwen3.8-Flash-Next-IQ3_S-00001-of-00002.gguf', '--max-context', '163840', '--kv', 'int8', '--pcie-frac', '0.4'],
  user_args: ['--pool-workers', '6'],
});
const valueOf = (tokens: string[], flag: string) => tokens[tokens.indexOf(flag) + 1];
const keysOf = (rows: { key: string }[]) => rows.map(row => row.key);

describe('full engine argument list keeps one stable row per parameter (#260)', () => {
  it('names rows by parameter, never by position', () => {
    const rows = startupArgumentRows(config());
    expect(rows.map(row => row.offset)).toEqual([0, 2, 4, 6, 8]);
    expect(rows.map(startupArgumentRowKey)).toEqual(['flag:--model', 'flag:--max-context', 'flag:--kv', 'flag:--pcie-frac', 'flag:--pool-workers']);
  });

  it('an edit moves the edited parameter to the user_args tail but re-reading by name puts it back on its own row', () => {
    const before = config();
    const shown = startupArgDisplayRows(before);
    // Row 3 is --kv: the value the user types there must go to --kv, never to the neighbouring operand.
    const kvRow = startupArgumentRows(before).find(row => row.tokens[0] === '--kv')!;
    const touched = startupArgTokenKeys(['--kv', 'q4_0'], startupEngineFlagsFor(before));
    const edited = replaceStartupArgument(before, kvRow, ['--kv', 'q4_0']);
    // The effective order changed (the override is listed after args) — that is allowed and untouched here.
    expect(effectiveArgsOf(edited).slice(-2)).toEqual(['--kv', 'q4_0']);
    // The write semantics are unchanged (#3216): editing a flag that came from `args` rather than `user_args` values it
    // in `args` and records the same value in `user_args`; nothing else is touched.
    expect(edited.args).toEqual(['--model', 'Qwen3.8-Flash-Next-IQ3_S-00001-of-00002.gguf', '--max-context', '163840', '--kv', 'q4_0', '--pcie-frac', '0.4']);
    expect(edited.user_args).toEqual(['--pool-workers', '6', '--kv', 'q4_0']);
    const after = startupArgDisplayRows(edited, keysOf(shown), touched);

    // Every other parameter still shows its own value on its own row.
    for (const flag of ['--model', '--max-context', '--pcie-frac', '--pool-workers']) {
      const row = after.find(item => item.key === `flag:${flag}`)!;
      expect(row).toBeDefined();
      expect(row.tokens[0]).toBe(flag);
      expect(row.tokens).toEqual(startupArgumentRows(before).find(item => item.tokens[0] === flag)!.tokens);
    }
    // The edited parameter keeps its row key; only its offset and value changed.
    const kvAfter = after.find(row => row.key === 'flag:--kv')!;
    expect(kvAfter.tokens).toEqual(['--kv', 'q4_0']);
    expect(kvAfter.offset).not.toBe(kvRow.offset);
    expect(keysOf(after).sort()).toEqual(keysOf(shown).sort());
  });

  it('typing 46 into --pool-workers writes 46 to --pool-workers and leaves every other operand alone', () => {
    const before = config();
    const shown = startupArgDisplayRows(before);
    const workersRow = startupArgumentRows(before).find(row => row.tokens[0] === '--pool-workers')!;
    const touched = startupArgTokenKeys(['--pool-workers', '46'], startupEngineFlagsFor(before));
    const edited = replaceStartupArgument(before, workersRow, ['--pool-workers', '46']);
    expect(edited.args).toEqual(before.args);
    expect(edited.user_args).toEqual(['--pool-workers', '46']);
    const after = startupArgDisplayRows(edited, keysOf(shown), touched);
    expect(after.find(row => row.key === 'flag:--pool-workers')!.tokens).toEqual(['--pool-workers', '46']);
    for (const [flag, value] of [['--model', 'Qwen3.8-Flash-Next-IQ3_S-00001-of-00002.gguf'], ['--max-context', '163840'], ['--kv', 'int8'], ['--pcie-frac', '0.4']] as const) {
      expect(valueOf(after.find(row => row.key === `flag:${flag}`)!.tokens, flag)).toBe(value);
    }
    expect(effectiveArgsOf(edited).filter(token => token === '46')).toHaveLength(1);
  });

  it('an `args`-only config edits in place without reordering', () => {
    const before = { args: ['--model', 'm.gguf', '--max-context', '163840', '--kv', 'int8'] };
    const shown = startupArgDisplayRows(before);
    const ctx = startupArgumentRows(before).find(row => row.tokens[0] === '--max-context')!;
    const edited = replaceStartupArgument(before, ctx, ['--max-context', '65536']);
    expect(edited.user_args).toBeUndefined();
    const after = startupArgDisplayRows(edited, keysOf(shown), startupArgTokenKeys(['--max-context', '65536'], startupEngineFlagsFor(before)));
    expect(keysOf(after)).toEqual(keysOf(shown));
    expect(valueOf(after.find(row => row.key === 'flag:--kv')!.tokens, '--kv')).toBe('int8');
  });

  it('repeatable options keep pairing by occurrence, and renaming a flag keeps the row the user edited', () => {
    const before = { args: ['--control-vector', 'a', '--control-vector', 'b', '--kv', 'int8'] };
    const shown = startupArgDisplayRows(before);
    expect(keysOf(shown)).toEqual(['flag:--control-vector', 'flag:--control-vector', 'flag:--kv']);
    const rows = startupArgumentRows(before);
    const second = replaceStartupArgument(before, rows[1]!, ['--control-vector', 'c']);
    const afterVector = startupArgDisplayRows(second, keysOf(shown), startupArgTokenKeys(['--control-vector', 'c'], startupEngineFlagsFor(before)));
    expect(afterVector.map(row => row.tokens.join(' '))).toEqual(['--control-vector a', '--control-vector c', '--kv int8']);
    expect(keysOf(afterVector)).toEqual(keysOf(shown));

    const renamed = replaceStartupArgument(before, rows[2]!, ['--pool-workers', '4']);
    const afterRename = startupArgDisplayRows(renamed, keysOf(shown), startupArgTokenKeys(['--pool-workers', '4'], startupEngineFlagsFor(before)));
    // The row the user typed the new name on keeps the parameter it now names; --kv is gone from the list.
    expect(afterRename.find(row => row.key === 'flag:--pool-workers')).toBeDefined();
    expect(keysOf(afterRename)).not.toContain('flag:--kv');
    expect(afterRename.find(row => row.key === 'flag:--pool-workers')!.tokens).toEqual(['--pool-workers', '4']);
  });

  it('does not rewrite the user_args write semantics it reads (#3216 keeps them)', () => {
    const before = config();
    const workersRow = startupArgumentRows(before).find(row => row.tokens[0] === '--pool-workers')!;
    const edited = replaceStartupArgument(before, workersRow, ['--pool-workers', '46']);
    expect(captureUserArgs(edited)).toEqual(['--pool-workers', '46']);
    expect(edited.args_written).toEqual(before.args);
    expect(Object.keys(edited).sort()).toEqual(Object.keys(before).sort());
  });

  it('splits `--flag=value` typed as a name, and ignores text that is not a flag yet', () => {
    expect(startupArgFlagDraft('--kv')).toEqual({ flag: '--kv' });
    expect(startupArgFlagDraft(' --pcie-frac=0.6 ')).toEqual({ flag: '--pcie-frac', value: '0.6' });
    expect(startupArgFlagDraft('k')).toBeUndefined();
    const known = Object.hasOwn(STARTUP_ENGINE_FLAGS, '--pool-workers');
    expect(known).toBe(true);
  });
});
