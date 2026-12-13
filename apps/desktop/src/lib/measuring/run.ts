/**
 * MTC3 (book 10I §Corrections after the hardware check 7; MC-MT7, MC-MT8; guide 05_working "How to make an action
 * instant"): the measuring run's own rules, written once for both screens, so a tap shows its result at once. The run's
 * actions go through one lane per run (`measuring:<run_id>`); each is predicted on the kept snapshot by `predictRun`
 * and the Mac's answer (the snapshot) replaces the prediction. Pure functions, mirrors of
 * `crates/core/src/mechanisms/measuring.rs` (`typed_number`, `has_value`, `next_empty`, `first_empty`) and of the
 * service's `choose`, `type_value`, `answer_count`, `back_to_properties` and `start_over`.
 */
import type { Predicted } from '@/lib/instant/pending';
import type { RunView } from '@/services/measuring';

type Step = RunView['steps'][number];
type Entry = NonNullable<Step['entries']>[number];
/** A place in the run: a step, and for a list step its entry (1-based). */
export type Position = { step: number; entry: number | null };

/** One action of the run, as the lane carries it. */
export type RunAction =
  | { kind: 'choose'; step: number; entry: number | null }
  | { kind: 'type'; step: number; entry: number | null; text: string }
  | { kind: 'count'; step: number; count: number }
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

/** The place to stand on a step entered as an empty one: a list step's first missing entry. */
function entering(steps: readonly Step[], index: number): Position {
  const step = steps[index];
  return { step: index, entry: step.kind === 'decimal_list' ? firstMissing(step) : null };
}

/**
 * MC-MT7 next empty after `position` (forward only, no wrap): first the later missing entries of its own list step,
 * then the first later available step without a value. `null`: none (Done).
 */
export function nextEmpty(steps: readonly Step[], position: Position): Position | null {
  const own = steps[position.step];
  if (own && own.available && own.kind === 'decimal_list' && own.count != null) {
    const after = position.entry ?? 0;
    const entry = (own.entries ?? []).find(e => e.index > after && e.index <= own.count! && e.value == null);
    if (entry) return { step: position.step, entry: entry.index };
  }
  for (let index = position.step + 1; index < steps.length; index += 1) {
    if (steps[index].available && !hasValue(steps[index])) return entering(steps, index);
  }
  return null;
}

/** MC-MT7: on entering Dimensions, the first available step without a value from the top (`null`: Done). */
export function firstEmpty(steps: readonly Step[]): Position | null {
  const index = steps.findIndex(step => step.available && !hasValue(step));
  return index < 0 ? null : entering(steps, index);
}

/** The list step's entries for `count` targets and the stored values `values` (MC-MT8: contiguous, extras beyond). */
function entriesFor(count: number | null, values: readonly (string | null | undefined)[]): Entry[] {
  const stored = values.filter((value): value is string => value != null);
  const shown = Math.max(count ?? 0, stored.length);
  return Array.from({ length: shown }, (_, at) => ({ index: at + 1, value: stored[at] ?? null, beyond_count: count !== null && at + 1 > count }));
}

/** The run with its steps replaced: `measured` and the empty count follow (as each snapshot is built). */
function withSteps(run: RunView, steps: Step[]): RunView {
  const measured = steps.map(step => ({ ...step, measured: hasValue(step) }));
  return { ...run, steps: measured, empty_count: measured.filter(step => step.available && !hasValue(step)).length };
}

/** The service's `enter`: stand on `position` (Done when none); a list step of unknown count asks for it. */
function enter(run: RunView, position: Position | null): RunView {
  if (position === null) return { ...run, phase: 'at_done', position: null };
  const step = run.steps[position.step];
  const asking = step.kind === 'decimal_list' && step.count == null;
  return { ...run, phase: asking ? 'asking_count' : 'ready', position: { step: position.step, entry: position.entry } };
}

/** The service's `choose`: where choosing `step` (`entry`) stands, or why it is refused. */
function chosen(run: RunView, step: number, entry: number | null): Predicted<RunView> {
  if (run.page !== 'dimensions') return { refused: 'invalid_value' };
  const target = run.steps[step];
  if (!target || !target.available) return { refused: 'invalid_value' };
  if (target.kind !== 'decimal_list') return { view: enter(run, { step, entry: null }) };
  const requested = entry === null ? null : Math.max(1, entry);
  if (target.count == null) return { view: enter(run, { step, entry: requested }) };
  // No gaps (MC-MT8): an entry past the first missing one chooses the first missing one.
  const missing = firstMissing(target);
  const wanted = requested ?? missing ?? 1;
  return { view: enter(run, { step, entry: missing === null ? wanted : Math.min(wanted, missing) }) };
}

/** `value` written to `position` (a single step's value, or a list entry replaced or appended). */
function written(run: RunView, position: Position, value: string): RunView {
  const steps = run.steps.map(step => {
    if (step.index !== run.steps[position.step].index) return step;
    if (step.kind !== 'decimal_list') return { ...step, value };
    const values = (step.entries ?? []).filter(entry => !entry.beyond_count || entry.value != null).map(entry => entry.value);
    const at = (position.entry ?? 1) - 1;
    const stored = values.filter(v => v != null);
    if (at > stored.length) return step;
    const next = [...stored];
    next[at] = value;
    return { ...step, entries: entriesFor(step.count ?? null, next) };
  });
  return withSteps(run, steps);
}

/**
 * The run as the Mac will answer `action` on `run` (D31: shown at the tap, replaced by the answer), or the code it would
 * refuse with. A typed value shows in its row and the run moves on by MC-MT7's next empty; a count answer opens the
 * first missing entry; Start over empties every dimension and stands on the first step. `continue` and `done` are
 * left to the answer (Continue reads the guide again; Done closes the run).
 */
export function predictRun(run: RunView, action: RunAction): Predicted<RunView> {
  switch (action.kind) {
    case 'choose':
      return chosen(run, action.step, action.entry);
    case 'type': {
      const value = typedNumber(action.text);
      if (value === null) return { refused: 'invalid_number' };
      const at = chosen(run, action.step, action.entry);
      if ('refused' in at) return at;
      const position = at.view.position;
      if (!position || at.view.phase === 'asking_count') return { refused: 'count_needed' };
      const after = written(at.view, { step: position.step, entry: position.entry ?? null }, value);
      return { view: enter(after, nextEmpty(after.steps, { step: position.step, entry: position.entry ?? null })) };
    }
    case 'count': {
      const { step, count } = action;
      if (!Number.isInteger(count) || count < 0 || count > MAX_COUNT) return { refused: 'invalid_number' };
      if (run.phase !== 'asking_count' || run.position?.step !== step) return { refused: 'invalid_value' };
      const target = run.steps[step];
      const values = (target.entries ?? []).map(entry => entry.value);
      const counted = withSteps(run, run.steps.map((s, at) => (at === step ? { ...s, count, entries: entriesFor(count, values) } : s)));
      const own = counted.steps[step];
      if (count === 0 || hasValue(own)) return { view: enter(counted, nextEmpty(counted.steps, { step, entry: null })) };
      return { view: { ...counted, phase: 'ready', position: { step, entry: firstMissing(own) ?? 1 } } };
    }
    case 'back':
      return { view: { ...run, page: 'properties', position: null } };
    case 'start_over': {
      if (run.page !== 'dimensions') return { refused: 'invalid_value' };
      const any = run.steps.some(step => step.available && (step.value != null || (step.entries ?? []).some(entry => entry.value != null)));
      if (!any) return { refused: 'invalid_value' };
      // Every dimension cleared (lists to no entries); the run's own count answers forgotten, a count field kept.
      const cleared = withSteps(run, run.steps.map(step => {
        if (!step.available) return step;
        if (step.kind !== 'decimal_list') return { ...step, value: null };
        const count = step.count_key ? step.count ?? null : null;
        return { ...step, count, entries: entriesFor(count, []) };
      }));
      return { view: enter({ ...cleared, last_write: null, notice: null }, firstEmpty(cleared.steps)) };
    }
    case 'continue':
    case 'done':
      return { view: run };
  }
}
