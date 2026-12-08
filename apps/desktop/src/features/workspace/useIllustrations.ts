import { useCallback, useEffect, useState } from 'react';
import { onIllustrationsChanged, type IllustrationsView } from '@/services/illustrations';
import { illustrationsFor, onIllustrations, refreshIllustrations, requestIllustrations } from './illustrationsCache';

/**
 * ID2 (IS1, IS8): the session's dimension illustrations, reloaded on `illustrations_changed` for this session (another
 * session's event is ignored). Without the research engine (or before the first answer) the list is empty, so no
 * strip is shown. IC4 (DS1–DS2): the list is asked when the session opens and read from `illustrationsCache`; a
 * session seen before shows its last answer at once, a session never seen shows no other session's cards.
 */
export function useIllustrations(sessionId: number | undefined): { view: IllustrationsView | null; reload: () => Promise<void> } {
  const [answer, setAnswer] = useState<{ sessionId: number | undefined; view: IllustrationsView | null } | null>(null);

  const reload = useCallback(async () => {
    if (sessionId !== undefined) await refreshIllustrations(sessionId);
  }, [sessionId]);

  useEffect(() => {
    if (sessionId === undefined) return;
    const stopAnswers = onIllustrations(sessionId, view => setAnswer({ sessionId, view }));
    void requestIllustrations(sessionId);
    let stop: (() => void) | undefined;
    let gone = false;
    onIllustrationsChanged(changed => {
      if (changed === sessionId) void refreshIllustrations(sessionId);
    })
      .then(unlisten => {
        if (gone) unlisten();
        else stop = unlisten;
      })
      .catch(() => undefined);
    return () => {
      gone = true;
      stopAnswers();
      stop?.();
    };
  }, [sessionId]);

  const view = sessionId === undefined
    ? null
    : answer?.sessionId === sessionId ? answer.view : illustrationsFor(sessionId) ?? null;
  return { view, reload };
}
