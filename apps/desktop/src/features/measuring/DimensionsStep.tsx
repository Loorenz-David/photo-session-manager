import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, type ReactNode } from 'react';
import { doneNote, lastButton, measuredLine, noGuide, NOT_MEASURED, passedRow, REQUIRED, stillNeeded, withUnit } from '@/lib/measuring/words';
import { useTyping } from '@/lib/measuring/typing';
import { useRunLane } from '@/lib/measuring/useRunLane';
import { reads, useWindowQuery } from '@/lib/query';
import { measuringClose, type RunView } from '@/services/measuring';
import { openSettingsSection } from '@/features/settings/SettingsNav';
import { StepCard } from './StepCard';
import { StepDrawing } from './StepDrawing';
import { macRunTransport, refusedNames, runAction } from './runAction';

/** The list re-centres the current row only after this long without the person scrolling it (the design's 1 s). */
export const CENTRE_IDLE_MS = 1_000;

type Step = RunView['steps'][number];
type Notice = { text: string | null; flash: (text: string) => void };

/**
 * MT2·U2 (book 10I §The design "Dimensions", MC-MT7, MC-MT8, MC-MT11): the square drawing beside the list. The list holds
 * every step in the run's order, one per field (a list step as one row per entry), the current one as a card, and ends in Done with its
 * note. Choosing a row makes it current (retake); the list follows the current step but never moves while the person
 * scrolls it.
 * DS13 (10I rules 17, 21; MC-MT19): the last button reads Open session on a New session run and Done otherwise. On a New
 * session run it is disabled while required values are missing, its note naming them ("Still needed: …"); a refusal
 * of the Mac (`values_missing`) names them the same way. A required step is marked so.
 */
export function DimensionsStep({ run: stored, notice, refused = null, onRefused }: {
  run: RunView; notice: Notice;
  /** The names of a refused Open session (`values_missing`), shown until the next snapshot. */
  refused?: string | null; onRefused?: (names: string) => void;
}) {
  // MTC3 (10I §Corrections 7): the run's lane (`measuring:<run_id>`): a chosen row, a typed value, a count, Start over
  // and Done show at once (`predictRun` folded over the kept run); the answer replaces the prediction.
  const rev = useWindowQuery(reads.measuring()).data?.rev ?? 0;
  const refusedRef = useRef(onRefused);
  refusedRef.current = onRefused;
  const transport = useMemo(() => {
    const mac = macRunTransport(stored.run_id);
    return {
      ...mac,
      refused: (action: Parameters<typeof mac.refused>[0], error: unknown) => {
        const names = action.kind === 'done' ? refusedNames(error) : null;
        if (names !== null && refusedRef.current) refusedRef.current(names);
        else mac.refused(action, error);
      },
    };
  }, [stored.run_id]);
  const { shown, act } = useRunLane({ rev, run: stored, closed: null }, transport);
  const run = shown ?? stored;
  const typing = useTyping(run.last_write);
  const atDone = run.phase === 'at_done';
  const position = !atDone && run.position ? run.position : null;
  const currentStep = position ? run.steps.find(step => step.key === position.key) ?? null : null;
  const currentEntry = position?.entry ?? null;
  const available = run.steps.filter(step => step.available);
  const total = available.length;
  const ordinal = (step: Step) => available.indexOf(step) + 1;
  // The typed-in value, for the step (entry) it was written to, while it types.
  const typedFor = (key: string, entry: number | null) =>
    typing && typing.typing && run.last_write && run.last_write.key === key && (run.last_write.entry ?? null) === entry ? typing.text : null;

  // MC-MT11 + design: the card that appears after the popup opened plays the 0.5 s move.
  const positionKey = atDone ? 'done' : position ? `${position.key}:${position.entry ?? ''}` : 'none';
  const firstKey = useRef(positionKey);
  const moved = positionKey !== firstKey.current;

  // The list follows the current step, never while the person scrolls it (1 s idle).
  const list = useRef<HTMLDivElement>(null);
  const lastUser = useRef(0);
  const centreTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const forced = useRef(false);
  const centre = useCallback((smooth: boolean) => {
    const element = list.current;
    const current = element?.querySelector<HTMLElement>('[data-current="true"]');
    if (!element || !current) return;
    const top = current.offsetTop + current.offsetHeight / 2 - element.clientHeight / 2;
    const reduce = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
    element.scrollTo?.({ top: Math.max(0, top), behavior: smooth && !reduce ? 'smooth' : 'auto' });
  }, []);
  const maybeCentre = useCallback(function follow(force: boolean) {
    if (centreTimer.current) clearTimeout(centreTimer.current);
    const idle = Date.now() - lastUser.current;
    if (!force && idle < CENTRE_IDLE_MS) {
      centreTimer.current = setTimeout(() => follow(false), CENTRE_IDLE_MS - idle);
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
    maybeCentre(force);
  }, [positionKey, maybeCentre]);
  useEffect(() => () => { if (centreTimer.current) clearTimeout(centreTimer.current); }, []);
  const userScrolls = () => { lastUser.current = Date.now(); };

  // At Done, Done has the focus (the design's focus ring).
  const done = useRef<HTMLButtonElement>(null);
  useEffect(() => { if (atDone) done.current?.focus(); }, [atDone]);

  const choose = (key: string, entry: number | null) => {
    forced.current = true;
    act({ kind: 'choose', key, entry });
  };

  const here = currentStep ? { step: currentStep.index, entry: currentEntry } : null;
  const rows: ReactNode[] = [];
  for (const step of run.steps) {
    const number = step.available ? String(ordinal(step)) : '';
    const isCurrent = currentStep?.key === step.key;
    const card = (entry: number | null) => <StepCard key={`card-${step.key}-${entry ?? ''}`} run={run} step={step} entry={entry} n={ordinal(step)} total={total}
      typed={typedFor(step.key, entry)} notice={notice.text} flash={notice.flash} moved={moved} />;
    const entries = step.kind === 'decimal_list' && step.entries && step.entries.length > 0 ? step.entries : null;
    if (!entries) {
      rows.push(isCurrent ? card(null) : <Row key={`row-${step.key}`} number={number} name={step.label} value={step.value ?? null} step={step}
        missing={step.available && !step.measured && passedRow(step.index, null, here, atDone)} onChoose={() => choose(step.key, null)} />);
      continue;
    }
    // A list step: its count question (when current without an entry), then one row per entry.
    if (isCurrent && currentEntry === null) rows.push(card(null));
    entries.forEach((entry, at) => {
      const name = `${step.label} ${entry.index}`;
      if (isCurrent && currentEntry === entry.index) rows.push(card(entry.index));
      else rows.push(<Row key={`row-${step.key}-${entry.index}`} number={at === 0 ? number : ''} name={name} value={entry.value ?? null} step={step} required={step.required && at === 0}
        beyond={entry.beyond_count} missing={step.available && !step.measured && !entry.beyond_count && entry.value == null && passedRow(step.index, entry.index, here, atDone)} onChoose={() => choose(step.key, entry.index)} />);
    });
  }

  const label = currentStep ? (typedFor(currentStep.key, currentEntry) ?? valueOf(currentStep, currentEntry)) : null;
  // MC-MT19: only a New session run is held by its required values; the disabled button is the picture of the Mac's gate.
  const blocking = run.origin === 'new_session' ? run.blocking : [];
  const held = blocking.length > 0;
  const doneText = atDone && notice.text !== null ? notice.text
    : held ? stillNeeded(blocking)
    : refused !== null ? stillNeeded([refused])
    : doneNote(run.empty_count);
  return <div className="mt-dimensions">
    <StepDrawing run={run} step={currentStep} label={label} />
    <div className="mt-list-column">
      <div className="mt-list-head">
        <span className="mt-caps">Dimensions</span>
        <span className="mt-list-count">{measuredLine(total - run.empty_count, total)}</span>
      </div>
      <div className="mt-list" ref={list} onWheel={userScrolls} onTouchStart={userScrolls} onTouchMove={userScrolls} onKeyDown={userScrolls}>
        {run.steps.length === 0 && <div className="mt-no-guide">
          <span>{noGuide(run.header.item_type)}</span>
          <button type="button" className="mt-link" onClick={() => { void runAction(() => measuringClose(run.run_id)).then(() => openSettingsSection('dimensions')); }}>Open Settings › Dimensions</button>
        </div>}
        {rows}
        <div className="mt-done-row">
          <button ref={done} type="button" className="mt-dark-button mt-done" data-current={atDone ? 'true' : undefined} data-focus={atDone ? 'true' : 'false'}
            disabled={held} onClick={() => act({ kind: 'done' })}>{lastButton(run.origin)}</button>
          {doneText && <span className="mt-done-note" role={(atDone && notice.text !== null) || refused !== null ? 'status' : undefined}>{doneText}</span>}
        </div>
      </div>
    </div>
  </div>;
}

/** A step's (entry's) stored display value. */
function valueOf(step: Step, entry: number | null): string | null {
  return (entry === null ? step.value : step.entries?.find(e => e.index === entry)?.value) ?? null;
}

/**
 * One even row: number, name, value with " cm" (empty: —). An unavailable step is dimmed, says why in its value slot
 * (a disabled button shows no tooltip in the Mac web view), and is not chosen.
 * MTC2 (10I §Corrections 4): a row of a step not measured (`measured = false`) that is not the current one shows "Not
 * measured" with a small warning dot in its value slot, so "6 of 7" always shows which one is missing.
 */
function Row({ number, name, value, step, beyond = false, missing = false, required = step.required, onChoose }: { number: string; name: string; value: string | null; step: Step; beyond?: boolean; missing?: boolean; required?: boolean; onChoose: () => void }) {
  const shown = value === null ? null : withUnit(value);
  const off = !step.available || beyond;
  return <button type="button" className="mt-row" disabled={off} data-unavailable={step.available ? undefined : 'true'}
    title={step.available ? undefined : step.reason ?? undefined} onClick={onChoose}>
    <span className="mt-row-number">{number}</span>
    <span className="mt-row-name">{name}{beyond && <span className="mt-row-beyond"> beyond the count</span>}{required && <span className="mt-required"> {REQUIRED}</span>}</span>
    {!step.available && step.reason
      ? <span className="mt-row-reason">{step.reason}</span>
      : shown
      ? <span className="mt-row-value mt-mono">{shown.number}<span className="mt-row-unit">{shown.unit}</span></span>
      : missing
        ? <span className="mt-row-missing"><span className="mt-row-missing-dot" aria-hidden="true" />{NOT_MEASURED}</span>
        : <span className="mt-row-value mt-mono">—</span>}
  </button>;
}
