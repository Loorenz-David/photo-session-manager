import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { AttributeValue, Definition, Form, FormField, Group } from '@/services/attributes';
import type { Item } from '@/services/items';

/**
 * CR34·C22–C24(a) (master_plan_corrections §5 LC8 (d)–(f); book 08D §19 rules 1, 3): the form's list of lengths, `cm`
 * beside a guide length, and no default or saved value for a list. Services mocked as `p67_form_values_ui` does.
 */
vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(), listDefinitions: vi.fn(), setAttributeValue: vi.fn(), clearAttribute: vi.fn(), acceptAllSuggestions: vi.fn(),
  readShopValues: vi.fn(), setFieldDefault: vi.fn(), addSavedValue: vi.fn(), removeSavedValue: vi.fn(), fillDefaults: vi.fn(),
  getPreset: vi.fn(), setPreset: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn(), setItemType: vi.fn(), refreshItem: vi.fn() }));
vi.mock('@/services/photos', () => ({ getSessionView: vi.fn() }));
vi.mock('@/services/stock', () => ({ stockLocations: vi.fn(), itemStockGet: vi.fn(), itemStockSet: vi.fn() }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn() } }));

import { FormDialog } from '@/features/form/FormDialog';
import { clearAttribute, getForm, getPreset, listDefinitions, setAttributeValue } from '@/services/attributes';
import { listItemTypes } from '@/services/items';
import { itemStockGet, stockLocations } from '@/services/stock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;

const ITEM_ID = 7;
const MX = 'measurements.extensions';
const item: Item = { id: ITEM_ID, sku: 'TABLE-1', folder_key: 'TABLE-1', barcode: null, item_type: 'Tables', title: 'Oak table', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };
const def = (key: string, core_type: string, label: string, validations: Record<string, unknown> = {}, group: Group = 'details'): Definition =>
  ({ integration: 'shopify', key, label, core_type, choices: [], validations: JSON.stringify(validations), group, description: null, writable: true });
const EXTENSIONS = def(MX, 'decimal_list', 'Extensions', { min: '0', length_cm: true });
const stored = (key: string, value: unknown): AttributeValue => ({ item_id: ITEM_ID, key, value: JSON.stringify(value), valid: true, provenance: 'human', ai_confidence: null, ai_status: null, ai_reason: null, ai_sources: null, ai_prior: null, updated_at: 1, conflict: false, waits_for_review: false });
const field = (definition: Definition, value: AttributeValue | null): FormField => ({ definition, value, is_default: false, is_severity: false, selected: null, default: null, saved: [] });
const form = (fields: FormField[]): Form => ({ item_id: ITEM_ID, item_type_from_integration: false, groups: (['details', 'condition', 'product'] as Group[]).map(group => ({ group, fields: group === 'details' ? fields : [], filled: 0, total: group === 'details' ? fields.length : 0 })) });

beforeEach(() => {
  vi.mocked(setAttributeValue).mockImplementation(async (_id, key, value) => stored(key, value));
  vi.mocked(clearAttribute).mockResolvedValue(undefined as never);
  vi.mocked(listItemTypes).mockResolvedValue(['Tables']);
  vi.mocked(stockLocations).mockResolvedValue({ locations: [], missing_access: null });
  vi.mocked(itemStockGet).mockResolvedValue({ new_item: false, choice: null });
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function showing(fields: FormField[]) {
  vi.mocked(getForm).mockResolvedValue(form(fields));
  render(<FormDialog open onOpenChange={vi.fn()} item={item} photos={[]} onItemChanged={vi.fn()} />);
}
const extensions = (value: string[]) => showing([field(EXTENSIONS, stored(MX, value))]);
const box = (label: string) => screen.getByLabelText(label).closest('[data-field]') as HTMLElement;

it('cr34_c22a_one_box_per_entry_with_cm', async () => {
  await extensions(['42', '50']);
  expect(await screen.findByLabelText('Extensions entry 1')).toHaveValue('42');
  expect(screen.getByLabelText('Extensions entry 2')).toHaveValue('50');
  expect(within(box('Extensions entry 1')).getAllByText('cm')).toHaveLength(2);
});

it('cr34_c22b_add_with_a_comma', async () => {
  await extensions(['42', '50']);
  fireEvent.click(await screen.findByRole('button', { name: 'Add an entry to Extensions' }));
  const added = screen.getByLabelText('Extensions entry 3');
  fireEvent.change(added, { target: { value: '45,5' } });
  fireEvent.blur(added);
  await waitFor(() => expect(setAttributeValue).toHaveBeenCalledExactlyOnceWith(ITEM_ID, MX, ['42', '50', '45.5']));
});

it('cr34_c22c_remove_one_of_two_equal_entries', async () => {
  await extensions(['50', '50', '42']);
  fireEvent.click(await screen.findByRole('button', { name: 'Remove entry 1 of Extensions' }));
  await waitFor(() => expect(setAttributeValue).toHaveBeenCalledExactlyOnceWith(ITEM_ID, MX, ['50', '42']));
});

it('cr34_c22d_removing_the_last_entry_clears_the_field', async () => {
  await extensions(['42']);
  fireEvent.click(await screen.findByRole('button', { name: 'Remove entry 1 of Extensions' }));
  await waitFor(() => expect(clearAttribute).toHaveBeenCalledExactlyOnceWith(ITEM_ID, MX));
  expect(setAttributeValue).not.toHaveBeenCalled();
});

it('cr34_c22e_below_the_minimum_is_not_written', async () => {
  await extensions(['42']);
  fireEvent.click(await screen.findByRole('button', { name: 'Add an entry to Extensions' }));
  const added = screen.getByLabelText('Extensions entry 2');
  fireEvent.change(added, { target: { value: '-1' } });
  fireEvent.blur(added);
  expect(await screen.findByText('At least 0')).toBeInTheDocument();
  await new Promise(resolve => setTimeout(resolve, 400));
  expect(setAttributeValue).not.toHaveBeenCalled();
  expect(clearAttribute).not.toHaveBeenCalled();
});

it('cr34_c23a_cm_beside_a_guide_length_only', async () => {
  await showing([
    field(def('measurements.width', 'decimal', 'Width', { length_cm: true }), stored('measurements.width', '120')),
    field(def('custom.weight_kg', 'decimal', 'Weight'), stored('custom.weight_kg', '12')),
  ]);
  expect(await screen.findByLabelText('Width')).toHaveValue('120');
  expect(within(box('Width')).getByText('cm')).toBeInTheDocument();
  expect(within(box('Weight')).queryByText('cm')).toBeNull();
});

it('cr34_c24a_a_list_has_no_default_and_no_saved_value', async () => {
  vi.mocked(listDefinitions).mockResolvedValue([EXTENSIONS]);
  vi.mocked(getPreset).mockResolvedValue([{ key: MX }]);
  await extensions(['42']);
  await screen.findByLabelText('Extensions entry 1');
  expect(screen.queryByRole('button', { name: 'Save Extensions as default' })).toBeNull();
  expect(screen.queryByRole('button', { name: 'Save Extensions value' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Customize fields' }));
  const group = await screen.findByRole('group', { name: 'Default value of Extensions' });
  expect(within(group).queryByRole('textbox')).toBeNull();
  expect(within(group).queryByRole('button')).toBeNull();
});
