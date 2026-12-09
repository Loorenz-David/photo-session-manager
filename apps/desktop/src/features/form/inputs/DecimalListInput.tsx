import { useEffect, useState } from 'react';
import { X } from 'lucide-react';
import { Input } from '@/components/ui/input';
import { isLengthCm, validationsOf, type FieldInputProps } from '../MetafieldInput';

/** A decimal as typed: a comma is read as a dot (LC8 (d)). */
function typed(text: string): string {
  return text.trim().replace(',', '.');
}
const DECIMAL = /^-?\d+(\.\d+)?$/;

/** Why an entry is not written: not a number, below `min`, above `max` (LC8 (d)); `null` when it may be. */
function problem(entry: string, min: string | undefined, max: string | undefined): string | null {
  if (!DECIMAL.test(entry)) return 'Not a number';
  if (min !== undefined && Number(entry) < Number(min)) return `At least ${min}`;
  if (max !== undefined && Number(entry) > Number(max)) return `At most ${max}`;
  return null;
}

/**
 * `decimal_list` (LC8 (d)): one box per entry, in order, "Add" at the end and a remove button per entry; duplicates are
 * kept. A changed box is written when it is left and every entry is a number within `min` / `max` (else the box says
 * why and nothing is written); `cm` beside each box for a guide length. Removing the last entry clears the field, as
 * the tags field does.
 */
export function DecimalListInput({ id, label, definition, value, onChange, onBlur }: FieldInputProps) {
  const stored = Array.isArray(value) ? (value as unknown[]).map(String) : [];
  const [entries, setEntries] = useState<string[]>(stored);
  /** The boxes left at least once: only they say why they are not written. */
  const [left, setLeft] = useState<ReadonlySet<number>>(new Set());
  const storedText = JSON.stringify(stored);
  // A stored value that changed elsewhere (a reload, another window) replaces the boxes.
  useEffect(() => { setEntries(JSON.parse(storedText) as string[]); }, [storedText]);
  const validations = validationsOf(definition);
  const min = validations.min as string | undefined;
  const max = validations.max as string | undefined;
  const cm = isLengthCm(definition);
  const problems = entries.map((entry, index) => (!left.has(index) || typed(entry) === '' ? null : problem(typed(entry), min, max)));

  /** Writes `next` (blank boxes left out) when every entry may be written. */
  const commit = (next: string[]) => {
    const clean = next.map(typed);
    if (clean.some(entry => entry !== '' && problem(entry, min, max) !== null)) return false;
    onChange(clean.filter(entry => entry !== ''));
    return true;
  };

  return (
    <div className="flex flex-col gap-1.5">
      {entries.map((entry, index) => (
        <div key={index} className="flex flex-col gap-0.5">
          <div className="flex items-center gap-2">
            <Input id={index === 0 ? id : `${id}-${index + 1}`} aria-label={`${label} entry ${index + 1}`} inputMode="decimal" className="w-32" value={entry}
              onChange={event => setEntries(entries.map((old, at) => (at === index ? event.target.value : old)))}
              onBlur={() => { setLeft(new Set([...left, index])); commit(entries); onBlur(); }} />
            {cm && <span className="text-xs text-muted-foreground">cm</span>}
            <button type="button" aria-label={`Remove entry ${index + 1} of ${label}`} className="text-muted-foreground"
              onClick={() => { const next = entries.filter((_, at) => at !== index); setEntries(next); setLeft(new Set()); commit(next); }}>
              <X className="size-3.5" />
            </button>
          </div>
          {problems[index] && <p role="alert" className="text-xs text-destructive">{problems[index]}</p>}
        </div>
      ))}
      <button type="button" aria-label={`Add an entry to ${label}`} className="self-start text-xs text-muted-foreground underline-offset-2 hover:underline"
        onClick={() => setEntries([...entries, ''])}>Add</button>
    </div>
  );
}
