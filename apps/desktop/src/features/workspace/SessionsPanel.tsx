import { useEffect, useRef, useState } from 'react';
import { useDroppable } from '@dnd-kit/core';
import { Search, X } from 'lucide-react';
import { useDebounced } from '@/lib/keyboard';
import { revisionedLoad } from '@/lib/instant/changes';
import { windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { onSessionsChanged } from '@/services/events';
import { listSessions } from '@/services/sessions';
import { Thumb } from '@/features/sessions/HoverPreview';
import type { SessionRowResponse_Serialize } from '@/services/bindings';

export type SessionRow = SessionRowResponse_Serialize;
export const sessionDropId = (sessionId: number) => `session:${sessionId}`;

/** Published sessions are never move or copy targets (MC-2, ratify R-I12/R-I3). */
export function acceptsPhotos(row: SessionRow): boolean {
  return row.status !== 'published';
}

function photoCount(row: SessionRow): number {
  return row.main_count + row.condition_count + row.unreviewed_count;
}

function SessionDropRow({ row }: { row: SessionRow }) {
  const enabled = acceptsPhotos(row);
  const { setNodeRef, isOver } = useDroppable({ id: sessionDropId(row.id), disabled: !enabled });
  return (
    <li
      ref={setNodeRef}
      className="sessions-panel-row"
      data-session-id={row.id}
      data-droppable={enabled}
      data-over={(enabled && isOver) || undefined}
      aria-disabled={!enabled || undefined}
      title={enabled ? `Drop photos to move them to ${row.title}` : 'Published sessions cannot receive photos'}
    >
      <Thumb path={row.cover_preview_path} className="row-thumb" />
      <span className="row-name">
        <strong>{row.item_type || row.title}</strong>
        <small>
          {row.sku} · {photoCount(row)} photos{enabled ? '' : ' · published'}
        </small>
      </span>
    </li>
  );
}

/** Sessions panel (NOTES.md §Screens 5): drag photos onto a session to move them there. */
export function SessionsPanel({ currentSessionId, onClose }: { currentSessionId: number; onClose: () => void }) {
  const [query, setQuery] = useState('');
  const [rows, setRows] = useState<SessionRow[]>([]);
  const debounced = useDebounced(query.trim(), 200);
  const load = useRef<() => Promise<void>>(async () => undefined);

  useEffect(() => {
    let alive = true;
    load.current = () => listSessions({ filter: 'all', query: debounced || null })
      .then(list => {
        if (!alive) return;
        // CR29 (KS1): every list answer writes its rows to their keys (the header shows a session's row from there).
        list.groups.flatMap(group => group.rows).forEach(row => windowClient().setQueryData(qk.sessionRow(row.id), row));
        setRows(list.groups.flatMap(group => group.rows).filter(row => row.id !== currentSessionId));
      })
      .catch(() => undefined);
    void load.current();
    return () => {
      alive = false;
    };
  }, [debounced, currentSessionId]);

  // IA8: at most one read in flight and one more after it, however many sessions changed meanwhile.
  useEffect(() => {
    let stop: (() => void) | undefined;
    let alive = true;
    const follower = revisionedLoad(() => load.current());
    onSessionsChanged(rev => follower.offer(rev))
      .then(unlisten => {
        if (alive) stop = unlisten;
        else unlisten();
      })
      .catch(() => undefined);
    return () => {
      alive = false;
      follower.stop();
      stop?.();
    };
  }, []);

  return (
    <aside className="sessions-panel" aria-label="Sessions">
      <div className="panel-head">
        <span className="panel-title">Sessions</span>
        <button type="button" className="stage-icon-button" onClick={onClose} aria-label="Close sessions panel">
          <X />
        </button>
      </div>
      <label className="search-field sessions-search">
        <Search aria-hidden />
        <input value={query} onChange={event => setQuery(event.target.value)} placeholder="Title or SKU" aria-label="Search sessions" />
      </label>
      <ul className="sessions-panel-list">
        {rows.map(row => (
          <SessionDropRow key={row.id} row={row} />
        ))}
      </ul>
    </aside>
  );
}
