import { useCallback, useEffect, useState } from 'react';
import { listSessions, sessionRow } from '@/services/sessions';
import { onSessionsChanged } from '@/services/events';
import { notificationsList, onPublishProgress, type NotificationDto } from '@/services/publish';
import type { RowLabelResponse } from '@/services/bindings';

/** Refreshes backend-derived labels after either publish or session events. */
export function usePublish(sessionId?: number) {
  const [label, setLabel] = useState<RowLabelResponse | null>(null);
  const [notifications, setNotifications] = useState<NotificationDto[]>([]);
  const [failedCount, setFailedCount] = useState(0);
  const refresh = useCallback(async () => {
    if (sessionId && sessionId !== 1) {
      void sessionRow(sessionId).then(row => setLabel(row?.label ?? null)).catch(() => setLabel(null));
    } else {
      setLabel(null);
    }
    const [list, history] = await Promise.all([listSessions({ filter: 'all', query: null }), notificationsList()]);
    setFailedCount(list.groups.flatMap(group => group.rows).filter(row => row.publish?.step === 'failed').length);
    setNotifications(history);
  }, [sessionId]);
  useEffect(() => {
    void refresh().catch(() => undefined);
    if (!('__TAURI_INTERNALS__' in window)) return;
    let alive = true;
    let offSessions: (() => void) | undefined;
    let offProgress: (() => void) | undefined;
    void onSessionsChanged(() => void refresh().catch(() => undefined)).then(off => { if (alive) offSessions = off; else off(); }).catch(() => undefined);
    void onPublishProgress(() => void refresh().catch(() => undefined)).then(off => { if (alive) offProgress = off; else off(); }).catch(() => undefined);
    return () => { alive = false; offSessions?.(); offProgress?.(); };
  }, [refresh]);
  return { label, notifications, failedCount, refresh };
}
