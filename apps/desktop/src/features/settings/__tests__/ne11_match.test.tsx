/**
 * NE11·C4 (`plans/NE11_looks_settings.md`; book `10K` MC-ND7; `10M` MC-ND17 §1, §4): Match to an approved photo on
 * Settings › Looks. The file picker and the looks service are mocked; the page reads through `lib/query`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));
vi.mock('@/services/looks', () => ({
  looksList: vi.fn(), lookGet: vi.fn(), baselinesList: vi.fn(), lookCreate: vi.fn(), lookRename: vi.fn(), lookSave: vi.fn(),
  lookDuplicate: vi.fn(), lookRemove: vi.fn(), lookSetReference: vi.fn(), lookMatch: vi.fn(), lookClearMatch: vi.fn(),
}));
vi.mock('@/services/develop', async importOriginal => ({ ...await importOriginal<typeof import('@/services/develop')>(), developControls: vi.fn() }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { open } from '@tauri-apps/plugin-dialog';
import { developControls } from '@/services/develop';
import {
  baselinesList, lookClearMatch, lookCreate, lookGet, lookMatch, lookSave, lookSetReference, looksList, type LookView,
} from '@/services/looks';
import { ServiceError } from '@/services/sessions';
import { getSettings, type Settings } from '@/services/settings';
import { LookEditor } from '../looks/LookEditor';
import { LooksPage } from '../looks/LooksPage';

const look = (over: Partial<LookView> = {}): LookView => ({
  id: 5, name: 'Main shot', revision: { rev: 3, global: {}, subject: {}, background: {} }, matched: 'none',
  where_used: { places: [], photos: 0 }, reference_photo_id: 44, ...over,
});
const reference = { photo_id: 44, original: null, before: { url: 'psm-img://photo/44/aaaaaaaaaaaa', render12: 'aaaaaaaaaaaa' }, after: { url: 'psm-img://photo/44/bbbbbbbbbbbb', render12: 'bbbbbbbbbbbb' } };

beforeEach(() => {
  vi.mocked(getSettings).mockResolvedValue({ development: { source: 'native', shadow_previews: true, main_look: null, condition_look: null } } as unknown as Settings);
  vi.mocked(looksList).mockResolvedValue([look()]);
  vi.mocked(lookGet).mockResolvedValue({ look: look(), reference });
  vi.mocked(baselinesList).mockResolvedValue([]);
  vi.mocked(developControls).mockResolvedValue([]);
  vi.mocked(open).mockResolvedValue('/Users/me/Exports/chair-front-approved.jpg');
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

/** Opens Match on the page's look and chooses the approved picture. */
async function matchOnce() {
  render(<LooksPage />);
  fireEvent.click(await screen.findByRole('button', { name: 'Match to an approved photo…' }));
  const dialog = await screen.findByRole('dialog', { name: 'Match to an approved photo' });
  fireEvent.click(within(dialog).getByRole('button', { name: 'Choose picture…' }));
  return dialog;
}

describe('NE11·C4 Match to an approved photo', () => {
  it('ne11_c4a_a_chosen_picture_is_matched_and_the_editor_says_so', async () => {
    vi.mocked(lookMatch).mockResolvedValue(look({ matched: 'fitted' }));
    await matchOnce();
    await waitFor(() => expect(lookMatch).toHaveBeenCalledWith(5, '/Users/me/Exports/chair-front-approved.jpg'));
    const editor = screen.getByRole('region', { name: 'Look Main shot' });
    expect(await within(editor).findByText('Matched to an approved photo')).toBeInTheDocument();
    expect(within(editor).getByRole('button', { name: 'Remove match' })).toBeInTheDocument();
    await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Match to an approved photo' })).not.toBeInTheDocument());
    expect(lookMatch).toHaveBeenCalledTimes(1);
  });

  it('ne11_c4b_a_picture_of_another_photo_is_refused_and_the_dialog_stays', async () => {
    vi.mocked(lookMatch).mockRejectedValue(new ServiceError({ code: 'not_same_photo', message: 'frame proportion differs', data: {} }));
    const dialog = await matchOnce();
    expect(await within(dialog).findByRole('alert')).toHaveTextContent('This picture is not of the same photo');
    expect(screen.getByRole('dialog', { name: 'Match to an approved photo' })).toBeInTheDocument();
    expect(lookMatch).toHaveBeenCalledTimes(1);
    for (const other of [lookSave, lookClearMatch, lookSetReference, lookCreate]) expect(other).not.toHaveBeenCalled();
    expect(screen.queryByText('Matched to an approved photo')).not.toBeInTheDocument();
  });

  it('ne11_c4c_a_fit_on_an_earlier_version_offers_fit_again', async () => {
    render(<LookEditor look={look({ matched: 'fitted_on_earlier_version' })} />);
    expect(screen.getByText('Fitted on an earlier version of this look')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Fit again' }));
    expect(await screen.findByRole('dialog', { name: 'Match to an approved photo' })).toBeInTheDocument();
    expect(screen.queryByText('Matched to an approved photo')).not.toBeInTheDocument();
  });
});
