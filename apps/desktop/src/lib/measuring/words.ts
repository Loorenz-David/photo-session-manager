/**
 * MT2 (book 10I §The design, MC-MT5, MC-MT7, MC-MT8; `master_plan_tape.md` §4.9): the measuring screens' words, one
 * home for the Mac popup and (MT4) the phone page. The tape's status text itself comes from the backend (`TapeState.text`)
 * so both screens show one wording; this file only adds what a screen adds to it.
 */
import type { TapeState } from '@/services/measuring';

/** The menu's status line: the backend's text, plus " · also open on the phone" when connected and a phone views the run. */
export function statusLine(tape: Pick<TapeState, 'status' | 'text'> | null | undefined, views: { phones: readonly number[] } | null | undefined): string {
  if (!tape) return '';
  const phones = views?.phones.length ?? 0;
  return tape.status === 'connected' && phones > 0 ? `${tape.text} · also open on the phone` : tape.text;
}

/** The note beside Done (Mac): how many available steps are still empty; nothing when none is. */
export function doneNote(n: number): string {
  return n > 0 ? `${n} not measured` : '';
}

/** MT4: the note under the phone's Done (`master_plan_tape.md` §4.9): Done goes on to the session's photos. */
export function phoneDoneNote(n: number): string {
  return n > 0 ? `${n} not measured · next: session photos` : 'Next: session photos';
}

/** An item type with no guide (the tape button's tooltip, the empty Dimensions page). */
export function noGuide(itemType: string): string {
  const type = itemType.trim();
  return type === '' ? 'No dimensions set for this item' : `No dimensions set for ${type}`;
}

/** The Properties page's sub line. */
export function propertiesSub(itemType: string): string {
  const type = itemType.trim().toLowerCase();
  return `These choose how this ${type === '' ? 'item' : type} is shot and measured.`;
}

/** The Dimensions header's count. */
export function measuredLine(measured: number, total: number): string {
  return `${measured} of ${total} measured`;
}

/** The count question (MC-MT8), the label lower-cased as the design's "How many extensions?". */
export function countQuestion(label: string): string {
  return `How many ${label.toLowerCase()}?`;
}

/** The − / + buttons of a whole-number field. */
export function oneFewer(label: string): string {
  return `One fewer ${label.toLowerCase()}`;
}
export function oneMore(label: string): string {
  return `One more ${label.toLowerCase()}`;
}

/** The typed value's refusal (`invalid_number`), shown in the notice slot. */
export const INVALID_NUMBER = 'Type a number of 0 or more';

/** DS11 (10I MC-MT17): an action named a dimension that is no longer in the list (`step_gone`). */
export const STEP_GONE = 'The list changed — choose the row again';

/** DS13 (10I rule 17, MC-MT15): the popup's last button by the run's origin. */
export const OPEN_SESSION = 'Open session';
export const DONE = 'Done';
export function lastButton(origin: 'new_session' | 'tool'): string {
  return origin === 'new_session' ? OPEN_SESSION : DONE;
}

/** DS13 (10I rule 21, MC-MT19): what Open session still waits for (the labels as the Mac gives them). */
export function stillNeeded(names: readonly string[]): string {
  return `Still needed: ${names.join(', ')}`;
}

/** DS13 (MC-MT19): a step whose value is required (by the sets, the drawing's size or the guide). */
export const REQUIRED = 'Required';

/** DS13 (10I rule 21, MC-MT20): the session header's way back into the sequence. */
export const DIMENSIONS_TO_TAKE = 'Dimensions to take';

/** The tape button. */
export const MEASURE = 'Measure';
export const MEASURE_ARIA = 'Measure with the tape';

/**
 * A stored display value with its unit: a plain number gets " cm"; a Dimension field whose stored unit is not cm comes
 * from the backend with its unit already ("47 in", `master_plan_tape.md` §6) and is shown as it is.
 */
export function withUnit(value: string): { number: string; unit: string } {
  return /^-?\d+(\.\d+)?$/.test(value) ? { number: value, unit: ' cm' } : { number: value, unit: '' };
}

/** MTC2 (10I §Corrections 4): a row whose step is not measured (Mac and phone). */
export const NOT_MEASURED = 'Not measured';
/** MTC2 (10I §Corrections 8): Start over in the measuring screen's ⋯ menu, its confirm question and buttons. */
export const START_OVER_ENTRY = 'Start over…';
export const START_OVER_QUESTION = 'Clear all dimensions and start from the first? You can undo it.';
export const START_OVER = 'Start over';
export const CANCEL = 'Cancel';

/**
 * Orchestrator tidy-up after MTC3 (MTC2 N2): the "Not measured" mark shows only on rows the photographer has passed
 * (before the current step, or before the current entry of the current list step) and on every empty row at Done; rows
 * still ahead stay plain, so a fresh run is not a column of "Not measured". `step`: the row's place in the list shown.
 */
export function passedRow(
  step: number, entry: number | null,
  current: { step: number; entry: number | null } | null, atDone: boolean,
): boolean {
  if (atDone) return true;
  if (!current) return false;
  if (step !== current.step) return step < current.step;
  return entry !== null && current.entry !== null && entry < current.entry;
}
