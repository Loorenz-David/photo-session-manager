import { useState, type ReactNode } from 'react';
import { OPEN_SESSION, oneFewer, oneMore, propertiesSub, stillNeeded } from '@/lib/measuring/words';
import { type MeasuringProperties, type MeasuringRun, measuringContinue, measuringField, measuringItemType } from '../../api';
import { keepProperties, keptProperties, useMeasuringProperties } from '../../query';
import { TEXT } from '../../state';
import type { Measure } from '../PropertiesPage';

type Field = MeasuringProperties['fields'][number];

/**
 * MT4·U1 (book 10I §The design "Properties", MC-MT12): the fields that choose the item's set and the list counts, full
 * width and sized for touch (52 px, 17 px text so the phone never zooms), drawn by kind: choice and boolean as the
 * phone's own picker (Yes / No), integer as a whole number with − / + (never below 0), decimal as a number (with "cm"
 * when it is a length of the guide), the others as the start step draws them. Every change is written at once and
 * shown at once (D31; the Mac's answer replaces it); nothing is required to Continue. With no item type, only the item
 * type choice. "Continue to measure" sits on the bottom gradient.
 * DS14 (10I MC-MT15, as the Mac's popup, DS13): on a New session run with nothing left to measure (no guide, or every
 * step filled and none blocking) the last button is Open session, which ends the run (`done`); a refusal names what is
 * missing ("Still needed: …").
 */
export function PhoneProperties({ measure, run, notice }: { measure: Measure; run: MeasuringRun; notice: string | null }) {
  const sessionId = run.session_id;
  const page = useMeasuringProperties(measure.token, sessionId);
  const itemType = page?.item_type ?? run.header.item_type;
  // A guide length: a field the run measures (its steps are the guide's dimensions).
  const lengths = new Set(run.steps.map(step => step.key));
  const setField = (key: string, value: unknown) => {
    const kept = keptProperties(sessionId);
    if (kept) keepProperties(sessionId, { ...kept, fields: kept.fields.map(field => (field.key === key ? { ...field, value } : field)) });
    measure.write(sessionId, id => measuringField(measure.token, run.run_id, key, value, id));
  };
  const setType = (type: string) => measure.write(sessionId, id => measuringItemType(measure.token, run.run_id, type, id));
  const opens = run.origin === 'new_session' && run.empty_count === 0 && run.blocking.length === 0;

  return <>
    <div className="pm-properties" data-testid="measuring-properties">
      <h2 className="pm-title">Properties</h2>
      <p className="pm-sub">{propertiesSub(itemType)}</p>
      {page && (page.item_type === ''
        ? <Labelled id="pm-item-type" label="Item type">
          <Select id="pm-item-type" value="" onChange={value => { if (value) setType(value); }}>
            <option value="">—</option>
            {page.item_types.map(type => <option key={type} value={type}>{type}</option>)}
          </Select>
        </Labelled>
        : page.fields.map(field => <FieldInput key={field.key} field={field} cm={lengths.has(field.key)} onSet={value => setField(field.key, value)} />))}
    </div>
    <div className="pm-continue-bar">
      {notice !== null && <span className="pm-notice-pill" role="status">{notice}</span>}
      {measure.refused !== null && <span className="pm-notice-pill" role="status">{stillNeeded([measure.refused])}</span>}
      {opens
        ? <button type="button" className="pm-pill" onClick={() => measure.lane({ kind: 'done' })}>{OPEN_SESSION}</button>
        : <button type="button" className="pm-pill" onClick={() => { void measure.act(id => measuringContinue(measure.token, run.run_id, id)); }}>Continue to measure</button>}
    </div>
  </>;
}

function Labelled({ id, label, children }: { id: string; label: string; children: ReactNode }) {
  return <div className="pm-field">
    <label htmlFor={id} className="pm-label">{label}</label>
    {children}
  </div>;
}

/** The design's full-width select with its chevron (the phone's own picker opens). */
function Select({ id, value, onChange, children }: { id: string; value: string; onChange: (value: string) => void; children: ReactNode }) {
  return <span className="pm-select-wrap">
    <select id={id} className="pm-select" value={value} onChange={event => onChange(event.target.value)}>{children}</select>
    <svg className="pm-chevron" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
  </span>;
}

/** What a box shows for a stored value. */
function shown(value: unknown): string {
  if (value === null || value === undefined) return '';
  if (typeof value === 'object' && 'value' in (value as object)) return String((value as { value: unknown }).value);
  return Array.isArray(value) ? value.join(', ') : String(value);
}

/** One field by its kind (MC-MT12 "Drawn by kind"). */
function FieldInput({ field, cm, onSet }: { field: Field; cm: boolean; onSet: (value: unknown) => void }) {
  const id = `pm-field-${field.key}`;
  if (field.kind === 'choice') {
    return <Labelled id={id} label={field.label}>
      <Select id={id} value={shown(field.value)} onChange={value => onSet(value === '' ? null : value)}>
        <option value="">—</option>
        {field.choices.map(choice => <option key={choice} value={choice}>{choice}</option>)}
      </Select>
    </Labelled>;
  }
  if (field.kind === 'boolean') {
    const value = field.value === true ? 'yes' : field.value === false ? 'no' : '';
    return <Labelled id={id} label={field.label}>
      <Select id={id} value={value} onChange={next => onSet(next === '' ? null : next === 'yes')}>
        <option value="">—</option>
        <option value="yes">Yes</option>
        <option value="no">No</option>
      </Select>
    </Labelled>;
  }
  if (field.kind === 'integer') return <WholeNumber id={id} field={field} onSet={onSet} />;
  if (field.kind === 'decimal' || field.kind === 'text') return <TypedBox id={id} field={field} cm={cm && field.kind === 'decimal'} onSet={onSet} />;
  if (field.kind === 'choices') {
    const now = Array.isArray(field.value) ? (field.value as unknown[]).map(String) : [];
    return <Labelled id={id} label={field.label}>
      <div id={id} className="pm-toggles" role="group" aria-label={field.label}>
        {field.choices.map(choice => {
          const on = now.includes(choice);
          return <button key={choice} type="button" className="pm-toggle" aria-pressed={on}
            onClick={() => { const next = on ? now.filter(c => c !== choice) : [...now, choice]; onSet(next.length === 0 ? null : next); }}>{choice}</button>;
        })}
      </div>
    </Labelled>;
  }
  if (field.kind === 'decimal_list') return <ListBoxes id={id} field={field} cm={cm} onSet={onSet} />;
  // other: shown, changed on the Mac (as the start step).
  return <Labelled id={id} label={field.label}>
    <p id={id} className="pm-readonly">{shown(field.value) || '—'} <span className="pm-muted">{TEXT.changeOnMac}</span></p>
  </Labelled>;
}

/** MC-MT12 integer: a whole number with − / + (never below 0); a typed number is sent on Enter or when left. */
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
    <div className="pm-stepper">
      <button type="button" aria-label={oneFewer(field.label)} disabled={known === null || known <= 0} onClick={() => { if (known !== null && known > 0) send(known - 1); }}>−</button>
      <input id={id} className="pm-mono" type="text" inputMode="numeric" pattern="[0-9]*" autoComplete="off" value={text ?? (stored === null ? '' : String(stored))}
        onChange={event => setText(event.target.value)} onBlur={commit} onKeyDown={event => { if (event.key === 'Enter') commit(); }} />
      <button type="button" aria-label={oneMore(field.label)} onClick={() => send((known ?? 0) + 1)}>+</button>
    </div>
  </Labelled>;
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
    <div className="pm-box">
      <input id={id} className="pm-input" type="text" inputMode={field.kind === 'decimal' ? 'decimal' : 'text'} autoComplete="off" spellCheck={false}
        value={text ?? shown(field.value)} onChange={event => setText(event.target.value)} onBlur={commit}
        onKeyDown={event => { if (event.key === 'Enter') commit(); }} />
      {cm && <span className="pm-box-unit">cm</span>}
    </div>
  </Labelled>;
}

/** A list's boxes as the value sent (comma as dot, blanks dropped; none → `null`), or `undefined` while a box is not a number. */
function listValue(entries: string[]): string[] | null | undefined {
  const kept = entries.map(entry => entry.trim().replace(',', '.')).filter(entry => entry !== '');
  if (kept.some(entry => !Number.isFinite(Number(entry)))) return undefined;
  return kept.length === 0 ? null : kept;
}

/** MC-MT12 `decimal_list`, as the start step draws it (CR34 LC8): a box per entry, Add, and remove per entry. */
function ListBoxes({ id, field, cm, onSet }: { id: string; field: Field; cm: boolean; onSet: (value: unknown) => void }) {
  const base = JSON.stringify(field.value ?? null);
  const [draft, setDraft] = useState<{ base: string; entries: string[]; dirty: boolean } | null>(null);
  const stored = Array.isArray(field.value) ? (field.value as unknown[]).map(String) : [];
  const entries = draft && draft.base === base ? draft.entries : stored;
  const edit = (next: string[], dirty = true) => setDraft({ base, entries: next, dirty });
  const send = (next: string[]) => {
    edit(next, false);
    const value = listValue(next);
    if (value !== undefined) onSet(value);
  };
  return <div className="pm-field">
    <span className="pm-label">{field.label}</span>
    <div id={id} className="pm-list-boxes" role="group" aria-label={field.label}>
      {entries.map((entry, index) => <div key={index} className="pm-box">
        <input className="pm-input" type="text" inputMode="decimal" autoComplete="off" spellCheck={false}
          aria-label={`${field.label} entry ${index + 1}`} value={entry}
          onChange={event => { const next = [...entries]; next[index] = event.target.value; edit(next); }}
          onBlur={() => { if (draft?.dirty) send(entries); }} />
        {cm && <span className="pm-box-unit">cm</span>}
        <button type="button" className="pm-box-remove" aria-label={`Remove entry ${index + 1} of ${field.label}`}
          onClick={() => send(entries.filter((_, at) => at !== index))}>×</button>
      </div>)}
      <button type="button" className="pm-toggle" aria-label={`Add an entry to ${field.label}`} onClick={() => edit([...entries, ''])}>Add</button>
    </div>
  </div>;
}
