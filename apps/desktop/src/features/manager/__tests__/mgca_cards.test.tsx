import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Item } from '@/services/items';
import type { SupplierFold, SupplierFoldInput, SupplierSearch } from '@/services/work';

// MGCa·U3 (plan MGCa_header_avatar_and_cards; book 09D §5, E36; master_plan_manager.md §12 SC, D20): Manager's hits on
// the same card as the other results of the New session search. Rows MGCa·C10, at `<NewSessionDialog />`; the commands
// are mocked at `services/work.ts` and `services/items.ts` (the harness of `mg8_search_group.test.tsx`; never the
// network). The Mac still sends a hit's upholstery and swatch flag (until MGCb): the window reads neither.

vi.mock('@/services/work', () => ({
  searchItemsSupplier: vi.fn(), searchItemsSupplierStop: vi.fn(async () => undefined), foldItemsSupplier: vi.fn(),
  itemsSupplierImage: vi.fn(), itemPickSupplier: vi.fn(),
}));
vi.mock('@/services/items', () => ({ nextSku: vi.fn(), searchItems: vi.fn(), searchItemsShop: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), refreshItem: vi.fn(), listItemTypes: vi.fn() }));
vi.mock('@/services/sessions', async original => ({ ...(await original<typeof import('@/services/sessions')>()), createSession: vi.fn() }));
vi.mock('@/services/templateRules', () => ({ templateRuleKeys: vi.fn(async () => []) }));
globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

import { NewSessionDialog, SHOP_SEARCH_DEBOUNCE_MS } from '@/features/sessions/NewSessionDialog';
import { listItemTypes, nextSku, searchItems, searchItemsShop } from '@/services/items';
import { foldItemsSupplier, itemsSupplierImage, searchItemsSupplier } from '@/services/work';

type Hit = SupplierSearch['hits'][number];
const PREVIEW = 'data:image/jpeg;base64,AAAA';
const SWATCH = 'data:image/png;base64,BBBB';
const ARMCHAIR: Hit = { supplier_id: 'itm_1', sku: 'PSMT-01', barcode: 'PSMA-01', category: 'Armchair', upholstery: { name: 'Velvet Moss', code: 'VM-1' }, has_preview: true, has_swatch: true, proposed_type: 'Armchair' };
const PLAIN: Hit = { supplier_id: 'itm_3', sku: 'PSMT-03', barcode: 'PSMA-03', category: null, upholstery: null, has_preview: false, has_swatch: false, proposed_type: null };
const NO_SKU: Hit = { supplier_id: 'itm_5', sku: null, barcode: 'PSMA-05', category: 'Dining', upholstery: null, has_preview: false, has_swatch: false, proposed_type: null };
const OAK: Item = { id: 9, sku: 'PSMT-09', title: 'Oak chair', item_type: 'Chair', folder_key: 'PSMT-09', barcode: null, origin: 'local', external_id: null, created_at: 0, updated_at: 0 };

const hits = (found: Hit[]): SupplierSearch => ({ state: 'hits', hits: found, truncated: false, phase: null });

beforeEach(() => {
  vi.useFakeTimers();
  vi.mocked(nextSku).mockResolvedValue('SKU-7');
  vi.mocked(searchItems).mockResolvedValue([]);
  vi.mocked(searchItemsShop).mockResolvedValue([]);
  vi.mocked(listItemTypes).mockResolvedValue(['Armchair', 'Chair']);
  // Nothing folds: every hit stays in the group.
  vi.mocked(foldItemsSupplier).mockImplementation(async (input: SupplierFoldInput): Promise<SupplierFold> => ({ folded: [], left: input.hits.map(hit => hit.supplier_id) }));
  vi.mocked(itemsSupplierImage).mockImplementation(async (_query, _id, which) => (which === 'preview' ? PREVIEW : SWATCH));
});
afterEach(() => { cleanup(); vi.useRealTimers(); vi.clearAllMocks(); });

/** A fresh dialog whose Manager answers `found`, with `text` typed and the shop's debounce passed. */
async function searched(found: Hit[], text: string) {
  cleanup();
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits(found));
  render(<NewSessionDialog open onOpenChange={() => undefined} onOpened={() => undefined} />);
  fireEvent.change(screen.getByLabelText('Search items by title, SKU or barcode'), { target: { value: text } });
  await act(async () => { await vi.advanceTimersByTimeAsync(SHOP_SEARCH_DEBOUNCE_MS); });
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
}
const group = () => screen.getByText('In Manager').closest('[cmdk-group]') as HTMLElement;
const managerRows = () => [...group().querySelectorAll('[cmdk-item]')] as HTMLElement[];
const title = (row: HTMLElement) => row.querySelector('.result-text > strong')?.textContent;
const line = (row: HTMLElement) => row.querySelector('.result-text > small')?.textContent;
const thumb = (row: HTMLElement) => row.querySelector('.result-thumb') as HTMLElement;
/** A row's element and class tree, down to (not into) its picture tile. */
function tree(element: Element): unknown[] {
  const self = `${element.tagName.toLowerCase()}.${(element.getAttribute('class') ?? '').split(/\s+/).filter(Boolean).sort().join('.')}`;
  return element.classList.contains('result-thumb') ? [self] : [self, ...[...element.children].map(tree)];
}

it('mgca_c10a_the_same_card_as_a_mac_row', async () => {
  vi.mocked(searchItems).mockResolvedValue([OAK]);
  await searched([ARMCHAIR], 'PSMT');
  const macRow = screen.getByText('Oak chair').closest('[cmdk-item]') as HTMLElement;
  expect(managerRows()).toHaveLength(1);
  const row = managerRows()[0];
  // [cmdk-item].result-row > span.result-thumb + span.result-text > strong + small, the Mac row's own tree.
  expect(row).toHaveClass('result-row');
  // (The list's own item part adds its check mark after them, on every row alike.)
  expect([...row.children].filter(child => child.tagName === 'SPAN').map(child => child.className)).toEqual(['result-thumb', 'result-text']);
  expect(row.firstElementChild).toHaveClass('result-thumb');
  expect([...row.querySelector('.result-text')!.children].map(child => child.tagName)).toEqual(['STRONG', 'SMALL']);
  expect(tree(row)).toEqual(tree(macRow));
  expect(line(macRow)).toBe('PSMT-09 · Chair · local item');

  expect(title(row)).toBe('PSMT-01');
  expect(line(row)).toBe('PSMT-01 · Armchair · in Manager');
  expect(group().textContent).not.toContain('PSMA-01');
  expect(group().textContent).not.toContain('Velvet Moss');
  expect(group().querySelector('[data-manager-image="swatch"]')).toBeNull();
  expect(vi.mocked(itemsSupplierImage).mock.calls.filter(call => call[2] !== 'preview')).toEqual([]);
  expect(vi.mocked(itemsSupplierImage).mock.calls).toEqual([['PSMT', 'itm_1', 'preview']]);
});

it('mgca_c10b_a_hit_without_sku_or_type', async () => {
  await searched([NO_SKU], 'PSMA');
  const row = managerRows()[0];
  expect(title(row)).toBe('PSMA-05');
  expect(line(row)).toBe('in Manager');
  expect(group().textContent).not.toContain('Dining');
});

it('mgca_c10c_found_by_its_barcode', async () => {
  await searched([ARMCHAIR], 'PSMA-01');
  expect(line(managerRows()[0])).toBe('PSMT-01 · Armchair · in Manager · barcode PSMA-01');
});

it('mgca_c10d_the_picture', async () => {
  await searched([ARMCHAIR], 'PSMT');
  let tile = thumb(managerRows()[0]);
  expect([...tile.querySelectorAll('img')].map(image => image.getAttribute('src'))).toEqual([PREVIEW]);
  expect(tile.textContent).toBe('');

  // The preview is lost: the first letter of the type, as a shop row without a picture shows its own.
  vi.mocked(itemsSupplierImage).mockResolvedValue(null);
  await searched([ARMCHAIR], 'PSMT');
  tile = thumb(managerRows()[0]);
  expect(tile.querySelectorAll('img')).toHaveLength(0);
  expect(tile.textContent).toBe('A');

  // No type and no preview: the first letter of the title; no picture is asked for.
  vi.mocked(itemsSupplierImage).mockClear();
  await searched([PLAIN], 'PSMT');
  tile = thumb(managerRows()[0]);
  expect(tile.querySelectorAll('img')).toHaveLength(0);
  expect(tile.textContent).toBe('P');
  expect(itemsSupplierImage).not.toHaveBeenCalled();
});
