/**
 * MTC3 (book 10I §Corrections after the hardware check 7; MC-MT7, MC-MT8; guide 05_working "How to make an action
 * instant"): the measuring run's own rules, written once for both screens, so a tap shows its result at once. The run's
 * actions go through one lane per run (`measuring:<run_id>`); each is predicted on the kept snapshot by `predictRun`
 * and the Mac's answer (the snapshot) replaces the prediction. Pure functions, mirrors of
 * `crates/core/src/mechanisms/measuring.rs` (`typed_number`, `has_value`, `next_empty`, `first_empty`) and of the
 * service's `choose`, `type_value`, `answer_count`, `back_to_properties` and `start_over`.
 * DS11 (MC-MT17, MC-MT18): a step is its attribute key. The list itself comes only from the Mac: a value on a step that
 * chooses the set (`chooses_set`) is shown on that step and the run waits there for the answer.
 */
import type { Predicted } from '@/lib/instant/pending';
import type { RunView } from '@/services/measuring';

type Step = RunView['steps'][number];
type Entry = NonNullable<Step['entries']>[number];
/** A place in the run: a step's attribute key, and for a list step its entry (1-based). */
export type Position = { key: string; entry: number | null };
type Origin = RunView['origin'];

/** One action of the run, as the lane carries it. */
export type RunAction =
  | { kind: 'choose'; key: string; entry: number | null }
  | { kind: 'type'; key: string; entry: number | null; text: string }
  | { kind: 'count'; key: string; count: number }
  | { kind: 'continue' }
  | { kind: 'back' }
  | { kind: 'done' }
  | { kind: 'start_over' };

/** The run's lane subject (one lane per run, the same on the Mac and the phone). */
export function runSubject(runId: number): string {
  return `measuring:${runId}`;
}

/** MC-MT8: a count answer is a whole number 0…99. */
export const MAX_COUNT = 99;

/**
 * MC-MT7 typed values (`typed_number`): a number ≥ 0 with a comma or a dot as its decimal sign, in its canonical form
 * (`"045,50"` → `"45.5"`); anything else is `null` (refused `invalid_number`).
 */
export function typedNumber(text: string): string | null {
  const normalised = text.trim().replace(',', '.');
  const match = /^(\d+)(?:\.(\d+))?$/.exec(normalised);
  if (!match) return null;
  const int = match[1].replace(/^0+/, '') || '0';
  const frac = (match[2] ?? '').replace(/0+$/, '');
  return frac ? `${int}.${frac}` : int;
}

/** MC-MT7 "has a value": a single step with a value; a list step whose known count is filled. */
export function hasValue(step: Step): boolean {
  if (!step.available) return false;
  if (step.kind === 'decimal_list') {
    if (step.count == null) return false;
    return (step.entries ?? []).filter(entry => !entry.beyond_count && entry.value != null).length >= step.count;
  }
  return step.value != null;
}

/** The first missing entry of a list step (none for a single step or a full list). */
function firstMissing(step: Step): number | null {
  return (step.entries ?? []).find(entry => !entry.beyond_count && entry.value == null)?.index ?? null;
}

/** Where to stand on `step` when it is empty (a list step: its first missing entry); `null` when it is not. */
function emptyTarget(step: Step): Position | null {
  if (!step.available || hasValue(step)) return null;
  return { key: step.key, entry: step.kind === 'decimal_list' ? firstMissing(step) : null };
}

/** The first of `steps` that is empty. */
export function firstEmpty(steps: readonly Step[]): Position | null {
  for (const step of steps) {
    const target = emptyTarget(step);
    if (target) return target;
  }
  return null;
}

/**
 * MC-MT18 (`return_target`): where to stand on a step the run returns to at the end — one that joined late and is empty,
 * or, for New session, one that blocks Open session (it may hold a size of 0).
 */
function returnTarget(step: Step, origin: Origin): Position | null {
  const blocks = step.blocks && origin === 'new_session';
  if (!step.late && !blocks) return null;
  return emptyTarget(step) ?? (blocks ? { key: step.key, entry: step.kind === 'decimal_list' ? 1 : null } : null);
}

/**
 * MC-MT7 and MC-MT18 next empty after `position`: the later missing entries of its own list step, then the first later
 * empty step (no wrap), then the first step the run returns to (joined late, or blocking Open session), never the one
 * just left. From a step reached that way: its own list, then only the other ones. `null`: none (Done).
 */
export function nextEmpty(steps: readonly Step[], position: Position, origin: Origin = 'tool'): Position | null {
  const at = steps.findIndex(step => step.key === position.key);
  if (at < 0) return null;
  const own = steps[at];
  if (own.available && own.kind === 'decimal_list' && own.count != null) {
    const after = position.entry ?? 0;
    const entry = (own.entries ?? []).find(e => e.index > after && e.index <= own.count! && e.value == null);
    if (entry) return { key: own.key, entry: entry.index };
  }
  const forward = own.late ? null : firstEmpty(steps.slice(at + 1));
  if (forward) return forward;
  for (const step of steps) {
    const target = step === own ? null : returnTarget(step, origin);
    if (target) return target;
  }
  return null;
}

/** The list step's entries for `count` targets and the stored values `values` (MC-MT8: contiguous, extras beyond). */
function entriesFor(count: number | null, values: readonly (string | null | undefined)[]): Entry[] {
  const stored = values.filter((value): value is string => value != null);
  const shown = Math.max(count ?? 0, stored.length);
  return Array.from({ length: shown }, (_, at) => ({ index: at + 1, value: stored[at] ?? null, beyond_count: count !== null && at + 1 > count }));
}

/** The run with its steps replaced: `measured`, the empty count and what blocks follow (as each snapshot is built). */
function withSteps(run: RunView, steps: Step[]): RunView {
  const measured = steps.map(step => ({ ...step, measured: hasValue(step) }));
  return {
    ...run, steps: measured, empty_count: measured.filter(step => step.available && !hasValue(step)).length,
    blocking: measured.filter(step => step.blocks).map(step => step.label),
  };
}

/** The run without the late marks of the steps `keys` (MC-MT18: chosen by hand, left by hand or entered going forward). */
function notLate(run: RunView, ...keys: (string | undefined)[]): RunView {
  if (!run.steps.some(step => step.late && keys.includes(step.key))) return run;
  return { ...run, steps: run.steps.map(step => (step.late && keys.includes(step.key) ? { ...step, late: false } : step)) };
}

/** The service's `enter`: stand on `position` (Done when none); a list step of unknown count asks for it. */
function enter(run: RunView, position: Position | null): RunView {
  if (position === null) return { ...run, phase: 'at_done', position: null };
  const step = run.steps.find(s => s.key === position.key);
  const asking = step?.kind === 'decimal_list' && step.count == null;
  return { ...run, phase: asking ? 'asking_count' : 'ready', position: { key: position.key, entry: position.entry } };
}

/** On from `from` by the next empty rule; a step entered going forward is no longer late, one returned to is. */
function goOn(run: RunView, from: Position): RunView {
  const next = nextEmpty(run.steps, from, run.origin);
  if (next === null || next.key === from.key) return enter(run, next);
  const place = (key: string) => run.steps.findIndex(step => step.key === key);
  const forward = !run.steps[place(from.key)]?.late && place(next.key) > place(from.key);
  if (forward) return enter(notLate(run, next.key), next);
  return enter({ ...run, steps: run.steps.map(step => (step.key === next.key ? { ...step, late: true } : step)) }, next);
}

/** The service's `choose`: where choosing the step `key` (`entry`) stands, or why it is refused. */
function chosen(run: RunView, key: string, entry: number | null, byHand = true): Predicted<RunView> {
  if (run.page !== 'dimensions') return { refused: 'invalid_value' };
  const target = run.steps.find(step => step.key === key);
  if (!target) return { refused: 'step_gone' };
  if (!target.available) return { refused: 'invalid_value' };
  const at = byHand ? notLate(run, run.position?.key, key) : run;
  if (target.kind !== 'decimal_list') return { view: enter(at, { key, entry: null }) };
  const requested = entry === null ? null : Math.max(1, entry);
  if (target.count == null) return { view: enter(at, { key, entry: requested }) };
  // No gaps (MC-MT8): an entry past the first missing one chooses the first missing one.
  const missing = firstMissing(target);
  const wanted = requested ?? missing ?? 1;
  return { view: enter(at, { key, entry: missing === null ? wanted : Math.min(wanted, missing) }) };
}

/** Whether `step` holds a value to clear (a list counts with one entry). */
function holdsValue(step: Step): boolean {
  return step.available && (step.value != null || (step.entries ?? []).some(entry => entry.value != null));
}

/**
 * `value` written to `position` (a single step's value, or a list entry replaced or appended). Above 0 it no longer
 * blocks Open session; whether a 0 does is the Mac's to say (MC-MT19), so it stays as it was.
 */
function written(run: RunView, position: Position, value: string): RunView {
  const steps = run.steps.map(step => {
    if (step.key !== position.key) return step;
    const blocks = step.blocks && !(Number(value) > 0);
    if (step.kind !== 'decimal_list') return { ...step, value, blocks };
    const values = (step.entries ?? []).filter(entry => !entry.beyond_count || entry.value != null).map(entry => entry.value);
    const at = (position.entry ?? 1) - 1;
    const stored = values.filter(v => v != null);
    if (at > stored.length) return step;
    const next = [...stored];
    next[at] = value;
    return { ...step, blocks, entries: entriesFor(step.count ?? null, next) };
  });
  return withSteps(run, steps);
}

/**
 * The run as the Mac will answer `action` on `run` (D31: shown at the tap, replaced by the answer), or the code it would
 * refuse with. A typed value shows in its row and the run moves on by MC-MT7's next empty; a count answer opens the
 * first missing entry; Start over empties every dimension and stands on the first step. Where the value may change the
 * list (`chooses_set`, MC-MT18) the value shows and the run stays where it is: the list is the Mac's to say. `continue`
 * and `done` are left to the answer (Continue reads the guide again; Done closes the run).
 */
export function predictRun(run: RunView, action: RunAction): Predicted<RunView> {
  switch (action.kind) {
    case 'choose':
      return chosen(run, action.key, action.entry);
    case 'type': {
      const value = typedNumber(action.text);
      if (value === null) return { refused: 'invalid_number' };
      const at = chosen(run, action.key, action.entry, run.position?.key !== action.key);
      if ('refused' in at) return at;
      if (!at.view.position || at.view.phase === 'asking_count') return { refused: 'count_needed' };
      const position = { key: at.view.position.key, entry: at.view.position.entry ?? null };
      const after = written(at.view, position, value);
      if (after.steps.some(step => step.key === action.key && step.chooses_set)) return { view: { ...after, phase: 'reviewing' } };
      return { view: goOn(after, position) };
    }
    case 'count': {
      const { key, count } = action;
      if (!Number.isInteger(count) || count < 0 || count > MAX_COUNT) return { refused: 'invalid_number' };
      if (run.page !== 'dimensions') return { refused: 'invalid_value' };
      const target = run.steps.find(step => step.key === key);
      if (!target) return { refused: 'step_gone' };
      if (run.phase !== 'asking_count' || run.position?.key !== key) return { refused: 'invalid_value' };
      const values = (target.entries ?? []).map(entry => entry.value);
      const counted = withSteps(run, run.steps.map(step => (step === target
        // A count of 0 in its own field fills the list (MC-MT19).
        ? { ...step, count, entries: entriesFor(count, values), blocks: step.blocks && !(count === 0 && step.count_key != null) }
        : step)));
      const own = counted.steps.find(step => step.key === key)!;
      // The question stays, with the number answered, until the Mac says which list follows.
      if (own.chooses_set) return { view: counted };
      if (count === 0 || hasValue(own)) return { view: goOn(counted, { key, entry: null }) };
      return { view: { ...counted, phase: 'ready', position: { key, entry: firstMissing(own) ?? 1 } } };
    }
    case 'back':
      return { view: { ...run, page: 'properties', position: null } };
    case 'start_over': {
      if (run.page !== 'dimensions') return { refused: 'invalid_value' };
      if (!run.steps.some(holdsValue)) return { refused: 'invalid_value' };
      // Every dimension cleared (lists to no entries); the run's own count answers forgotten, a count field kept.
      const cleared = withSteps(run, run.steps.map(step => {
        if (!step.available) return { ...step, late: false };
        if (step.kind !== 'decimal_list') return { ...step, late: false, value: null };
        const count = step.count_key ? step.count ?? null : null;
        return { ...step, late: false, count, entries: entriesFor(count, []) };
      }));
      const after = { ...cleared, last_write: null, notice: null };
      if (run.steps.some(step => step.chooses_set && holdsValue(step))) return { view: after };
      return { view: enter(after, firstEmpty(after.steps)) };
    }
    case 'continue':
    case 'done':
      return { view: run };
  }
}
