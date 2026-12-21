import { useMemo, useState } from 'react';
import { useDroppable } from '@dnd-kit/core';
import { Search, X } from 'lucide-react';
import { useDebounced } from '@/lib/keyboard';
import { useWindowQuery } from '@/lib/query/client';
import { reads } from '@/lib/query/reads';
import { Thumb } from '@/features/sessions/HoverPreview';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import { SessionSourceMenu } from './SourceSwitchDialog';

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
      {/* NE15 (MC-ND14 §2): the session's development source switch. */}
      <SessionSourceMenu sessionId={row.id} title={row.item_type || row.title} />
    </li>
  );
}

/** Sessions panel (NOTES.md §Screens 5): drag photos onto a session to move them there. */
export function SessionsPanel({ currentSessionId, onClose }: { currentSessionId: number; onClose: () => void }) {
  const [query, setQuery] = useState('');
  const debounced = useDebounced(query.trim(), 200);
  // CR30 (QC2, QC3): the sessions list's key, shared with the pickers and kept current by the bridge.
  const list = useWindowQuery({ ...reads.sessionsList('all', debounced || null), placeholderData: previous => previous }).data;
  const rows = useMemo(() => list?.groups.flatMap(group => group.rows).filter(row => row.id !== currentSessionId) ?? [], [list, currentSessionId]);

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
