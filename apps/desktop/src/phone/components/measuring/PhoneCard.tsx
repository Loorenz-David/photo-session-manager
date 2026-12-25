import { type MutableRefObject, useEffect, useRef, useState } from 'react';
import { MAX_COUNT, typedNumber } from '@/lib/measuring/run';
import { countQuestion, INVALID_NUMBER, oneFewer, oneMore, REQUIRED, withUnit } from '@/lib/measuring/words';
import type { MeasuringRun, MeasuringStep } from '../../api';
import type { Measure } from '../PropertiesPage';

/** After the last − / + tap, the count is sent this much later (MT2's delegated choice, followed: no Confirm button). */
export const COUNT_SEND_MS = 800;

type Props = {
  measure: Measure;
  run: MeasuringRun;
  step: MeasuringStep;
  entry: number | null;
  /** "n of N": the step's place among the available steps, and their number. */
  n: number;
  total: number;
  /** The value typing in for this step (entry), while it types. */
  typed: string | null;
  notice: string | null;
  flash: (text: string) => void;
  moved: boolean;
  /**
   * MTC3: the list sends the card's typed text with this before another row is chosen (the card unmounts then).
   * Answers `false` when the text is not a number (it stays, the notice says why, and the row is not chosen).
   */
  flushRef: MutableRefObject<(() => boolean) | null>;
};

/**
 * MT4·U2 (book 10I §The design "Dimensions", MC-MT7, MC-MT8): the current step as a card — "n of N", its name, its
 * value large in cm (typed in digit by digit after a write), its hint. Tapping the value opens the phone's number
 * keypad to type it (card MT11). MTC3 (10I §Corrections 6): the phone's decimal keypad has no Return key, so a typed
 * text is sent when the field loses focus and when another row is chosen (before the choose), once; Enter still sends
 * it. A text that is not a number of 0 or more stays, nothing is sent, and the notice slot says why. A notice shows for
 * 1.6 s where the value is. A list step of unknown count asks for its count instead. No explanation line and no Save,
 * Skip, Retake, Confirm or Cancel (owner).
 */
export function PhoneCard({ measure, run, step, entry, n, total, typed, notice, flash, moved, flushRef }: Props) {
  const asking = run.phase === 'asking_count';
  const name = entry === null ? step.label : `${step.label} ${entry}`;
  const stored = (entry === null ? step.value : step.entries?.find(e => e.index === entry)?.value) ?? null;
  // A reading or typed value is in cm (MC-MT10); a stored Dimension value in another unit carries its unit.
  const { number, unit } = typed !== null ? { number: typed, unit: ' cm' } : stored === null ? { number: '—', unit: ' cm' } : withUnit(stored);
  const [editing, setEditing] = useState(false);
  const [text, setText] = useState('');
  // The text as typed, read by the send (a blur and a choose in one tap send it once: the first one clears it).
  const current = useRef('');
  const type = (value: string) => { current.current = value; setText(value); };
  const send = (): boolean => {
    const value = current.current;
    if (value.trim() === '') {
      setEditing(false);
      return true;
    }
    if (typedNumber(value) === null) {
      flash(INVALID_NUMBER);
      return false;
    }
    current.current = '';
    setText('');
    setEditing(false);
    measure.lane({ kind: 'type', key: step.key, entry, text: value });
    return true;
  };
  useEffect(() => {
    if (!editing) return undefined;
    flushRef.current = send;
    return () => { if (flushRef.current === send) flushRef.current = null; };
  });

  return <div className={moved ? 'pm-card pm-card-enter' : 'pm-card'} data-current="true" data-testid="measuring-card">
    <div className="pm-card-top">
      <div className="pm-card-names">
        <div className="pm-caps">{n} of {total}</div>
        <div className="pm-card-name">{name}{step.required && <span className="pm-required"> {REQUIRED}</span>}</div>
      </div>
      {!asking && (editing
        ? <input className="pm-card-input" aria-label="Type a value in cm" placeholder="cm" inputMode="decimal" autoComplete="off" spellCheck={false} autoFocus
          value={text} onChange={event => type(event.target.value)}
          onKeyDown={event => { if (event.key === 'Enter') send(); }}
          onBlur={() => { send(); }} />
        : notice !== null
          ? <span className="pm-card-notice" role="status">{notice}</span>
          : <button type="button" className="pm-card-value" data-testid="card-value" onClick={() => setEditing(true)}>
            {number}{typed !== null && <span className="pm-caret" aria-hidden="true" />}<span className="pm-card-unit">{unit}</span>
          </button>)}
    </div>
    {step.hint && <div className="pm-card-hint">{step.hint}</div>}
    {(asking || editing) && notice !== null && <div className="pm-card-notice-line" role="status">{notice}</div>}
    {asking && <CountQuestion measure={measure} step={step} />}
  </div>;
}

/**
 * MC-MT8 `asking_count`: "How many <label>?" with − / + (56 px) around a whole number, prefilled with the step's count,
 * else the stored list's length when above 0. MTC3 (10I §Corrections 6): a visible **OK** beside − / + sends the number
 * shown, even unchanged (the prefilled 2). The number is also sent on Enter, when the field is left after a change, or
 * 800 ms after the last − / + tap — each number once (an OK right after the field was left sends nothing again).
 */
function CountQuestion({ measure, step }: { measure: Measure; step: MeasuringStep }) {
  const stored = step.entries?.filter(entry => !entry.beyond_count && entry.value != null).length ?? 0;
  const initial = step.count ?? (stored > 0 ? stored : null);
  const [text, setText] = useState(initial === null ? '' : String(initial));
  const changed = useRef(false);
  const sent = useRef<number | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  const number = (value: string): number | null => {
    const n = Number(value.trim());
    return value.trim() !== '' && Number.isInteger(n) && n >= 0 && n <= MAX_COUNT ? n : null;
  };
  const send = (value: string, always = false) => {
    if (timer.current) { clearTimeout(timer.current); timer.current = null; }
    const n = number(value);
    if (n === null || (!always && !changed.current)) return;
    if (!changed.current && sent.current === n) return;
    changed.current = false;
    sent.current = n;
    measure.lane({ kind: 'count', key: step.key, count: n });
  };
  const nudge = (by: number) => {
    const next = String(Math.min(MAX_COUNT, Math.max(0, (number(text) ?? 0) + by)));
    setText(next);
    changed.current = true;
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(() => send(next), COUNT_SEND_MS);
  };
  const current = number(text);
  const question = countQuestion(step.label);
  return <div className="pm-count">
    <div className="pm-count-question">{question}</div>
    <div className="pm-count-row">
      <div className="pm-stepper">
        <button type="button" aria-label={oneFewer(step.label)} disabled={current === null || current <= 0} onClick={() => nudge(-1)}>−</button>
        <input className="pm-mono" type="text" inputMode="numeric" pattern="[0-9]*" autoComplete="off" aria-label={question} value={text}
          onChange={event => { setText(event.target.value); changed.current = true; }}
          onKeyDown={event => { if (event.key === 'Enter') send(text, true); }}
          onBlur={() => send(text)} />
        <button type="button" aria-label={oneMore(step.label)} disabled={current !== null && current >= MAX_COUNT} onClick={() => nudge(1)}>+</button>
      </div>
      <button type="button" className="pm-count-ok" disabled={current === null} onClick={() => send(text, true)}>OK</button>
    </div>
  </div>;
}
