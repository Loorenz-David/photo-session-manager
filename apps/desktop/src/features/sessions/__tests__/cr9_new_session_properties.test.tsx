import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { NewSessionDialog } from '../NewSessionDialog';
import { createItem, listItemTypes, nextSku, searchItems, searchItemsShop, type Item } from '@/services/items';
import { createSession } from '@/services/sessions';
import { getForm, setAttributeValue, type AttributeValue, type Form, type FormField } from '@/services/attributes';
import { templateRuleKeys } from '@/services/templateRules';
import { sessionSequenceBegin } from '@/services/measuring';

// CR9·U3 — the properties at session creation (corrections master plan §5 NS; book 10G §11 rule 4, A16):
// rows CR9·C12–C13. Re-derived by DS13 (book 10I rule 17, MC-MT15: "the Mac window's own property fields are replaced
// by this sequence, so there is one place and one write path"): the window no longer reads the rule keys or the form
// and asks no field; once the session exists it asks New session's sequence once and opens the session. The fields
// are the measuring popup's Properties page now (`features/measuring/__tests__/ds13_sequence.test.tsx`).

vi.mock('@/services/items', () => ({ nextSku: vi.fn(), searchItems: vi.fn(), searchItemsShop: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), refreshItem: vi.fn(), listItemTypes: vi.fn() }));
vi.mock('@/services/sessions', async original => ({ ...(await original<typeof import('@/services/sessions')>()), createSession: vi.fn() }));
vi.mock('@/services/templateRules', () => ({ templateRuleKeys: vi.fn() }));
vi.mock('@/services/attributes', async original => ({ ...(await original<typeof import('@/services/attributes')>()), getForm: vi.fn(), setAttributeValue: vi.fn(), clearAttribute: vi.fn() }));
vi.mock('@/services/measuring', async original => ({ ...(await original<typeof import('@/services/measuring')>()), sessionSequenceBegin: vi.fn() }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));
globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

const item = (id: number, title: string, item_type: string): Item => ({
  id, sku: `SKU-${id}`, title, item_type, folder_key: `SKU-${id}`, barcode: null, origin: 'local', external_id: null, created_at: 0, updated_at: 0,
});
const field = (key: string, label: string, core_type: string, value: unknown = undefined, choices: string[] = []): FormField => ({
  definition: { integration: 'shopify', key, label, core_type, choices, validations: '{}', group: 'details', description: null, writable: true },
  value: value === undefined ? null : ({ item_id: 0, key, value: JSON.stringify(value), valid: true, provenance: 'human' } as unknown as AttributeValue),
  is_default: false, is_severity: false, selected: null, default: null, saved: [],
});
const form = (itemId: number, fields: FormField[]): Form => ({ item_id: itemId, groups: [{ group: 'details', fields, filled: 0, total: fields.length }], item_type_from_integration: false });

beforeEach(() => {
  vi.mocked(nextSku).mockResolvedValue('SKU-7');
  vi.mocked(searchItemsShop).mockResolvedValue([]);
  vi.mocked(listItemTypes).mockResolvedValue(['Table', 'Chair']);
  vi.mocked(setAttributeValue).mockResolvedValue({} as AttributeValue);
  // The sequence answers "no page": the session opens without the popup.
  vi.mocked(sessionSequenceBegin).mockResolvedValue({ page: 'session', measuring: { rev: 1, run: null, closed: null } } as Awaited<ReturnType<typeof sessionSequenceBegin>>);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

/** Types `title`, creates it as a new item of `type`; `createItem` gives item 7, `createSession` session 70. */
async function createNew(title: string, type: string, onOpened: (id: number) => void) {
  vi.mocked(searchItems).mockResolvedValue([]);
  vi.mocked(createItem).mockResolvedValue(item(7, title, type));
  vi.mocked(createSession).mockResolvedValue({ id: 70 } as Awaited<ReturnType<typeof createSession>>);
  render(<NewSessionDialog open onOpenChange={() => undefined} onOpened={onOpened} />);
  fireEvent.change(screen.getByLabelText('Search items by title, SKU or barcode'), { target: { value: title } });
  fireEvent.click(await screen.findByText(`Create “${title}”`));
  await waitFor(() => expect(screen.getByLabelText('SKU')).toHaveValue('SKU-7'));
  fireEvent.change(screen.getByLabelText('Item type'), { target: { value: type } });
  await waitFor(() => expect(screen.getByRole('button', { name: 'Create session' })).not.toBeDisabled());
  fireEvent.click(screen.getByRole('button', { name: 'Create session' }));
  await waitFor(() => expect(createSession).toHaveBeenCalledWith(7));
}
/** Opens the existing local item 9 "Round table" (type "Table"); `createSession` gives session 90. */
async function openExisting(onOpened: (id: number) => void) {
  vi.mocked(searchItems).mockResolvedValue([item(9, 'Round table', 'Table')]);
  vi.mocked(createSession).mockResolvedValue({ id: 90 } as Awaited<ReturnType<typeof createSession>>);
  render(<NewSessionDialog open onOpenChange={() => undefined} onOpened={onOpened} />);
  fireEvent.change(screen.getByLabelText('Search items by title, SKU or barcode'), { target: { value: 'Round table' } });
  fireEvent.click(await screen.findByText('Round table'));
  await waitFor(() => expect(createSession).toHaveBeenCalledWith(9));
}

// DS13 re-derivation of CR9·C12(a): was "the rule fields show in the window, saved on blur, Open session opens";
// now the session opens once the sequence has answered, and the window shows and saves nothing.
it('cr9_c12a_a_new_table_shows_only_the_rule_fields_before_the_session_opens', async () => {
  const onOpened = vi.fn();
  vi.mocked(templateRuleKeys).mockResolvedValue(['custom.extensions']);
  vi.mocked(getForm).mockResolvedValue(form(7, [field('custom.extensions', 'Extensions', 'integer'), field('custom.notes', 'Notes', 'textarea')]));
  await createNew('Oak table', 'Table', onOpened);
  await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(70));
  expect(sessionSequenceBegin).toHaveBeenCalledExactlyOnceWith(70, 'new_session');
  expect(screen.queryByText('Properties for the shots')).not.toBeInTheDocument();
  expect(screen.queryByLabelText('Extensions')).not.toBeInTheDocument();
  expect(templateRuleKeys).not.toHaveBeenCalled();
  expect(getForm).not.toHaveBeenCalled();
});

// DS13 re-derivation of CR10·C15(c): was "the window's hint reads 'These decide which set of the Table template you
// shoot.'"; the window has no properties step any more, so the hint is gone with it.
it('cr10_c15c_the_new_session_hint_says_set', async () => {
  const onOpened = vi.fn();
  vi.mocked(templateRuleKeys).mockResolvedValue(['custom.extensions']);
  await createNew('Oak table', 'Table', onOpened);
  await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(70));
  expect(screen.queryByText('These decide which set of the Table template you shoot.')).not.toBeInTheDocument();
});

// DS13 re-derivation of CR9·C12(b): was "an existing item's rule fields are prefilled in the window, a choice saves on
// change"; now its session opens after the sequence, with no field shown and nothing saved by the window.
it('cr9_c12b_an_existing_item_is_prefilled_and_a_choice_saves_on_change', async () => {
  const onOpened = vi.fn();
  vi.mocked(templateRuleKeys).mockResolvedValue(['custom.extensions', 'custom.table_shape']);
  vi.mocked(getForm).mockResolvedValue(form(9, [
    field('custom.table_shape', 'Shape', 'choice', 'Round', ['Round', 'Square', 'Oval']),
    field('custom.extensions', 'Extensions', 'integer', 1),
  ]));
  await openExisting(onOpened);
  await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(90));
  expect(sessionSequenceBegin).toHaveBeenCalledExactlyOnceWith(90, 'new_session');
  expect(document.querySelectorAll('[data-field]')).toHaveLength(0);
  expect(setAttributeValue).not.toHaveBeenCalled();
});

it('cr9_c13a_a_type_without_rule_keys_opens_at_once', async () => {
  const onOpened = vi.fn();
  vi.mocked(templateRuleKeys).mockResolvedValue([]);
  await createNew('Oak chair', 'Chair', onOpened);
  await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(70));
  // DS13: the window no longer asks the rule keys (was: asked for 'Chair'); the sequence decides.
  expect(templateRuleKeys).not.toHaveBeenCalled();
  expect(getForm).not.toHaveBeenCalled();
  expect(screen.queryByText('Properties for the shots')).not.toBeInTheDocument();
});

it('cr9_c13b_a_failed_rule_keys_read_opens_at_once', async () => {
  const onOpened = vi.fn();
  vi.mocked(templateRuleKeys).mockRejectedValue(new Error('no database'));
  await openExisting(onOpened);
  await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(90));
  expect(screen.queryByText('Properties for the shots')).not.toBeInTheDocument();
});

// DS13 re-derivation of CR9·C13(c): was "a failed save shows in the window, which stays until Open session"; the window
// saves nothing now, so the session opens at once.
it('cr9_c13c_a_save_failure_is_shown_and_open_session_still_opens', async () => {
  const onOpened = vi.fn();
  vi.mocked(templateRuleKeys).mockResolvedValue(['custom.extensions']);
  vi.mocked(setAttributeValue).mockRejectedValue(new Error('not a number'));
  await createNew('Oak table', 'Table', onOpened);
  await waitFor(() => expect(onOpened).toHaveBeenCalledExactlyOnceWith(70));
  expect(setAttributeValue).not.toHaveBeenCalled();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});
