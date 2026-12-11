import { useEffect, useMemo, useRef, useState } from 'react';
import { Command, CommandGroup, CommandInput, CommandItem, CommandList } from '@/components/ui/command';
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@/components/ui/dialog';
import { ITEM_SEARCH_DEBOUNCE_MS, SHOP_SEARCH_DEBOUNCE_MS } from '@/features/sessions/NewSessionDialog';
import { useDebounced } from '@/lib/keyboard';
import { useAction } from '@/lib/pending';
import { useWindowQuery } from '@/lib/query/client';
import { reads } from '@/lib/query/reads';
import { searchItemsShop, type Item } from '@/services/items';
import { ResultThumb } from '@/features/sessions/ResultThumb';
import { usePictures } from '@/features/sessions/usePictures';
import { acceptsPhotos, type SessionRow } from './SessionsPanel';

const NO_ITEMS: Item[] = [];

type PickerProps<T> = {
  open: boolean;
  title: string;
  onOpenChange: (open: boolean) => void;
  onPick: (picked: T) => void | Promise<unknown>;
};

/** "Move to session…" / "Copy to session…": pick a target session; published sessions are listed but disabled (MC-2). */
export function SessionPickerDialog({ open, title, onOpenChange, onPick, excludeSessionId }: PickerProps<SessionRow> & { excludeSessionId: number }) {
  const [query, setQuery] = useState('');
  const debounced = useDebounced(query.trim(), ITEM_SEARCH_DEBOUNCE_MS);
  const pick = useAction(async (row: SessionRow) => { await onPick(row); });

  useEffect(() => {
    if (open) setQuery('');
  }, [open]);

  // CR30 (QC2): the sessions panel's key: a list already brought shows at the first render and reads nothing again.
  const list = useWindowQuery({ ...reads.sessionsList('all', debounced || null), enabled: open, placeholderData: previous => previous }).data;
  const rows = useMemo(() => list?.groups.flatMap(group => group.rows).filter(row => row.id !== excludeSessionId) ?? [], [list, excludeSessionId]);

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="new-session-dialog" showCloseButton={false}>
        <DialogTitle className="dialog-eyebrow">{title}</DialogTitle>
        <DialogDescription className="sr-only">Search sessions by title or SKU.</DialogDescription>
        <Command shouldFilter={false} className="new-session-command">
          <CommandInput value={query} onValueChange={setQuery} placeholder="Title or SKU" aria-label="Search sessions by title or SKU" autoFocus />
          <CommandList className="new-session-results">
            <CommandGroup heading={pick.busy ? 'Opening session…' : 'Sessions'}>
              {rows.map(row => (
                <CommandItem
                  key={row.id}
                  value={`session-${row.id}`}
                  disabled={!acceptsPhotos(row) || pick.busy}
                  aria-busy={pick.busy ? 'true' : undefined}
                  onSelect={() => void pick.run(row)}
                  className="result-row"
                >
                  <span className="result-text">
                    <strong>{row.item_type || row.title}</strong>
                    <small>
                      {row.sku}
                      {acceptsPhotos(row) ? '' : ' · published, cannot receive photos'}
                    </small>
                  </span>
                </CommandItem>
              ))}
            </CommandGroup>
          </CommandList>
        </Command>
      </DialogContent>
    </Dialog>
  );
}

/** "Assign product" / "Assign to product…": the New session dialog's item search, picking an existing item. */
export function ItemPickerDialog({ open, title, onOpenChange, onPick }: PickerProps<Item>) {
  const pictures = usePictures();
  const [query, setQuery] = useState('');
  const [shop, setShop] = useState<Item[]>([]);
  const [shopFor, setShopFor] = useState<string | null>(null);
  const [shopFailedFor, setShopFailedFor] = useState<string | null>(null);
  const debounced = useDebounced(query.trim(), ITEM_SEARCH_DEBOUNCE_MS);
  const debouncedShop = useDebounced(query.trim(), SHOP_SEARCH_DEBOUNCE_MS);
  const currentQuery = query.trim();
  const currentQueryRef = useRef(currentQuery);
  currentQueryRef.current = currentQuery;
  const pick = useAction(async (item: Item) => { await onPick(item); });

  useEffect(() => {
    if (!open) return;
    setQuery('');
    setShop([]);
    setShopFor(null);
    setShopFailedFor(null);
  }, [open]);

  // CR30 (QC2): the local items per typed text (a search key, shared with the New session dialog).
  const local = useWindowQuery({ ...reads.itemSearch(debounced), enabled: open && debounced !== '' }).data ?? NO_ITEMS;

  useEffect(() => {
    if (!open || !debouncedShop) { setShop([]); setShopFor(null); setShopFailedFor(null); return; }
    let alive = true;
    searchItemsShop(debouncedShop).then(found => {
      if (alive && currentQueryRef.current === debouncedShop) { setShop(found); setShopFor(debouncedShop); setShopFailedFor(null); }
    }).catch(() => { if (alive && currentQueryRef.current === debouncedShop) setShopFailedFor(debouncedShop); });
    return () => { alive = false; };
  }, [open, debouncedShop]);

  const shopDone = debouncedShop === currentQuery && shopFor === currentQuery;
  const results = [...(debounced === currentQuery ? local : []), ...(shopDone ? shop : [])];

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="new-session-dialog" showCloseButton={false}>
        <DialogTitle className="dialog-eyebrow">{title}</DialogTitle>
        <DialogDescription className="sr-only">Search items by title or SKU.</DialogDescription>
        <Command shouldFilter={false} className="new-session-command">
          <CommandInput value={query} onValueChange={setQuery} placeholder="Title or SKU" aria-label="Search items by title or SKU" autoFocus />
          {currentQuery !== '' && (
            <CommandList className="new-session-results">
              <CommandGroup heading={pick.busy ? 'Assigning…' : `${results.length} found · ${shopDone ? `${shop.length} in the shop` : shopFailedFor === currentQuery ? 'shop unavailable' : 'searching the shop…'}`}>
                {results.map(item => (
                  <CommandItem key={item.external_id ?? item.id} value={`item-${item.external_id ?? item.id}`} onSelect={() => void pick.run(item)} disabled={pick.busy} aria-busy={pick.busy ? 'true' : undefined} className="result-row">
                    <ResultThumb item={item} pictures={pictures} />
                    <span className="result-text">
                      <strong>{item.title}</strong>
                      <small>
                        {item.sku}
                        {item.item_type ? ` · ${item.item_type}` : ''}
                      </small>
                    </span>
                  </CommandItem>
                ))}
              </CommandGroup>
            </CommandList>
          )}
        </Command>
      </DialogContent>
    </Dialog>
  );
}
