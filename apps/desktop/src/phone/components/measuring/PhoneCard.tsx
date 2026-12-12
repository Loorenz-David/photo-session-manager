import { useEffect, useRef, useState } from 'react';
import { countQuestion, INVALID_NUMBER, oneFewer, oneMore, withUnit } from '@/lib/measuring/words';
import { type MeasuringRun, measuringCount, type MeasuringStep, measuringType } from '../../api';
import type { Measure } from '../PropertiesPage';

/** After the last − / + tap, the count is sent this much later (MT2's delegated choice, followed: no Confirm button). */
export const COUNT_SEND_MS = 800;
/** MC-MT8: the answer is a whole number 0…99. */
const MAX_COUNT = 99;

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
};

/**
 * MT4·U2 (book 10I §The design "Dimensions", MC-MT7, MC-MT8): the current step as a card — "n of N", its name, its
 * value large in cm (typed in digit by digit after a write), its hint. Tapping the value opens the phone's number
 * keypad to type it (card MT11); Enter sends it as typed. A notice shows for 1.6 s where the value is. A list step of
 * unknown count asks for its count instead. No explanation line and no Save, Skip, Retake, Confirm or Cancel (owner).
 */
export function PhoneCard({ measure, run, step, entry, n, total, typed, notice, flash, moved }: Props) {
  const asking = run.phase === 'asking_count';
  const name = entry === null ? step.label : `${step.label} ${entry}`;
  const stored = (entry === null ? step.value : step.entries?.find(e => e.index === entry)?.value) ?? null;
  // A reading or typed value is in cm (MC-MT10); a stored Dimension value in another unit carries its unit.
  const { number, unit } = typed !== null ? { number: typed, unit: ' cm' } : stored === null ? { number: '—', unit: ' cm' } : withUnit(stored);
  const [editing, setEditing] = useState(false);
  const [text, setText] = useState('');
  const send = async () => {
    if (text.trim() === '') return;
    const code = await measure.act(id => measuringType(measure.token, run.run_id, step.index, entry, text, id));
    if (code === null) {
      setEditing(false);
      setText('');
    } else if (code === 'invalid_number') flash(INVALID_NUMBER);
  };

  return <div className={moved ? 'pm-card pm-card-enter' : 'pm-card'} data-current="true" data-testid="measuring-card">
    <div className="pm-card-top">
      <div className="pm-card-names">
        <div className="pm-caps">{n} of {total}</div>
        <div className="pm-card-name">{name}</div>
      </div>
      {!asking && (editing
        ? <input className="pm-card-input" aria-label="Type a value in cm" placeholder="cm" inputMode="decimal" autoComplete="off" spellCheck={false} autoFocus
          value={text} onChange={event => setText(event.target.value)}
          onKeyDown={event => { if (event.key === 'Enter') void send(); }}
          onBlur={() => { if (text.trim() === '') setEditing(false); }} />
        : notice !== null
          ? <span className="pm-card-notice" role="status">{notice}</span>
          : <button type="button" className="pm-card-value" data-testid="card-value" onClick={() => setEditing(true)}>
            {number}{typed !== null && <span className="pm-caret" aria-hidden="true" />}<span className="pm-card-unit">{unit}</span>
          </button>)}
    </div>
    {step.hint && <div className="pm-card-hint">{step.hint}</div>}
    {(asking || editing) && notice !== null && <div className="pm-card-notice-line" role="status">{notice}</div>}
    {asking && <CountQuestion measure={measure} runId={run.run_id} step={step} />}
  </div>;
}

/**
 * MC-MT8 `asking_count`: "How many <label>?" with − / + (56 px) around a whole number, prefilled with the step's count,
 * else the stored list's length when above 0. Sent on Enter, when left after a change, or 800 ms after the last − / +
 * tap — once.
 */
function CountQuestion({ measure, runId, step }: { measure: Measure; runId: number; step: MeasuringStep }) {
  const stored = step.entries?.filter(entry => !entry.beyond_count && entry.value != null).length ?? 0;
  const initial = step.count ?? (stored > 0 ? stored : null);
  const [text, setText] = useState(initial === null ? '' : String(initial));
  const changed = useRef(false);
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
    changed.current = false;
    void measure.act(id => measuringCount(measure.token, runId, step.index, n, id));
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
    <div className="pm-stepper">
      <button type="button" aria-label={oneFewer(step.label)} disabled={current === null || current <= 0} onClick={() => nudge(-1)}>−</button>
      <input className="pm-mono" type="text" inputMode="numeric" pattern="[0-9]*" autoComplete="off" aria-label={question} value={text}
        onChange={event => { setText(event.target.value); changed.current = true; }}
        onKeyDown={event => { if (event.key === 'Enter') send(text, true); }}
        onBlur={() => send(text)} />
      <button type="button" aria-label={oneMore(step.label)} disabled={current !== null && current >= MAX_COUNT} onClick={() => nudge(1)}>+</button>
    </div>
  </div>;
}
