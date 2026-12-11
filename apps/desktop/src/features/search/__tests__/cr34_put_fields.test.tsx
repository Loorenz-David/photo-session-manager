import { expect, it } from 'vitest';
import type { Definition, FormField } from '@/services/attributes';
import { putFields } from '@/features/search/SearchWindow';

function def(key: string, label: string, core_type: string): Definition {
  return { integration: 'shopify', key, label, core_type, choices: [], validations: '{}', group: 'details', description: null, writable: true };
}
function field(definition: Definition): FormField {
  return { definition, value: null, is_default: false, is_severity: false, selected: null, default: null, saved: [] };
}

it('cr34_c24b_the_search_window_never_offers_a_list_field_to_fill', () => {
  const offered = putFields([
    field(def('measurements.extensions', 'Extensions', 'decimal_list')),
    field(def('measurements.width', 'Width', 'decimal')),
  ]).map(f => f.definition.key);
  expect(offered).toEqual(['measurements.width']);
});
