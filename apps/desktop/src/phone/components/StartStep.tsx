import { useRef, useState } from 'react';
import type { FieldView } from '../api';
import { setInUseText, TEXT } from '../state';

type Props = {
  sku: string;
  title: string;
  fields: FieldView[];
  setInUse: string | null;
  /** A field changed (`null` clears it): sent as a `field` action on the lane (PS3). */
  onField: (key: string, value: unknown) => void;
  /** Start shooting: `open` on the lane, after the field actions before it. */
  onStart: () => void;
  /** ‹: back to the Sessions screen (the session stays made, not active). */
  onBack: () => void;
};

/** The kinds typed into a box: sent when the box is left (the others at the choice). */
const TYPED = ['integer', 'decimal', 'text'];

/** What a typed box shows for a stored value. */
function boxText(value: unknown): string {
  if (value === null || value === undefined) return '';
  return typeof value === 'string' ? value : String(value);
}

/** A typed box's text as the value sent (CR11's comma decimals; empty → `null`, cleared). */
function typedValue(kind: string, text: string): unknown {
  const trimmed = text.trim();
  if (trimmed === '') return null;
  if (kind === 'integer') {
    const number = Number(trimmed.replace(',', '.'));
    return Number.isInteger(number) ? number : trimmed;
  }
  if (kind === 'decimal') return trimmed.replace(',', '.');
  return trimmed;
}

/** A list field's stored entries, as box texts. */
function listEntries(value: unknown): string[] {
  return Array.isArray(value) ? value.map(entry => String(entry)) : [];
}

/** CR34 LC8 (i): a list's boxes as the value sent (comma as dot, blanks dropped; none → `null`), or `undefined` when a box is not a number. */
function listValue(entries: string[]): string[] | null | undefined {
  const kept = entries.map(entry => entry.trim().replace(',', '.')).filter(entry => entry !== '');
  if (kept.some(entry => !Number.isFinite(Number(entry)))) return undefined;
  return kept.length === 0 ? null : kept;
}

/** The value of a field the step cannot edit, as text. */
function readOnly(value: unknown): string {
  if (value === null || value === undefined) return '—';
  if (typeof value === 'object' && value !== null && 'value' in value) {
    const measured = value as { value: unknown; unit?: unknown };
    return `${String(measured.value)}${measured.unit ? ` ${String(measured.unit)}` : ''}`;
  }
  return Array.isArray(value) ? value.join(', ') : String(value);
}

/**
 * CR24 PS10 (book 10J LV-D26 (4)): the set-fields step, after a start the Mac did not open because the item's type has
 * set fields. The item's SKU and title; each field by kind (choice → a picker, choices → toggles, boolean → a switch,
 * integer / decimal → a number box, text → a text box, decimal_list → a number box per entry with Add and remove (CR34),
 * other → its value read-only and "Change this on the Mac");
 * "Set in use: <name>"; Start shooting.
 */
export function StartStep({ sku, title, fields, setInUse, onField, onStart, onBack }: Props) {
  const [texts, setTexts] = useState<Record<string, string>>({});
  const dirty = useRef(new Set<string>());
  // A list's boxes as edited, kept while the stored value they started from is unchanged.
  const [lists, setLists] = useState<Record<string, { base: string; entries: string[] }>>({});
  const listsDirty = useRef(new Set<string>());

  const entriesOf = (field: FieldView): string[] => {
    const draft = lists[field.key];
    return draft && draft.base === JSON.stringify(field.value ?? null) ? draft.entries : listEntries(field.value);
  };
  const editList = (field: FieldView, entries: string[]) =>
    setLists(now => ({ ...now, [field.key]: { base: JSON.stringify(field.value ?? null), entries } }));
  const sendList = (field: FieldView, entries: string[]) => {
    listsDirty.current.delete(field.key);
    const value = listValue(entries);
    if (value !== undefined) onField(field.key, value);
  };

  const commit = (field: FieldView) => {
    if (!dirty.current.has(field.key)) return;
    dirty.current.delete(field.key);
    const text = texts[field.key] ?? '';
    setTexts(now => {
      const next = { ...now };
      delete next[field.key];
      return next;
    });
    onField(field.key, typedValue(field.kind, text));
  };
  const start = () => {
    // A value typed but not yet left is sent before the session opens.
    for (const field of fields) if (TYPED.includes(field.kind)) commit(field);
    for (const field of fields) if (field.kind === 'decimal_list' && listsDirty.current.has(field.key)) sendList(field, entriesOf(field));
    onStart();
  };

  return <div className="ph-sessions ph-step" data-testid="start-step">
    <div className="ph-step-head">
      <button type="button" className="ph-step-back" aria-label={TEXT.backLabel} onClick={onBack}>‹</button>
      <div className="ph-session-text">
        <span className="ph-mono ph-session-sku">{sku}</span>
        <span className="ph-session-title">{title}</span>
      </div>
    </div>
    <div className="ph-sessions-list">
      {fields.map(field => {
        const id = `ph-step-${field.key}`;
        return <div key={field.key} className="ph-step-field" data-field={field.key} data-kind={field.kind}>
          <label htmlFor={id} className="ph-step-label">{field.label}</label>
          {field.kind === 'choice' ? <select id={id} className="ph-step-input" value={boxText(field.value)}
            onChange={event => onField(field.key, event.target.value === '' ? null : event.target.value)}>
            <option value="">—</option>
            {field.choices.map(choice => <option key={choice} value={choice}>{choice}</option>)}
          </select>
            : field.kind === 'choices' ? <div id={id} className="ph-step-toggles" role="group" aria-label={field.label}>
              {field.choices.map(choice => {
                const now = Array.isArray(field.value) ? (field.value as unknown[]).map(String) : [];
                const on = now.includes(choice);
                return <button key={choice} type="button" className="ph-step-toggle" aria-pressed={on}
                  onClick={() => {
                    const next = on ? now.filter(c => c !== choice) : [...now, choice];
                    onField(field.key, next.length === 0 ? null : next);
                  }}>{choice}</button>;
              })}
            </div>
              : field.kind === 'boolean' ? <button id={id} type="button" role="switch" className="ph-step-switch" aria-checked={field.value === true}
                onClick={() => onField(field.key, field.value !== true)} />
                : TYPED.includes(field.kind) ? <input id={id} className="ph-step-input" type="text" autoComplete="off" spellCheck={false}
                  inputMode={field.kind === 'text' ? 'text' : field.kind === 'integer' ? 'numeric' : 'decimal'}
                  value={texts[field.key] ?? boxText(field.value)}
                  onChange={event => {
                    const text = event.target.value;
                    dirty.current.add(field.key);
                    setTexts(now => ({ ...now, [field.key]: text }));
                  }}
                  onBlur={() => commit(field)} />
                  : field.kind === 'decimal_list' ? <div id={id} className="ph-step-list" role="group" aria-label={field.label}>
                    {entriesOf(field).map((entry, index) => <div key={index} className="ph-step-entry">
                      <input className="ph-step-input" type="text" autoComplete="off" spellCheck={false} inputMode="decimal"
                        aria-label={`${field.label} entry ${index + 1}`} value={entry}
                        onChange={event => {
                          const next = [...entriesOf(field)];
                          next[index] = event.target.value;
                          listsDirty.current.add(field.key);
                          editList(field, next);
                        }}
                        onBlur={() => { if (listsDirty.current.has(field.key)) sendList(field, entriesOf(field)); }} />
                      <button type="button" className="ph-step-remove" aria-label={`Remove entry ${index + 1} of ${field.label}`}
                        onClick={() => {
                          const next = entriesOf(field).filter((_, at) => at !== index);
                          editList(field, next);
                          sendList(field, next);
                        }}>×</button>
                    </div>)}
                    <button type="button" className="ph-step-toggle" aria-label={`Add an entry to ${field.label}`}
                      onClick={() => editList(field, [...entriesOf(field), ''])}>Add</button>
                  </div>
                  : <p id={id} className="ph-step-readonly">{readOnly(field.value)} <span className="ph-step-mac">{TEXT.changeOnMac}</span></p>}
          {field.unit && field.kind !== 'other' && <span className="ph-step-unit">{field.unit}</span>}
        </div>;
      })}
      <p className="ph-step-set" data-testid="set-in-use">{setInUseText(setInUse)}</p>
      <button type="button" className="ph-button ph-button-solid ph-step-start" onClick={start}>{TEXT.startShooting}</button>
    </div>
  </div>;
}
