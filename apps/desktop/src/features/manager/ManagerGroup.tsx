import { useEffect, useRef, useState } from 'react';
import { CommandGroup, CommandItem } from '@/components/ui/command';
import { onWorkSearchReady } from '@/services/events';
import { foldItemsSupplier, itemsSupplierImage, searchItemsSupplier, searchItemsSupplierStop, type SupplierImage, type SupplierSearch } from '@/services/work';
import { SEARCH } from './texts';
import './manager.css';

/** One of Manager's hits as the Mac gives it: never an address, only whether it has a preview and a swatch. */
export type ManagerHit = SupplierSearch['hits'][number];
/** A Mac or shop row of the box as the fold needs it, under the dialog's own key. */
export type FoldRow = { key: string; sku: string | null; barcode: string | null };

/** What the box shows of Manager for its current text. `none`: no group at all (off, under 3 characters, another text). */
export type ManagerSearch = {
  state: 'none' | 'hits' | 'waking' | 'unavailable';
  /** The text the answer is for (the images are asked under it). */
  query: string;
  /** The hits left in the group, in Manager's order. */
  hits: ManagerHit[];
  truncated: boolean;
  /** Manager answered no hit at all. */
  nothing: boolean;
  /** Row key → the hit folded into that Mac or shop row. */
  folded: Map<string, ManagerHit>;
};

const NONE: ManagerSearch = { state: 'none', query: '', hits: [], truncated: false, nothing: false, folded: new Map() };
/** MC-MG14 §4: Manager is asked only for 3…128 characters (the Mac refuses the rest too). */
const MIN = 3;
const MAX = 128;

type Answer = SupplierSearch & { query: string };
type Folded = { answer: Answer; left: Set<string> | null; rows: Map<string, string> };

/**
 * MG8 (book 09D §5, MC-MG14 §2, D11): Manager's hits for the New session box. `title` is the box's trimmed text,
 * `debounced` the same text at the shop search's pace: Manager is asked once per debounced text of 3…128 characters,
 * and only an answer for the box's current text is shown or folded. Which hit is the same piece as a Mac or shop row
 * is decided by the Mac (`foldItemsSupplier`), asked again whenever one of the three answers changes; this window
 * never compares identifiers. While Manager starts, `work_search_ready` for the box's text asks again. Closing the
 * dialog tells the Mac to drop the answer, its images and any wait (`searchItemsSupplierStop`).
 */
export function useManagerSearch({ open, title, debounced, mac, shop }: {
  open: boolean;
  title: string;
  debounced: string;
  mac: FoldRow[];
  shop: FoldRow[];
}): ManagerSearch {
  const [answer, setAnswer] = useState<Answer | null>(null);
  const [fold, setFold] = useState<Folded | null>(null);
  const current = useRef(title);
  current.current = title;
  const asks = useRef(0);
  const folds = useRef(0);
  const asked = useRef(false);

  const ask = useRef((query: string) => {
    const mine = ++asks.current;
    asked.current = true;
    searchItemsSupplier(query).then(
      found => { if (mine === asks.current && current.current === query) setAnswer({ ...found, query }); },
      () => { if (mine === asks.current) setAnswer(null); },
    );
  }).current;

  useEffect(() => {
    const length = [...debounced].length;
    if (!open || length < MIN || length > MAX) {
      asks.current += 1;
      setAnswer(null);
      return;
    }
    ask(debounced);
  }, [open, debounced, ask]);

  // MC-MG15 §2: the dialog closed; the Mac drops the kept answer and stops waiting for Manager.
  useEffect(() => {
    if (!open) return;
    return () => {
      if (!asked.current) return;
      asked.current = false;
      searchItemsSupplierStop().catch(() => undefined);
    };
  }, [open]);

  const shown = answer !== null && answer.query === title ? answer : null;
  // D11: while Manager starts, the Mac says when the waiting search has its answer; ask again if the box still holds
  // that text. Listened to only while the box waits.
  const waking = open && shown !== null && shown.state === 'waking';
  useEffect(() => {
    if (!waking) return;
    let alive = true;
    let off: (() => void) | undefined;
    onWorkSearchReady(event => { if (alive && event.query === current.current) ask(event.query); })
      .then(unlisten => { if (alive) off = unlisten; else unlisten(); }, () => undefined);
    return () => { alive = false; off?.(); };
  }, [waking, ask]);
  const foldable = shown !== null && shown.state === 'hits' && shown.hits.length > 0 ? shown : null;
  useEffect(() => {
    if (!foldable) return;
    const mine = ++folds.current;
    foldItemsSupplier({
      hits: foldable.hits.map(hit => ({ supplier_id: hit.supplier_id, sku: hit.sku, barcode: hit.barcode })),
      mac,
      shop,
    }).then(
      result => { if (mine === folds.current) setFold({ answer: foldable, left: new Set(result.left), rows: new Map(result.folded.map(row => [row.row_key, row.supplier_id])) }); },
      // The fold could not be asked: every hit stays in the group, nothing is marked.
      () => { if (mine === folds.current) setFold({ answer: foldable, left: null, rows: new Map() }); },
    );
  }, [foldable, mac, shop]);

  if (!open || shown === null) return NONE;
  if (shown.state === 'waking') return { ...NONE, state: 'waking', query: shown.query };
  if (shown.state === 'unavailable') return { ...NONE, state: 'unavailable', query: shown.query };
  if (shown.state !== 'hits') return NONE;
  if (shown.hits.length === 0) return { ...NONE, state: 'hits', query: shown.query, truncated: shown.truncated, nothing: true };
  // Hits are shown once the Mac has said which of them are rows of the box already.
  if (fold === null || fold.answer !== shown) return NONE;
  const byId = new Map(shown.hits.map(hit => [hit.supplier_id, hit]));
  const folded = new Map<string, ManagerHit>();
  for (const [key, id] of fold.rows) { const hit = byId.get(id); if (hit) folded.set(key, hit); }
  const left = fold.left;
  return {
    state: 'hits', query: shown.query, truncated: shown.truncated, nothing: false, folded,
    hits: left === null ? shown.hits : shown.hits.filter(hit => left.has(hit.supplier_id)),
  };
}

/**
 * A hit's preview or swatch: asked of the Mac, which answers its bytes as a `data:` URL from memory (MC-MG14 §4). Only
 * a `data:` address is ever put in an `<img>`; no image, a lost one or anything else leaves the neutral tile.
 */
function HitImage({ query, hit, which }: { query: string; hit: ManagerHit; which: SupplierImage }) {
  const has = which === 'preview' ? hit.has_preview : hit.has_swatch;
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => {
    setUrl(null);
    if (!has) return;
    let alive = true;
    itemsSupplierImage(query, hit.supplier_id, which).then(
      data => { if (alive) setUrl(data !== null && data.startsWith('data:') ? data : null); },
      () => undefined,
    );
    return () => { alive = false; };
  }, [query, hit.supplier_id, which, has]);
  const image = url ? <img src={url} alt="" /> : null;
  if (which === 'preview') return <span className="result-thumb" data-manager-image="preview" aria-hidden>{image}</span>;
  return has ? <span className="mg-swatch" data-manager-image="swatch" aria-hidden>{image}</span> : null;
}

/** The hit's name in the list: its SKU, else its article number. */
export function hitName(hit: ManagerHit): string {
  return hit.sku ?? hit.barcode ?? '';
}

/**
 * MG8 (book 09D §5, card 7): the "In Manager" group of the New session results, in the look of the dialog's own
 * groups: Manager's hits in Manager's order (SKU, article number, category, upholstery with its swatch, the preview),
 * "type more" when Manager has more, and its waiting and empty lines. Rendered inside the dialog's `CommandList`.
 */
export function ManagerGroup({ search, onPick, disabled }: { search: ManagerSearch; onPick: (hit: ManagerHit) => void; disabled?: boolean }) {
  if (search.state === 'none') return null;
  if (search.state === 'unavailable') return <p className="mg-note mg-search-note">{SEARCH.unavailable}</p>;
  if (search.state === 'hits' && !search.nothing && search.hits.length === 0 && !search.truncated) return null;
  return (
    <CommandGroup heading={SEARCH.group}>
      {search.state === 'waking' && <p className="mg-note mg-search-note" role="status">{SEARCH.waking}</p>}
      {search.nothing && <p className="mg-note mg-search-note">{SEARCH.nothing}</p>}
      {search.hits.map(hit => (
        <CommandItem key={hit.supplier_id} value={`manager-${hit.supplier_id}`} onSelect={() => onPick(hit)} disabled={disabled} className="result-row">
          <HitImage query={search.query} hit={hit} which="preview" />
          <span className="result-text">
            <strong>{hitName(hit)}</strong>
            <small className="mg-hit-facts">
              {hit.sku !== null && hit.barcode !== null && <span>{hit.barcode}</span>}
              {hit.category && <span>{hit.category}</span>}
              {hit.upholstery && <span className="mg-hit-upholstery"><HitImage query={search.query} hit={hit} which="swatch" />{hit.upholstery.name}</span>}
            </small>
          </span>
        </CommandItem>
      ))}
      {search.truncated && <p className="mg-note mg-search-note">{SEARCH.more}</p>}
    </CommandGroup>
  );
}
