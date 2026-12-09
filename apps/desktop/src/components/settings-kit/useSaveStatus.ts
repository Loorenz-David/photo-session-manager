import { useCallback, useMemo, useRef, useState } from 'react';

export type SaveState = 'idle' | 'saving' | 'saved' | 'undone' | 'failed';

export type SaveStatusHandle = {
  status: SaveState;
  /** Follows one save: `saving` while any tracked save is pending, then `saved` (or `undone` for an undo's commands)
   *  when the last one answers, `failed` when one of them was refused or failed. `retry` runs the failed save again. */
  track: (promise: Promise<unknown>, retry?: () => Promise<unknown>, outcome?: 'saved' | 'undone') => void;
  /** Runs the failed save's `retry` (null unless the status is `failed` and that save gave one). */
  retry: (() => void) | null;
};

type Batch = { pending: number; failed: boolean; retry: (() => Promise<unknown>) | null; outcome: 'saved' | 'undone' };

/** UD.1 (MC-VA6, VA-D3): the save status of an always-saved page. The page keeps the edited value on screen when a
 *  save fails; this hook only says so and offers the retry. Saves that overlap are one batch: the status settles when
 *  the last of them answers, and a new save after that starts a new batch. */
export function useSaveStatus(): SaveStatusHandle {
  const [status, setStatus] = useState<SaveState>('idle');
  const [failedRetry, setFailedRetry] = useState<(() => Promise<unknown>) | null>(null);
  const batch = useRef<Batch>({ pending: 0, failed: false, retry: null, outcome: 'saved' });

  const track = useCallback<SaveStatusHandle['track']>((promise, retry, outcome = 'saved') => {
    const current = batch.current;
    if (current.pending === 0) { current.failed = false; current.retry = null; }
    current.pending += 1;
    setStatus('saving');
    const settle = (ok: boolean) => {
      current.pending -= 1;
      if (ok) current.outcome = outcome;
      else { current.failed = true; current.retry = retry ?? null; }
      if (current.pending > 0) return;
      const again = current.failed ? current.retry : null;
      setFailedRetry(() => again);
      setStatus(current.failed ? 'failed' : current.outcome);
    };
    promise.then(() => settle(true), () => settle(false));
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
