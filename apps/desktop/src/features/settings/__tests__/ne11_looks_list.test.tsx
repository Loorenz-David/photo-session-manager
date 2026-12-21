/**
 * NE11·C1, C5, C6 (`plans/NE11_looks_settings.md`; book `10K` §Design 4, NS3; `10M` MC-ND9 §1): Settings › Looks in the
 * drawer, the looks list with where each look is used, New look / Duplicate / Remove, the default looks, and the
 * read-only Camera baseline card. The looks and settings services are mocked; the page reads through `lib/query`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/looks', () => ({
  looksList: vi.fn(), lookGet: vi.fn(), baselinesList: vi.fn(), lookCreate: vi.fn(), lookRename: vi.fn(), lookSave: vi.fn(),
  lookDuplicate: vi.fn(), lookRemove: vi.fn(), lookSetReference: vi.fn(), lookMatch: vi.fn(), lookClearMatch: vi.fn(),
}));
vi.mock('@/services/develop', async importOriginal => ({ ...await importOriginal<typeof import('@/services/develop')>(), developControls: vi.fn() }));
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
import { baselinesList, lookCreate, lookDuplicate, lookRemove, looksList, type LookView } from '@/services/looks';
import { getSettings, saveSettings, type Settings } from '@/services/settings';
import { chooseValue } from '@/test/select';
import { SettingsPage } from '../SettingsPage';
import { BaselineCard } from '../looks/BaselineCard';
import { LooksList } from '../looks/LooksList';
import { LooksPage } from '../looks/LooksPage';

const SETTINGS = {
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
  document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc',
  preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
  output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
  effective_preview_delay_s: 15, theme: 'light', sku_prefix: null, integration: null, research: {},
  development: { source: 'capture_one', shadow_previews: true, main_look: null, condition_look: null },
} as unknown as Settings;

const revision = { rev: 1, global: {}, subject: {}, background: {} };
const look = (id: number, name: string, places: { kind: string; label: string }[], photos: number): LookView => ({
  id, name, revision, matched: 'none', where_used: { places, photos }, reference_photo_id: null,
});
const MAIN = look(5, 'Main shot', [{ kind: 'template_shot', label: 'Chair · Front' }], 3);
const SPARE = look(9, 'Spare', [], 0);

beforeEach(() => {
  vi.mocked(getSettings).mockResolvedValue(SETTINGS);
  vi.mocked(looksList).mockResolvedValue([MAIN, SPARE]);
  vi.mocked(baselinesList).mockResolvedValue([]);
  vi.mocked(developControls).mockResolvedValue([]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

const row = (name: string) => screen.getByRole('listitem', { name });

describe('NE11·C1 the looks list', () => {
  it('ne11_c1a_looks_follows_shooting_templates_and_opens_the_looks_page', async () => {
    render(<SettingsPage />);
    const nav = await screen.findByRole('navigation', { name: 'Settings sections' });
    const names = within(nav).getAllByRole('button').map(button => button.textContent);
    expect(names.indexOf('Looks')).toBe(names.indexOf('Shooting templates') + 1);
    fireEvent.click(within(nav).getByRole('button', { name: 'Looks' }));
    expect(await screen.findByRole('heading', { name: 'Looks' })).toBeInTheDocument();
  });

  it('ne11_c1b_a_used_look_says_where_and_cannot_be_removed_an_unused_one_can', async () => {
    vi.mocked(lookRemove).mockResolvedValue(undefined);
    render(<LooksList looks={[MAIN, SPARE]} selected={null} onSelect={() => undefined} />);
    expect(within(row('Main shot')).getByText('Chair · Front · 3 photos')).toBeInTheDocument();
    const used = within(row('Main shot')).getByRole('button', { name: 'Remove Main shot' });
    expect(used).toBeDisabled();
    expect(used).toHaveAccessibleDescription('Still used');
    fireEvent.click(within(row('Spare')).getByRole('button', { name: 'Remove Spare' }));
    await waitFor(() => expect(lookRemove).toHaveBeenCalledWith(9));
    expect(lookRemove).toHaveBeenCalledTimes(1);
  });

  it('ne11_c1c_new_look_named_detail_and_duplicate_on_a_row', async () => {
    vi.mocked(lookCreate).mockResolvedValue(look(11, 'Detail', [], 0));
    vi.mocked(lookDuplicate).mockResolvedValue(look(12, 'Main shot copy', [], 0));
    render(<LooksList looks={[MAIN, SPARE]} selected={null} onSelect={() => undefined} />);
    fireEvent.click(screen.getByRole('button', { name: 'New look' }));
    const field = screen.getByRole('textbox', { name: 'New look name' });
    fireEvent.change(field, { target: { value: 'Detail' } });
    fireEvent.keyDown(field, { key: 'Enter' });
    await waitFor(() => expect(lookCreate).toHaveBeenCalledWith('Detail', null));
    fireEvent.click(within(row('Main shot')).getByRole('button', { name: 'Duplicate Main shot' }));
    await waitFor(() => expect(lookDuplicate).toHaveBeenCalledWith(5));
    expect(lookCreate).toHaveBeenCalledTimes(1);
    expect(lookDuplicate).toHaveBeenCalledTimes(1);
  });
});

describe('NE11·C5 the default looks', () => {
  it('ne11_c5a_main_shots_without_a_look_set_to_look_b_saves_main_look', async () => {
    vi.mocked(saveSettings).mockResolvedValue({ ...SETTINGS, development: { source: 'capture_one', shadow_previews: true, main_look: 9, condition_look: null } } as Settings);
    render(<LooksPage />);
    const select = await screen.findByRole('combobox', { name: 'Main shots without a look' });
    await waitFor(() => expect(select).toBeEnabled());
    await chooseValue(select, '9');
    await waitFor(() => expect(saveSettings).toHaveBeenCalledWith({ development: { main_look: 9 } }));
    expect(saveSettings).toHaveBeenCalledTimes(1);
  });
});

describe('NE11·C6 the Camera baseline card', () => {
  it('ne11_c6a_no_baseline_then_one_with_its_delta_e', async () => {
    const { unmount } = render(<BaselineCard />);
    expect(await screen.findByText("No camera baseline yet. Photos are developed with the camera's own neutral colour.")).toBeInTheDocument();
    unmount();
    cleanup();
    const { forgetViews } = await import('@/lib/instant/changes');
    forgetViews();
    vi.mocked(baselinesList).mockResolvedValue([{
      camera_key: 'SONY|ILCE-7RM5', rev: 1, matrix: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], chart_edition: 'classic-2014', delta_e_mean: 1.4, delta_e_max: 3.2, created_at: null,
    }]);
    render(<BaselineCard />);
    const camera = await screen.findByRole('listitem');
    expect(within(camera).getByText('SONY ILCE-7RM5')).toBeInTheDocument();
    expect(within(camera).getByText('ΔE mean 1.4 · max 3.2')).toBeInTheDocument();
    expect(screen.queryByText(/No camera baseline yet/)).not.toBeInTheDocument();
  });
});
