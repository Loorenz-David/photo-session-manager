import { useCallback, useRef, useState } from 'react';
import { toast } from 'sonner';

const message = (error: unknown) => error instanceof Error ? error.message : String(error);

/** Keeps the lock in a ref so two clicks in one render cannot both start an action. */
export function useAction<T, A extends unknown[]>(fn: (...args: A) => Promise<T>, onError: (error: unknown) => void = error => toast.error(message(error))) {
  const locked = useRef(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const run = useCallback(async (...args: A): Promise<T | undefined> => {
    if (locked.current) return undefined;
    locked.current = true;
    setBusy(true);
    setError(null);
    try {
      return await fn(...args);
    } catch (failure) {
      setError(failure);
      onError(failure);
      return undefined;
    } finally {
      locked.current = false;
      setBusy(false);
    }
  }, [fn, onError]);
  return { run, busy, error };
}
