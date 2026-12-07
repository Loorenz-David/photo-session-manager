import { useCallback, useEffect, useRef, useState } from 'react';
import { illustrationsList, onIllustrationsChanged, type IllustrationsView } from '@/services/illustrations';

/**
 * ID2 (IS1, IS8): the session's dimension illustrations, reloaded on `illustrations_changed` for this session (another
 * session's event is ignored). Without the research engine (or before the first answer) the list is empty, so no
 * strip is shown.
 */
export function useIllustrations(sessionId: number | undefined): { view: IllustrationsView | null; reload: () => Promise<void> } {
  const [view, setView] = useState<IllustrationsView | null>(null);
  const current = useRef(sessionId);
  current.current = sessionId;

  const reload = useCallback(async () => {
    if (sessionId === undefined) {
      setView(null);
      return;
    }
    try {
      const next = await illustrationsList(sessionId);
      if (current.current === sessionId) setView(next);
    } catch {
      if (current.current === sessionId) setView(null);
    }
  }, [sessionId]);

  useEffect(() => {
    setView(null);
    void reload();
    if (sessionId === undefined) return;
    let stop: (() => void) | undefined;
    let gone = false;
    onIllustrationsChanged(changed => {
      if (changed === sessionId) void reload();
    })
      .then(unlisten => {
        if (gone) unlisten();
        else stop = unlisten;
      })
      .catch(() => undefined);
    return () => {
      gone = true;
      stop?.();
    };
  }, [sessionId, reload]);

  return { view, reload };
}
