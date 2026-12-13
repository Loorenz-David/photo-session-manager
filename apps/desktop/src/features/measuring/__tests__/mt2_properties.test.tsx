/**
 * MT2·C3 — the Properties page (`plans/MT2_mac_measuring.md` U1; book 10I §The design "Properties", MC-MT7, MC-MT12).
 * `PropertiesStep` with `measuringProperties` mocked; the guide read says which decimal field is a guide length.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/dimensionGuide', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/dimensionGuide')>()), dimensionGuideGet: vi.fn() }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn() }) }));

import { dimensionGuideGet } from '@/services/dimensionGuide';
import { measuringContinue, measuringFieldSet, measuringItemTypeSet, measuringProperties, type MeasuringProperties } from '@/services/measuring';
import { PropertiesStep } from '../PropertiesStep';
import { propertiesOf, snapshotOf } from './fixtures';
import { resetMeasuringEvents } from './serviceMock';

afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); });

const RUN = snapshotOf({ run: { run_id: 3, session_id: 7, header: { item_type: 'table', id_line: '4412' } } }).run!;
type Field = MeasuringProperties['fields'][number];
const field = (key: string, label: string, kind: string, value: unknown, choices: string[] = []): Field => ({ key, label, kind, choices, unit: null, value }) as Field;
const TABLE = (extensions: number) => propertiesOf({
  item_type: 'table',
  fields: [
    field('shape', 'Shape', 'choice', 'rectangular', ['rectangular', 'round', 'oval']),
    field('glass', 'Glass', 'boolean', null),
    field('extensions', 'Extensions', 'integer', extensions),
    field('top_width', 'Top width', 'decimal', '120'),
  ],
});

function page(properties: MeasuringProperties) {
  vi.mocked(measuringProperties).mockResolvedValue(properties);
  vi.mocked(dimensionGuideGet).mockResolvedValue({
    item_type: 'table', views: [], lines: [], references: [],
    dimensions: [{ id: 1, attribute_key: 'top_width', label: 'Width', hint: null, required: false, field_missing: false }],
  });
  render(<PropertiesStep run={RUN} notice={null} />);
}

it('mt2_c3a_each_field_is_drawn_by_its_kind', async () => {
  page(TABLE(2));
  expect(screen.getByRole('heading', { name: 'Properties' })).toBeInTheDocument();
  expect(screen.getByText('These choose how this table is shot and measured.')).toBeInTheDocument();
  const shape = await screen.findByLabelText('Shape');
  expect(shape.tagName).toBe('SELECT');
  expect(Array.from((shape as HTMLSelectElement).options).map(option => option.value).filter(Boolean)).toEqual(['rectangular', 'round', 'oval']);
  const glass = screen.getByLabelText('Glass') as HTMLSelectElement;
  expect(glass.tagName).toBe('SELECT');
  expect(Array.from(glass.options).map(option => option.textContent).filter(text => text !== '—')).toEqual(['Yes', 'No']);
  expect(screen.getByLabelText('Extensions')).toHaveValue('2');
  expect(screen.getByRole('button', { name: 'One fewer extensions' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'One more extensions' })).toBeInTheDocument();
  const width = screen.getByLabelText('Top width');
  expect(width).toHaveValue('120');
  await waitFor(() => expect(within(width.parentElement!).getByText('cm')).toBeInTheDocument());
});

it('mt2_c3b_changes_are_written_at_once_and_minus_stops_at_zero', async () => {
  vi.mocked(measuringFieldSet).mockImplementation(async (_run, key, value) => key === 'extensions' ? TABLE(value as number) : TABLE(2));
  page(TABLE(2));
  fireEvent.change(await screen.findByLabelText('Shape'), { target: { value: 'round' } });
  expect(measuringFieldSet).toHaveBeenLastCalledWith(3, 'shape', 'round');
  fireEvent.click(screen.getByRole('button', { name: 'One more extensions' }));
  expect(measuringFieldSet).toHaveBeenLastCalledWith(3, 'extensions', 3);
  await waitFor(() => expect(screen.getByLabelText('Extensions')).toHaveValue('3'));

  const box = screen.getByLabelText('Extensions');
  fireEvent.change(box, { target: { value: '0' } });
  fireEvent.keyDown(box, { key: 'Enter' });
  expect(measuringFieldSet).toHaveBeenLastCalledWith(3, 'extensions', 0);
  await waitFor(() => expect(screen.getByLabelText('Extensions')).toHaveValue('0'));
  const calls = vi.mocked(measuringFieldSet).mock.calls.length;
  const fewer = screen.getByRole('button', { name: 'One fewer extensions' });
  expect(fewer).toBeDisabled();
  fireEvent.click(fewer);
  expect(measuringFieldSet).toHaveBeenCalledTimes(calls);
});

it('mt2_c3c_an_item_without_a_type_chooses_one', async () => {
  vi.mocked(measuringItemTypeSet).mockResolvedValue(TABLE(2));
  page(propertiesOf({ item_type: '', fields: [], item_types: ['table', 'chair'] }));
  const type = await screen.findByLabelText('Item type') as HTMLSelectElement;
  expect(Array.from(type.options).map(option => option.value).filter(Boolean)).toEqual(['table', 'chair']);
  expect(screen.getAllByRole('combobox')).toHaveLength(1);
  fireEvent.change(type, { target: { value: 'table' } });
  expect(measuringItemTypeSet).toHaveBeenCalledWith(3, 'table');
});

it('mt2_c3d_continue_to_measure', async () => {
  vi.mocked(measuringContinue).mockResolvedValue(snapshotOf({ rev: 2000 }));
  page(TABLE(2));
  fireEvent.click(screen.getByRole('button', { name: 'Continue to measure' }));
  expect(measuringContinue).toHaveBeenCalledWith(3);
});

// Candidate row MT2·C3(e) (review r1 B1-1; book 10I MC-MT12 "Drawn by kind": `decimal_list` as the phone's start step).
it('mt2_c3e_a_list_field_is_edited_per_entry', async () => {
  const LEAVES = (value: unknown) => propertiesOf({ item_type: 'table', fields: [field('leaf_lengths', 'Leaf lengths', 'decimal_list', value)] });
  vi.mocked(measuringFieldSet).mockImplementation(async (_run, _key, value) => LEAVES(value));
  page(LEAVES(['60', '55']));
  const group = await screen.findByRole('group', { name: 'Leaf lengths' });
  expect(within(group).getAllByRole('textbox').map(box => (box as HTMLInputElement).value)).toEqual(['60', '55']);

  const second = screen.getByLabelText('Leaf lengths entry 2');
  fireEvent.change(second, { target: { value: 'abc' } });
  fireEvent.blur(second);
  expect(measuringFieldSet).not.toHaveBeenCalled();
  fireEvent.change(second, { target: { value: '50,5' } });
  fireEvent.blur(second);
  expect(measuringFieldSet).toHaveBeenLastCalledWith(3, 'leaf_lengths', ['60', '50.5']);
  await waitFor(() => expect(screen.getByLabelText('Leaf lengths entry 2')).toHaveValue('50.5'));

  fireEvent.click(screen.getByRole('button', { name: 'Remove entry 1 of Leaf lengths' }));
  expect(measuringFieldSet).toHaveBeenLastCalledWith(3, 'leaf_lengths', ['50.5']);
  await waitFor(() => expect(screen.getAllByRole('textbox')).toHaveLength(1));

  fireEvent.click(screen.getByRole('button', { name: 'Add an entry to Leaf lengths' }));
  const added = screen.getByLabelText('Leaf lengths entry 2');
  fireEvent.change(added, { target: { value: '45' } });
  fireEvent.blur(added);
  expect(measuringFieldSet).toHaveBeenLastCalledWith(3, 'leaf_lengths', ['50.5', '45']);
  await waitFor(() => expect(screen.getAllByRole('textbox')).toHaveLength(2));

  fireEvent.click(screen.getByRole('button', { name: 'Remove entry 2 of Leaf lengths' }));
  fireEvent.click(screen.getByRole('button', { name: 'Remove entry 1 of Leaf lengths' }));
  expect(measuringFieldSet).toHaveBeenLastCalledWith(3, 'leaf_lengths', null);
  expect(screen.queryByText(/change this in the product form/)).not.toBeInTheDocument();
});
