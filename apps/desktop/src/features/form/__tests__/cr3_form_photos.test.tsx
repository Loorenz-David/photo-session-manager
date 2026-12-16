import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { AttributeValue, Definition, Form, FormField, Group } from '@/services/attributes';
import type { Item } from '@/services/items';

vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(), listDefinitions: vi.fn(), setAttributeValue: vi.fn(), clearAttribute: vi.fn(), acceptAllSuggestions: vi.fn(),
  readShopValues: vi.fn(), setFieldDefault: vi.fn(), addSavedValue: vi.fn(), removeSavedValue: vi.fn(), fillDefaults: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn(), setItemType: vi.fn(), refreshItem: vi.fn() }));
vi.mock('@/services/photos', () => ({ getSessionView: vi.fn() }));
vi.mock('@/services/stock', () => ({ stockLocations: vi.fn(), itemStockGet: vi.fn(), itemStockSet: vi.fn() }));
vi.mock('@/services/search', () => ({ openSearchWindow: vi.fn(async () => undefined) }));
vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), previewUrl: (path: string) => `asset://${path}` }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn() } }));

import { FormDialog } from '@/features/form/FormDialog';
import { getForm, setAttributeValue } from '@/services/attributes';
import { listItemTypes } from '@/services/items';
import { openSearchWindow } from '@/services/search';
import { itemStockGet, stockLocations } from '@/services/stock';
import { FIXTURE_F, SESSION } from './cr3_fixture';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;

const ITEM_ID = 7;
const item: Item = { id: ITEM_ID, sku: 'TABLE-1', folder_key: 'TABLE-1', barcode: null, item_type: 'Table', title: 'Dining table', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };
const def = (key: string, label: string, group: Group = 'details'): Definition => ({ integration: 'shopify', key, label, core_type: 'text', choices: [], validations: '{}', group, description: null, writable: true });
const stored = (key: string, value: unknown): AttributeValue => ({ item_id: ITEM_ID, key, value: JSON.stringify(value), valid: true, provenance: 'human', ai_confidence: null, ai_status: null, ai_reason: null, ai_sources: null, ai_prior: null, updated_at: 1, conflict: false, waits_for_review: false });
const field = (definition: Definition, value: AttributeValue | null): FormField => ({ definition, value, is_default: false, is_severity: false, selected: null, default: null, saved: [] });
const FORM: Form = { item_id: ITEM_ID, item_type_from_integration: false, groups: (['details', 'condition', 'product'] as Group[]).map(group => ({
  group, fields: group === 'details' ? [field(def('custom.wood', 'Wood'), stored('custom.wood', 'Oak'))] : [], filled: 0, total: group === 'details' ? 1 : 0,
})) };

beforeEach(() => {
  vi.mocked(getForm).mockResolvedValue(FORM);
  vi.mocked(setAttributeValue).mockImplementation(async (_id, key, value) => stored(key, value));
  vi.mocked(listItemTypes).mockResolvedValue(['Table']);
  vi.mocked(stockLocations).mockResolvedValue({ locations: [], missing_access: null });
  vi.mocked(itemStockGet).mockResolvedValue({ new_item: false, choice: null });
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

async function renderForm(onOpenChange = vi.fn()) {
  render(<FormDialog open onOpenChange={onOpenChange} item={item} photos={FIXTURE_F} onItemChanged={vi.fn()} />);
  await screen.findByLabelText('Wood');
  return onOpenChange;
}

const column = () => screen.getByRole('button', { name: 'Photo 1' }).closest('.border-r') as HTMLElement;
const largeView = () => screen.queryByLabelText('Large photo');
const largeTitle = () => within(screen.getByLabelText('Large photo')).getByText(/^Photo /).textContent;

it('cr3_c2a_the_form_photos_carry_their_numbers', async () => {
  await renderForm();
  const buttons = within(column()).getAllByRole('button');
  expect(buttons.map(button => button.getAttribute('aria-label'))).toEqual(['Photo 1', 'Photo 2', 'Photo 3', 'Photo 4', 'Photo C1', 'Photo C2']);
  expect(buttons.map(button => button.querySelector('[data-photo-number]')?.textContent)).toEqual(['1', '2', '3', '4', 'C1', 'C2']);
  expect(within(column()).queryByText('Search')).toBeNull();
  expect(within(column()).queryByRole('button', { name: /Search/ })).toBeNull();
});

it('cr3_c2b_a_click_opens_the_photo_large_beside_the_fields', async () => {
  await renderForm();
  const fields = screen.getByLabelText('Details fields');
  const fieldsClass = fields.className;
  fireEvent.click(screen.getByRole('button', { name: 'Photo 2' }));
  const large = screen.getByLabelText('Large photo');
  expect(largeTitle()).toBe('Photo 2');
  const zoomable = within(large).getByTestId('zoomable-photo');
  expect(zoomable.querySelector('img')).toHaveAttribute('src', 'asset:///previews/10.jpg');
  expect(screen.getByLabelText('Details fields')).toBe(fields);
  expect(fields.className).toBe(fieldsClass);
  expect(fields.contains(large)).toBe(false);
});

it('cr3_c2c_previous_and_next_step_through_the_form_order', async () => {
  await renderForm();
  fireEvent.click(screen.getByRole('button', { name: 'Photo 4' }));
  fireEvent.click(screen.getByRole('button', { name: 'Next photo' }));
  expect(largeTitle()).toBe('Photo C1');
  fireEvent.click(screen.getByRole('button', { name: 'Photo 1' }));
  expect(largeTitle()).toBe('Photo 1');
  expect(screen.getByRole('button', { name: 'Previous photo' })).toBeDisabled();
  expect(screen.getByRole('button', { name: 'Next photo' })).toBeEnabled();
  fireEvent.click(screen.getByRole('button', { name: 'Photo C2' }));
  expect(largeTitle()).toBe('Photo C2');
  expect(screen.getByRole('button', { name: 'Next photo' })).toBeDisabled();
  expect(screen.getByRole('button', { name: 'Previous photo' })).toBeEnabled();
});

it('cr3_c2d_escape_closes_the_large_view_before_the_form', async () => {
  const onOpenChange = await renderForm();
  fireEvent.click(screen.getByRole('button', { name: 'Photo 2' }));
  fireEvent.keyDown(document.body, { key: 'Escape' });
  expect(largeView()).toBeNull();
  expect(screen.getByLabelText('Details fields')).toBeInTheDocument();
  await act(async () => {});
  expect(onOpenChange).not.toHaveBeenCalled();
  fireEvent.keyDown(document.body, { key: 'Escape' });
  await waitFor(() => expect(onOpenChange).toHaveBeenCalledExactlyOnceWith(false));
});

it('cr3_c2e_close_button_closes_the_large_view_only', async () => {
  const onOpenChange = await renderForm();
  fireEvent.click(screen.getByRole('button', { name: 'Photo 2' }));
  fireEvent.click(screen.getByRole('button', { name: 'Close large photo' }));
  expect(largeView()).toBeNull();
  expect(screen.getByLabelText('Details fields')).toBeInTheDocument();
  await act(async () => {});
  expect(onOpenChange).not.toHaveBeenCalled();
});

it('cr3_c2f_pointer_on_the_large_photo_keeps_the_form_open', async () => {
  const onOpenChange = await renderForm();
  fireEvent.click(screen.getByRole('button', { name: 'Photo 2' }));
  const image = within(screen.getByLabelText('Large photo')).getByTestId('zoomable-photo').querySelector('img') as HTMLElement;
  fireEvent.pointerDown(image);
  fireEvent.click(image);
  await act(async () => {});
  expect(onOpenChange).not.toHaveBeenCalled();
  expect(largeView()).toBeInTheDocument();
  expect(screen.getByLabelText('Details fields')).toBeInTheDocument();
});

it('cr3_c3a_the_right_click_menu_offers_view_larger_and_search', async () => {
  await renderForm();
  fireEvent.contextMenu(screen.getByRole('button', { name: 'Photo C1' }));
  const menu = await screen.findByRole('menu');
  expect(within(menu).getAllByRole('menuitem').map(entry => entry.textContent)).toEqual(['View larger', 'Search this photo']);
});

it('cr3_c3b_menu_searches_the_photo_or_opens_it_large', async () => {
  await renderForm();
  fireEvent.contextMenu(screen.getByRole('button', { name: 'Photo C1' }));
  fireEvent.click(await screen.findByRole('menuitem', { name: 'Search this photo' }));
  await waitFor(() => expect(openSearchWindow).toHaveBeenCalledExactlyOnceWith(SESSION, 31));
  expect(largeView()).toBeNull();
  fireEvent.contextMenu(screen.getByRole('button', { name: 'Photo 2' }));
  fireEvent.click(await screen.findByRole('menuitem', { name: 'View larger' }));
  expect(largeTitle()).toBe('Photo 2');
  expect(openSearchWindow).toHaveBeenCalledTimes(1);
});

it('cr3_c4a_the_large_view_takes_the_space_left_of_the_fields', async () => {
  await renderForm();
  const rect = (left: number, top: number, right: number, bottom: number) => ({ left, top, right, bottom, width: right - left, height: bottom - top, x: left, y: top, toJSON: () => ({}) }) as DOMRect;
  let fieldsLeft = 520;
  vi.spyOn(screen.getByLabelText('Details fields'), 'getBoundingClientRect').mockImplementation(() => rect(fieldsLeft, 120, 1200, 780));
  vi.spyOn(document.querySelector('[data-slot="dialog-content"]') as HTMLElement, 'getBoundingClientRect').mockImplementation(() => rect(220, 60, 1200, 840));
  fireEvent.click(screen.getByRole('button', { name: 'Photo 2' }));
  const style = screen.getByLabelText('Large photo').style;
  expect([style.position, style.left, style.width, style.top, style.height]).toEqual(['fixed', '0px', '520px', '60px', '780px']);
  fieldsLeft = 600;
  act(() => { window.dispatchEvent(new Event('resize')); });
  expect(screen.getByLabelText('Large photo').style.width).toBe('600px');
});
