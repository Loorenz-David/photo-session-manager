import { useCallback, useEffect, useState } from 'react';
import { listSessions, sessionRow } from '@/services/sessions';
import { revisionedLoad } from '@/lib/instant/changes';
import { onSessionsChanged } from '@/services/events';
import { notificationsList, onPublishProgress, type NotificationDto } from '@/services/publish';
import type { RowLabelResponse } from '@/services/bindings';

/** Refreshes backend-derived labels after either publish or session events. */
export function usePublish(sessionId?: number) {
  const [label, setLabel] = useState<RowLabelResponse | null>(null);
  const [notifications, setNotifications] = useState<NotificationDto[]>([]);
  const [failedCount, setFailedCount] = useState(0);
  const refresh = useCallback(async () => {
    let row: Promise<void> = Promise.resolve();
    if (sessionId && sessionId !== 1) row = sessionRow(sessionId).then(found => setLabel(found?.label ?? null)).catch(() => setLabel(null));
    else setLabel(null);
    const [list, history] = await Promise.all([listSessions({ filter: 'all', query: null }), notificationsList(), row]);
    setFailedCount(list.groups.flatMap(group => group.rows).filter(row => row.publish?.step === 'failed').length);
    setNotifications(history);
  }, [sessionId]);
  useEffect(() => {
    void refresh().catch(() => undefined);
    if (!('__TAURI_INTERNALS__' in window)) return;
    let alive = true;
    let offSessions: (() => void) | undefined;
    let offProgress: (() => void) | undefined;
    // IA8: one read in flight at most and one more after it; a publish's progress always counts as wanted (IA10).
    const follower = revisionedLoad(refresh);
    void onSessionsChanged(rev => follower.offer(rev)).then(off => { if (alive) offSessions = off; else off(); }).catch(() => undefined);
    void onPublishProgress(() => follower.offer()).then(off => { if (alive) offProgress = off; else off(); }).catch(() => undefined);
    return () => { alive = false; follower.stop(); offSessions?.(); offProgress?.(); };
  }, [refresh]);
  return { label, notifications, failedCount, refresh };
}
