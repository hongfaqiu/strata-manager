import { useLayoutEffect, useRef, useState } from 'react';
import { startupArgFlagDraft, type StartupArgDisplayRow } from '@strata-manager/core';
import { Plus, Trash2 } from 'lucide-react';
import { Dropdown } from '../OfficialControls';
import { StartupArgumentValue } from './StartupArgumentValue';

interface Props {
  row: StartupArgDisplayRow; zh: boolean; disabled: boolean; added: boolean;
  /** Where the row is painted, 0-based: the row number is this position, never a token offset. */
  index: number;
  flagOptions: { value: string; label: string }[]; operandChoices: string[]; fieldChoices: string[];
  onTokens: (tokens: string[]) => void;
  /** An edit made by typing in one of this row's boxes (the name, or value `0`…). */
  onToken: (box: 'name' | number, tokens: string[]) => void;
  onKeepText: (value: string) => void;
  /** Text typed into this row that is not written to the configuration yet (e.g. a flag name not finished yet). */
  keptText?: string;
  /** The box the user is typing in for this row (`name` or a value index), from the panel's memory. */
  nameKey?: string;
}

/**
 * One row of the full engine argument list (#260). The row is mounted under a key made from the parameter's name, so an
 * edit that reorders the list moves this element with its parameter instead of handing the DOM (and the caret) to a
 * neighbour. Every value box holds its own raw text while it is being typed; the configuration is written per keystroke
 * by the panel, and the box's text is only re-adopted when the value that actually reached the config differs from what
 * the box last wrote (e.g. clamped or normalised), so focus and caret stay where the user is typing.
 */
export function StartupArgumentRow({ row, zh, disabled, added, index, flagOptions, operandChoices, fieldChoices, onTokens, onToken, onKeepText, keptText, nameKey }: Props) {
  const flag = row.tokens[0] ?? '';
  const values = row.tokens.slice(1);
  const [texts, setTexts] = useState(() => ({ signature: '', name: flag, values }));
  // After "Add operand" an empty box awaits a value; the row then looks like a positional "Custom token" and would
  // take its flagless key.
  const [adding, setAdding] = useState(false);
  // Remembering a half-typed name re-renders the panel; the caret must stay where it is in that box.
  const nameBox = useRef<HTMLInputElement | null>(null);
  const nameCaret = useRef<number | null>(null);
  useLayoutEffect(() => {
    const caret = nameCaret.current;
    nameCaret.current = null;
    const input = nameBox.current;
    if (caret !== null && input && document.activeElement === input) input.setSelectionRange(caret, caret);
  });
  // Which box the user typed in (`nameKey`, from the panel) and the row's tokens decide whose text this is. The row is
  // mounted per parameter and keeps its text across re-renders; text the parameter no longer carries (the configuration
  // was reloaded, the row was edited elsewhere) is replaced during this render, so a box shows its own value again
  // rather than a neighbour's half-typed one.
  const signature = `${nameKey ?? ''}\u0001${adding ? 'adding\u0001' : ''}${row.tokens.join('\u0000')}`;
  let current = texts;
  if (current.signature !== signature) {
    current = { signature, name: flag, values };
    setTexts(current);
    if (adding && values.length >= row.arity) setAdding(false);
  }
  const setNameText = (name: string) => { const next = { ...current, name }; setTexts(next); current = next; };
  const setValueTexts = (update: (previous: string[]) => string[]) => { const next = { ...current, values: update(current.values) }; setTexts(next); current = next; };
  const nameText = current.name;
  const valueTexts = current.values;
  const knownName = flagOptions.some(option => option.value === flag);
  const nameShown = !knownName && keptText !== undefined ? keptText : nameText;
  const number = index + 1;
  return <div className={`startup-argument-row${added ? ' is-added' : ''}`} data-testid={added ? 'startup-argument-added' : undefined} data-arg-key={row.key} data-arg-name={flag || undefined}>
    <span className="startup-argument-number">{number}</span>
    <div className="startup-argument-name" ref={element => { nameBox.current = element?.querySelector('input') ?? null; }}>
    <Dropdown editable ariaLabel={`${zh ? '参数名称' : 'Argument'} ${number}`} disabled={disabled} value={flag} editableDisplayValue={nameShown} options={flagOptions}
      // Picking the name it already has is not an edit (it would read as a bare flag), and typed text is an edit only
      // once it is a complete flag: until then it is just text waiting in the box.
      onValueChange={value => { if (value === flag) return; setNameText(value); onKeepText(value); onToken('name', [value, ...values]); }}
      onInputChange={value => {
        nameCaret.current = (document.activeElement as HTMLInputElement | null)?.selectionStart ?? null;
        setNameText(value); onKeepText(value);
        if (value === flag) return;
        const draft = startupArgFlagDraft(value);
        if (draft) onToken('name', draft.value === undefined ? [draft.flag, ...values] : [`${draft.flag}=${draft.value}`, ...values.slice(1)]);
      }}/>
    </div>
    <div className="startup-argument-operands">
      {values.map((token, index) => {
        // Known choices for this value, and the current value itself as one of them: an editable Dropdown marks the
        // current value as selected, so it never hides its own text behind the "no data" state (#260).
        const choices = [...new Set([token, ...(index === 0 ? fieldChoices : operandChoices)])];
        return <StartupArgumentValue key={`${flag}:${index}`} ariaLabel={`${flag} ${zh ? '值' : 'value'} ${index + 1}`} disabled={disabled} value={token}
        text={valueTexts[index] ?? token} options={choices.map(value => value === token ? { value, label: token } : { value, label: value })}
        // Entered text is reported even when it repeats the current value: the panel must know this box owns the text.
        onChange={next => { setValueTexts(previous => { const copied = [...previous]; copied[index] = next; return copied; }); const tokens = [...row.tokens]; tokens[index + 1] = next; onToken(index, tokens); }}
        onText={next => setValueTexts(previous => { const copied = [...previous]; copied[index] = next; return copied; })}/>;
      })}
      {values.length === 0 && row.arity === 0 && <small>{row.known ? (zh ? '无值开关' : 'Flag without value') : (zh ? '自定义参数' : 'Custom token')}</small>}
      {values.length < row.arity && <button type="button" disabled={disabled} onClick={() => { setAdding(true); onToken(values.length, [...row.tokens, '']); }}><Plus size={13}/>{zh ? '补充值' : 'Add operand'}</button>}
    </div>
    <button className="startup-remove-value" type="button" disabled={disabled} aria-label={`${zh ? '移除参数' : 'Remove argument'} ${flag}`} onClick={() => onTokens([])}><Trash2 size={14}/></button>
  </div>;
}
