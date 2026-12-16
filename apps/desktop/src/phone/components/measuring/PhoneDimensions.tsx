import { useCallback, useEffect, useLayoutEffect, useRef, type ReactNode } from 'react';
import { useTyping } from '@/lib/measuring/typing';
import { noGuide, NOT_MEASURED, phoneDoneNote, withUnit, passedRow } from '@/lib/measuring/words';
import type { MeasuringRun, MeasuringStep } from '../../api';
import type { Measure } from '../PropertiesPage';
import { PhoneCard } from './PhoneCard';
import { PhoneDrawing } from './PhoneDrawing';

/** The list re-centres the current step only after this long without the person scrolling it (the design's 1 s). */
export const CENTRE_IDLE_MS = 1_000;

type Notice = { text: string | null; flash: (text: string) => void };

/**
 * MT4·U2 (book 10I §The design "Dimensions" and "Phone", MC-MT7, MC-MT8, MC-MT11): the square drawing on top, the list
 * right under it down to Done. The list holds every step in guide order (a list step as one row per entry), the current
 * one as the card; choosing a row makes it current (measures it again). The list follows the current step, never while
 * the person scrolls it. Done (a 52 px pill) ends the run; under it, how many are still empty and that the session's
 * photos come next. MTC3: a chosen row and Done go through the run's lane (shown at once); a text typed in the card is
 * sent before another row is chosen; a step not measured shows the Mac's mark on its row.
 */
export function PhoneDimensions({ measure, run, notice }: { measure: Measure; run: MeasuringRun; notice: Notice }) {
  const typing = useTyping(run.last_write);
  const atDone = run.phase === 'at_done';
  const position = !atDone && run.position ? run.position : null;
  const currentStep = position ? run.steps.find(step => step.index === position.step) ?? null : null;
  const currentEntry = position?.entry ?? null;
  const available = run.steps.filter(step => step.available);
  const total = available.length;
  const ordinal = (step: MeasuringStep) => available.indexOf(step) + 1;
  // The typed-in value, for the step (entry) it was written to, while it types.
  const typedFor = (step: number, entry: number | null) =>
    typing && typing.typing && run.last_write && run.last_write.step === step && (run.last_write.entry ?? null) === entry ? typing.text : null;

  // MC-MT11 + design: a card that appears after the page opened plays the 0.5 s move.
  const positionKey = atDone ? 'done' : position ? `${position.step}:${position.entry ?? ''}` : 'none';
  const firstKey = useRef(positionKey);
  const moved = positionKey !== firstKey.current;

  // The list follows the current step, never while the person scrolls it (1 s idle); a chosen row is followed at once.
  const list = useRef<HTMLDivElement>(null);
  const lastUser = useRef(0);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const forced = useRef(false);
  const centre = useCallback((smooth: boolean) => {
    const element = list.current;
    const current = element?.querySelector<HTMLElement>('[data-current="true"]');
    if (!element || !current) return;
    const top = current.offsetTop + current.offsetHeight / 2 - element.clientHeight / 2;
    const reduce = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
    element.scrollTo?.({ top: Math.max(0, top), behavior: smooth && !reduce ? 'smooth' : 'auto' });
  }, []);
  const follow = useCallback(function again(force: boolean) {
    if (timer.current) clearTimeout(timer.current);
    const idle = Date.now() - lastUser.current;
    if (!force && idle < CENTRE_IDLE_MS) {
      timer.current = setTimeout(() => again(false), CENTRE_IDLE_MS - idle);
      return;
    }
    centre(true);
  }, [centre]);
  useLayoutEffect(() => { centre(false); }, [centre]);
  const previousKey = useRef(positionKey);
  useEffect(() => {
    if (previousKey.current === positionKey) return;
    previousKey.current = positionKey;
    const force = forced.current;
    forced.current = false;
    follow(force);
  }, [positionKey, follow]);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  const userScrolls = () => { lastUser.current = Date.now(); };

  // The card's typed text, sent before another row is chosen (MTC3, 10I §Corrections 6).
  const flush = useRef<(() => boolean) | null>(null);
  const choose = (step: number, entry: number | null) => {
    if (flush.current && !flush.current()) return;
    forced.current = true;
    measure.lane({ kind: 'choose', step, entry });
  };

  const here = currentStep ? { step: currentStep.index, entry: currentEntry } : null;
  const rows: ReactNode[] = [];
  for (const step of run.steps) {
    const number = step.available ? String(ordinal(step)) : '';
    const isCurrent = currentStep?.index === step.index;
    const card = (entry: number | null) => <PhoneCard key={`card-${step.index}-${entry ?? ''}`} measure={measure} run={run} step={step} entry={entry}
      n={ordinal(step)} total={total} typed={typedFor(step.index, entry)} notice={notice.text} flash={notice.flash} moved={moved} flushRef={flush} />;
    const entries = step.kind === 'decimal_list' && step.entries && step.entries.length > 0 ? step.entries : null;
    if (!entries) {
      rows.push(isCurrent ? card(null) : <Row key={`row-${step.index}`} number={number} name={step.label} value={step.value ?? null} step={step}
        missing={step.available && !step.measured && passedRow(step.index, null, here, atDone)} onChoose={() => choose(step.index, null)} />);
      continue;
    }
    // A list step: its count question (current without an entry), then one row per entry.
    if (isCurrent && currentEntry === null) rows.push(card(null));
    entries.forEach((entry, at) => {
      if (isCurrent && currentEntry === entry.index) rows.push(card(entry.index));
      else rows.push(<Row key={`row-${step.index}-${entry.index}`} number={at === 0 ? number : ''} name={`${step.label} ${entry.index}`} value={entry.value ?? null}
        step={step} beyond={entry.beyond_count} missing={step.available && !step.measured && !entry.beyond_count && entry.value == null && passedRow(step.index, entry.index, here, atDone)}
        onChoose={() => choose(step.index, entry.index)} />);
    });
  }

  const valueOf = (step: MeasuringStep, entry: number | null) => (entry === null ? step.value : step.entries?.find(e => e.index === entry)?.value) ?? null;
  const label = currentStep ? (typedFor(currentStep.index, currentEntry) ?? valueOf(currentStep, currentEntry)) : null;
  const doneText = atDone && notice.text !== null ? notice.text : phoneDoneNote(run.empty_count);
  return <div className="pm-dimensions" data-testid="measuring-dimensions">
    <PhoneDrawing token={measure.token} runId={run.run_id} ruleId={run.rule_id ?? null} drawingsRev={run.drawings_rev ?? 0} step={currentStep} label={label} />
    <div className="pm-list" ref={list} onTouchStart={userScrolls} onTouchMove={userScrolls} onWheel={userScrolls}>
      {run.steps.length === 0 && <div className="pm-no-guide">{noGuide(run.header.item_type)}</div>}
      {rows}
      <button type="button" className="pm-pill pm-done" data-current={atDone ? 'true' : undefined}
        onClick={() => { if (flush.current && !flush.current()) return; measure.lane({ kind: 'done' }); }}>Done</button>
      <div className="pm-done-note" data-testid="done-note" role={atDone && notice.text !== null ? 'status' : undefined}>{doneText}</div>
    </div>
  </div>;
}

/**
 * One even row (54 px): number, name, value with its unit (empty: —). An unavailable step is dimmed, says why in its
 * value slot (a phone shows no tooltip), and is not chosen.
 * MTC3 (10I §Corrections 4): a row of a step not measured (`measured = false`) that is not the current one shows a
 * small warning dot and "Not measured" in its value slot, so "6 of 7" always shows which one is missing.
 */
function Row({ number, name, value, step, beyond = false, missing = false, onChoose }: { number: string; name: string; value: string | null; step: MeasuringStep; beyond?: boolean; missing?: boolean; onChoose: () => void }) {
  const shown = value === null ? null : withUnit(value);
  return <button type="button" className="pm-row" disabled={!step.available || beyond} data-unavailable={step.available ? undefined : 'true'}
    title={step.available ? undefined : step.reason ?? undefined} onClick={onChoose}>
    <span className="pm-row-number">{number}</span>
    <span className="pm-row-name">{name}{beyond && <span className="pm-row-beyond"> beyond the count</span>}</span>
    {!step.available && step.reason
      ? <span className="pm-row-reason">{step.reason}</span>
      : shown
      ? <span className="pm-row-value pm-mono">{shown.number}<span className="pm-row-unit">{shown.unit}</span></span>
      : missing
        ? <span className="pm-row-missing"><span className="pm-row-missing-dot" aria-hidden="true" />{NOT_MEASURED}</span>
        : <span className="pm-row-value pm-mono">—</span>}
  </button>;
}
