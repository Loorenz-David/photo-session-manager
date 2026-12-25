import { useRef, useState, type ReactNode } from 'react';
import { toast } from 'sonner';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { measuringChanged } from '@/lib/query/bridge';
import { OPEN_SESSION, oneFewer, oneMore, propertiesSub, stillNeeded } from '@/lib/measuring/words';
import { measuringContinue, measuringDone, measuringFieldSet, measuringItemTypeSet, type MeasuringProperties, type RunView } from '@/services/measuring';
import { errorText, refusedNames, runAction } from './runAction';

type Field = MeasuringProperties['fields'][number];

/**
 * MT2·U1 (book 10I §The design "Properties", MC-MT12): the fields that choose the item's set and the list counts, in two
 * columns, drawn by kind — choice and boolean as dropdowns, integer as a whole number with − / + (never below 0),
 * decimal as a number (with "cm" when it is a guide length), a list as one box per entry with Add and remove. Every change is written at once (the start step's path);
 * nothing is required to Continue. With no item type, only the item type choice.
 * DS13 (10I MC-MT15): on a New session run with nothing left to measure (no guide, or every step filled and none
 * blocking) the last button is Open session, which ends the run; otherwise Continue to measure.
 */
export function PropertiesStep({ run, notice, refused = null, onRefused }: {
  run: RunView; notice: string | null;
  /** The names of a refused Open session (`values_missing`), shown until the next snapshot. */
  refused?: string | null; onRefused?: (names: string) => void;
}) {
  const sessionId = run.session_id;
  const page = useWindowQuery(reads.measuringProperties(sessionId)).data;
  const itemType = page?.item_type ?? run.header.item_type;
  const guide = useWindowQuery({ ...reads.dimensionGuide(itemType), enabled: itemType !== '' }).data;
  const lengths = new Set((guide?.dimensions ?? []).map(dimension => dimension.attribute_key));
  const keep = (answer: MeasuringProperties) => { writeAnswer(qk.measuringProperties(sessionId), answer); };
  const setField = (key: string, value: unknown) => {
    measuringFieldSet(run.run_id, key, value).then(keep, error => toast.error(errorText(error)));
  };
  const setType = (type: string) => {
    measuringItemTypeSet(run.run_id, type).then(keep, error => toast.error(errorText(error)));
  };
  const opens = run.origin === 'new_session' && run.empty_count === 0 && run.blocking.length === 0;
  const open = () => {
    measuringDone(run.run_id).then(measuringChanged, error => {
      const names = refusedNames(error);
      if (names !== null && onRefused) onRefused(names);
      else toast.error(errorText(error));
    });
  };

  return <div className="mt-properties">
    <h2 className="mt-page-title">Properties</h2>
    <p className="mt-sub">{propertiesSub(itemType)}</p>
    {page && (page.item_type === ''
      ? <div className="mt-fields">
        <Labelled id="mt-item-type" label="Item type">
          <select id="mt-item-type" className="mt-select" value="" onChange={event => { if (event.target.value) setType(event.target.value); }}>
            <option value="">—</option>
            {page.item_types.map(type => <option key={type} value={type}>{type}</option>)}
          </select>
        </Labelled>
      </div>
      : <div className="mt-fields">
        {page.fields.map(field => <FieldInput key={field.key} field={field} cm={lengths.has(field.key)} onSet={value => setField(field.key, value)} />)}
      </div>)}
    <div className="mt-grow" />
    <div className="mt-properties-foot">
      {notice && <span className="mt-notice" role="status">{notice}</span>}
      {refused !== null && <span className="mt-notice mt-still-needed" role="status">{stillNeeded([refused])}</span>}
      {opens
        ? <button type="button" className="mt-dark-button" onClick={open}>{OPEN_SESSION}</button>
        : <button type="button" className="mt-dark-button" onClick={() => { void runAction(() => measuringContinue(run.run_id)); }}>Continue to measure</button>}
    </div>
  </div>;
}

function Labelled({ id, label, children }: { id: string; label: string; children: ReactNode }) {
  return <div className="mt-field">
    <label htmlFor={id} className="mt-label">{label}</label>
    {children}
  </div>;
}

/** What a typed box shows for a stored value. */
function shown(value: unknown): string {
  if (value === null || value === undefined) return '';
  if (typeof value === 'object' && 'value' in (value as object)) return String((value as { value: unknown }).value);
  return Array.isArray(value) ? value.join(', ') : String(value);
}

/** One field by its kind (MC-MT12 "Drawn by kind"). */
function FieldInput({ field, cm, onSet }: { field: Field; cm: boolean; onSet: (value: unknown) => void }) {
  const id = `mt-field-${field.key}`;
  if (field.kind === 'choice') {
    return <Labelled id={id} label={field.label}>
      <select id={id} className="mt-select" value={shown(field.value)} onChange={event => onSet(event.target.value === '' ? null : event.target.value)}>
        <option value="">—</option>
        {field.choices.map(choice => <option key={choice} value={choice}>{choice}</option>)}
      </select>
    </Labelled>;
  }
  if (field.kind === 'boolean') {
    const value = field.value === true ? 'yes' : field.value === false ? 'no' : '';
    return <Labelled id={id} label={field.label}>
      <select id={id} className="mt-select" value={value} onChange={event => onSet(event.target.value === '' ? null : event.target.value === 'yes')}>
        <option value="">—</option>
        <option value="yes">Yes</option>
        <option value="no">No</option>
      </select>
    </Labelled>;
  }
  if (field.kind === 'choices') {
    const now = Array.isArray(field.value) ? (field.value as unknown[]).map(String) : [];
    return <Labelled id={id} label={field.label}>
      <div id={id} className="mt-toggles" role="group" aria-label={field.label}>
        {field.choices.map(choice => {
          const on = now.includes(choice);
          return <button key={choice} type="button" className="mt-toggle" aria-pressed={on}
            onClick={() => { const next = on ? now.filter(c => c !== choice) : [...now, choice]; onSet(next.length === 0 ? null : next); }}>{choice}</button>;
        })}
      </div>
    </Labelled>;
  }
  if (field.kind === 'integer') return <WholeNumber id={id} field={field} onSet={onSet} />;
  if (field.kind === 'decimal' || field.kind === 'text') return <TypedBox id={id} field={field} cm={cm && field.kind === 'decimal'} onSet={onSet} />;
  if (field.kind === 'decimal_list') return <ListBoxes id={id} field={field} cm={cm} onSet={onSet} />;
  // other: shown, changed in the product form (as the phone's start step).
  return <Labelled id={id} label={field.label}>
    <div id={id} className="mt-readonly">{shown(field.value) || '—'} <span className="mt-muted">· change this in the product form</span></div>
  </Labelled>;
}

/** A list's boxes as the value sent (comma as dot, blanks dropped; none → `null`), or `undefined` while a box is not a number. */
function listValue(entries: string[]): string[] | null | undefined {
  const kept = entries.map(entry => entry.trim().replace(',', '.')).filter(entry => entry !== '');
  if (kept.some(entry => !Number.isFinite(Number(entry)))) return undefined;
  return kept.length === 0 ? null : kept;
}

/**
 * MC-MT12 `decimal_list`, drawn as the phone's start step draws it (CR34 LC8): one box per stored entry, Add, and a
 * remove button per entry. The list is sent when a changed box is left, and at once on remove.
 */
function ListBoxes({ id, field, cm, onSet }: { id: string; field: Field; cm: boolean; onSet: (value: unknown) => void }) {
  const base = JSON.stringify(field.value ?? null);
  // The boxes as edited, kept while the stored value they started from is unchanged.
  const [draft, setDraft] = useState<{ base: string; entries: string[] } | null>(null);
  const dirty = useRef(false);
  const stored = Array.isArray(field.value) ? (field.value as unknown[]).map(String) : [];
  const entries = draft && draft.base === base ? draft.entries : stored;
  const edit = (next: string[]) => setDraft({ base, entries: next });
  const send = (next: string[]) => {
    dirty.current = false;
    const value = listValue(next);
    if (value !== undefined) onSet(value);
  };
  return <div className="mt-field">
    <span className="mt-label">{field.label}</span>
    <div id={id} className="mt-list" role="group" aria-label={field.label}>
      {entries.map((entry, index) => <div key={index} className="mt-box mt-list-entry">
        <input className="mt-input" type="text" inputMode="decimal" autoComplete="off" spellCheck={false}
          aria-label={`${field.label} entry ${index + 1}`} value={entry}
          onChange={event => { const next = [...entries]; next[index] = event.target.value; dirty.current = true; edit(next); }}
          onBlur={() => { if (dirty.current) send(entries); }} />
        {cm && <span className="mt-box-unit">cm</span>}
        <button type="button" className="mt-list-remove" aria-label={`Remove entry ${index + 1} of ${field.label}`}
          onClick={() => { const next = entries.filter((_, at) => at !== index); edit(next); send(next); }}>×</button>
      </div>)}
      <button type="button" className="mt-toggle mt-list-add" aria-label={`Add an entry to ${field.label}`}
        onClick={() => edit([...entries, ''])}>Add</button>
    </div>
  </div>;
}

/** A decimal (comma as dot) or a text, sent when the box is left or on Enter; empty clears it. */
function TypedBox({ id, field, cm, onSet }: { id: string; field: Field; cm: boolean; onSet: (value: unknown) => void }) {
  const [text, setText] = useState<string | null>(null);
  const commit = () => {
    if (text === null) return;
    const trimmed = text.trim();
    setText(null);
    onSet(trimmed === '' ? null : field.kind === 'decimal' ? trimmed.replace(',', '.') : trimmed);
  };
  return <Labelled id={id} label={field.label}>
    <div className="mt-box">
      <input id={id} className="mt-input" type="text" inputMode={field.kind === 'decimal' ? 'decimal' : 'text'} autoComplete="off" spellCheck={false}
        value={text ?? shown(field.value)} onChange={event => setText(event.target.value)} onBlur={commit}
        onKeyDown={event => { if (event.key === 'Enter') commit(); }} />
      {cm && <span className="mt-box-unit">cm</span>}
    </div>
  </Labelled>;
}

/** MC-MT12 integer: a whole number with − / +, never below 0; the typed number is sent on Enter or when left. */
function WholeNumber({ id, field, onSet }: { id: string; field: Field; onSet: (value: unknown) => void }) {
  const [text, setText] = useState<string | null>(null);
  const stored = field.value === null || field.value === undefined || field.value === '' ? null : Number(field.value);
  const current = text !== null ? (text.trim() === '' ? null : Number(text)) : stored;
  const known = current !== null && Number.isInteger(current) && current >= 0 ? current : null;
  const send = (value: number | null) => { setText(null); onSet(value); };
  const commit = () => {
    if (text === null) return;
    const trimmed = text.trim();
    if (trimmed === '') return send(null);
    const number = Number(trimmed);
    if (Number.isInteger(number) && number >= 0) send(number);
    else setText(null);
  };
  return <Labelled id={id} label={field.label}>
    <div className="mt-stepper">
      <button type="button" aria-label={oneFewer(field.label)} disabled={known === null || known <= 0} onClick={() => { if (known !== null && known > 0) send(known - 1); }}>−</button>
      <input id={id} className="mt-mono" type="text" inputMode="numeric" autoComplete="off" value={text ?? (stored === null ? '' : String(stored))}
        onChange={event => setText(event.target.value)} onBlur={commit} onKeyDown={event => { if (event.key === 'Enter') commit(); }} />
      <button type="button" aria-label={oneMore(field.label)} onClick={() => send((known ?? 0) + 1)}>+</button>
    </div>
  </Labelled>;
}
