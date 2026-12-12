import { useEffect, useRef, useState } from 'react';
import { countQuestion, oneFewer, oneMore } from '@/lib/measuring/words';
import { measuringCount, type RunView } from '@/services/measuring';
import { runAction } from './runAction';

/** After the last − / + click, the number is sent this much later (the plan's delegated choice: no Confirm button). */
export const COUNT_SEND_MS = 800;
/** MC-MT8: the answer is a whole number 0…99. */
const MAX_COUNT = 99;

type Step = RunView['steps'][number];

/**
 * MT2·U2 (MC-MT8 `asking_count`): "How many <label>?" with a whole-number field and − / +, prefilled with the step's
 * count, else the stored list's length when above 0. The number is sent on Enter, when the field is left after a
 * change, or 800 ms after the last − / + click — once.
 */
export function CountQuestion({ runId, step }: { runId: number; step: Step }) {
  const stored = step.entries?.filter(entry => !entry.beyond_count && entry.value !== null).length ?? 0;
  const initial = step.count ?? (stored > 0 ? stored : null);
  const [text, setText] = useState(initial === null ? '' : String(initial));
  const changed = useRef(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  const number = (value: string): number | null => {
    const n = Number(value.trim());
    return value.trim() !== '' && Number.isInteger(n) && n >= 0 && n <= MAX_COUNT ? n : null;
  };
  /** Enter sends what the field shows (the prefilled number too); leaving it, only after a change. */
  const send = (value: string, always = false) => {
    if (timer.current) { clearTimeout(timer.current); timer.current = null; }
    const n = number(value);
    if (n === null || (!always && !changed.current)) return;
    changed.current = false;
    void runAction(() => measuringCount(runId, step.index, n));
  };
  const nudge = (by: number) => {
    const next = Math.min(MAX_COUNT, Math.max(0, (number(text) ?? 0) + by));
    const nextText = String(next);
    setText(nextText);
    changed.current = true;
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(() => send(nextText), COUNT_SEND_MS);
  };
  const current = number(text);
  const question = countQuestion(step.label);
  return <div className="mt-count">
    <div className="mt-count-question">{question}</div>
    <div className="mt-stepper mt-count-stepper">
      <button type="button" aria-label={oneFewer(step.label)} disabled={current === null || current <= 0} onClick={() => nudge(-1)}>−</button>
      <input className="mt-mono" type="text" inputMode="numeric" autoComplete="off" aria-label={question} value={text}
        onChange={event => { setText(event.target.value); changed.current = true; }}
        onKeyDown={event => { if (event.key === 'Enter') send(text, true); }}
        onBlur={() => send(text)} />
      <button type="button" aria-label={oneMore(step.label)} disabled={current !== null && current >= MAX_COUNT} onClick={() => nudge(1)}>+</button>
    </div>
  </div>;
}
