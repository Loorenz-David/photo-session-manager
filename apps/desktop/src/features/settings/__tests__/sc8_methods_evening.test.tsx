/**
 * SC8·C4(a), C4(b), C5(a), C5(b) (`plans/SC8_studio_set_page.md`; book `10L` SR11, SR14, SR17, MC-SR5, N14): the removal
 * methods (Surrounding floor the only active one; the later ones disabled; nothing to reorder), the contact-shadow
 * calibration (at least three photos), Even background, and the reference white (Measure, Set…, no wide plate).
 * The services are mocked at their modules.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

vi.mock('@/services/studio', () => ({
  studioSetMethods: vi.fn(), contactShadowCalibrate: vi.fn(), studioSetEvenBackground: vi.fn(), referenceWhiteMeasure: vi.fn(),
  studioSetReferenceWhite: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...await importOriginal<typeof import('@/services/sessions')>(), activeSession: vi.fn(), previewUrl: (path: string) => `asset:${path}`,
}));
vi.mock('@/services/photos', async importOriginal => ({ ...await importOriginal<typeof import('@/services/photos')>(), getSessionView: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { getSessionView, type SessionView } from '@/services/photos';
import { activeSession, type Session } from '@/services/sessions';
import {
  contactShadowCalibrate, referenceWhiteMeasure, studioSetEvenBackground, studioSetMethods, studioSetReferenceWhite, type StudioView,
} from '@/services/studio';
import { EveningCard } from '../studio/EveningCard';
import { MethodsCard } from '../studio/MethodsCard';

function view(over: { plate?: boolean; even?: boolean; shadow?: StudioView['contact_shadow'] } = {}): StudioView {
  const set = { id: 1, name: 'Studio', active: true, methods: ['surround'], set_region: null, reference_white: [0.9, 0.9, 0.9] as [number, number, number], even_background: over.even ?? false };
  return {
    set, sets: [set], wide_plate: over.plate === false ? { state: 'missing', taken_at: null, preview_path: null } : { state: 'present', taken_at: 1, preview_path: null },
    armed: false, armed_session_id: null, roller_kinds: [], contact_shadow: over.shadow ?? null,
  };
}

beforeEach(() => {
  vi.mocked(activeSession).mockResolvedValue({ id: 3 } as Session);
  vi.mocked(getSessionView).mockResolvedValue({
    session: { id: 3 }, item: null, rev: 1,
    photos: [201, 202, 203, 204].map((id, i) => ({ id, session_id: 3, position: i + 1, thumbnail_path: `/thumbs/${id}.jpg` })),
  } as unknown as SessionView);
});
afterEach(() => { cleanup(); vi.resetAllMocks(); });

it('sc8_c4a_surrounding_floor_active_later_methods_disabled_nothing_to_move', () => {
  render(<MethodsCard methods={['surround']} />);
  const methods = screen.getByRole('list', { name: 'Methods' });
  const surround = within(methods).getByRole('listitem', { name: 'Surrounding floor' });
  expect(surround).not.toHaveAttribute('aria-disabled');
  expect(within(surround).getByText('On')).toBeInTheDocument();
  for (const name of ['Clean plate per shot', 'AI fill']) {
    const row = within(methods).getByRole('listitem', { name });
    expect(row).toHaveAttribute('aria-disabled', 'true');
    expect(within(row).getByText('Later')).toBeInTheDocument();
  }
  expect(within(methods).getAllByRole('listitem').map(row => row.getAttribute('aria-label'))).toEqual(['Surrounding floor', 'Clean plate per shot', 'AI fill']);
  expect(within(methods).queryAllByRole('button')).toHaveLength(0);
  expect(studioSetMethods).not.toHaveBeenCalled();
});

it('sc8_c4b_contact_shadow_needs_three_photos', async () => {
  vi.mocked(contactShadowCalibrate).mockResolvedValue(view({ shadow: { radius_px: 12.4, density: 0.3, rev: 1 } }));
  render(<MethodsCard methods={['surround']} contactShadow={null} />);
  expect(screen.getByRole('status')).toHaveTextContent(/^Not calibrated$/);
  fireEvent.click(screen.getByRole('button', { name: 'Calibrate (3 shots)…' }));
  const dialog = await screen.findByRole('dialog', { name: 'Calibrate the contact shadow' });
  fireEvent.click(await within(dialog).findByRole('button', { name: 'Photo 1' }));
  fireEvent.click(within(dialog).getByRole('button', { name: 'Photo 3' }));
  expect(within(dialog).getByRole('button', { name: 'Calibrate' })).toBeDisabled();
  expect(within(dialog).getByText('Choose at least three')).toBeInTheDocument();
  fireEvent.click(within(dialog).getByRole('button', { name: 'Photo 4' }));
  expect(within(dialog).queryByText('Choose at least three')).toBeNull();
  fireEvent.click(within(dialog).getByRole('button', { name: 'Calibrate' }));
  await waitFor(() => expect(contactShadowCalibrate).toHaveBeenCalledExactlyOnceWith([201, 203, 204]));
  // After the calibration the card shows its strength and radius.
  await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent(/^Contact shadow: 30 % · 12 px$/));
});

it('sc8_c5a_even_background_switched_on', async () => {
  vi.mocked(studioSetEvenBackground).mockResolvedValue(view({ even: true }));
  render(<EveningCard studio={view()} />);
  const card = screen.getByRole('region', { name: 'Background' });
  expect(within(card).getByText('Remembered for this set. A photo can override it in the editor. Published photos keep theirs.')).toBeInTheDocument();
  const toggle = within(card).getByRole('switch', { name: 'Even background' });
  expect(toggle).toHaveAttribute('aria-checked', 'false');
  fireEvent.click(toggle);
  await waitFor(() => expect(studioSetEvenBackground).toHaveBeenCalledExactlyOnceWith(true));
});

it('sc8_c5b_reference_white_measured_set_and_no_wide_plate', async () => {
  vi.mocked(referenceWhiteMeasure).mockResolvedValue(view());
  vi.mocked(studioSetReferenceWhite).mockResolvedValue(view());
  const { rerender } = render(<EveningCard studio={view()} />);
  fireEvent.click(screen.getByRole('button', { name: 'Measure from the wide plate' }));
  await waitFor(() => expect(referenceWhiteMeasure).toHaveBeenCalledExactlyOnceWith());

  fireEvent.click(screen.getByRole('button', { name: 'Set…' }));
  const dialog = await screen.findByRole('dialog', { name: 'Set the reference white' });
  // #FFFFFF is linear (1, 1, 1); #808080 is linear 0.2158605 per channel (the sRGB curve).
  fireEvent.change(within(dialog).getByLabelText('Colour'), { target: { value: '#FF8080' } });
  fireEvent.click(within(dialog).getByRole('button', { name: 'Save' }));
  await waitFor(() => expect(studioSetReferenceWhite).toHaveBeenCalledTimes(1));
  const [white] = vi.mocked(studioSetReferenceWhite).mock.calls[0];
  expect(white[0]).toBe(1);
  expect(white[1]).toBeCloseTo(0.2158605, 6);
  expect(white[2]).toBeCloseTo(0.2158605, 6);

  rerender(<EveningCard studio={view({ plate: false })} />);
  expect(screen.getByRole('button', { name: 'Measure from the wide plate' })).toBeDisabled();
  expect(referenceWhiteMeasure).toHaveBeenCalledTimes(1);
});
