/**
 * MTC3 (book 10I §Corrections after the hardware check 7; guide 05_working "How to make an action instant"): one lane
 * per run (`measuring:<run_id>`), the same on both screens. Each action is added to the lane and never awaited: it is
 * sent at once, in the order made, with its own request id (`requestIds`, as the phone's other actions), and the
 * screen shows `fold(stored run, pending)` (`predictRun`, the pending fold of `lib/instant/pending`) at once. The Mac's
 * answer (the whole snapshot) is kept by the screen (`keep`) and replaces the prediction; a refusal leaves with its
 * dependants (`dropWithDependants`), so the stored state shows again, and the screen says why (`refused`).
 *
 * The run's actions are not held back behind an unanswered one (as the measuring page sent them before, MT4): each
 * names its own step (by its field, DS11), and a phone request the Mac never answers must not stop every later tap.
 */
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { requestIds } from '@/lib/instant/lane';
import { dropWithDependants, fold, type Pending } from '@/lib/instant/pending';
import type { MeasuringSnapshot, RunView } from '@/services/measuring';
import { predictRun, runSubject, type RunAction } from './run';

export type RunLaneTransport = {
  /** Sends one action with its request id; resolves with the Mac's snapshot, rejects with the refusal. */
  send: (action: RunAction, requestId: string) => Promise<MeasuringSnapshot | null | undefined>;
  /** Keeps an answer (the highest `rev` wins, MC-MT11). */
  keep: (snapshot: MeasuringSnapshot) => void;
  /** The Mac refused `action`; the screen shows why (and reads the snapshot again where it may have moved). */
  refused: (action: RunAction, error: unknown) => void;
};

type Entry = Pending<RunAction>;
const predictEntry = (view: RunView, entry: Entry) => predictRun(view, entry.action);

/**
 * An answered action leaves once the kept snapshot is at its answer's `rev` (IA5 (a)); a typed value stays one
 * snapshot longer, while the Mac shows the value in its 0.5 s review on the typed step (MC-MT7), so the card does not
 * step back from the next empty step it already shows. DS11 (MC-MT18): not when the answer already stands elsewhere
 * (the list changed), nor for a step that chooses the set: there the Mac's list is what the prediction waited for.
 */
function stays(entry: Entry, rev: number, run: RunView | null): boolean {
  if (entry.answered_rev === null || rev < entry.answered_rev) return true;
  if (entry.action.kind !== 'type' || rev > entry.answered_rev) return false;
  const { key } = entry.action;
  return run?.phase === 'reviewing' && run.position?.key === key && !run.steps.some(step => step.key === key && step.chooses_set);
}

/** The lanes in use, by subject (`measuring:<run_id>`), so another part of the screen adds to the same lane. */
const lanes = new Map<string, (action: RunAction) => void>();

/** Adds `action` to run `runId`'s lane; `false` when no screen part keeps that lane now. */
export function addToRunLane(runId: number, action: RunAction): boolean {
  const add = lanes.get(runSubject(runId));
  if (!add) return false;
  add(action);
  return true;
}

/** The lane of the kept run `stored` (`null`: no run): what to show, and how to act. */
export function useRunLane(stored: MeasuringSnapshot | null | undefined, transport: RunLaneTransport): { shown: RunView | null; act: (action: RunAction) => void } {
  const run = stored?.run ?? null;
  const runId = run?.run_id ?? null;
  const rev = stored?.rev ?? 0;
  const [pending, setPending] = useState<readonly Entry[]>([]);
  const list = useRef<readonly Entry[]>([]);
  const latest = useRef({ run, rev, transport });
  latest.current = { run, rev, transport };
  const nextId = useMemo(() => requestIds(), []);
  // Orchestrator tidy-up (MTC3 N2): actions are sent one after the other, each when the one before has answered, so a
  // typed value and the row tapped right after it reach the Mac in that order. The prediction shows both at once.
  const sending = useRef<Promise<unknown> | null>(null);

  const set = useCallback((next: readonly Entry[]) => {
    list.current = next;
    setPending(next);
  }, []);
  // A new run starts with an empty lane.
  useEffect(() => { set([]); sending.current = null; }, [runId, set]);
  useEffect(() => { set(list.current.filter(entry => stays(entry, rev, latest.current.run))); }, [rev, set]);

  const act = useCallback((action: RunAction) => {
    if (runId === null) return;
    const request_id = nextId();
    set([...list.current, { request_id, action, sent: true, answered_rev: null }]);
    // Sent at once when nothing is waiting for an answer; otherwise after the one before has answered.
    const send = () => latest.current.transport.send(action, request_id);
    const before = sending.current;
    let answer: Promise<MeasuringSnapshot | null | undefined>;
    if (before) answer = before.then(send);
    else {
      try {
        answer = Promise.resolve(send());
      } catch (error) {
        answer = Promise.reject(error);
      }
    }
    const settled: Promise<unknown> = answer.catch(() => undefined).then(() => {
      if (sending.current === settled) sending.current = null;
    });
    sending.current = settled;
    answer.then(
      snapshot => {
        const answered = snapshot && typeof snapshot.rev === 'number' ? snapshot.rev : 0;
        if (snapshot && answered > 0) latest.current.transport.keep(snapshot);
        const kept = Math.max(latest.current.rev, answered);
        const keptRun = snapshot && answered === kept ? snapshot.run ?? null : latest.current.run;
        set(list.current.map(entry => (entry.request_id === request_id ? { ...entry, answered_rev: answered } : entry)).filter(entry => stays(entry, kept, keptRun)));
      },
      error => {
        latest.current.transport.refused(action, error);
        set(dropWithDependants<RunView, Entry>(latest.current.run, list.current, request_id, {
          shownOf: (view, kept) => (view ? fold(view, kept, predictEntry) : view),
          predict: predictEntry,
        }));
      },
    );
  }, [runId, nextId, set]);

  useEffect(() => {
    if (runId === null) return undefined;
    const subject = runSubject(runId);
    lanes.set(subject, act);
    return () => { if (lanes.get(subject) === act) lanes.delete(subject); };
  }, [runId, act]);

  const shown = run && pending.length > 0 ? fold(run, pending, predictEntry) : run;
  return { shown, act };
}
