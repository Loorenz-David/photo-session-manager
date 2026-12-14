import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Item } from '@/services/items';
import type { SupplierFold, SupplierFoldInput, SupplierSearch } from '@/services/work';

// MGCd·U1 (plan MGCd_sku_box_follows_type; book 05B §"MC-22 amended" Where it shows, 09D §5; master_plan_manager.md §13
// FT, D35–D37): the Mac's SKU box follows the chosen type until typed in. Rows MGCd·C1–C5 at `<NewSessionDialog />`;
// the commands are mocked at `services/items.ts`, `services/sessions.ts` and `services/work.ts`.

vi.mock('@/services/work', () => ({
  searchItemsSupplier: vi.fn(), searchItemsSupplierStop: vi.fn(async () => undefined), foldItemsSupplier: vi.fn(),
  itemsSupplierImage: vi.fn(), itemPickSupplier: vi.fn(),
}));
vi.mock('@/services/items', () => ({ nextSku: vi.fn(), searchItems: vi.fn(), searchItemsShop: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), refreshItem: vi.fn(), listItemTypes: vi.fn() }));
vi.mock('@/services/sessions', async original => ({ ...(await original<typeof import('@/services/sessions')>()), createSession: vi.fn() }));
vi.mock('@/services/templateRules', () => ({ templateRuleKeys: vi.fn(async () => []) }));
vi.mock('@/services/events', async original => ({
  ...(await original<typeof import('@/services/events')>()),
  onWorkSearchReady: vi.fn(async () => () => undefined),
}));
globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

import { NewSessionDialog, SKU_CHECK_DEBOUNCE_MS } from '@/features/sessions/NewSessionDialog';
import { createItem, listItemTypes, nextSku, searchItems, searchItemsShop } from '@/services/items';
import { createSession } from '@/services/sessions';
import { foldItemsSupplier, itemPickSupplier, itemsSupplierImage, searchItemsSupplier } from '@/services/work';

type Hit = SupplierSearch['hits'][number];
const PROPOSALS: Record<string, string | null> = { '': 'VF-0421', 'Dining Chairs': 'Ch1-141226', Sofas: 'Sf1-141226', Chair: null };
const item = (over: Partial<Item>): Item => ({ id: 9, sku: 'X', title: 'oak', item_type: '', folder_key: 'X', barcode: null, origin: 'local', external_id: null, created_at: 0, updated_at: 0, ...over });
const hits = (found: Hit[]): SupplierSearch => ({ state: 'hits', hits: found, truncated: false, phase: null });
function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>(yes => { resolve = yes; });
  return { promise, resolve };
}

beforeEach(() => {
  vi.mocked(nextSku).mockImplementation(async (itemType = '') => PROPOSALS[itemType] ?? null);
  vi.mocked(searchItems).mockResolvedValue([]);
  vi.mocked(searchItemsShop).mockResolvedValue([]);
  vi.mocked(listItemTypes).mockResolvedValue(['Chair', 'Dining Chairs', 'Sofas']);
  vi.mocked(createItem).mockImplementation(async input => item({ sku: input.sku, item_type: input.itemType }));
  vi.mocked(itemPickSupplier).mockImplementation(async input => item({ sku: input.sku, item_type: input.item_type }));
  vi.mocked(createSession).mockImplementation(async itemId => ({ id: itemId * 10 }) as Awaited<ReturnType<typeof createSession>>);
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([]));
  vi.mocked(foldItemsSupplier).mockImplementation(async (input: SupplierFoldInput): Promise<SupplierFold> => ({ folded: [], left: input.hits.map(hit => hit.supplier_id) }));
  vi.mocked(itemsSupplierImage).mockResolvedValue('data:image/png;base64,AAAA');
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

const search = () => screen.getByLabelText('Search items by title, SKU or barcode');
const skuBox = () => screen.getByLabelText('SKU');
const createButton = () => screen.getByRole('button', { name: 'Create session' });
const dialog = (open = true) => <NewSessionDialog open={open} onOpenChange={() => undefined} onOpened={() => undefined} />;
/** Real time passing (more than the settle delay), so a follow that should not happen would have happened. */
const settle = () => new Promise(done => setTimeout(done, SKU_CHECK_DEBOUNCE_MS + 150));

/** Opens the dialog, types `text` and chooses its Create row. */
async function openCreate(text = 'oak') {
  const view = render(dialog());
  fireEvent.change(search(), { target: { value: text } });
  fireEvent.click(await screen.findByText(`Create “${text}”`));
  return view;
}
/** Chooses `type` from the item type list. */
async function chooseType(type: string) {
  fireEvent.click(screen.getByRole('button', { name: 'Show item types' }));
  fireEvent.click(await screen.findByRole('option', { name: type }));
  expect(screen.getByLabelText('Item type')).toHaveValue(type);
}
async function boxHolds(value: string) {
  await waitFor(() => expect(skuBox()).toHaveValue(value));
}

it('mgcd_c1a_create_starts_with_the_no_type_proposal', async () => {
  await openCreate();
  expect(vi.mocked(nextSku).mock.calls[0]).toEqual(['']);
  await boxHolds('VF-0421');
});

it('mgcd_c1b_to_c1e_the_box_follows_each_chosen_type_and_create_sends_it', async () => {
  await openCreate();
  await boxHolds('VF-0421');
  // C1(b)
  await chooseType('Dining Chairs');
  await boxHolds('Ch1-141226');
  // C1(c)
  await chooseType('Sofas');
  await boxHolds('Sf1-141226');
  // C1(d): no house prefix and no fallback → empty, and Create waits for a SKU.
  await chooseType('Chair');
  await boxHolds('');
  expect(createButton()).toBeDisabled();
  // C1(e)
  await chooseType('Sofas');
  await boxHolds('Sf1-141226');
  await waitFor(() => expect(createButton()).not.toBeDisabled());
  fireEvent.click(createButton());
  await waitFor(() => expect(createItem).toHaveBeenCalledExactlyOnceWith({ sku: 'Sf1-141226', title: 'oak', itemType: 'Sofas' }));
});

it('mgcd_c1f_a_type_still_being_typed_is_not_asked', async () => {
  await openCreate();
  await boxHolds('VF-0421');
  const type = screen.getByLabelText('Item type');
  fireEvent.change(type, { target: { value: 'Din' } });
  fireEvent.change(type, { target: { value: 'Dining Chairs' } });
  await boxHolds('Ch1-141226');
  expect(nextSku).toHaveBeenCalledWith('Dining Chairs');
  expect(nextSku).not.toHaveBeenCalledWith('Din');
});

it('mgcd_c2a_c2d_a_typed_sku_is_kept_until_the_dialog_opens_again', async () => {
  const view = await openCreate();
  await chooseType('Dining Chairs');
  await boxHolds('Ch1-141226');
  fireEvent.change(skuBox(), { target: { value: 'MY-1' } });
  await chooseType('Sofas');
  await settle();
  expect(skuBox()).toHaveValue('MY-1');
  await waitFor(() => expect(createButton()).not.toBeDisabled());
  fireEvent.click(createButton());
  await waitFor(() => expect(createItem).toHaveBeenCalledExactlyOnceWith({ sku: 'MY-1', title: 'oak', itemType: 'Sofas' }));
  // C2(d): closed and opened again, the box follows again.
  view.rerender(dialog(false));
  view.rerender(dialog(true));
  fireEvent.change(search(), { target: { value: 'oak' } });
  fireEvent.click(await screen.findByText('Create “oak”'));
  await boxHolds('VF-0421');
});

it('mgcd_c2b_a_cleared_box_stays_empty', async () => {
  await openCreate();
  await chooseType('Dining Chairs');
  await boxHolds('Ch1-141226');
  fireEvent.change(skuBox(), { target: { value: '' } });
  await chooseType('Sofas');
  await chooseType('Dining Chairs');
  await settle();
  expect(skuBox()).toHaveValue('');
  expect(createButton()).toBeDisabled();
});

it('mgcd_c2c_a_late_open_answer_does_not_replace_typed_text', async () => {
  const held = deferred<string | null>();
  vi.mocked(nextSku).mockImplementation(itemType => (itemType ? Promise.resolve(PROPOSALS[itemType] ?? null) : held.promise));
  await openCreate();
  fireEvent.change(skuBox(), { target: { value: 'MY-2' } });
  held.resolve('VF-0421');
  await settle();
  expect(skuBox()).toHaveValue('MY-2');
});

it('mgcd_c3a_only_the_type_chosen_last_is_applied', async () => {
  const held = deferred<string | null>();
  vi.mocked(nextSku).mockImplementation(itemType => (itemType === 'Dining Chairs' ? held.promise : Promise.resolve(PROPOSALS[itemType ?? ''] ?? null)));
  await openCreate();
  await chooseType('Dining Chairs');
  await waitFor(() => expect(nextSku).toHaveBeenCalledWith('Dining Chairs'));
  await chooseType('Sofas');
  await boxHolds('Sf1-141226');
  held.resolve('Ch1-141226');
  await settle();
  expect(skuBox()).toHaveValue('Sf1-141226');
});

it('mgcd_c4a_c4b_a_manager_hit_without_sku_gets_the_house_sku_of_its_type', async () => {
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([{ supplier_id: 'itm_5', sku: null, barcode: 'PSMA-05', category: 'Dining Chairs', has_preview: false, proposed_type: 'Dining Chairs' }]));
  render(dialog());
  fireEvent.change(search(), { target: { value: 'PSMA' } });
  fireEvent.click(await screen.findByText('PSMA-05'));
  await boxHolds('Ch1-141226');
  expect(screen.getByText('Barcode PSMA-05 · from Manager')).toBeInTheDocument();
  await waitFor(() => expect(createButton()).not.toBeDisabled());
  fireEvent.click(createButton());
  await waitFor(() => expect(itemPickSupplier).toHaveBeenCalledExactlyOnceWith({ supplier_id: 'itm_5', folded: null, sku: 'Ch1-141226', title: '', item_type: 'Dining Chairs', barcode: 'PSMA-05' }));
  // C4(b): a changed type proposes again for the hit.
  await chooseType('Sofas');
  await boxHolds('Sf1-141226');
});

it('mgcd_c4c_c4d_a_hit_with_its_own_sku_keeps_it_and_create_follows_again', async () => {
  vi.mocked(searchItemsSupplier).mockResolvedValue(hits([{ supplier_id: 'itm_3', sku: 'PSMT-03', barcode: 'PSMA-03', category: 'Chair', has_preview: false, proposed_type: 'Chair' }]));
  render(dialog());
  fireEvent.change(search(), { target: { value: 'PSMT' } });
  fireEvent.click(await screen.findByText('PSMT-03'));
  expect(skuBox()).toHaveValue('PSMT-03');
  await chooseType('Sofas');
  await settle();
  expect(skuBox()).toHaveValue('PSMT-03');
  // C4(d): the Create row proposes for the type in the field.
  fireEvent.click(screen.getByText('Create “PSMT”'));
  await boxHolds('Sf1-141226');
});

it('mgcd_c5a_a_failed_proposal_keeps_the_box_and_says_nothing', async () => {
  vi.mocked(nextSku).mockImplementation(async (itemType = '') => {
    if (itemType === 'Sofas') throw new Error('proposal failed');
    return PROPOSALS[itemType] ?? null;
  });
  await openCreate();
  await chooseType('Dining Chairs');
  await boxHolds('Ch1-141226');
  await chooseType('Sofas');
  await waitFor(() => expect(nextSku).toHaveBeenCalledWith('Sofas'));
  await settle();
  expect(skuBox()).toHaveValue('Ch1-141226');
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});
