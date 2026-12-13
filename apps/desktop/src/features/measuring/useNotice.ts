import { useCallback, useEffect, useRef, useState } from 'react';

/** How long a notice shows where the value would appear (book 10I MC-MT7, the design's 1.6 s). */
export const NOTICE_MS = 1_600;

type Notice = { id: number; text: string } | null | undefined;

/**
 * MC-MT11 `notice`: each notice id is shown once, for `NOTICE_MS`, then gone; a later snapshot carrying the same id
 * shows nothing again. `flash(text)` shows a screen's own notice (a refused typed value) the same way.
 */
export function useNotice(notice: Notice): { text: string | null; flash: (text: string) => void } {
  const [text, setText] = useState<string | null>(null);
  const shown = useRef<number | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const flash = useCallback((next: string) => {
    if (timer.current) clearTimeout(timer.current);
    setText(next);
    timer.current = setTimeout(() => {
      timer.current = null;
      setText(null);
    }, NOTICE_MS);
  }, []);
  const id = notice?.id ?? null;
  const noticeText = notice?.text ?? '';
  useEffect(() => {
    if (id === null || (shown.current !== null && id <= shown.current)) return;
    shown.current = id;
    flash(noticeText);
  }, [id, noticeText, flash]);
  useEffect(() => () => { if (timer.current) clearTimeout(timer.current); }, []);
  return { text, flash };
}
