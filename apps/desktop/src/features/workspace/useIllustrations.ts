import { useCallback, useEffect } from 'react';
import { skipToken } from '@tanstack/react-query';
import type { IllustrationsView } from '@/services/illustrations';
import { useWindowQuery } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { refreshIllustrations, requestIllustrations } from './illustrationsCache';

/**
 * ID2 (IS1, IS8): the session's dimension illustrations. Without the research engine (or before the first answer) the
 * list is empty, so no strip is shown. IC4 (DS1–DS2): the list is asked when the session opens; a session seen before
 * shows its last answer at once, a session never seen shows no other session's cards. CR29 (KS1, QC3): the answer is the
 * session's `drawings` key of the window's client, written by `illustrationsCache`; the window's bridge reads it again on
 * `illustrations_changed` for this session.
 */
export function useIllustrations(sessionId: number | undefined): { view: IllustrationsView | null; reload: () => Promise<void> } {
  const kept = useWindowQuery<IllustrationsView | null>({ queryKey: qk.drawings(sessionId ?? -1), queryFn: skipToken });

  const reload = useCallback(async () => {
    if (sessionId !== undefined) await refreshIllustrations(sessionId);
  }, [sessionId]);

  useEffect(() => {
    if (sessionId !== undefined) void requestIllustrations(sessionId);
  }, [sessionId]);

  return { view: sessionId === undefined ? null : kept.data ?? null, reload };
}
