import { useEffect, useMemo, useRef, useState } from 'react';
import { Plus } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Command, CommandGroup, CommandInput, CommandItem, CommandList } from '@/components/ui/command';
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog';
import { useDebounced } from '@/lib/keyboard';
import { useAction } from '@/lib/pending';
import { toast } from 'sonner';
import { adoptItem, createItem, nextSku, searchItemsShop, type Item } from '@/services/items';
import { freshRead, reads } from '@/lib/query';
import { measuringChanged } from '@/lib/query/bridge';
import { ItemTypePicker, useItemTypes } from '@/features/form/ItemTypePicker';
import { createSession, ServiceError } from '@/services/sessions';
import { sessionSequenceBegin } from '@/services/measuring';
import { ManagerGroup, useManagerSearch, type FoldRow, type ManagerHit } from '@/features/manager/ManagerGroup';
import { itemPickSupplier } from '@/services/work';
import { ResultCard, resultLine } from './ResultCard';
import { ResultThumb } from './ResultThumb';
import { usePictures } from './usePictures';

export const ITEM_SEARCH_DEBOUNCE_MS = 75;
export const SHOP_SEARCH_DEBOUNCE_MS = 300;
export const SKU_CHECK_DEBOUNCE_MS = 250;

type NewSessionDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Called with the session to open once it exists. */
  onOpened: (sessionId: number) => void;
};

type SkuCheck = { sku: string; conflict: Item | null };

/** A search hit whose origin is not `local` comes from (or is linked to) the shop. */
function inShop(item: Item): boolean {
  return item.origin !== 'local';
}

/** MG8 (MC-MG14 §2): a result row's key in the Manager fold: a Mac item by its id, a shop product by its shop id. */
function foldKey(item: Item): string {
  return item.id !== 0 ? `mac:${item.id}` : `shop:${item.external_id ?? ''}`;
}
function foldRows(items: Item[]): FoldRow[] {
  return items.map(item => ({ key: foldKey(item), sku: item.sku, barcode: item.barcode }));
}
const NO_ITEMS: Item[] = [];

function conflictText(check: SkuCheck): string | null {
  if (!check.conflict) return null;
  return inShop(check.conflict)
    ? `${check.sku} is already in the shop`
    : `${check.sku} is already used by “${check.conflict.title}”`;
}

function errorText(error: unknown): string {
  if (error instanceof ServiceError && error.code === 'sku_collision') {
    return `That SKU collides with ${error.data.existing_sku ?? 'another item'}.`;
  }
  return (error as Error).message || 'Something went wrong.';
}

/** New session (ch04 S-B, S-D; 05B MC-22): find an item, or create a local one with a proposed, editable SKU. */
export function NewSessionDialog({ open, onOpenChange, onOpened }: NewSessionDialogProps) {
  const pictures = usePictures();
  const [query, setQuery] = useState('');
  const [localResults, setLocalResults] = useState<Item[]>([]);
  const [shopResults, setShopResults] = useState<Item[]>([]);
  const [shopFor, setShopFor] = useState<string | null>(null);
  const [shopFailedFor, setShopFailedFor] = useState<string | null>(null);
  const [searchedFor, setSearchedFor] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [sku, setSku] = useState('');
  const [itemType, setItemType] = useState('');
  const { types, failed: typesFailed } = useItemTypes(open);
  const [skuCheck, setSkuCheck] = useState<SkuCheck | null>(null);
  const [error, setError] = useState<string | null>(null);
  // MG8 (09D §5, card 5): the Manager hit being made into a new item (the new-item step, prefilled from it).
  const [picked, setPicked] = useState<ManagerHit | null>(null);
  // MGC5 (05B Where it shows; master_plan_manager.md §13 FT): the box follows the settled type until the photographer
  // changes it (clearing included); reset on open, on a Manager hit and on the Create row.
  const [skuTyped, setSkuTypedState] = useState(false);
  const skuTypedRef = useRef(false);
  const setSkuTyped = (typed: boolean) => {
    skuTypedRef.current = typed;
    setSkuTypedState(typed);
  };
  const skuInput = useRef<HTMLInputElement>(null);
  const currentTitle = useRef('');

  const title = query.trim();
  const debouncedTitle = useDebounced(title, ITEM_SEARCH_DEBOUNCE_MS);
  const debouncedShop = useDebounced(title, SHOP_SEARCH_DEBOUNCE_MS);
  currentTitle.current = title;
  const typedSku = sku.trim();
  const debouncedSku = useDebounced(typedSku, SKU_CHECK_DEBOUNCE_MS);
  const debouncedType = useDebounced(itemType, SKU_CHECK_DEBOUNCE_MS);
  // The type once unchanged for SKU_CHECK_DEBOUNCE_MS (null while it is still changing, e.g. just after reopening).
  const settledType = debouncedType === itemType ? itemType : null;
  // FT.2: a Manager hit with its own SKU keeps it; otherwise the box follows until typed in.
  const follows = !skuTyped && !picked?.sku;

  // Fresh state each time the dialog opens (the follow effect below asks the proposal for the empty type).
  useEffect(() => {
    if (!open) return;
    setQuery('');
    setLocalResults([]);
    setShopResults([]);
    setShopFor(null);
    setShopFailedFor(null);
    setSearchedFor(null);
    setCreating(false);
    setSku('');
    setItemType('');
    setSkuCheck(null);
    setError(null);
    setPicked(null);
    setSkuTyped(false);
  }, [open]);

  // FT.2–FT.5: one ask per settled type while the box follows; only this run's answer is applied, and only while the
  // box is still untyped; a failed read leaves the box as it is.
  useEffect(() => {
    if (!open || !follows || settledType === null) return;
    let alive = true;
    nextSku(settledType)
      .then(proposal => {
        if (alive && !skuTypedRef.current) setSku(proposal ?? '');
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, [open, settledType, follows]);

  useEffect(() => {
    if (!open || !debouncedTitle) {
      setLocalResults([]);
      setSearchedFor(null);
      return;
    }
    let alive = true;
    // CR30: the local search through the window's client, fresh (an item made since must be found).
    freshRead(reads.itemSearch(debouncedTitle))
      .then(found => {
        if (!alive) return;
        setLocalResults(found);
        setSearchedFor(debouncedTitle);
      })
      .catch(searchError => alive && setError(errorText(searchError)));
    return () => {
      alive = false;
    };
  }, [open, debouncedTitle]);

  useEffect(() => {
    if (!open || !debouncedShop) {
      setShopResults([]);
      setShopFor(null);
      setShopFailedFor(null);
      return;
    }
    let alive = true;
    searchItemsShop(debouncedShop)
      .then(found => {
        if (!alive || currentTitle.current !== debouncedShop) return;
        setShopResults(found);
        setShopFor(debouncedShop);
        setShopFailedFor(null);
      })
      .catch(() => {
        if (alive && currentTitle.current === debouncedShop) setShopFailedFor(debouncedShop);
      });
    return () => { alive = false; };
  }, [open, debouncedShop]);

  // The SKU in the box is checked against local items and (when configured) the shop before Create enables.
  useEffect(() => {
    if (!open || !creating || !debouncedSku) return;
    let alive = true;
    Promise.all([freshRead(reads.itemSearch(debouncedSku)), searchItemsShop(debouncedSku)])
      .then(([local, shop]) => alive && setSkuCheck({ sku: debouncedSku, conflict: [...local, ...shop].find(item => item.sku === debouncedSku) ?? null }))
      .catch(checkError => alive && setError(errorText(checkError)));
    return () => {
      alive = false;
    };
  }, [open, creating, debouncedSku]);

  useEffect(() => {
    if (creating) skuInput.current?.focus();
  }, [creating]);

  const searchDone = title !== '' && searchedFor === title;
  const shopDone = debouncedShop === title && shopFor === title;
  const macShown = searchDone ? localResults : NO_ITEMS;
  const shopShown = shopDone ? shopResults : NO_ITEMS;
  const results = [...macShown, ...shopShown];
  // MG8 (09D §5): Manager's hits for the box's text, and which of them are these Mac and shop rows (decided by the Mac).
  const macRows = useMemo(() => foldRows(macShown.filter(item => item.id !== 0)), [macShown]);
  const shopRows = useMemo(() => foldRows(shopShown.filter(item => item.id === 0)), [shopShown]);
  const manager = useManagerSearch({ open, title, debounced: debouncedShop, mac: macRows, shop: shopRows });
  const exactTitle = results.some(item => item.title.trim().toLowerCase() === title.toLowerCase());
  const showCreate = searchDone && !exactTitle;
  const checked = skuCheck !== null && skuCheck.sku === typedSku;
  const conflict = checked ? conflictText(skuCheck) : null;
  const canCreate = creating && typedSku !== '' && checked && !skuCheck.conflict && (!types?.length || types.includes(itemType));

  /**
   * DS13 (book 10I rule 17, MC-MT15): once the session exists, New session's sequence is asked once for it. The Mac makes
   * it the active session, reads the shop's values of a linked item first, decides the page and arms the run its popup
   * shows (`MeasuringHost`, over the session): Properties, Dimensions, or none. The window then closes and the session
   * opens. A failed sequence still opens the session, and says why; the session is never made twice.
   */
  async function proceed(sessionId: number) {
    try {
      measuringChanged((await sessionSequenceBegin(sessionId, 'new_session')).measuring);
    } catch (failure) {
      toast.error(errorText(failure));
    }
    onOpened(sessionId);
  }

  const openAction = useAction(async (item: Item) => {
    // MG8 (MC-MG14 §3): a row Manager's hit folded into is picked through the Mac's pick (it reuses the Mac item or
    // adopts the shop product, then adds the Manager link and the barcode); the session then opens as for that row.
    const hit = manager.folded.get(foldKey(item));
    if (hit) {
      const folded = item.id !== 0 ? { kind: 'item' as const, item_id: item.id } : { kind: 'shop' as const, external_id: item.external_id ?? '' };
      const local = await itemPickSupplier({ supplier_id: hit.supplier_id, folded, sku: item.sku, title: item.title, item_type: item.item_type, barcode: hit.barcode });
      await proceed((await createSession(local.id)).id);
      return;
    }
    if (item.id === 0 && item.external_id) {
      // A shop hit becomes a local item first (its id is what the session needs).
      const local = await adoptItem(item.external_id);
      await proceed((await createSession(local.id)).id);
      return;
    }
    // A linked item's shop values are read by the sequence (MC-MT15 (2)).
    await proceed((await createSession(item.id)).id);
  }, failure => setError(errorText(failure)));

  function openExisting(item: Item) {
    void openAction.run(item);
  }

  /**
   * MG8 (card 5): an unfolded Manager hit opens the new-item step prefilled: its SKU, its type. MGC5 (09D §5): a hit
   * without a SKU gets the house SKU of its type through the follow effect.
   */
  function pickHit(hit: ManagerHit) {
    setPicked(hit);
    setCreating(true);
    setError(null);
    setSkuTyped(false);
    setItemType(hit.proposed_type ?? '');
    if (hit.sku !== null) setSku(hit.sku);
  }

  const createAction = useAction(async () => {
    // MG8 (MC-MG14 §3): confirmed from a Manager hit, the Mac makes the item under 05B (no title of Manager's: the Mac
    // names it by its SKU), with the Manager link and the article number as its barcode.
    const item = picked
      ? await itemPickSupplier({ supplier_id: picked.supplier_id, folded: null, sku: typedSku, title: '', item_type: itemType, barcode: picked.barcode })
      : await createItem({ sku: typedSku, title, itemType });
    await proceed((await createSession(item.id)).id);
  }, failure => setError(errorText(failure)));

  const shopCount = results.filter(inShop).length;
  const heading = searchDone ? `${results.length} found · ${shopDone ? `${shopCount} in the shop` : shopFailedFor === title ? 'shop unavailable' : 'searching the shop…'}` : 'Searching…';

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="new-session-dialog" showCloseButton={false}>
        <DialogTitle className="dialog-eyebrow">New session</DialogTitle>
        <DialogDescription className="sr-only">Search items by title, SKU or barcode, or create a new item.</DialogDescription>
        <Command shouldFilter={false} className="new-session-command">
          <CommandInput
            value={query}
            onValueChange={value => {
              setQuery(value);
              setCreating(false);
              setPicked(null);
              setError(null);
            }}
            placeholder="Title, SKU or barcode"
            aria-label="Search items by title, SKU or barcode"
            autoFocus
          />
          {title !== '' && (
            <CommandList className="new-session-results">
              <CommandGroup heading={openAction.busy ? 'Opening session…' : heading}>
                {results.map(item => (
                  <ResultCard key={item.external_id ?? item.id} value={`item-${item.external_id ?? item.id}`} onSelect={() => openExisting(item)} disabled={openAction.busy} busy={openAction.busy}
                    thumb={<ResultThumb item={item} pictures={pictures} />} title={item.title}
                    line={resultLine({ sku: item.sku, type: item.item_type, where: inShop(item) ? 'in the shop' : 'local item', barcode: item.barcode, typed: title, folded: manager.folded.has(foldKey(item)) })} />
                ))}
                {showCreate && (
                  <CommandItem value="create" onSelect={() => { setPicked(null); setSkuTyped(false); setCreating(true); }} disabled={openAction.busy} className="result-row">
                    <span className="result-thumb" aria-hidden>
                      <Plus />
                    </span>
                    <span className="result-text">
                      <strong>Create “{title}”</strong>
                      <small>New item · saved locally; created on the shop when you publish</small>
                    </span>
                  </CommandItem>
                )}
              </CommandGroup>
              <ManagerGroup search={manager} onPick={pickHit} disabled={openAction.busy} />
            </CommandList>
          )}
        </Command>

        {creating && (
          <form
            className="sku-entry"
            onSubmit={event => {
              event.preventDefault();
              if (canCreate) void createAction.run();
            }}
          >
            <label htmlFor="new-item-sku">SKU</label>
            <div className="sku-line">
              <input
                id="new-item-sku"
                ref={skuInput}
                value={sku}
                onChange={event => {
                  setSku(event.target.value);
                  setSkuTyped(true);
                  setError(null);
                }}
                placeholder="Required"
                autoComplete="off"
                spellCheck={false}
                aria-invalid={conflict ? true : undefined}
              />
              <Button type="submit" disabled={!canCreate || createAction.busy} aria-busy={createAction.busy ? 'true' : undefined}>Create session{createAction.busy ? '…' : ''}</Button>
            </div>
            <ItemTypePicker id="new-item-type" value={itemType} onChange={setItemType} types={types} failed={typesFailed} />
            {picked?.barcode && <p className="mg-note mg-picked-barcode">Barcode {picked.barcode} · from Manager</p>}
            {conflict && <p className="sku-message">{conflict}</p>}
          </form>
        )}
        {error && (
          <p className="sku-message" role="alert">
            {error}
          </p>
        )}
      </DialogContent>
    </Dialog>
  );
}
