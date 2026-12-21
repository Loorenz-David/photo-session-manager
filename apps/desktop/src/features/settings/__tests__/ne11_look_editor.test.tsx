/**
 * NE11·C2, C3, C8 (`plans/NE11_looks_settings.md`; book `10K` §The adjustment set, §Design 2, §Design 4; `10M` MC-ND8
 * §1, §2): the look editor (tabs, groups, every registered control once per tab, a release saves the look), the curve
 * editor and its core mechanism `movePoint`, the reference photo's Before / After and its picker, and the editor's
 * "Colour ranges, curves, detail ›" opening Settings › Looks on the photo's look.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { DevelopControl, DevelopView } from '@/services/develop';

vi.mock('@/services/looks', () => ({
  looksList: vi.fn(), lookGet: vi.fn(), baselinesList: vi.fn(), lookCreate: vi.fn(), lookRename: vi.fn(), lookSave: vi.fn(),
  lookDuplicate: vi.fn(), lookRemove: vi.fn(), lookSetReference: vi.fn(), lookMatch: vi.fn(), lookClearMatch: vi.fn(),
}));
vi.mock('@/services/develop', async importOriginal => ({
  ...await importOriginal<typeof import('@/services/develop')>(),
  developControls: vi.fn(), developAdjust: vi.fn(), developInteractive: vi.fn(), developSetLook: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({ ...await importOriginal<typeof import('@/services/sessions')>(), activeSession: vi.fn(), previewUrl: (path: string) => `asset:${path}` }));
vi.mock('@/services/photos', async importOriginal => ({ ...await importOriginal<typeof import('@/services/photos')>(), getSessionView: vi.fn() }));
vi.mock('@/lib/routes', async importOriginal => ({ ...await importOriginal<typeof import('@/lib/routes')>(), goTo: vi.fn() }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn().mockResolvedValue({ user: [], built_in: [] }) }));
vi.mock('../CameraSection', () => ({ CameraSection: () => <h2>Camera</h2> }));
vi.mock('../StockSection', () => ({ StockSection: () => <p>Stock for new products</p> }));
vi.mock('../StorageSection', () => ({ StorageSection: () => <h2>Storage</h2> }));
vi.mock('../PricingSection', () => ({ PricingSection: () => <h2>Pricing</h2> }));
vi.mock('../ResearchSection', () => ({ ResearchSection: () => <h2>Research</h2> }));
vi.mock('../WriterSection', () => ({ WriterSection: () => <h2>Writer</h2> }));
vi.mock('../TemplatesSection', () => ({ TemplatesSection: () => <h2>Shooting templates</h2> }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { developControls } from '@/services/develop';
import { baselinesList, lookGet, lookSave, lookSetReference, looksList, type LookView } from '@/services/looks';
import { getSessionView, type SessionView } from '@/services/photos';
import { activeSession, type Session } from '@/services/sessions';
import { getSettings, type Settings } from '@/services/settings';
import { goTo } from '@/lib/routes';
import { LookSection } from '@/features/compose/LookSection';
import { SettingsPage } from '../SettingsPage';
import { movePoint } from '../looks/CurveEditor';
import { LookEditor } from '../looks/LookEditor';
import { LookPreview } from '../looks/LookPreview';

/** The schema-1 registry as `develop_controls` answers it (MC-ND8 §2, `crates/core/src/mechanisms/develop.rs`). */
const CONTROLS: DevelopControl[] = [
  { id: 'exposure', unit: '1/100 EV', min: -500, max: 500, default: 0 },
  { id: 'temperature', unit: 'K', min: 2000, max: 15000, default: null },
  { id: 'tint', unit: '1/10', min: -1500, max: 1500, default: null },
  { id: 'contrast', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'brightness', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'highlights', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'shadows', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'black', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'white', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'saturation', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'vibrance', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'curve_rgb', unit: '0..1000 point', min: 0, max: 1000, default: [] },
  { id: 'curve_r', unit: '0..1000 point', min: 0, max: 1000, default: [] },
  { id: 'curve_g', unit: '0..1000 point', min: 0, max: 1000, default: [] },
  { id: 'curve_b', unit: '0..1000 point', min: 0, max: 1000, default: [] },
  { id: 'curve_luma', unit: '0..1000 point', min: 0, max: 1000, default: [] },
  { id: 'colour_balance', unit: 'whole step', min: -100, max: 100, default: { shadows: [0, 0, 0], midtones: [0, 0, 0], highlights: [0, 0, 0] } },
  { id: 'colour_editor', unit: 'hue degree; whole step', min: -100, max: 359, default: [] },
  { id: 'sharpening_amount', unit: 'step', min: 0, max: 1000, default: 0 },
  { id: 'sharpening_radius', unit: '1/100 px', min: 10, max: 500, default: 100 },
  { id: 'sharpening_threshold', unit: '1/10', min: 0, max: 100, default: 0 },
  { id: 'noise_luma', unit: 'step', min: 0, max: 100, default: 0 },
  { id: 'noise_colour', unit: 'step', min: 0, max: 100, default: 0 },
  { id: 'noise_detail', unit: 'step', min: 0, max: 100, default: 0 },
  { id: 'moire', unit: 'step', min: 0, max: 100, default: 0 },
];

// jsdom has no PointerEvent: without one a fired pointer event carries no position (the curve reads clientX / clientY).
if (typeof window.PointerEvent === 'undefined') {
  class TestPointerEvent extends MouseEvent {}
  window.PointerEvent = TestPointerEvent as unknown as typeof PointerEvent;
}

const look = (over: Partial<LookView> = {}): LookView => ({
  id: 5, name: 'Main shot', revision: { rev: 2, global: {}, subject: {}, background: {} }, matched: 'none',
  where_used: { places: [], photos: 0 }, reference_photo_id: null, ...over,
});
const SPARE = look({ id: 9, name: 'Spare' });

beforeEach(() => {
  vi.mocked(developControls).mockResolvedValue(CONTROLS);
  vi.mocked(lookSave).mockImplementation(async (id: number) => look({ id }));
  vi.mocked(looksList).mockResolvedValue([look(), SPARE]);
  vi.mocked(baselinesList).mockResolvedValue([]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

const tab = (name: string) => within(screen.getByRole('group', { name: 'Apply to' })).getByRole('button', { name });

describe('NE11·C2 the look editor', () => {
  it('ne11_c2a_tabs_groups_and_every_registered_control_once_per_tab', async () => {
    render(<LookEditor look={look()} />);
    await screen.findByRole('group', { name: 'Light' });
    expect(within(screen.getByRole('group', { name: 'Apply to' })).getAllByRole('button').map(button => button.textContent))
      .toEqual(['Global', 'Subject', 'Background']);
    expect([...document.querySelectorAll('.adjust-group-title')].map(title => title.textContent)).toEqual(['Light', 'Colour', 'Detail', 'Lens']);
    const sliders = (group: string) => within(screen.getByRole('group', { name: group })).getAllByRole('slider')
      .filter(input => input.closest('.adjust-slider')).map(input => (input as HTMLInputElement).labels?.[0]?.textContent);
    expect(sliders('Light')).toEqual(['Exposure', 'Contrast', 'Brightness', 'Highlights', 'Shadows', 'Black level', 'White level']);
    expect(sliders('Colour')).toEqual(['Temperature', 'Tint', 'Saturation', 'Vibrance']);
    const colour = screen.getByRole('group', { name: 'Colour' });
    expect(within(colour).getByRole('group', { name: 'Colour balance' })).toBeInTheDocument();
    expect(within(colour).getByRole('group', { name: 'Colour ranges' })).toBeInTheDocument();
    expect(within(colour).getByRole('group', { name: 'Curves' })).toBeInTheDocument();
    expect(sliders('Detail')).toEqual(['Sharpening amount', 'Sharpening radius', 'Sharpening threshold', 'Noise luma', 'Noise colour', 'Noise detail', 'Moiré']);
    expect(within(screen.getByRole('group', { name: 'Lens' })).getByText('Lens corrections are always on')).toBeInTheDocument();
    for (const layer of ['Global', 'Subject', 'Background']) {
      fireEvent.click(tab(layer));
      expect(tab(layer)).toHaveAttribute('aria-pressed', 'true');
      for (const control of CONTROLS) expect(document.querySelectorAll(`[data-control="${control.id}"]`), `${layer} ${control.id}`).toHaveLength(1);
    }
  });

  it('ne11_c2b_subject_saturation_dragged_to_minus_20_saves_once_on_release', async () => {
    render(<LookEditor look={look()} />);
    await screen.findByRole('group', { name: 'Light' });
    fireEvent.click(tab('Subject'));
    const saturation = within(screen.getByRole('group', { name: 'Colour' })).getByLabelText('Saturation', { selector: 'input[type="range"]' });
    fireEvent.pointerDown(saturation);
    fireEvent.change(saturation, { target: { value: '-10' } });
    fireEvent.change(saturation, { target: { value: '-20' } });
    expect(lookSave).not.toHaveBeenCalled();
    fireEvent.pointerUp(window);
    await waitFor(() => expect(lookSave).toHaveBeenCalledTimes(1));
    expect(lookSave).toHaveBeenCalledWith(5, 'subject', { saturation: -20 });
  });

  it('ne11_c2c_a_curve_holds_five_points_and_a_point_stops_before_its_neighbour', async () => {
    render(<LookEditor look={look()} />);
    const curve = await screen.findByRole('group', { name: 'Curve, RGB' });
    curve.getBoundingClientRect = () => ({ left: 0, top: 0, width: 100, height: 100, right: 100, bottom: 100, x: 0, y: 0, toJSON: () => ({}) });
    const press = (x: number, y: number) => { fireEvent.pointerDown(curve, { clientX: x, clientY: y }); fireEvent.pointerUp(window); };
    press(10, 80); press(30, 60); press(50, 50); press(70, 40); press(90, 20);
    expect(curve).toHaveAttribute('data-points', '5');
    await waitFor(() => expect(lookSave).toHaveBeenCalledTimes(5));
    press(95, 10);
    expect(curve).toHaveAttribute('data-points', '5');
    expect(lookSave).toHaveBeenCalledTimes(5);
    // Point 2 (x 300) dragged past point 3 (x 500).
    fireEvent.pointerDown(screen.getByRole('button', { name: 'Point 2: 300, 400' }));
    fireEvent.pointerMove(window, { clientX: 80, clientY: 60 });
    expect(lookSave).toHaveBeenCalledTimes(5);
    fireEvent.pointerUp(window);
    await waitFor(() => expect(lookSave).toHaveBeenCalledTimes(6));
    expect(lookSave).toHaveBeenLastCalledWith(5, 'global', {
      curve_rgb: [{ x: 100, y: 200 }, { x: 499, y: 400 }, { x: 500, y: 500 }, { x: 700, y: 600 }, { x: 900, y: 800 }],
    });
  });
});

describe('NE11 core mechanism movePoint (MC-ND8 §2)', () => {
  const points = [{ x: 100, y: 100 }, { x: 400, y: 500 }, { x: 800, y: 900 }];
  it('ne11_movepoint_stops_one_unit_before_each_neighbour', () => {
    expect(movePoint(points, 1, { x: 950, y: 500 })[1]).toEqual({ x: 799, y: 500 });
    expect(movePoint(points, 1, { x: 20, y: 500 })[1]).toEqual({ x: 101, y: 500 });
  });
  it('ne11_movepoint_ends_stay_within_0_and_1000_and_y_is_clamped', () => {
    expect(movePoint(points, 0, { x: -40, y: -5 })[0]).toEqual({ x: 0, y: 0 });
    expect(movePoint(points, 2, { x: 1200, y: 1300 })[2]).toEqual({ x: 1000, y: 1000 });
  });
  it('ne11_movepoint_keeps_the_others_and_at_most_five_points', () => {
    expect(movePoint(points, 1, { x: 450.6, y: 520.4 })).toEqual([{ x: 100, y: 100 }, { x: 451, y: 520 }, { x: 800, y: 900 }]);
    const six = [0, 1, 2, 3, 4, 5].map(i => ({ x: i * 100, y: i * 100 }));
    expect(movePoint(six, 0, { x: 0, y: 50 })).toHaveLength(5);
    expect(movePoint(points, 7, { x: 1, y: 1 })).toEqual(points);
  });
});

describe('NE11·C3 the reference photo', () => {
  const reference = { photo_id: 44, original: null, before: { url: 'psm-img://photo/44/aaaaaaaaaaaa', render12: 'aaaaaaaaaaaa' }, after: { url: 'psm-img://photo/44/bbbbbbbbbbbb', render12: 'bbbbbbbbbbbb' } };

  it('ne11_c3a_before_and_after_show_the_addresses_of_look_get', async () => {
    const withReference = look({ reference_photo_id: 44 });
    vi.mocked(lookGet).mockResolvedValue({ look: withReference, reference });
    render(<LookPreview look={withReference} />);
    fireEvent.click(screen.getByRole('button', { name: 'Before' }));
    expect(await screen.findByRole('img', { name: 'Reference photo, before the look' })).toHaveAttribute('src', 'psm-img://photo/44/aaaaaaaaaaaa');
    fireEvent.click(screen.getByRole('button', { name: 'After' }));
    expect(screen.getByRole('img', { name: 'Reference photo, with the look' })).toHaveAttribute('src', 'psm-img://photo/44/bbbbbbbbbbbb');
    expect(lookGet).toHaveBeenCalledWith(5);
  });

  it('ne11_c3b_change_reference_photo_sets_the_chosen_photo', async () => {
    vi.mocked(activeSession).mockResolvedValue({ id: 3 } as Session);
    const photo = (id: number, position: number) => ({ id, session_id: 3, position, thumbnail_path: `/thumbs/${id}.jpg` });
    vi.mocked(getSessionView).mockResolvedValue({ session: { id: 3 }, item: null, photos: [photo(101, 1), photo(102, 2)], rev: 1 } as unknown as SessionView);
    vi.mocked(lookSetReference).mockResolvedValue(look({ reference_photo_id: 102 }));
    render(<LookPreview look={look()} />);
    fireEvent.click(screen.getByRole('button', { name: 'Change reference photo…' }));
    fireEvent.click(await screen.findByRole('listitem', { name: 'Photo 2' }));
    await waitFor(() => expect(lookSetReference).toHaveBeenCalledWith(5, 102));
    expect(lookSetReference).toHaveBeenCalledTimes(1);
  });
});

describe('NE11·C8 the editor opens Settings › Looks', () => {
  it('ne11_c8a_colour_ranges_curves_detail_opens_looks_on_the_photos_look', async () => {
    vi.mocked(getSettings).mockResolvedValue({
      camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
      document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc',
      preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
      output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
      effective_preview_delay_s: 15, theme: 'light', sku_prefix: null, integration: null, research: {},
      development: { source: 'native', shadow_previews: true, main_look: null, condition_look: null },
    } as unknown as Settings);
    const view: DevelopView = {
      photo_id: 1, source: 'native', native_preview: '/previews/1/native-a-b.jpg', capture_one_preview: null, render12: 'b', stale: false,
      look: { id: 9, name: 'Spare', origin: 'picked', shot_name: null }, by_hand: false, pin_state: 'following',
      controls: { global: {}, subject: {}, background: {} },
    } as DevelopView;
    render(<LookSection view={view} looks={[{ id: 5, name: 'Main shot' }, { id: 9, name: 'Spare' }]} nativeShown tag={null} others={[]} />);
    fireEvent.click(screen.getByRole('button', { name: 'Adjust this photo…' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Colour ranges, curves, detail ›' }));
    expect(goTo).toHaveBeenCalledWith('#/settings');
    cleanup();
    render(<SettingsPage />);
    const editor = await screen.findByRole('region', { name: 'Look Spare' });
    expect(editor).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Looks' })).toBeInTheDocument();
    expect(within(screen.getByRole('listitem', { name: 'Spare' })).getByRole('button', { name: /^Spare/ })).toHaveAttribute('aria-current', 'true');
  });
});
