import { useEffect, useRef, useState } from 'react';

/** One more character every this many ms (book 10I §The design: "about 60 ms a digit, never slowed"). */
export const CHAR_MS = 60;

type LastWrite = { value: string; rev: number } | null | undefined;

/** The typed-in value of a `last_write`: the characters shown so far, and whether more are coming. */
export type Typed = { rev: number; text: string; typing: boolean };

/**
 * MC-MT11 `last_write`: the value types itself in, one more character every `CHAR_MS`, starting once per `rev` (a later
 * snapshot carrying the same `rev` never restarts it). Returns null before the first write is seen. Shared by the card
 * and the drawing's line, so both type in step.
 */
export function useTyping(lastWrite: LastWrite): Typed | null {
  const rev = lastWrite?.rev ?? null;
  const value = useRef('');
  value.current = lastWrite?.value ?? '';
  const started = useRef<number | null>(null);
  const [state, setState] = useState<{ rev: number; text: string; n: number } | null>(null);
  useEffect(() => {
    if (rev === null || (started.current !== null && rev <= started.current)) return;
    const before = started.current;
    started.current = rev;
    const text = value.current;
    let n = 0;
    setState({ rev, text, n });
    const timer = setInterval(() => {
      n = Math.min(n + 1, text.length);
      setState({ rev, text, n });
      if (n >= text.length) clearInterval(timer);
    }, CHAR_MS);
    return () => {
      clearInterval(timer);
      // Stopped before the end (React's development double run): the next run of this rev types it again.
      if (n < text.length && started.current === rev) started.current = before;
    };
  }, [rev]);
  if (!state || state.rev !== rev) return null;
  return { rev: state.rev, text: state.text.slice(0, state.n), typing: state.n < state.text.length };
}
