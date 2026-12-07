import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { Definition, Form, FormField, Group } from '@/services/attributes';
import type { Item } from '@/services/items';

vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(),
  listDefinitions: vi.fn(),
  setAttributeValue: vi.fn(),
  clearAttribute: vi.fn(),
  acceptAllSuggestions: vi.fn(),
  acceptSuggestion: vi.fn(),
  getPreset: vi.fn(),
  setPreset: vi.fn(),
  updateIdentity: vi.fn(),
}));

import { FormDialog } from '@/features/form/FormDialog';
import { getForm } from '@/services/attributes';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

const ITEM: Item = {
  id: 7, sku: 'VF-2310', folder_key: 'VF-2310', barcode: null, item_type: 'Dining Table', title: 'Dining table',
  origin: 'local', external_id: null, created_at: 0, updated_at: 0,
};
const def = (key: string, label: string, core_type: string, group: Group): Definition =>
  ({ integration: 'shopify', key, label, core_type, choices: [], validations: '{}', group, description: null, writable: true });
const field = (definition: Definition): FormField =>
  ({ definition, value: null, is_default: false, is_severity: false, selected: null, default: null, saved: [] });

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

it('id4_c1d_a_dimensions_group_is_no_step_and_its_field_is_not_rendered', async () => {
  const drawings = def('custom.test_illustration_drawings', 'Dimension drawings', 'media_list', 'dimensions');
  const form: Form = {
    item_id: 7,
    item_type_from_integration: false,
    groups: [
      { group: 'details', fields: [field(def('custom.maker', 'Maker', 'text', 'details'))], filled: 0, total: 1 },
      { group: 'condition', fields: [], filled: 0, total: 0 },
      { group: 'product', fields: [], filled: 0, total: 0 },
      { group: 'dimensions', fields: [field(drawings)], filled: 0, total: 1 },
    ],
  };
  vi.mocked(getForm).mockResolvedValue(form);
  render(<FormDialog open onOpenChange={() => undefined} item={ITEM} photos={[]} onItemChanged={() => undefined} />);
  await screen.findByLabelText('Maker');
  const steps = screen.getByRole('tablist', { name: 'Steps' });
  const names = Array.from(steps.querySelectorAll('[role="tab"]')).map(tab => tab.textContent ?? '');
  expect(names.some(name => name.includes('Dimensions'))).toBe(false);
  expect(names.filter(name => /Details|Condition|Product/.test(name))).toHaveLength(3);
  // No step shows the drawings field.
  for (const tab of Array.from(steps.querySelectorAll('[role="tab"]'))) {
    fireEvent.click(tab);
    expect(document.querySelector('[data-field="custom.test_illustration_drawings"]')).toBeNull();
    expect(screen.queryByText('Dimension drawings')).toBeNull();
  }
});
