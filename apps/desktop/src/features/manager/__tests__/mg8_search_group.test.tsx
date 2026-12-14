import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Item } from '@/services/items';
import type { SupplierFold, SupplierFoldInput, SupplierSearch } from '@/services/work';

// MG8·U1 (plan MG8_search_and_correction_screens; book 09D §5, MC-MG14 §2–§4, MC-MG15 §2, card 5; master_plan_manager.md
// §4.6, §4.9, D11): the "In Manager" group of the New session search. Rows MG8·C1–C5, at `<NewSessionDialog />`; the
// commands are mocked at `services/work.ts` and `services/items.ts` (never the network).

vi.mock('@/services/work', () => ({
  searchItemsSupplier: vi.fn(), searchItemsSupplierStop: vi.fn(async () => undefined), foldItemsSupplier: vi.fn(),
  itemsSupplierImage: vi.fn(), itemPickSupplier: vi.fn(),
}));
vi.mock('@/services/items', () => ({ nextSku: vi.fn(), searchItems: vi.fn(), searchItemsShop: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), refreshItem: vi.fn(), listItemTypes: vi.fn() }));
vi.mock('@/services/sessions', async original => ({ ...(await original<typeof import('@/services/sessions')>()), createSession: vi.fn() }));
vi.mock('@/services/templateRules', () => ({ templateRuleKeys: vi.fn(async () => []) }));
const ready: { handler: ((event: { query: string }) => void) | null } = { handler: null };
vi.mock('@/services/events', async original => ({
  ...(await original<typeof import('@/services/events')>()),
  onWorkSearchReady: vi.fn(async (handler: (event: { query: string }) => void) => { ready.handler = handler; return () => { ready.handler = null; }; }),
}));
globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

import { NewSessionDialog, SHOP_SEARCH_DEBOUNCE_MS } from '@/features/sessions/NewSessionDialog';
import { adoptItem, createItem, listItemTypes, nextSku, searchItems, searchItemsShop } from '@/services/items';
import { createSession } from '@/services/sessions';
import { foldItemsSupplier, itemPickSupplier, itemsSupplierImage, searchItemsSupplier, searchItemsSupplierStop } from '@/services/work';

type Hit = SupplierSearch['hits'][number];
const PREVIEW = 'data:image/jpeg;base64,AAAA';
const SWATCH = 'data:image/png;base64,BBBB';
const ARMCHAIR: Hit = { supplier_id: 'itm_1', sku: 'PSMT-01', barcode: 'PSMA-01', category: 'Armchair', has_preview: true, proposed_type: 'Armchair' };
const PLAIN: Hit = { supplier_id: 'itm_3', sku: 'PSMT-03', barcode: 'PSMA-03', category: null, has_preview: false, proposed_type: null };
const CHAIR: Hit = { ...PLAIN, category: 'Chair', proposed_type: 'Chair' };
const NO_SKU: Hit = { ...PLAIN, supplier_id: 'itm_5', sku: null, barcode: 'PSMA-05' };

const hits = (found: Hit[], truncated = false): SupplierSearch => ({ state: 'hits', hits: found, truncated, phase: null });
const state = (name: string): SupplierSearch => ({ state: name, hits: [], truncated: false, phase: null });
const item = (over: Partial<Item>): Item => ({ id: 5, sku: 'PSMT-01', title: 'Green armchair', item_type: 'Armchair', folder_key: 'PSMT-01', barcode: null, origin: 'local', external_id: null, created_at: 0, updated_at: 0, ...over });
function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>(yes => { resolve = yes; });
  return { promise, resolve };
}

beforeEach(() => {
  vi.mocked(nextSku).mockResolvedValue('SKU-7');
  vi.mocked(searchItems).mockResolvedValue([]);
  vi.mocked(searchItemsShop).mockResolvedValue([]);
  vi.mocked(listItemTypes).mockResolvedValue(['Armchair', 'Chair']);
  vi.mocked(createSession).mockImplementation(async itemId => ({ id: itemId * 10 }) as Awaited<ReturnType<typeof createSession>>);
  // By default nothing folds: every hit stays in the group.
  vi.mocked(foldItemsSupplier).mockImplementation(async (input: SupplierFoldInput): Promise<SupplierFold> => ({ folded: [], left: input.hits.map(hit => hit.supplier_id) }));
  vi.mocked(itemsSupplierImage).mockImplementation(async (_query, _id, which) => (which === 'preview' ? PREVIEW : SWATCH));
});
afterEach(() => { cleanup(); vi.useRealTimers(); vi.clearAllMocks(); ready.handler = null; });

const box = () => screen.getByLabelText('Search items by title, SKU or barcode');
function open(onOpened: (id: number) => void = () => undefined) {
  return render(<NewSessionDialog open onOpenChange={() => undefined} onOpened={onOpened} />);
}
/** Types `text` and lets the shop's debounce pass (fake timers). */
async function type(text: string) {
  fireEvent.change(box(), { target: { value: text } });
  await act(async () => { await vi.advanceTimersByTimeAsync(SHOP_SEARCH_DEBOUNCE_MS); });
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
}
/** The "In Manager" group's element, or `null` when the box shows no such group. */
const group = () => screen.queryByText('In Manager')?.closest('[cmdk-group]') ?? null;
/** Each row of the group, in order, as its card reads: the title, then the line (MGCa: the shop's card). */
const rows = () => [...(group()?.querySelectorAll('[cmdk-item] .result-text') ?? [])].map(row => row.textContent);

it('mg8_c1a_manager_is_asked_from_three_characters', async () => {
  vi.useFakeTimers();
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([]));
  open();
  await type('PS');
  expect(searchItemsShop).toHaveBeenCalledWith('PS');
  expect(searchItemsSupplier).not.toHaveBeenCalled();
  await type('PSM');
  expect(searchItemsSupplier).toHaveBeenCalledExactlyOnceWith('PSM');
});

it('mg8_c1b_the_group_lists_the_hits_in_managers_order_with_their_facts_and_images', async () => {
  vi.useFakeTimers();
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([ARMCHAIR, PLAIN]));
  open();
  await type('PSM');
  expect(group()).not.toBeNull();
  // The shop's card (MGCa, E36): the SKU as the title, then SKU, type and where; the second hit has no type.
  expect(rows()).toEqual(['PSMT-01PSMT-01 · Armchair · in Manager', 'PSMT-03PSMT-03 · in Manager']);
  const first = group()!.querySelectorAll('[cmdk-item]')[0];
  expect(first.querySelector('.result-thumb img')).toHaveAttribute('src', PREVIEW);
  expect(vi.mocked(itemsSupplierImage).mock.calls).toEqual([['PSM', 'itm_1', 'preview']]);
});

it('mg8_c1c_more_and_nothing', async () => {
  vi.useFakeTimers();
  vi.mocked(searchItemsSupplier).mockImplementation(async query => (query === 'PSM' ? hits([ARMCHAIR], true) : hits([])));
  open();
  await type('PSM');
  expect(rows()).toHaveLength(1);
  expect(screen.getByText('More in Manager: type more')).toBeInTheDocument();
  expect(screen.queryByText('Nothing in Manager')).not.toBeInTheDocument();
  await type('PSMX');
  expect(group()).not.toBeNull();
  expect(rows()).toEqual([]);
  expect(screen.getByText('Nothing in Manager')).toBeInTheDocument();
  expect(screen.queryByText('More in Manager: type more')).not.toBeInTheDocument();
});

it('mg8_c2a_a_folded_hit_marks_its_mac_row_and_leaves_the_group', async () => {
  vi.useFakeTimers();
  vi.mocked(searchItems).mockResolvedValue([item({})]);
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([ARMCHAIR, PLAIN]));
  vi.mocked(foldItemsSupplier).mockResolvedValue({ folded: [{ row_key: 'mac:5', supplier_id: 'itm_1' }], left: ['itm_3'] });
  open();
  await type('PSM');
  // The Mac decides the fold: it is given the hits and the box's rows under the window's keys.
  expect(foldItemsSupplier).toHaveBeenLastCalledWith({
    hits: [{ supplier_id: 'itm_1', sku: 'PSMT-01', barcode: 'PSMA-01' }, { supplier_id: 'itm_3', sku: 'PSMT-03', barcode: 'PSMA-03' }],
    mac: [{ key: 'mac:5', sku: 'PSMT-01', barcode: null }],
    shop: [],
  });
  expect(screen.getByText('PSMT-01 · Armchair · local item · in Manager')).toBeInTheDocument();
  expect(rows()).toEqual(['PSMT-03PSMT-03 · in Manager']);
});

it('mg8_c2b_an_answer_for_an_older_text_is_not_shown_or_folded', async () => {
  vi.useFakeTimers();
  const old = deferred<SupplierSearch>();
  const latest = deferred<SupplierSearch>();
  vi.mocked(searchItemsSupplier).mockImplementation(query => (query === 'PSM' ? old.promise : latest.promise));
  open();
  await type('PSM');
  expect(searchItemsSupplier).toHaveBeenCalledWith('PSM');
  await type('PSMT-0');
  await act(async () => { old.resolve(hits([ARMCHAIR])); });
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
  expect(group()).toBeNull();
  expect(screen.queryByText('PSMA-01')).not.toBeInTheDocument();
  expect(foldItemsSupplier).not.toHaveBeenCalled();
  // The current text's own answer is shown.
  await act(async () => { latest.resolve(hits([PLAIN])); });
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
  expect(rows()).toEqual(['PSMT-03PSMT-03 · in Manager']);
});

it('mg8_c3a_off_shows_no_group_and_unavailable_a_small_note', async () => {
  vi.useFakeTimers();
  vi.mocked(searchItems).mockResolvedValue([item({})]);
  vi.mocked(searchItemsSupplier).mockImplementation(async query => state(query === 'PSM' ? 'off' : 'unavailable'));
  open();
  await type('PSM');
  expect(searchItemsSupplier).toHaveBeenCalledWith('PSM');
  expect(group()).toBeNull();
  expect(screen.queryByText('Manager unavailable')).not.toBeInTheDocument();
  expect(screen.getByText('Green armchair')).toBeInTheDocument();
  expect(screen.getByText('1 found · 0 in the shop')).toBeInTheDocument();
  await type('PSMT');
  expect(screen.getByText('Manager unavailable')).toBeInTheDocument();
  expect(group()).toBeNull();
  expect(screen.getByText('Green armchair')).toBeInTheDocument();
  expect(screen.getByText('PSMT-01 · Armchair · local item')).toBeInTheDocument();
  expect(screen.getByText('1 found · 0 in the shop')).toBeInTheDocument();
});

it('mg8_c3b_waking_says_so_and_shows_the_hits_when_manager_is_ready', async () => {
  vi.useFakeTimers();
  vi.mocked(searchItemsSupplier).mockResolvedValueOnce({ ...state('waking'), phase: 'server' }).mockResolvedValue(hits([PLAIN]));
  open();
  await type('PSMT');
  expect(group()).not.toBeNull();
  expect(screen.getByText('Starting Manager…')).toBeInTheDocument();
  expect(rows()).toEqual([]);
  // A ready search for another text asks nothing.
  await act(async () => { ready.handler?.({ query: 'PSM' }); });
  expect(searchItemsSupplier).toHaveBeenCalledTimes(1);
  await act(async () => { ready.handler?.({ query: 'PSMT' }); });
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
  expect(searchItemsSupplier).toHaveBeenCalledTimes(2);
  expect(searchItemsSupplier).toHaveBeenLastCalledWith('PSMT');
  expect(screen.queryByText('Starting Manager…')).not.toBeInTheDocument();
  expect(rows()).toEqual(['PSMT-03PSMT-03 · in Manager']);
});

it('mg8_c3c_closing_the_dialog_stops_the_wait', async () => {
  vi.useFakeTimers();
  vi.mocked(searchItemsSupplier).mockResolvedValue(state('waking'));
  const view = open();
  await type('PSMT');
  expect(screen.getByText('Starting Manager…')).toBeInTheDocument();
  expect(searchItemsSupplierStop).not.toHaveBeenCalled();
  view.rerender(<NewSessionDialog open={false} onOpenChange={() => undefined} onOpened={() => undefined} />);
  await act(async () => { await vi.advanceTimersByTimeAsync(0); });
  expect(searchItemsSupplierStop).toHaveBeenCalledTimes(1);
});

it('mg8_c4a_picking_an_unfolded_hit_prefills_the_new_item_step_and_confirming_picks_it', async () => {
  const onOpened = vi.fn();
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([ARMCHAIR, CHAIR]));
  vi.mocked(itemPickSupplier).mockResolvedValue(item({ id: 7, sku: 'PSMT-03', title: 'PSMT-03', item_type: 'Chair', barcode: 'PSMA-03' }));
  open(onOpened);
  fireEvent.change(box(), { target: { value: 'PSM' } });
  fireEvent.click(await screen.findByText('PSMT-03'));
  expect(screen.getByLabelText('SKU')).toHaveValue('PSMT-03');
  expect(screen.getByText('Barcode PSMA-03 · from Manager')).toBeInTheDocument();
  expect(screen.getByLabelText('Item type')).toHaveValue('Chair');
  expect(itemPickSupplier).not.toHaveBeenCalled();
  await waitFor(() => expect(screen.getByRole('button', { name: 'Create session' })).not.toBeDisabled());
  fireEvent.click(screen.getByRole('button', { name: 'Create session' }));
  await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(70));
  expect(itemPickSupplier).toHaveBeenCalledExactlyOnceWith({ supplier_id: 'itm_3', folded: null, sku: 'PSMT-03', title: '', item_type: 'Chair', barcode: 'PSMA-03' });
  expect(createItem).not.toHaveBeenCalled();
  expect(createSession).toHaveBeenCalledExactlyOnceWith(7);
});

it('mg8_c4b_a_hit_without_sku_gets_the_proposed_sku', async () => {
  vi.mocked(nextSku).mockResolvedValue('PSM-0042');
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([{ ...NO_SKU, proposed_type: 'Chair' }]));
  vi.mocked(itemPickSupplier).mockResolvedValue(item({ id: 7, sku: 'PSM-0042', barcode: 'PSMA-05' }));
  open();
  await waitFor(() => expect(nextSku).toHaveBeenCalledExactlyOnceWith(''));
  fireEvent.change(box(), { target: { value: 'PSMA' } });
  fireEvent.click(await screen.findByText('PSMA-05'));
  // MGCd (FT.2): the picked hit's type is asked once it has settled.
  await waitFor(() => expect(nextSku).toHaveBeenLastCalledWith('Chair'));
  await waitFor(() => expect(screen.getByLabelText('SKU')).toHaveValue('PSM-0042'));
  expect(screen.getByText('Barcode PSMA-05 · from Manager')).toBeInTheDocument();
  await waitFor(() => expect(screen.getByRole('button', { name: 'Create session' })).not.toBeDisabled());
  fireEvent.click(screen.getByRole('button', { name: 'Create session' }));
  await waitFor(() => expect(itemPickSupplier).toHaveBeenCalledExactlyOnceWith({ supplier_id: 'itm_5', folded: null, sku: 'PSM-0042', title: '', item_type: 'Chair', barcode: 'PSMA-05' }));
});

it('mg8_c4c_picking_a_folded_row_picks_through_the_mac_and_opens_as_that_row_does', async () => {
  // A folded Mac row: its item is reused.
  const onOpened = vi.fn();
  vi.mocked(searchItems).mockResolvedValue([item({})]);
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([ARMCHAIR]));
  vi.mocked(foldItemsSupplier).mockResolvedValue({ folded: [{ row_key: 'mac:5', supplier_id: 'itm_1' }], left: [] });
  vi.mocked(itemPickSupplier).mockResolvedValue(item({ barcode: 'PSMA-01' }));
  open(onOpened);
  fireEvent.change(box(), { target: { value: 'PSM' } });
  await screen.findByText('PSMT-01 · Armchair · local item · in Manager');
  fireEvent.click(screen.getByText('Green armchair'));
  await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(50));
  expect(itemPickSupplier).toHaveBeenCalledExactlyOnceWith({ supplier_id: 'itm_1', folded: { kind: 'item', item_id: 5 }, sku: 'PSMT-01', title: 'Green armchair', item_type: 'Armchair', barcode: 'PSMA-01' });
  expect(createSession).toHaveBeenCalledExactlyOnceWith(5);

  // A folded shop row: the Mac's pick adopts it (the window adopts nothing itself).
  cleanup();
  vi.clearAllMocks();
  const shopOpened = vi.fn();
  vi.mocked(searchItems).mockResolvedValue([]);
  vi.mocked(searchItemsShop).mockResolvedValue([item({ id: 0, title: 'Shop armchair', origin: 'linked', external_id: 'gid://shop/1' })]);
  vi.mocked(foldItemsSupplier).mockResolvedValue({ folded: [{ row_key: 'shop:gid://shop/1', supplier_id: 'itm_1' }], left: [] });
  vi.mocked(itemPickSupplier).mockResolvedValue(item({ id: 8, title: 'Shop armchair', origin: 'linked', external_id: 'gid://shop/1', barcode: 'PSMA-01' }));
  open(shopOpened);
  fireEvent.change(box(), { target: { value: 'PSM' } });
  await screen.findByText('PSMT-01 · Armchair · in the shop · in Manager');
  fireEvent.click(screen.getByText('Shop armchair'));
  await waitFor(() => expect(shopOpened).toHaveBeenCalledExactlyOnceWith(80));
  expect(itemPickSupplier).toHaveBeenCalledExactlyOnceWith({ supplier_id: 'itm_1', folded: { kind: 'shop', external_id: 'gid://shop/1' }, sku: 'PSMT-01', title: 'Shop armchair', item_type: 'Armchair', barcode: 'PSMA-01' });
  expect(adoptItem).not.toHaveBeenCalled();
  expect(createSession).toHaveBeenCalledExactlyOnceWith(8);
});

it('mg8_c4d_a_refused_pick_shows_the_refusal_and_opens_nothing', async () => {
  const onOpened = vi.fn();
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([CHAIR]));
  vi.mocked(itemPickSupplier).mockRejectedValue(new Error('PSMT-03 is already in the shop'));
  open(onOpened);
  fireEvent.change(box(), { target: { value: 'PSM' } });
  fireEvent.click(await screen.findByText('PSMT-03'));
  await waitFor(() => expect(screen.getByRole('button', { name: 'Create session' })).not.toBeDisabled());
  fireEvent.click(screen.getByRole('button', { name: 'Create session' }));
  expect(await screen.findByRole('alert')).toHaveTextContent('PSMT-03 is already in the shop');
  expect(itemPickSupplier).toHaveBeenCalledTimes(1);
  expect(createSession).not.toHaveBeenCalled();
  expect(onOpened).not.toHaveBeenCalled();
});

it('mg8_c5a_an_image_is_shown_only_from_a_data_address', async () => {
  vi.useFakeTimers();
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([ARMCHAIR, { ...CHAIR, has_preview: true }]));
  // The Mac only answers `data:` addresses; anything else would never be put in an image.
  vi.mocked(itemsSupplierImage).mockImplementation(async (_query, id, which) => (id === 'itm_1' ? (which === 'preview' ? PREVIEW : SWATCH) : 'https://img.test/preview.jpg'));
  open();
  await type('PSM');
  expect(rows()).toHaveLength(2);
  const images = [...group()!.querySelectorAll('img')];
  expect(images.map(image => image.getAttribute('src'))).toEqual([PREVIEW]);
  expect(document.body.innerHTML).not.toContain('https:');
});

it('mg8_c5b_a_lost_image_leaves_the_letter_tile', async () => {
  vi.useFakeTimers();
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([ARMCHAIR]));
  vi.mocked(itemsSupplierImage).mockResolvedValue(null);
  open();
  await type('PSM');
  expect(rows()).toEqual(['PSMT-01PSMT-01 · Armchair · in Manager']);
  expect(itemsSupplierImage).toHaveBeenCalledWith('PSM', 'itm_1', 'preview');
  expect(group()!.querySelectorAll('img')).toHaveLength(0);
  // The tile of a result without a picture: the first letter of its type (MGCa·C10(d)).
  const tile = group()!.querySelector('.result-thumb');
  expect(tile).toBeInTheDocument();
  expect(tile!.textContent).toBe('A');
});
