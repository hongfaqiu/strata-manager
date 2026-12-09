import { useLayoutEffect, useRef, useState } from 'react';
import { Dropdown } from '../OfficialControls';

interface Props {
  ariaLabel: string; disabled: boolean; value: string; text: string; options: { value: string; label: string }[];
  onChange: (value: string) => void; onText: (value: string) => void;
}

/**
 * One value box of a full engine argument row (#260). It holds its own raw text while the user types: the panel writes
 * the configuration on every keystroke, and the box only re-adopts the stored value when that value is not the text this
 * box last wrote (trimmed, clamped, or changed elsewhere). Its identity is its row and operand position, so the text and
 * the caret stay with the parameter being edited.
 */
export function StartupArgumentValue({ ariaLabel, disabled, value, text, options, onChange, onText }: Props) {
  const written = useRef(value);
  const [shown, setShown] = useState(text);
  // A box that belongs to another parameter (it kept a name that now sits on a different row) starts from its own value.
  const [lastLabel, setLastLabel] = useState(ariaLabel);
  if (lastLabel.split(' ')[0] !== ariaLabel.split(' ')[0]) { setLastLabel(ariaLabel); setShown(text); written.current = value; }
  useLayoutEffect(() => {
    const writtenText = written.current;
    written.current = value;
    setShown(current => current === writtenText ? value : current);
  }, [value]);
  return <Dropdown editable ariaLabel={ariaLabel} disabled={disabled} value={value} editableDisplayValue={shown} options={options}
    onValueChange={next => { written.current = next; setShown(next); onChange(next); }}
    onInputChange={next => { written.current = next; setShown(next); onText(next); onChange(next); }}/>;
}
