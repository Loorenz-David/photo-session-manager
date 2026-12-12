import { useState } from 'react';
import { Input } from '@/components/ui/input';
import { DangerTextButton, QuietButton } from './buttons';
import { Dialog } from './Dialog';

/** What a stored secret looks like: always these eight dots, whatever its length. */
const MASK = '••••••••';

/** The kit's field for a secret kept outside the window (a key in the Keychain). The window never has the stored
 *  value, so this part has none to show or keep: `stored` only says that one exists, drawn as eight dots with
 *  `Replace key` and `Remove key`. Without one (or after `Replace key`) it is a `type="password"` input: Enter or
 *  `Save` hands the typed text to `onSave` and forgets it; Esc cancels. `Remove key` asks first, in the kit's
 *  `Dialog`. `id` is the input's, for a `FormGrid` row's label. */
export function SecretField({ stored, label, onSave, onRemove, id, disabled }: {
  stored: boolean;
  label: string;
  onSave: (value: string) => void;
  onRemove: () => void;
  id?: string;
  disabled?: boolean;
}) {
  const [draft, setDraft] = useState('');
  const [replacing, setReplacing] = useState(false);
  const [asking, setAsking] = useState(false);

  const close = () => { setDraft(''); setReplacing(false); };
  const save = () => {
    const value = draft.trim();
    if (value === '') return;
    close();
    onSave(value);
  };

  if (stored && !replacing) return <span className="sk-secret">
    <span className="sk-secret-mask">{MASK}</span>
    <QuietButton disabled={disabled} onClick={() => setReplacing(true)}>Replace key</QuietButton>
    <DangerTextButton disabled={disabled} onClick={() => setAsking(true)}>Remove key</DangerTextButton>
    <Dialog open={asking} onOpenChange={setAsking} title={`Remove the ${label}?`} footer={<>
      <QuietButton onClick={() => setAsking(false)}>Cancel</QuietButton>
      <DangerTextButton onClick={() => { setAsking(false); onRemove(); }}>Remove</DangerTextButton>
    </>} />
  </span>;

  return <span className="sk-secret">
    <Input id={id} type="password" className="sk-secret-input" aria-label={label} value={draft} disabled={disabled} autoFocus={replacing}
      autoComplete="off" spellCheck={false}
      onChange={event => setDraft(event.target.value)}
      onKeyDown={event => {
        if (event.key === 'Enter') { event.preventDefault(); save(); }
        if (event.key === 'Escape' && (replacing || draft !== '')) { event.preventDefault(); event.stopPropagation(); close(); }
      }} />
    <QuietButton disabled={disabled || draft.trim() === ''} onClick={save}>Save</QuietButton>
    {replacing && <QuietButton onClick={close}>Cancel</QuietButton>}
  </span>;
}
