import { type RefObject, useCallback, useEffect, useRef, useState } from 'react';
import { coverUrl, type ItemHit, type ManagerHit, type NewItem, newItem, proposeSku, searchShop, type SessionRow, type StartFrom } from '../api';
import { loadDecoder } from '../barcode';
import { phoneClient, phoneReads, pk, usePhoneQuery } from '../query';
import { newItemHeading, TEXT } from '../state';
import { ItemRow } from './ItemRow';
import { ManagerGroup, useManagerSearch } from './ManagerGroup';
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

/** §6 v13: "<n> photos" / "1 photo". */
/** MGC5 (master_plan_manager.md §13 FT.6, D38): the New item facts when the Mac refused them. */
const NO_FACTS: NewItem = { sku: null, types: [], types_failed: true };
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
  /** The pages after the first that "Show more" brought (dropped when page 1 is answered again). */
  const [more, setMore] = useState<OpenList | null>(null);
  const [shop, setShop] = useState<Shop | null>(null);
  const [fresh, setFresh] = useState<NewItem | null>(null);
  const [sheet, setSheet] = useState(false);
  // MG8 (09D §5, card 5): the Manager hit whose New item sheet shows (prefilled from it).
  const [picked, setPicked] = useState<ManagerHit | null>(null);
  const scanInput = useRef<HTMLInputElement | null>(null);
  const alive = useRef(false);
  const textNow = useRef('');
  textNow.current = text;
  const failed = useRef(onError);
  failed.current = onError;
  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false;
    };
  }, []);

  // CR31 QC9 (e): page 1 is kept in the phone's client (`pk.sessionsPage(1)`): shown at once when the screen opens again,
  // and read again at each opening (`refetchOnMount: 'always'`).
  const first = usePhoneQuery({ ...phoneReads.sessionsPage(token, 1), refetchOnMount: 'always' });
  const firstAnswer = first.data;
  useEffect(() => {
    setMore(null);
  }, [firstAnswer]);
  useEffect(() => {
    if (first.error) failed.current(first.error);
  }, [first.error]);
  // SY3's rule for the list, once more per new `rev` told while this shows: one read in flight, at most one more.
  const again = useRef(false);
  const readFirst = useCallback(() => {
    const client = phoneClient();
    if (client.getQueryState(pk.sessionsPage(1))?.fetchStatus === 'fetching') {
      again.current = true;
      return;
    }
    void client.refetchQueries({ queryKey: pk.sessionsPage(1), exact: true });
  }, []);
  const firstStamp = useRef(stamp);
  useEffect(() => {
    if (stamp !== firstStamp.current) readFirst();
  }, [stamp, readFirst]);
  useEffect(() => {
    if (!first.isFetching && again.current) {
      again.current = false;
      readFirst();
    }
  }, [first.isFetching, readFirst]);
  const open: OpenList | null = more ?? (firstAnswer ? { rows: firstAnswer.rows ?? [], page: firstAnswer.page ?? 1, pages: firstAnswer.pages ?? 1 } : null);

  const showMore = () => {
    if (!open) return;
    const next = open.page + 1;
    phoneClient().fetchQuery({ ...phoneReads.sessionsPage(token, next), staleTime: 0 })
      .then(answer => {
        if (!alive.current) return;
        setMore(now => {
          const base = now ?? open;
          return base.page === next - 1
            ? { rows: [...base.rows, ...(answer.rows ?? [])], page: answer.page ?? next, pages: answer.pages ?? base.pages }
            : now;
        });
      })
      .catch(error => failed.current(error));
  };

  // The search: 75 ms after the last change (PS5). CR31 QC9 (f): each text's answers are kept in the phone's client
  // (`pk.search(kind, q)`, dropped `SEARCH_GC_MS` unobserved): a text searched before shows its answers at once and is
  // read again; the request of a text the box no longer holds is aborted (TanStack's `signal`).
  const q = text.trim();
  const [searched, setSearched] = useState('');
  useEffect(() => {
    if (q === '') {
      setSearched('');
      return;
    }
    const timer = setTimeout(() => setSearched(q), SEARCH_MS);
    return () => clearTimeout(timer);
  }, [q]);
  const sessionsFound = usePhoneQuery({ ...phoneReads.searchSessions(token, searched), enabled: searched !== '', staleTime: 0 });
  const itemsFound = usePhoneQuery({ ...phoneReads.searchItems(token, searched), enabled: starting && searched !== '', staleTime: 0 });
  useEffect(() => {
    if (sessionsFound.error) failed.current(sessionsFound.error);
  }, [sessionsFound.error]);
  useEffect(() => {
    if (itemsFound.error) failed.current(itemsFound.error);
  }, [itemsFound.error]);

  // CR24: the shop's search at 300 ms, never kept (QC9 (g)): each request before aborted; a stale answer dropped.
  useEffect(() => {
    if (q === '' || !starting) {
      setShop(null);
      return;
    }
    const controller = new AbortController();
    const stale = () => controller.signal.aborted || !alive.current || textNow.current.trim() !== q;
    const shopTimer = setTimeout(() => {
      searchShop(token, q, controller.signal)
        .then(answer => {
          if (alive.current && textNow.current.trim() === q) setShop({ q, hits: answer.items ?? [], failed: false });
        })
        .catch(error => {
          if (stale()) return;
          setShop({ q, hits: [], failed: true });
          failed.current(error);
        });
    }, SHOP_SEARCH_MS);
    return () => {
      clearTimeout(shopTimer);
      controller.abort();
    };
  }, [q, token, starting]);

  // CR24 PS9: the New item facts, read once per showing when the box first has text. MGC5 (FT.6, D38): refused, the
  // sheet still opens (no proposal, typed type).
  const freshRead = useRef(false);
  useEffect(() => {
    if (!starting || freshRead.current || text.trim() === '') return;
    freshRead.current = true;
    newItem(token)
      .then(answer => {
        if (alive.current) setFresh(answer);
      })
      .catch(error => {
        if (alive.current) setFresh(NO_FACTS);
        failed.current(error);
      });
  }, [starting, text, token]);

  /** MGC5 (FT.2, FT.5): the house SKU for a type; an answer whose `sku` is neither a string nor `null` is refused. */
  const propose = useCallback(async (itemType: string): Promise<string | null> => {
    const answer = await proposeSku(token, itemType);
    const sku = (answer as { sku?: unknown } | null)?.sku;
    if (typeof sku === 'string' || sku === null) return sku;
    throw new Error('malformed SKU proposal');
  }, [token]);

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

  /** MG8 (MC-MG14 §2): the Manager hit the Mac folded into this Mac or shop row, if any. */
  const managerOf = (hit: ItemHit): ManagerHit | undefined =>
    hit.kind === 'item' ? (hit.item_id !== undefined ? manager.inItem.get(hit.item_id) : undefined)
      : hit.external_id !== undefined ? manager.inShop.get(hit.external_id) : undefined;

  const tapHit = (hit: ItemHit) => {
    if (!onStart) return;
    // MG8 (MC-MG14 §3): a row Manager's hit folded into starts through the Mac's pick (the Manager link, the barcode).
    const folded = managerOf(hit);
    if (folded?.folded) {
      onStart({ kind: 'supplier', supplier_id: folded.supplier_id, folded: folded.folded, sku: hit.sku, title: hit.title, item_type: hit.item_type, barcode: folded.barcode }, hit.sku, hit.title);
      return;
    }
    if (hit.kind === 'item' && hit.item_id !== undefined) onStart({ kind: 'item', item_id: hit.item_id }, hit.sku, hit.title);
    else if (hit.kind === 'shop' && hit.external_id !== undefined) onStart({ kind: 'shop', external_id: hit.external_id }, hit.sku, hit.title);
  };

  // MG8 (09D §5, master plan §11): Manager's hits for the box's text, at the shop search's pace.
  const manager = useManagerSearch({ token, q, enabled: starting, delayMs: SHOP_SEARCH_MS });

  const current = searched === q && q !== '';
  const answered: Found | null = !current ? null : sessionsFound.data ? { q, rows: sessionsFound.data } : sessionsFound.error ? { q, rows: [] } : null;
  const itemsNow: Hits | null = !current || !starting ? null : itemsFound.data ? { q, hits: itemsFound.data } : itemsFound.error ? { q, hits: [] } : null;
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
        {open && open.page < open.pages && <button type="button" className="ph-button ph-sessions-more" onClick={showMore}>{TEXT.showMore}</button>}
      </> : nothingAnswered ? <p className="ph-sessions-empty">{TEXT.searching}</p>
        : <>
          {empty && manager.hits.length === 0 && <p className="ph-sessions-empty">{TEXT.nothingFound}</p>}
          {answered !== null && answered.rows.length > 0 && <>
            <h2 className="ph-sessions-heading">{TEXT.sessionsHeading}</h2>
            <ul className="ph-sessions-rows" data-testid="sessions-found">
              {answered.rows.map(row => <Row key={row.id} token={token} row={row} onOpen={onOpen} />)}
            </ul>
          </>}
          {showStart && !empty && <>
            <h2 className="ph-sessions-heading">{TEXT.startHeading}</h2>
            {hits.length > 0 && <ul className="ph-sessions-rows" data-testid="items-found">
              {hits.map(hit => <ItemRow key={`${hit.kind}-${hit.item_id ?? hit.external_id}`} sku={hit.sku} title={hit.title} meta={hit.kind === 'shop' ? TEXT.inTheShop : null}
                inManager={managerOf(hit) !== undefined} onTap={() => tapHit(hit)} />)}
            </ul>}
            {shopNow === null && <p className="ph-sessions-empty">{TEXT.searchingShop}</p>}
            {shopNow?.failed && <p className="ph-sessions-empty">{TEXT.shopUnavailable}</p>}
          </>}
          {starting && <ManagerGroup token={token} view={manager} onTap={setPicked} />}
          {starting && fresh !== null && <h2 className="ph-sessions-heading">
            <button type="button" className="ph-sessions-new" onClick={() => setSheet(true)}>{freshSku !== null ? newItemHeading(freshSku) : TEXT.newItem}</button>
          </h2>}
        </>}
    </div>
    {sheet && fresh !== null && <NewItemSheet sku={freshSku} follows propose={propose} types={fresh.types} typesFailed={fresh.types_failed}
      onClose={() => setSheet(false)} onStart={(item_type, sku) => {
        setSheet(false);
        onStart?.({ kind: 'new', sku, title: q, item_type }, sku, q === '' ? sku : q);
      }} />}
    {picked !== null && fresh !== null && <NewItemSheet sku={picked.sku ?? freshSku} follows={picked.sku === null} propose={propose}
      types={fresh.types} typesFailed={fresh.types_failed} barcode={picked.barcode} proposedType={picked.proposed_type}
      onClose={() => setPicked(null)} onStart={(item_type, sku) => {
        setPicked(null);
        // The Mac names the item by its SKU (Manager gives no title).
        onStart?.({ kind: 'supplier', supplier_id: picked.supplier_id, folded: null, sku, title: '', item_type, barcode: picked.barcode }, sku, sku);
      }} />}
  </div>;
}
