/**
 * IA2, IA5 (`master_plan_corrections.md` §5 IA2, IA5; PL1, PL5): the pending fold, for any subject. Moved from the
 * phone's state (`withPending`'s fold, `dropWithDependants`), generic over the stored view and the action.
 *
 * - `shown = fold(stored, pending, predict)`: each pending action predicted on the result of the ones before it, an
 *   action the prediction refuses skipped (IA2).
 * - (a) answered by revision: an action leaves once every stored part it folds over is at `rev ≥ answered_rev`
 *   (`settled`).
 * - (b) refused: it leaves with every later action the prediction now refuses on what remains (`dropWithDependants`).
 */

/** IA2: an action made and not yet in the stored view: its request id, whether it was sent, its answer's revision. */
export type Pending<A> = {
  request_id: string;
  action: A;
  sent: boolean;
  answered_rev: number | null;
};

/** A prediction: the view the subject's owner will answer, or the code it would refuse with. */
export type Predicted<V> = { view: V } | { refused: string };

/** IA2: the pending actions folded over `stored` in the order made; one the prediction refuses is skipped. */
export function fold<V, E>(stored: V, pending: readonly E[], predict: (view: V, entry: E) => Predicted<V>): V {
  return pending.reduce((view, entry) => {
    const result = predict(view, entry);
    return 'view' in result ? result.view : view;
  }, stored);
}

/**
 * IA5 (b), PL5 (b): `pending` without `request_id`, and without every later action the prediction now refuses on what
 * remains. `shownOf` folds the kept actions over `stored` (the phone's capture folds its own way); `stacked` (the
 * Mac's) also drops a later action made on what the refused one changed (its photo put back where it was, 06).
 */
export function dropWithDependants<V, E extends { request_id: string }>(
  stored: V | null | undefined,
  pending: readonly E[],
  request_id: string,
  rules: {
    shownOf: (stored: V | null | undefined, kept: readonly E[]) => V | null | undefined;
    predict: (view: V, entry: E) => Predicted<V>;
    stacked?: (refused: E, later: E) => boolean;
  },
): E[] {
  const at = pending.findIndex(entry => entry.request_id === request_id);
  if (at < 0) return [...pending];
  const refused = pending[at];
  const kept = pending.slice(0, at);
  let shown = rules.shownOf(stored, kept);
  for (const entry of pending.slice(at + 1)) {
    if (rules.stacked?.(refused, entry)) continue;
    const result = shown ? rules.predict(shown, entry) : { refused: 'session_changed' };
    if ('refused' in result) continue;
    kept.push(entry);
    shown = result.view;
  }
  return kept;
}

/** IA5 (a): the actions still shown once the stored parts are at `rev` (an answered one leaves at `rev ≥ answered_rev`). */
export function settled<E extends { answered_rev: number | null }>(pending: readonly E[], rev: number): E[] {
  return pending.filter(entry => entry.answered_rev === null || rev < entry.answered_rev);
}
