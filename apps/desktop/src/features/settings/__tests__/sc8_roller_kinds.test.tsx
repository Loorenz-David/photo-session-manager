/**
 * SC8·C3(a)–C3(c) (`plans/SC8_studio_set_page.md`; book `10L` §Design, §Domain model, SR8, MC-SR5): the Rollers card's
 * rows, the roller kind dialog's save, and Calibrate (shoot it alone)… with a refusal shown in the dialog.
 * The services are mocked at their modules; the dialog reads the open session through `lib/query`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

vi.mock('@/services/studio', () => ({ rollerKindSave: vi.fn(), rollerKindCreate: vi.fn(), rollerKindCalibrate: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({
  ...await importOriginal<typeof import('@/services/sessions')>(), activeSession: vi.fn(), previewUrl: (path: string) => `asset:${path}`,
}));
vi.mock('@/services/photos', async importOriginal => ({ ...await importOriginal<typeof import('@/services/photos')>(), getSessionView: vi.fn() }));

import { getSessionView, type SessionView } from '@/services/photos';
import { ServiceError, activeSession, type Session } from '@/services/sessions';
import { rollerKindCalibrate, rollerKindSave, type StudioView } from '@/services/studio';
import { RollerKindsCard } from '../studio/RollerKindsCard';

type RollerKind = StudioView['roller_kinds'][number];

const FELT: RollerKind = {
  id: 4, set_id: 1, name: 'Felt sliders', role: 'roller', height_mm: 60, finders: ['colour', 'location'],
  params: { colour: { hue_from: 270, hue_to: 290, min_saturation: 0.3 }, shape: { outline: [[0, 0], [10, 0], [10, -5]] }, location: null },
  threshold: 0.8, rev: 3,
};
const PADS: RollerKind = {
  id: 5, set_id: 1, name: 'Swivel pads', role: 'roller', height_mm: 24, finders: ['colour', 'shape', 'location'],
  params: { colour: null, shape: null, location: null }, threshold: null, rev: 1,
};

beforeEach(() => {
  vi.mocked(activeSession).mockResolvedValue({ id: 3 } as Session);
  vi.mocked(getSessionView).mockResolvedValue({
    session: { id: 3 }, item: null, rev: 1,
    photos: [101, 102].map((id, i) => ({ id, session_id: 3, position: i + 1, thumbnail_path: `/thumbs/${id}.jpg` })),
  } as unknown as SessionView);
});
afterEach(() => { cleanup(); vi.resetAllMocks(); });

it('sc8_c3a_each_kind_with_height_finders_and_calibration', () => {
  render(<RollerKindsCard kinds={[FELT, PADS]} />);
  const felt = screen.getByRole('listitem', { name: 'Felt sliders' });
  expect(within(felt).getByText('60 mm')).toBeInTheDocument();
  expect(within(felt).getByText('Colour')).toBeInTheDocument();
  expect(within(felt).getByText('Location under the feet')).toBeInTheDocument();
  expect(within(felt).queryByText('Shape')).toBeNull();
  expect(within(felt).getByText('Calibrated')).toBeInTheDocument();
  const pads = screen.getByRole('listitem', { name: 'Swivel pads' });
  expect(within(pads).getByText('Not calibrated')).toBeInTheDocument();
  expect(within(pads).queryByText('Calibrated')).toBeNull();
});

it('sc8_c3b_shape_toggled_on_and_height_45_saved', async () => {
  vi.mocked(rollerKindSave).mockResolvedValue({} as StudioView);
  render(<RollerKindsCard kinds={[FELT, PADS]} />);
  fireEvent.click(screen.getByRole('button', { name: 'Edit Felt sliders' }));
  const dialog = await screen.findByRole('dialog', { name: 'Felt sliders' });
  const shape = within(dialog).getByRole('button', { name: 'Shape' });
  expect(shape).toHaveAttribute('aria-pressed', 'false');
  fireEvent.click(shape);
  fireEvent.change(within(dialog).getByLabelText('Height (mm)'), { target: { value: '45' } });
  fireEvent.click(within(dialog).getByRole('button', { name: 'Save' }));
  await waitFor(() => expect(rollerKindSave).toHaveBeenCalledTimes(1));
  expect(rollerKindSave).toHaveBeenCalledWith(4, expect.objectContaining({ name: 'Felt sliders', finders: ['colour', 'shape', 'location'], height_mm: 45 }));
  // The kind's calibration travels with the save (a save is not a calibration).
  expect(vi.mocked(rollerKindSave).mock.calls[0][1].params).toEqual(FELT.params);
});

it('sc8_c3c_calibrate_with_a_photo_and_the_refusal_shown', async () => {
  const sentence = 'Shoot the roller alone, fully in the frame';
  vi.mocked(rollerKindCalibrate).mockRejectedValue(new ServiceError({ code: 'invalid_value', message: sentence, data: {} } as ConstructorParameters<typeof ServiceError>[0]));
  render(<RollerKindsCard kinds={[FELT, PADS]} />);
  fireEvent.click(screen.getByRole('button', { name: 'Edit Swivel pads' }));
  const dialog = await screen.findByRole('dialog', { name: 'Swivel pads' });
  fireEvent.click(within(dialog).getByRole('button', { name: 'Calibrate (shoot it alone)…' }));
  fireEvent.click(await within(dialog).findByRole('button', { name: 'Photo 2' }));
  fireEvent.click(within(dialog).getByRole('button', { name: 'Calibrate' }));
  await waitFor(() => expect(rollerKindCalibrate).toHaveBeenCalledExactlyOnceWith(5, 102));
  expect(await within(dialog).findByRole('alert')).toHaveTextContent(sentence);
  expect(screen.getByRole('dialog', { name: 'Swivel pads' })).toBeInTheDocument();
});
