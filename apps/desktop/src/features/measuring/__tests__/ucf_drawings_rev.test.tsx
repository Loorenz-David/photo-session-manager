import '@testing-library/jest-dom/vitest';
import { act, cleanup, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/illustrations', async original => ({
  ...(await original<typeof import('@/services/illustrations')>()),
  illustrationUrl: (path: string) => `asset://${path}`,
}));

import { measuringDrawingsGet, type MeasuringDrawings } from '@/services/measuring';
import { resetWindowClient } from '@/lib/query/client';
import { StepDrawing } from '../StepDrawing';
import { snapshotOf, stepOf } from './fixtures';

class FakeImage extends EventTarget {
  static made: FakeImage[] = [];
  src = '';
  constructor() { super(); FakeImage.made.push(this); }
}
const realImage = globalThis.Image;
afterEach(() => {
  cleanup(); resetWindowClient(); vi.clearAllMocks();
  globalThis.Image = realImage; FakeImage.made = [];
});

const front = (sha: string): MeasuringDrawings => ({ views: [{
  view_id: 1, view_name: 'Front', drawing: { path: `/drawings/${sha}.webp`, sha, width: 100, height: 80 },
  lines: [{ line_id: 5, dimension_id: 100, a: { x: 0.1, y: 0.2, words: null }, b: { x: 0.8, y: 0.2, words: null } }],
}] });
const run = (drawings_rev: number, rev = 1) => snapshotOf({ rev, run: {
  page: 'dimensions', phase: 'ready', position: { key: 'width', entry: null }, drawings_rev,
  steps: [stepOf({ index: 0, label: 'Width', drawing: { view_id: 1, view_name: 'Front', line_id: 5 } })],
} }).run!;
const step = run(0).steps[0];
const image = () => screen.getByRole<HTMLImageElement>('img', { name: 'Front drawing' });
const loaded = async (sha: string) => act(async () => {
  for (const img of FakeImage.made.filter(i => i.src === `asset:///drawings/${sha}.webp`))
    img.dispatchEvent(new Event('load'));
});

test('ucf_c7a_new_drawings_revision_reads_and_shows_the_new_image', async () => {
  globalThis.Image = FakeImage as unknown as typeof Image;
  vi.mocked(measuringDrawingsGet).mockResolvedValueOnce(front('one')).mockResolvedValueOnce(front('two'));
  const view = render(<StepDrawing run={run(0)} step={step} label="Width" />);
  await waitFor(() => expect(image()).toHaveAttribute('src', 'asset:///drawings/one.webp'));
  await loaded('one');
  view.rerender(<StepDrawing run={run(1, 2)} step={step} label="Width" />);
  await waitFor(() => expect(measuringDrawingsGet).toHaveBeenCalledTimes(2));
  await loaded('two');
  await waitFor(() => expect(image()).toHaveAttribute('src', 'asset:///drawings/two.webp'));
});

test('ucf_c7b_the_first_image_stays_while_the_new_read_is_pending', async () => {
  globalThis.Image = FakeImage as unknown as typeof Image;
  let resolve!: (value: MeasuringDrawings) => void;
  vi.mocked(measuringDrawingsGet).mockResolvedValueOnce(front('one'))
    .mockImplementationOnce(() => new Promise<MeasuringDrawings>(r => { resolve = r; }));
  const view = render(<StepDrawing run={run(0)} step={step} label="Width" />);
  await waitFor(() => expect(image()).toHaveAttribute('src', 'asset:///drawings/one.webp'));
  await loaded('one');
  view.rerender(<StepDrawing run={run(1, 2)} step={step} label="Width" />);
  await waitFor(() => expect(measuringDrawingsGet).toHaveBeenCalledTimes(2));
  expect(image()).toHaveAttribute('src', 'asset:///drawings/one.webp');
  await act(async () => { resolve(front('two')); });
  expect(image()).toHaveAttribute('src', 'asset:///drawings/one.webp');
  await loaded('two');
  await waitFor(() => expect(image()).toHaveAttribute('src', 'asset:///drawings/two.webp'));
});

test('ucf_c7c_a_higher_snapshot_revision_without_drawings_change_reuses_the_read', async () => {
  globalThis.Image = FakeImage as unknown as typeof Image;
  vi.mocked(measuringDrawingsGet).mockResolvedValue(front('one'));
  const view = render(<StepDrawing run={run(0)} step={step} label="Width" />);
  await waitFor(() => expect(image()).toHaveAttribute('src', 'asset:///drawings/one.webp'));
  view.rerender(<StepDrawing run={run(0, 2)} step={step} label="Width" />);
  await act(async () => undefined);
  expect(measuringDrawingsGet).toHaveBeenCalledTimes(1);
});
