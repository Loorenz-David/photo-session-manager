/**
 * SC8·C1(a), C2(a)–C2(d) (`plans/SC8_studio_set_page.md`; book `10L` §Design, SR17; `10M` MC-SR6a, MC-SR7 §1, §5, N14):
 * Settings › Studio set listed after Looks with its four cards in order; the Wide plate card (time, Retake / Take wide
 * plate, arming in the open session and cancelling, no session open) and the outline editor's save over the plate's
 * picture; SC8·C7(a): the Advanced fields (a threshold saved, Reset to defaults).
 * The services are mocked at their modules; the page reads through `lib/query`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

vi.mock('@/services/studio', () => ({
  studioGet: vi.fn(), plateArm: vi.fn(), plateArmCancel: vi.fn(), studioSetOutline: vi.fn(), onStudioChanged: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...await importOriginal<typeof import('@/services/sessions')>(), activeSession: vi.fn(), previewUrl: (path: string) => `asset:${path}`,
}));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
// The other Settings pages are not under test here.
vi.mock('../LegacyPages', () => ({ LegacyPages: () => null, DRAWINGS_KEY_REFUSED: '', STYLES_UNREADABLE: '' }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));

import { getSettings, saveSettings, type Settings } from '@/services/settings';
import { activeSession, type Session } from '@/services/sessions';
import { plateArm, plateArmCancel, studioGet, studioSetOutline, type StudioView } from '@/services/studio';
import { openSettingsSection } from '../SettingsNav';
import { SettingsPage } from '../SettingsPage';
import { STUDIO_DEFAULTS, StudioAdvanced } from '../studio/StudioSetPage';
import { WidePlateCard } from '../studio/WidePlateCard';

// jsdom has no PointerEvent (as in the editor's harness): a mouse event with the pointer's fields.
if (!('PointerEvent' in window)) {
  class PointerEventPolyfill extends MouseEvent {
    readonly pointerId: number;
    readonly isPrimary: boolean;
    constructor(type: string, init: PointerEventInit = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 1;
      this.isPrimary = init.isPrimary ?? true;
    }
  }
  Object.assign(window, { PointerEvent: PointerEventPolyfill });
}

/** 09:12 on the Mac's clock. */
const TAKEN = new Date(2026, 11, 21, 9, 12).getTime();

function view(over: { plate?: boolean; armed?: boolean; region?: [number, number][] | null } = {}): StudioView {
  const set = { id: 1, name: 'Studio', active: true, methods: ['surround'], set_region: over.region ?? null, reference_white: [0.9, 0.9, 0.9] as [number, number, number], even_background: false };
  return {
    set, sets: [set],
    wide_plate: over.plate === false ? { state: 'missing', taken_at: null, preview_path: null } : { state: 'present', taken_at: TAKEN, preview_path: '/data/plates/1/5-analysis-abc.png' },
    armed: over.armed ?? false, armed_session_id: over.armed ? 7 : null, roller_kinds: [], contact_shadow: null,
  };
}

/** The stage of the outline editor measures 400 × 300 at (10, 20) in the window. */
const STAGE = { left: 10, top: 20, width: 400, height: 300 };

beforeEach(() => {
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    if (this.matches('.outline-stage')) {
      return { ...STAGE, right: STAGE.left + STAGE.width, bottom: STAGE.top + STAGE.height, x: STAGE.left, y: STAGE.top, toJSON: () => ({}) } as DOMRect;
    }
    return { left: 0, top: 0, width: 0, height: 0, right: 0, bottom: 0, x: 0, y: 0, toJSON: () => ({}) } as DOMRect;
  });
  vi.mocked(activeSession).mockResolvedValue({ id: 7 } as Session);
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.resetAllMocks(); });

it('sc8_c1a_studio_set_is_listed_after_looks_with_its_four_cards', async () => {
  vi.mocked(getSettings).mockResolvedValue({ research: null } as unknown as Settings);
  vi.mocked(studioGet).mockResolvedValue(view());
  openSettingsSection('studio-set');
  render(<SettingsPage />);
  const nav = await screen.findByRole('button', { name: 'Studio set' });
  const labels = within(nav.closest('nav') ?? document.body).getAllByRole('button').map(b => b.textContent);
  expect(labels.indexOf('Studio set')).toBe(labels.indexOf('Looks') + 1);
  await screen.findByRole('region', { name: 'Wide plate' });
  const cards = screen.getAllByRole('region').map(card => card.getAttribute('aria-label'));
  expect(cards).toEqual(['Wide plate', 'Rollers', 'Removing rollers', 'Background']);
});

it('sc8_c2a_the_wide_plate_with_its_time_and_retake', async () => {
  render(<WidePlateCard studio={view()} sessionId={7} />);
  const card = screen.getByRole('region', { name: 'Wide plate' });
  expect(within(card).getByText('Wide plate · 09:12')).toBeInTheDocument();
  expect(within(card).getByRole('button', { name: 'Retake wide plate' })).toBeEnabled();
  expect(within(card).getByRole('button', { name: 'Edit outline…' })).toBeEnabled();
  expect(within(card).getByText('Rollers are removed from the surrounding floor on every shot. Retake the wide plate when the lights or the paper change.')).toBeInTheDocument();
  // No row per template shot: the card's only list-like content is the one plate line.
  expect(within(card).queryAllByRole('listitem')).toHaveLength(0);
  expect(within(card).queryByText(/Take clean plate|No plate yet|Camera moved/)).toBeNull();
});

it('sc8_c2b_outline_point_dragged_and_added_then_saved_as_fractions', async () => {
  vi.mocked(studioSetOutline).mockResolvedValue(view({ region: [[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]] }));
  render(<WidePlateCard studio={view({ region: [[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]] })} sessionId={7} />);
  fireEvent.click(screen.getByRole('button', { name: 'Edit outline…' }));
  const dialog = await screen.findByRole('dialog', { name: "The set's outline" });
  // The points are drawn over the wide plate's own picture.
  expect(within(dialog).getByRole('img', { name: 'Wide plate' })).toHaveAttribute('src', 'asset:/data/plates/1/5-analysis-abc.png');
  const handles = () => [...dialog.querySelectorAll<HTMLElement>('.perspective-handle')];
  await waitFor(() => expect(handles()).toHaveLength(4));
  // Point 1 (40, 30 in the stage) dragged to (80, 60): fractions (0.2, 0.2).
  const client = (x: number, y: number) => ({ clientX: STAGE.left + x, clientY: STAGE.top + y });
  fireEvent(handles()[0], new PointerEvent('pointerdown', { pointerId: 2, isPrimary: true, button: 0, ...client(40, 30), bubbles: true }));
  fireEvent(handles()[0], new PointerEvent('pointermove', { pointerId: 2, isPrimary: true, ...client(80, 60), bubbles: true }));
  fireEvent(handles()[0], new PointerEvent('pointerup', { pointerId: 2, isPrimary: true, ...client(80, 60), bubbles: true }));
  // A click on the right edge (x = 360) half way down (y = 150) adds a point there, after point 2.
  fireEvent.click(dialog.querySelector('.outline-stage')!, client(360, 150));
  await waitFor(() => expect(handles()).toHaveLength(5));
  fireEvent.click(within(dialog).getByRole('button', { name: 'Save' }));
  await waitFor(() => expect(studioSetOutline).toHaveBeenCalledTimes(1));
  expect(studioSetOutline).toHaveBeenCalledWith([[0.2, 0.2], [0.9, 0.1], [0.9, 0.5], [0.9, 0.9], [0.1, 0.9]]);
});

it('sc8_c2c_no_wide_plate_yet', () => {
  render(<WidePlateCard studio={view({ plate: false })} sessionId={7} />);
  const card = screen.getByRole('region', { name: 'Wide plate' });
  expect(within(card).getByText('No wide plate yet')).toBeInTheDocument();
  expect(within(card).getByRole('button', { name: 'Take wide plate' })).toBeEnabled();
  expect(within(card).queryByRole('button', { name: 'Retake wide plate' })).toBeNull();
  expect(within(card).getByRole('button', { name: 'Edit outline…' })).toBeDisabled();
});

it('sc8_c2d_arming_in_the_open_session_cancelling_and_no_session', async () => {
  vi.mocked(plateArm).mockResolvedValue(view({ armed: true }));
  vi.mocked(plateArmCancel).mockResolvedValue(view());
  const { rerender } = render(<WidePlateCard studio={view()} sessionId={7} />);
  fireEvent.click(screen.getByRole('button', { name: 'Retake wide plate' }));
  await waitFor(() => expect(plateArm).toHaveBeenCalledExactlyOnceWith(7));
  // `studioGet` then reports the arm.
  rerender(<WidePlateCard studio={view({ armed: true })} sessionId={7} />);
  const armed = screen.getByRole('button', { name: 'Next shot is the wide plate…' });
  fireEvent.click(armed);
  await waitFor(() => expect(plateArmCancel).toHaveBeenCalledExactlyOnceWith());
  expect(plateArm).toHaveBeenCalledTimes(1);
  // No session open.
  rerender(<WidePlateCard studio={view()} sessionId={null} />);
  expect(screen.getByRole('button', { name: 'Retake wide plate' })).toBeDisabled();
  expect(screen.getByText('Open a session to take it')).toBeInTheDocument();
});

it('sc8_c7a_advanced_threshold_saved_then_reset_to_defaults', async () => {
  const stored = { ...STUDIO_DEFAULTS, registration: { ...STUDIO_DEFAULTS.registration } };
  vi.mocked(saveSettings).mockResolvedValue({ studio: stored } as unknown as Settings);
  render(<StudioAdvanced studio={stored} />);
  fireEvent.click(screen.getByRole('button', { name: 'Advanced' }));
  const field = await screen.findByLabelText('Largest alignment error (px)');
  expect(field).toHaveValue('1');
  fireEvent.change(field, { target: { value: '0.8' } });
  fireEvent.blur(field);
  await waitFor(() => expect(saveSettings).toHaveBeenCalledTimes(1));
  expect(saveSettings).toHaveBeenLastCalledWith({ studio: { registration: { max_rms_px: 0.8 } } });
  fireEvent.click(screen.getByRole('button', { name: 'Reset to defaults' }));
  await waitFor(() => expect(saveSettings).toHaveBeenCalledTimes(2));
  expect(saveSettings).toHaveBeenLastCalledWith({
    studio: {
      registration: { min_features: 40, min_inliers: 40, min_inlier_ratio: 0.5, max_rms_px: 1.0, reproj_px: 2.0, iterations: 2000 },
      surround: { max_texture: 0.015 },
    },
  });
});
