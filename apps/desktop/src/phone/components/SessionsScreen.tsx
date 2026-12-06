import { type RefObject, useCallback, useEffect, useRef, useState } from 'react';
import { coverUrl, searchSessions, type SessionRow, sessionsPage } from '../api';
import { TEXT } from '../state';

/** PS5: the search waits this long without typing. */
export const SEARCH_MS = 75;

type Props = {
  token: string;
  /** Counts the `session` messages with a `rev` not seen before (PS5: each one read once more while this shows). */
  stamp: number;
  /** PS5: the search box (Done and Arranged — next focus it in their tap). */
  box: RefObject<HTMLInputElement | null>;
  onOpen: (row: SessionRow) => void;
  /** A read failed (the phone is no longer paired, …). */
  onError: (error: unknown) => void;
};

type OpenList = { rows: SessionRow[]; page: number; pages: number };
type Found = { q: string; rows: SessionRow[] };

/** §6 v13: "<n> photos" / "1 photo". */
const photosText = (n: number) => (n === 1 ? '1 photo' : `${n} photos`);

function Row({ token, row, onOpen }: { token: string; row: SessionRow; onOpen: (row: SessionRow) => void }) {
  const mark = row.published ? TEXT.published : row.arranged ? TEXT.arranged : null;
  return <li>
    <button type="button" className="ph-session-row" data-testid="session-row" onClick={() => onOpen(row)}>
      <span className="ph-session-cover">
        {row.cover !== null && <img alt="" draggable={false} src={coverUrl(token, row.id, row.cover)} />}
      </span>
      <span className="ph-session-text">
        <span className="ph-mono ph-session-sku">{row.sku}</span>
        <span className="ph-session-title">{row.title}</span>
        <span className="ph-session-meta">{photosText(row.photos)}{mark && <span className="ph-session-mark"> · {mark}</span>}</span>
      </span>
    </button>
  </li>;
}

/**
 * CR23 PS5 (book 10J LV-D26 (1), (8)): the phone's Sessions screen, shown while its target is no session. The box at
 * the top; empty, the open sessions (read once per showing, and once more per `session` message with a new `rev`; one
 * read in flight, at most one more), "Show more" while pages are left; with text, after 75 ms without typing the
 * sessions found (the request before aborted; an answer for a text that is no longer the box's is dropped). Nothing
 * reads on a timer.
 */
export function SessionsScreen({ token, stamp, box, onOpen, onError }: Props) {
  const [text, setText] = useState('');
  const [open, setOpen] = useState<OpenList | null>(null);
  const [found, setFound] = useState<Found | null>(null);
  const alive = useRef(false);
  const textNow = useRef('');
  textNow.current = text;
  const failed = useRef(onError);
  failed.current = onError;

  // SY3's rule for the list: one read in flight, at most one more.
  const reading = useRef({ inFlight: false, again: false, done: false });
  const readOpen = useCallback(() => {
    const r = reading.current;
    if (r.inFlight) {
      r.again = true;
      return;
    }
    r.inFlight = true;
    sessionsPage(token, 1)
      .then(answer => {
        if (alive.current) setOpen({ rows: answer.rows ?? [], page: answer.page ?? 1, pages: answer.pages ?? 1 });
      })
      .catch(error => failed.current(error))
      .finally(() => {
        r.inFlight = false;
        if (r.again && alive.current) {
          r.again = false;
          readOpen();
        }
      });
  }, [token]);

  // Once per showing.
  useEffect(() => {
    alive.current = true;
    if (!reading.current.done) {
      reading.current.done = true;
      readOpen();
    }
    return () => {
      alive.current = false;
    };
  }, [readOpen]);

  // Once more per new `rev` told while this shows.
  const firstStamp = useRef(stamp);
  useEffect(() => {
    if (stamp !== firstStamp.current) readOpen();
  }, [stamp, readOpen]);

  const more = () => {
    if (!open) return;
    const next = open.page + 1;
    sessionsPage(token, next)
      .then(answer => {
        if (!alive.current) return;
        setOpen(now => (now && now.page === next - 1
          ? { rows: [...now.rows, ...(answer.rows ?? [])], page: answer.page ?? next, pages: answer.pages ?? now.pages }
          : now));
      })
      .catch(error => failed.current(error));
  };

  // The search: 75 ms after the last change, the one before aborted; a stale answer dropped.
  useEffect(() => {
    const q = text.trim();
    if (q === '') {
      setFound(null);
      return;
    }
    const controller = new AbortController();
    const timer = setTimeout(() => {
      searchSessions(token, q, controller.signal)
        .then(answer => {
          if (alive.current && textNow.current.trim() === q) setFound({ q, rows: answer.rows ?? [] });
        })
        .catch(error => {
          if (controller.signal.aborted || !alive.current || textNow.current.trim() !== q) return;
          setFound({ q, rows: [] });
          failed.current(error);
        });
    }, SEARCH_MS);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [text, token]);

  const q = text.trim();
  const answered = found !== null && found.q === q ? found : null;
  return <div className="ph-sessions" data-testid="sessions-screen">
    <div className="ph-sessions-box">
      <input ref={box} type="text" inputMode="search" enterKeyHint="search" autoComplete="off" autoCorrect="off" autoCapitalize="characters"
        spellCheck={false} aria-label="Search sessions" placeholder={TEXT.searchPlaceholder} value={text} onChange={event => setText(event.target.value)} />
    </div>
    <div className="ph-sessions-list">
      {q === '' ? <>
        <h2 className="ph-sessions-heading">{TEXT.openSessions}</h2>
        {open && open.rows.length === 0 && <p className="ph-sessions-empty">{TEXT.noOpenSessions}</p>}
        {open && open.rows.length > 0 && <ul className="ph-sessions-rows">
          {open.rows.map(row => <Row key={row.id} token={token} row={row} onOpen={onOpen} />)}
        </ul>}
        {open && open.page < open.pages && <button type="button" className="ph-button ph-sessions-more" onClick={more}>{TEXT.showMore}</button>}
      </> : answered === null ? <p className="ph-sessions-empty">{TEXT.searching}</p>
        : answered.rows.length === 0 ? <p className="ph-sessions-empty">{TEXT.nothingFound}</p>
          : <>
            <h2 className="ph-sessions-heading">{TEXT.sessionsHeading}</h2>
            <ul className="ph-sessions-rows" data-testid="sessions-found">
              {answered.rows.map(row => <Row key={row.id} token={token} row={row} onOpen={onOpen} />)}
            </ul>
          </>}
    </div>
  </div>;
}
