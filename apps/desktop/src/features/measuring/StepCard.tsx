import { useState } from 'react';
import { typedNumber } from '@/lib/measuring/run';
import { INVALID_NUMBER, REQUIRED, withUnit } from '@/lib/measuring/words';
import type { RunView } from '@/services/measuring';
import { CountQuestion } from './CountQuestion';
import { runLaneAction } from './runAction';

type Step = RunView['steps'][number];

/**
 * MT2·U2 (book 10I §The design "Dimensions", MC-MT7): the current step as a card — "n of N", its name, its value large
 * in cm (typed in digit by digit after a write), its hint and the Type field. A notice shows for 1.6 s where the value
 * is. A list step of unknown count asks for its count instead (MC-MT8). No explanation line and no Save, Skip, Retake,
 * Confirm or Cancel (owner, 10I §The design).
 */
export function StepCard({ run, step, entry, n, total, typed, notice, flash, moved }: {
  run: RunView; step: Step; entry: number | null; n: number; total: number;
  /** The value typing in for this step (entry), while it types. */
  typed: string | null;
  notice: string | null; flash: (text: string) => void; moved: boolean;
}) {
  const asking = run.phase === 'asking_count';
  const name = entry === null ? step.label : `${step.label} ${entry}`;
  const stored = (entry === null ? step.value : step.entries?.find(e => e.index === entry)?.value) ?? null;
  // A reading or typed value is in cm (MC-MT10); a stored Dimension value in another unit carries its unit.
  const { number, unit } = typed !== null ? { number: typed, unit: ' cm' } : stored === null ? { number: '—', unit: ' cm' } : withUnit(stored);
  return <div className={moved ? 'mt-card mt-card-enter' : 'mt-card'} data-current="true">
    <div className="mt-card-top">
      <div className="mt-card-names">
        <div className="mt-caps">{n} of {total}</div>
        <div className="mt-card-name">{name}{step.required && <span className="mt-required"> {REQUIRED}</span>}</div>
      </div>
      {!asking && <div className="mt-card-value mt-mono" aria-live="polite">
        {notice !== null
          ? <span className="mt-card-notice" role="status">{notice}</span>
          : <>{number}{typed !== null && <span className="mt-caret" aria-hidden="true" />}<span className="mt-card-unit">{unit}</span></>}
      </div>}
    </div>
    {step.hint && <div className="mt-card-hint">{step.hint}</div>}
    {asking
      ? <>
        <CountQuestion runId={run.run_id} step={step} />
        {notice !== null && <div className="mt-card-notice" role="status">{notice}</div>}
      </>
      : <TypeField run={run} stepKey={step.key} entry={entry} flash={flash} />}
  </div>;
}

/**
 * MC-MT7 typed values: Enter sends the text as typed (comma or dot) through the run's lane (MTC3: the value shows in
 * its row at once and the card moves on); the field clears at once. A text that is not a number of 0 or more stays in
 * the field, nothing is sent, and the notice slot says why.
 */
function TypeField({ run, stepKey, entry, flash }: { run: RunView; stepKey: string; entry: number | null; flash: (text: string) => void }) {
  const [text, setText] = useState('');
  const send = () => {
    if (text.trim() === '') return;
    if (typedNumber(text) === null) {
      flash(INVALID_NUMBER);
      return;
    }
    runLaneAction(run.run_id, { kind: 'type', key: stepKey, entry, text });
    setText('');
  };
  return <div className="mt-card-foot">
    <label className="mt-type">Type
      <input className="mt-mono" aria-label="Type a value in cm" placeholder="cm" inputMode="decimal" autoComplete="off" spellCheck={false}
        value={text} onChange={event => setText(event.target.value)} onKeyDown={event => { if (event.key === 'Enter') send(); }} />
    </label>
  </div>;
}
