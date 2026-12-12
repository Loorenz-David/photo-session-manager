import { useEffect, useState } from 'react';
import { type ManagerAnswer, type ManagerHit, managerImage, searchManager } from '../api';
import { TEXT } from '../state';

/** Master plan §11: while Manager starts, the phone asks the Mac again this often (a call to the Mac only). */
export const MANAGER_WAKING_MS = 3000;
/** MC-MG14 §4: Manager is asked only for 3…128 characters. */
const MIN = 3;
const MAX = 128;

/** What the start list shows of Manager for the box's text. `none`: no group (off, under 3 characters, no answer). */
export type ManagerView = {
  state: 'none' | 'hits' | 'waking' | 'unavailable';
  /** The text the answer is for (the images are asked under it). */
  q: string;
  /** The hits left in the group (those the Mac folded into no row), in Manager's order. */
  hits: ManagerHit[];
  truncated: boolean;
  /** Manager answered no hit at all. */
  nothing: boolean;
  /** The hit the Mac folded into a Mac item's row, by item id; into a shop product's row, by its shop id. */
  inItem: Map<number, ManagerHit>;
  inShop: Map<string, ManagerHit>;
};

const NONE: ManagerView = { state: 'none', q: '', hits: [], truncated: false, nothing: false, inItem: new Map(), inShop: new Map() };

/**
 * MG8·U3 (book 09D §5, master plan §11, MC-MG15): Manager's hits for the phone's search box. Asked `delayMs` after the
 * last change (the shop search's pace) once the trimmed text has 3…128 characters; the request of a text the box no
 * longer holds is aborted and its answer dropped. While the Mac says Manager is starting, the same route is asked again
 * every 3 s for as long as the box holds that text. The Mac says which hit is which Mac or shop row (`folded`); the
 * phone only looks it up. A failed ask shows nothing: Manager never disturbs the list.
 */
export function useManagerSearch({ token, q, enabled, delayMs }: { token: string; q: string; enabled: boolean; delayMs: number }): ManagerView {
  const [answer, setAnswer] = useState<(ManagerAnswer & { q: string }) | null>(null);
  useEffect(() => {
    const length = [...q].length;
    if (!enabled || length < MIN || length > MAX) {
      setAnswer(null);
      return;
    }
    const controller = new AbortController();
    let timer: ReturnType<typeof setTimeout>;
    const ask = () => {
      searchManager(token, q, controller.signal).then(
        found => {
          if (controller.signal.aborted) return;
          setAnswer({ ...found, q });
          if (found.state === 'waking') timer = setTimeout(ask, MANAGER_WAKING_MS);
        },
        () => { if (!controller.signal.aborted) setAnswer(null); },
      );
    };
    timer = setTimeout(ask, delayMs);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [token, q, enabled, delayMs]);

  if (answer === null || answer.q !== q) return NONE;
  if (answer.state === 'waking') return { ...NONE, state: 'waking', q };
  if (answer.state === 'unavailable') return { ...NONE, state: 'unavailable', q };
  if (answer.state !== 'hits') return NONE;
  const items = answer.items ?? [];
  const inItem = new Map<number, ManagerHit>();
  const inShop = new Map<string, ManagerHit>();
  for (const hit of items) {
    if (hit.folded?.kind === 'item') inItem.set(hit.folded.item_id, hit);
    else if (hit.folded?.kind === 'shop') inShop.set(hit.folded.external_id, hit);
  }
  return { state: 'hits', q, hits: items.filter(hit => !hit.folded), truncated: answer.truncated === true, nothing: items.length === 0, inItem, inShop };
}

/**
 * A hit's preview or swatch, asked of the Mac, which answers its bytes as a `data:` URL from memory (MC-MG14 §4). Only a
 * `data:` address is ever put in an `<img>`; no image, a lost one or anything else leaves the neutral tile.
 */
function ManagerImage({ token, q, hit, which }: { token: string; q: string; hit: ManagerHit; which: 'preview' | 'swatch' }) {
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    setUrl(null);
    managerImage(token, q, hit.supplier_id, which).then(
      answer => {
        const data = answer.data_url;
        if (alive) setUrl(typeof data === 'string' && data.startsWith('data:') ? data : null);
      },
      () => undefined,
    );
    return () => {
      alive = false;
    };
  }, [token, q, hit.supplier_id, which]);
  return <span className={which === 'preview' ? 'ph-session-cover' : 'ph-manager-swatch'} data-manager-image={which}>
    {url !== null && <img alt="" draggable={false} src={url} />}
  </span>;
}

/** The hit's name in the list: its SKU, else its article number. */
const hitName = (hit: ManagerHit) => hit.sku ?? hit.barcode ?? '';

/**
 * MG8·U3 (book 09D §5, card 7): the phone's "In Manager" group in the start list, in the phone's own look: Manager's
 * hits in Manager's order (SKU, article number, category, upholstery with its swatch, the preview), "type more", and
 * the waiting, empty and unavailable lines. A hit that cannot be started (`canStart`: no SKU and none proposed) is
 * shown and cannot be tapped.
 */
export function ManagerGroup({ token, view, onTap, canStart }: { token: string; view: ManagerView; onTap: (hit: ManagerHit) => void; canStart: (hit: ManagerHit) => boolean }) {
  if (view.state === 'none') return null;
  if (view.state === 'unavailable') return <p className="ph-sessions-empty ph-manager-note">{TEXT.managerUnavailable}</p>;
  if (view.state === 'hits' && !view.nothing && view.hits.length === 0 && !view.truncated) return null;
  return <div data-testid="manager-group">
    <h2 className="ph-sessions-heading">{TEXT.inManager}</h2>
    {view.state === 'waking' && <p className="ph-sessions-empty" role="status">{TEXT.managerStarting}</p>}
    {view.nothing && <p className="ph-sessions-empty">{TEXT.managerNothing}</p>}
    {view.hits.length > 0 && <ul className="ph-sessions-rows">
      {view.hits.map(hit => <li key={hit.supplier_id}>
        <button type="button" className="ph-session-row" data-testid="manager-row" disabled={!canStart(hit)} onClick={() => onTap(hit)}>
          <ManagerImage token={token} q={view.q} hit={hit} which="preview" />
          <span className="ph-session-text">
            <span className="ph-mono ph-session-sku">{hitName(hit)}</span>
            {hit.category && <span className="ph-session-title">{hit.category}</span>}
            <span className="ph-session-meta ph-manager-facts">
              {hit.sku !== null && hit.barcode !== null && <span>{hit.barcode}</span>}
              {hit.upholstery && <span className="ph-manager-upholstery"><ManagerImage token={token} q={view.q} hit={hit} which="swatch" />{hit.upholstery.name}</span>}
            </span>
          </span>
        </button>
      </li>)}
    </ul>}
    {view.truncated && <p className="ph-sessions-empty">{TEXT.managerMore}</p>}
  </div>;
}
