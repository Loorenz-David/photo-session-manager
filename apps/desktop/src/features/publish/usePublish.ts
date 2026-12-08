import { useCallback, useMemo } from 'react';
import { useWindowQuery, windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { reads } from '@/lib/query/reads';
import type { NotificationDto } from '@/services/publish';

const NO_NOTIFICATIONS: NotificationDto[] = [];

/**
 * The open session's publish label, the publish history and the failed count. CR30 (QC2, QC3): the session's row is the
 * header's key, the count the sessions list's, the history `notifications()`; the bridge keeps them current at the
 * sessions' changes and a publish's progress.
 */
export function usePublish(sessionId?: number) {
  const rowFor = sessionId && sessionId !== 1 ? sessionId : null;
  const row = useWindowQuery({ ...reads.sessionRow(rowFor ?? -1), enabled: rowFor !== null });
  const list = useWindowQuery(reads.sessionsList('all', null)).data;
  const notifications = useWindowQuery(reads.notifications()).data ?? NO_NOTIFICATIONS;
  const failedCount = useMemo(() => list?.groups.flatMap(group => group.rows).filter(candidate => candidate.publish?.step === 'failed').length ?? 0, [list]);
  const refresh = useCallback(async () => {
    // QC7: after the confirmation closed, what it may have changed is read again where shown.
    await windowClient().invalidateQueries({ queryKey: qk.notifications(), refetchType: 'active' });
    if (rowFor !== null) await windowClient().invalidateQueries({ queryKey: qk.sessionRow(rowFor), exact: true, refetchType: 'active' });
  }, [rowFor]);
  return { label: rowFor === null ? null : row.data?.label ?? null, notifications, failedCount, refresh };
}
