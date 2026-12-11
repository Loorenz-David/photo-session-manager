import { useCallback, useMemo, useRef, useState } from 'react';

/** What a tracked save answers when it was not made at all (the page moved to another item type, set or view before
 *  its turn; UD.1): it counts neither as saved nor as failed, and the status stays what the other saves make it. */
export const NOT_MADE = Symbol('not made');

export type SaveState = 'idle' | 'saving' | 'saved' | 'undone' | 'failed';

export type SaveStatusHandle = {
  status: SaveState;
  /** Follows one save: `saving` while any tracked save is pending, then `saved` (or `undone` for an undo's commands)
   *  when the last one answers, `failed` when one of them was refused or failed. `retry` runs the failed save again.
   *  A save that answers `NOT_MADE` is not counted: when nothing else was saved, the status is the one before it. */
  track: (promise: Promise<unknown>, retry?: () => Promise<unknown>, outcome?: 'saved' | 'undone') => void;
  /** Runs the failed save's `retry` (null unless the status is `failed` and that save gave one). */
  retry: (() => void) | null;
};

type Batch = { pending: number; failed: boolean; retry: (() => Promise<unknown>) | null; outcome: 'saved' | 'undone'; made: number; before: SaveState };

/** UD.1 (MC-VA6, VA-D3): the save status of an always-saved page. The page keeps the edited value on screen when a
 *  save fails; this hook only says so and offers the retry. Saves that overlap are one batch: the status settles when
 *  the last of them answers, and a new save after that starts a new batch. */
export function useSaveStatus(): SaveStatusHandle {
  const [status, setStatus] = useState<SaveState>('idle');
  const [failedRetry, setFailedRetry] = useState<(() => Promise<unknown>) | null>(null);
  const batch = useRef<Batch>({ pending: 0, failed: false, retry: null, outcome: 'saved', made: 0, before: 'idle' });
  const shown = useRef(status);
  shown.current = status;

  const track = useCallback<SaveStatusHandle['track']>((promise, retry, outcome = 'saved') => {
    const current = batch.current;
    if (current.pending === 0) { current.failed = false; current.retry = null; current.made = 0; current.before = shown.current; }
    current.pending += 1;
    setStatus('saving');
    const settle = (result: 'made' | 'not_made' | 'failed') => {
      current.pending -= 1;
      if (result === 'made') { current.outcome = outcome; current.made += 1; }
      else if (result === 'failed') { current.failed = true; current.retry = retry ?? null; }
      if (current.pending > 0) return;
      const again = current.failed ? current.retry : null;
      setFailedRetry(() => again);
      setStatus(current.failed ? 'failed' : current.made > 0 ? current.outcome : current.before);
    };
    promise.then(answer => settle(answer === NOT_MADE ? 'not_made' : 'made'), () => settle('failed'));
  }, []);

  const retry = useMemo(() => {
    if (status !== 'failed' || !failedRetry) return null;
    return () => {
      let again: Promise<unknown>;
      try { again = Promise.resolve(failedRetry()); } catch (error) { again = Promise.reject(error); }
      track(again, failedRetry);
    };
  }, [status, failedRetry, track]);

  return useMemo(() => ({ status, track, retry }), [status, track, retry]);
}
