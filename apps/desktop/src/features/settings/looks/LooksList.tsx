import { useState } from 'react';
import { toast } from 'sonner';
import { DangerTextButton, QuietButton } from '@/components/settings-kit';
import { lookCreate, lookDuplicate, lookRemove, lookRename, type LookView } from '@/services/looks';
import { LOOKS_TEXTS, inUse, lookAnswered, lookDropped, whereUsedLine } from './useLooks';

const failed = (what: string) => (error: unknown) => { toast.error(`${what}: ${(error as Error).message}`); };

/** A name field: Enter saves a non-empty name, Esc or leaving it empty puts it away. */
function NameField({ label, initial, onName, onClose }: { label: string; initial: string; onName: (name: string) => void; onClose: () => void }) {
  const [text, setText] = useState(initial);
  return <input className="sk-card-answer" aria-label={label} autoFocus value={text} maxLength={60}
    onChange={event => setText(event.target.value)}
    onKeyDown={event => {
      if (event.key === 'Enter') {
        event.preventDefault();
        const name = text.trim();
        onClose();
        if (name !== '' && name !== initial) onName(name);
      } else if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); onClose(); }
    }}
    onBlur={onClose} />;
}

/**
 * NE11 Task 2 (10K §Design 4): the looks, each with where it is used ("Chair · Front, Settings: main look · 3 photos"),
 * **New look**, and per look Duplicate, Rename and Remove. Remove is disabled with "Still used" while anything names
 * the look (the service refuses it too, `look_in_use`). The kit's list (`sk-item-list`) with three quiet actions a row.
 */
export function LooksList({ looks, selected, onSelect }: { looks: readonly LookView[]; selected: number | null; onSelect: (id: number) => void }) {
  const [naming, setNaming] = useState(false);
  const [renaming, setRenaming] = useState<number | null>(null);
  const create = (name: string) => {
    lookCreate(name, null).then(made => { lookAnswered(made); onSelect(made.id); }, failed('Look not made'));
  };
  return <div className="sk-item-list">
    <div className="sk-item-list-header">
      <span className="sk-item-list-title">{`${LOOKS_TEXTS.page} · ${looks.length}`}</span>
      <QuietButton aria-expanded={naming} onClick={() => setNaming(true)}>{LOOKS_TEXTS.newLook}</QuietButton>
    </div>
    {naming && <NameField label="New look name" initial="" onName={create} onClose={() => setNaming(false)} />}
    <ul className="sk-item-rows" aria-label={LOOKS_TEXTS.page}>
      {looks.map(look => {
        const used = inUse(look);
        return <li key={look.id} className="sk-item" aria-label={look.name}>
          {renaming === look.id
            ? <NameField label={`Name of ${look.name}`} initial={look.name} onClose={() => setRenaming(null)}
              onName={name => { lookRename(look.id, name).then(lookAnswered, failed('Look not renamed')); }} />
            : <button type="button" className="sk-item-row" aria-current={look.id === selected ? 'true' : undefined} onClick={() => onSelect(look.id)}>
              <span className="sk-item-text">
                <span className="sk-item-title">{look.name}</span>
                <span className="sk-item-sub">{whereUsedLine(look)}</span>
              </span>
            </button>}
          <span className="sk-item-order">
            <QuietButton aria-label={`Duplicate ${look.name}`} onClick={() => { lookDuplicate(look.id).then(copy => { lookAnswered(copy); onSelect(copy.id); }, failed('Look not duplicated')); }}>Duplicate</QuietButton>
            <QuietButton aria-label={`Rename ${look.name}`} onClick={() => setRenaming(look.id)}>Rename</QuietButton>
            <DangerTextButton aria-label={`Remove ${look.name}`} disabled={used} title={used ? LOOKS_TEXTS.stillUsed : undefined}
              aria-describedby={used ? `look-${look.id}-used` : undefined}
              onClick={() => { lookRemove(look.id).then(() => lookDropped(look.id), failed('Look not removed')); }}>Remove</DangerTextButton>
            {used && <span id={`look-${look.id}-used`} className="sk-item-sub">{LOOKS_TEXTS.stillUsed}</span>}
          </span>
        </li>;
      })}
    </ul>
  </div>;
}
