import { type RefObject, useCallback, useEffect, useRef, useState } from 'react';
import { coverUrl, type ItemHit, type NewItem, newItem, searchItems, searchSessions, searchShop, type SessionRow, sessionsPage, type StartFrom } from '../api';
import { loadDecoder } from '../barcode';
import { newItemHeading, TEXT } from '../state';
import { NewItemSheet } from './NewItemSheet';

/** PS5: the search waits this long without typing. */
export const SEARCH_MS = 75;
/** CR24 PS5: the shop's search waits this long without typing. */
export const SHOP_SEARCH_MS = 300;

type Props = {
  token: string;
  /** Counts the `session` messages with a `rev` not seen before (PS5: each one read once more while this shows). */
  stamp: number;
  /** PS5: the search box (Done and Arranged — next focus it in their tap). */
  box: RefObject<HTMLInputElement | null>;
  onOpen: (row: SessionRow) => void;
  /** A read failed (the phone is no longer paired, …). */
  onError: (error: unknown) => void;
  /** CR24 PS1: the Mac offers `start_session` (the item groups, New item, the scan). */
  starting?: boolean;
  /** CR24 PS9: a session started for `from` (its SKU and title show at once). */
  onStart?: (from: StartFrom, sku: string, title: string) => void;
  /** CR24 PS11: a notice ("No barcode found"). */
  onNotice?: (text: string) => void;
};

type OpenList = { rows: SessionRow[]; page: number; pages: number };
type Found = { q: string; rows: SessionRow[] };
type Hits = { q: string; hits: ItemHit[] };
type Shop = { q: string; hits: ItemHit[]; failed: boolean };

function ItemRow({ hit, onTap }: { hit: ItemHit; onTap: (hit: ItemHit) => void }) {
  return <li>
    <button type="button" className="ph-session-row" data-testid="item-row" onClick={() => onTap(hit)}>
      <span className="ph-session-text">
        <span className="ph-mono ph-session-sku">{hit.sku}</span>
        <span className="ph-session-title">{hit.title}</span>
        {hit.kind === 'shop' && <span className="ph-session-meta">{TEXT.inTheShop}</span>}
      </span>
    </button>
  </li>;
}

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
export function SessionsScreen({ token, stamp, box, onOpen, onError, starting = false, onStart, onNotice }: Props) {
  const [text, setText] = useState('');
  const [open, setOpen] = useState<OpenList | null>(null);
  const [found, setFound] = useState<Found | null>(null);
  const [items, setItems] = useState<Hits | null>(null);
  const [shop, setShop] = useState<Shop | null>(null);
  const [fresh, setFresh] = useState<NewItem | null>(null);
  const [sheet, setSheet] = useState(false);
  const scanInput = useRef<HTMLInputElement | null>(null);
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

  // The search: 75 ms after the last change (CR24: the Mac's items with it, the shop's at 300 ms), each request before
  // aborted; a stale answer dropped.
  useEffect(() => {
    const q = text.trim();
    if (q === '') {
      setFound(null);
      setItems(null);
      setShop(null);
      return;
    }
    const controller = new AbortController();
    const stale = () => controller.signal.aborted || !alive.current || textNow.current.trim() !== q;
    const timer = setTimeout(() => {
      searchSessions(token, q, controller.signal)
        .then(answer => {
          if (alive.current && textNow.current.trim() === q) setFound({ q, rows: answer.rows ?? [] });
        })
        .catch(error => {
          if (stale()) return;
          setFound({ q, rows: [] });
          failed.current(error);
        });
      if (!starting) return;
      searchItems(token, q, controller.signal)
        .then(answer => {
          if (alive.current && textNow.current.trim() === q) setItems({ q, hits: answer.items ?? [] });
        })
        .catch(error => {
          if (stale()) return;
          setItems({ q, hits: [] });
          failed.current(error);
        });
    }, SEARCH_MS);
    const shopTimer = starting ? setTimeout(() => {
      searchShop(token, q, controller.signal)
        .then(answer => {
          if (alive.current && textNow.current.trim() === q) setShop({ q, hits: answer.items ?? [], failed: false });
        })
        .catch(error => {
          if (stale()) return;
          setShop({ q, hits: [], failed: true });
          failed.current(error);
        });
    }, SHOP_SEARCH_MS) : null;
    return () => {
      clearTimeout(timer);
      if (shopTimer !== null) clearTimeout(shopTimer);
      controller.abort();
    };
  }, [text, token, starting]);

  // CR24 PS9: the New item facts, read once per showing when the box first has text.
  const freshRead = useRef(false);
  useEffect(() => {
    if (!starting || freshRead.current || text.trim() === '') return;
    freshRead.current = true;
    newItem(token)
      .then(answer => {
        if (alive.current) setFresh(answer);
      })
      .catch(error => failed.current(error));
  }, [starting, text, token]);

  /** CR24 PS11: a picture chosen: its first barcode goes into the box as if typed; none → "No barcode found". */
  const scanned = async (file: File | undefined) => {
    if (!file) return;
    let read: string | null = null;
    try {
      const decode = await loadDecoder();
      read = await decode(file);
    } catch {
      read = null;
    }
    if (!alive.current) return;
    if (read) setText(read);
    else onNotice?.(TEXT.noBarcode);
  };

  const tapHit = (hit: ItemHit) => {
    if (!onStart) return;
    if (hit.kind === 'item' && hit.item_id !== undefined) onStart({ kind: 'item', item_id: hit.item_id }, hit.sku, hit.title);
    else if (hit.kind === 'shop' && hit.external_id !== undefined) onStart({ kind: 'shop', external_id: hit.external_id }, hit.sku, hit.title);
  };

  const q = text.trim();
  const answered = found !== null && found.q === q ? found : null;
  const itemsNow = items !== null && items.q === q ? items : null;
  const shopNow = shop !== null && shop.q === q ? shop : null;
  const nothingAnswered = answered === null && (!starting || itemsNow === null);
  const hits = [...(itemsNow?.hits ?? []), ...(shopNow?.hits ?? [])];
  const showStart = starting && (hits.length > 0 || (answered !== null && shopNow === null) || (shopNow?.failed ?? false));
  const empty = answered !== null && answered.rows.length === 0
    && (!starting || (itemsNow !== null && itemsNow.hits.length === 0 && shopNow !== null && !shopNow.failed && shopNow.hits.length === 0));
  const freshSku = fresh?.sku ?? null;
  return <div className="ph-sessions" data-testid="sessions-screen">
    <div className="ph-sessions-box">
      <input ref={box} type="text" inputMode="search" enterKeyHint="search" autoComplete="off" autoCorrect="off" autoCapitalize="characters"
        spellCheck={false} aria-label="Search sessions" placeholder={TEXT.searchPlaceholder} value={text} onChange={event => setText(event.target.value)} />
      {starting && <>
        <button type="button" className="ph-sessions-scan" aria-label={TEXT.scan} onClick={() => scanInput.current?.click()}>
          <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
            <path d="M4 8V5h3M17 5h3v3M20 16v3h-3M7 19H4v-3M8 9v6M11 9v6M14 9v6M17 9v6" />
          </svg>
        </button>
        <input ref={scanInput} type="file" accept="image/*" capture="environment" className="ph-sessions-scan-input" data-testid="scan-input" tabIndex={-1}
          onChange={event => {
            const file = event.target.files?.[0];
            event.target.value = '';
            void scanned(file);
          }} />
      </>}
    </div>
    <div className="ph-sessions-list">
      {q === '' ? <>
        <h2 className="ph-sessions-heading">{TEXT.openSessions}</h2>
        {open && open.rows.length === 0 && <p className="ph-sessions-empty">{TEXT.noOpenSessions}</p>}
        {open && open.rows.length > 0 && <ul className="ph-sessions-rows">
          {open.rows.map(row => <Row key={row.id} token={token} row={row} onOpen={onOpen} />)}
        </ul>}
        {open && open.page < open.pages && <button type="button" className="ph-button ph-sessions-more" onClick={more}>{TEXT.showMore}</button>}
      </> : nothingAnswered ? <p className="ph-sessions-empty">{TEXT.searching}</p>
        : <>
          {empty && <p className="ph-sessions-empty">{TEXT.nothingFound}</p>}
          {answered !== null && answered.rows.length > 0 && <>
            <h2 className="ph-sessions-heading">{TEXT.sessionsHeading}</h2>
            <ul className="ph-sessions-rows" data-testid="sessions-found">
              {answered.rows.map(row => <Row key={row.id} token={token} row={row} onOpen={onOpen} />)}
            </ul>
          </>}
          {showStart && !empty && <>
            <h2 className="ph-sessions-heading">{TEXT.startHeading}</h2>
            {hits.length > 0 && <ul className="ph-sessions-rows" data-testid="items-found">
              {hits.map(hit => <ItemRow key={`${hit.kind}-${hit.item_id ?? hit.external_id}`} hit={hit} onTap={tapHit} />)}
            </ul>}
            {shopNow === null && <p className="ph-sessions-empty">{TEXT.searchingShop}</p>}
            {shopNow?.failed && <p className="ph-sessions-empty">{TEXT.shopUnavailable}</p>}
          </>}
          {starting && freshSku !== null && <h2 className="ph-sessions-heading">
            <button type="button" className="ph-sessions-new" onClick={() => setSheet(true)}>{newItemHeading(freshSku)}</button>
          </h2>}
        </>}
    </div>
    {sheet && fresh !== null && freshSku !== null && <NewItemSheet sku={freshSku} types={fresh.types} typesFailed={fresh.types_failed}
      onClose={() => setSheet(false)} onStart={item_type => {
        setSheet(false);
        onStart?.({ kind: 'new', sku: freshSku, title: q, item_type }, freshSku, q === '' ? freshSku : q);
      }} />}
  </div>;
}
