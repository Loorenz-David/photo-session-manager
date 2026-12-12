import { useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';
import { measuringChanged } from '@/lib/query/bridge';
import { INVALID_NUMBER, withUnit } from '@/lib/measuring/words';
import { measuringType, type RunView } from '@/services/measuring';
import { CountQuestion } from './CountQuestion';
import { errorCode, errorText } from './runAction';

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
        <div className="mt-card-name">{name}</div>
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
      : <TypeField run={run} step={step.index} entry={entry} flash={flash} />}
  </div>;
}

/**
 * MC-MT7 typed values: Enter sends the text as typed (comma or dot); the field clears when a snapshot reports the write
 * on this step (`last_write`); a refused text (`invalid_number`) stays in the field and the notice slot says why.
 */
function TypeField({ run, step, entry, flash }: { run: RunView; step: number; entry: number | null; flash: (text: string) => void }) {
  const [text, setText] = useState('');
  const pending = useRef<number | null>(null);
  const lastWrite = run.last_write;
  useEffect(() => {
    if (pending.current === null || !lastWrite) return;
    if (lastWrite.rev > pending.current && lastWrite.step === step && (lastWrite.entry ?? null) === entry) {
      pending.current = null;
      setText('');
    }
  }, [lastWrite, step, entry]);
  const send = () => {
    if (text.trim() === '') return;
    pending.current = lastWrite?.rev ?? -1;
    measuringType(run.run_id, step, entry, text).then(measuringChanged, error => {
      pending.current = null;
      if (errorCode(error) === 'invalid_number') flash(INVALID_NUMBER);
      else toast.error(errorText(error));
    });
  };
  return <div className="mt-card-foot">
    <label className="mt-type">Type
      <input className="mt-mono" aria-label="Type a value in cm" placeholder="cm" inputMode="decimal" autoComplete="off" spellCheck={false}
        value={text} onChange={event => setText(event.target.value)} onKeyDown={event => { if (event.key === 'Enter') send(); }} />
    </label>
  </div>;
}
