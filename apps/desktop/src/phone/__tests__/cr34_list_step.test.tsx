// CR34·U5 — the phone's set-fields step edits a list field (master_plan_corrections LC8 (i); book 08D §19 rule 3):
// rows CR34·C25(b), C25(c). Fixture: the field view the Mac sends for Extensions (`decimal_list`, `["42","50"]`).
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import type { FieldView } from '../api';
import { StartStep } from '../components/StartStep';

const EXT = 'measurements.extensions';
const FIELD: FieldView = { key: EXT, label: 'Extensions', kind: 'decimal_list', choices: [], unit: null, value: ['42', '50'] };

afterEach(cleanup);

function open() {
  const onField = vi.fn();
  render(<StartStep sku="T-100" title="Oak table" fields={[FIELD]} setInUse={null} onField={onField} onStart={() => undefined} onBack={() => undefined} />);
  return { onField, step: screen.getByTestId('start-step') };
}

const boxes = (step: HTMLElement) => within(step).queryAllByRole('textbox') as HTMLInputElement[];

test('cr34_c25b_the_entries_show_in_order_and_are_editable', () => {
  const { step } = open();
  expect(boxes(step).map(box => box.value)).toEqual(['42', '50']);
  expect(within(step).getByLabelText('Extensions entry 1')).toBeTruthy();
  expect(within(step).queryByText('Change this on the Mac')).toBeNull();
});

test('cr34_c25c_add_an_entry_then_remove_them_all', () => {
  const { onField, step } = open();
  fireEvent.click(within(step).getByRole('button', { name: 'Add an entry to Extensions' }));
  const third = within(step).getByLabelText('Extensions entry 3');
  fireEvent.change(third, { target: { value: '45,5' } });
  fireEvent.blur(third);
  expect(onField).toHaveBeenLastCalledWith(EXT, ['42', '50', '45.5']);
  for (let left = 3; left > 0; left -= 1) fireEvent.click(within(step).getByRole('button', { name: `Remove entry ${left} of Extensions` }));
  expect(boxes(step)).toHaveLength(0);
  expect(onField).toHaveBeenLastCalledWith(EXT, null);
});
