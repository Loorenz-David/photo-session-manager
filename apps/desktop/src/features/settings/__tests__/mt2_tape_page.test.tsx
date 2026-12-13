/**
 * MT2·C12 — Settings › Tape (`plans/MT2_mac_measuring.md` U3; book 10I MC-MT5 "Settings › Tape", MC-MT9). The drawer
 * at `<SettingsPage />` (the `t1_settings_drawer` harness) and `TapePage` with the measuring services mocked.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/measuring', async () => (await import('@/features/measuring/__tests__/serviceMock')).measuringMock());
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn().mockResolvedValue({ user: [], built_in: [] }) }));
vi.mock('../CameraSection', () => ({ CameraSection: () => <h2>Camera</h2> }));
vi.mock('../StockSection', () => ({ StockSection: () => <p>Stock for new products</p> }));
vi.mock('../StorageSection', () => ({ StorageSection: () => <h2>Storage</h2> }));
vi.mock('../PricingSection', () => ({ PricingSection: () => <h2>Pricing</h2> }));
vi.mock('../ResearchSection', () => ({ ResearchSection: () => <h2>Research</h2> }));
vi.mock('../WriterSection', () => ({ WriterSection: () => <h2>Writer</h2> }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { getSettings, type Settings } from '@/services/settings';
import { tapeCandidates, tapeChoose, tapeForget, tapeGet, tapeScan, type TapeCandidate } from '@/services/measuring';
import { resetMeasuringEvents } from '@/features/measuring/__tests__/serviceMock';
import { tapeOf } from '@/features/measuring/__tests__/fixtures';
import { SettingsPage } from '../SettingsPage';
import { TapePage } from '../TapePage';

const SETTINGS = {
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
  document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc',
  preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
  output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
  effective_preview_delay_s: 15, theme: 'light', sku_prefix: null, integration: null, research: {},
} as unknown as Settings;

const CHOSEN = 'a1b2c3d4e5f60708';
const candidate = (partial: Partial<TapeCandidate>): TapeCandidate => ({ device_id: null, name: 'T1M', model: null, battery: null, keyboard_mode: false, ...partial } as TapeCandidate);

beforeEach(() => { vi.mocked(getSettings).mockResolvedValue(SETTINGS); });
afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); });

describe('MT2·C12 Settings › Tape', () => {
  it('mt2_c12a_tape_is_listed_after_dimensions_and_scans_while_shown', async () => {
    vi.mocked(tapeGet).mockResolvedValue(tapeOf({ status: 'disconnected', reason: 'not_chosen', device_id: null, name: null, battery: null, text: 'No tape chosen — pick one in Settings › Tape' }));
    vi.mocked(tapeCandidates).mockResolvedValue([]);
    render(<SettingsPage />);
    const nav = await screen.findByRole('navigation', { name: 'Settings sections' });
    const names = within(nav).getAllByRole('button').map(button => button.textContent);
    expect(names.indexOf('Tape')).toBe(names.indexOf('Dimensions') + 1);
    expect(tapeScan).not.toHaveBeenCalled();
    fireEvent.click(within(nav).getByRole('button', { name: 'Tape' }));
    await waitFor(() => expect(tapeScan).toHaveBeenCalledWith(true));
    expect(tapeScan).toHaveBeenCalledTimes(1);
    expect(document.querySelector('[data-section="tape"]')).toHaveAttribute('data-active', 'true');
    fireEvent.click(within(screen.getByRole('navigation', { name: 'Settings sections' })).getByRole('button', { name: 'Capture One' }));
    await waitFor(() => expect(tapeScan).toHaveBeenLastCalledWith(false));
    expect(tapeScan).toHaveBeenCalledTimes(2);
  });

  it('mt2_c12b_the_chosen_tape_first_then_the_candidates', async () => {
    vi.mocked(tapeGet).mockResolvedValue(tapeOf({ status: 'connected', device_id: CHOSEN, name: 'T1M', battery: 82, text: 'Connected' }));
    vi.mocked(tapeCandidates).mockResolvedValue([
      // The chosen tape seen while it still advertised (its model), not listed again.
      candidate({ device_id: CHOSEN, name: 'T1M', model: 'T1M 16 ft', battery: 82 }),
      candidate({ device_id: '1111111111111111', name: 'T1M', model: 'T1M 25 ft', battery: 70 }),
      candidate({ device_id: null, name: 'REEKON T1M [HID]', keyboard_mode: true }),
    ]);
    render(<TapePage active />);
    const chosen = await screen.findByRole('list', { name: 'Chosen tape' });
    await waitFor(() => expect(within(chosen).getByText('T1M 16 ft · Connected · 82%')).toBeInTheDocument());
    expect(within(chosen).getByText('T1M')).toBeInTheDocument();
    expect(within(chosen).getByRole('button', { name: /^Forget/ })).toHaveTextContent('Forget');
    const nearby = screen.getByRole('list', { name: 'Nearby' });
    const items = within(nearby).getAllByRole('listitem');
    expect(items).toHaveLength(2);
    expect(items[0]).toHaveTextContent('T1MT1M 25 ft · 70%');
    expect(within(items[0]).getByRole('button', { name: /Use this tape/ })).toHaveTextContent('Use this tape');
    expect(items[1]).toHaveTextContent('REEKON T1M [HID]In keyboard mode — switch it to APP');
    expect(within(items[1]).queryByRole('button', { name: /Use this tape/ })).toBeNull();
    // The chosen tape is listed first, above the candidates.
    expect(chosen.compareDocumentPosition(nearby) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(screen.queryByText('No tape found nearby. Wake the tape with a press.')).toBeNull();
    cleanup();

    vi.mocked(tapeCandidates).mockResolvedValue([]);
    render(<TapePage active />);
    expect(await screen.findByText('No tape found nearby. Wake the tape with a press.')).toBeInTheDocument();
  });

  it('mt2_c12c_use_this_tape_and_forget', async () => {
    vi.mocked(tapeGet).mockResolvedValue(tapeOf({ status: 'connected', device_id: CHOSEN, name: 'T1M', battery: 82, text: 'Connected' }));
    vi.mocked(tapeCandidates).mockResolvedValue([candidate({ device_id: '1111111111111111', name: 'Shop tape', model: 'T1M 25 ft', battery: 70 })]);
    vi.mocked(tapeChoose).mockResolvedValue(tapeOf({ status: 'connecting', device_id: '1111111111111111', name: 'Shop tape', text: 'Connecting…' }));
    vi.mocked(tapeForget).mockResolvedValue(tapeOf({ status: 'disconnected', reason: 'not_chosen', device_id: null, name: null, battery: null, text: 'No tape chosen — pick one in Settings › Tape' }));
    render(<TapePage active />);
    fireEvent.click(await screen.findByRole('button', { name: /Use this tape/ }));
    expect(tapeChoose).toHaveBeenCalledWith('1111111111111111', 'Shop tape');
    await act(async () => undefined);
    fireEvent.click(await screen.findByRole('button', { name: /^Forget/ }));
    expect(tapeForget).toHaveBeenCalledTimes(1);
    await waitFor(() => expect(screen.queryByRole('list', { name: 'Chosen tape' })).toBeNull());
  });
});
