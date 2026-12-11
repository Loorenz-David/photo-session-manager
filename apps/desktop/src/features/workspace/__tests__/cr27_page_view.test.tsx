// The compose harness registers the service mocks; it must be evaluated before this file's own service imports.
import { announce, composition, openWorkspace, photo, view } from '@/features/compose/__tests__/harness';
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { toast } from 'sonner';
import type { IllustrationCard } from '@/services/illustrations';
import type { Rect } from '@/services/compositions';
import type { Photo } from '@/services/photos';

vi.mock('@/services/publish', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/publish')>()),
  publishPagePhotos: vi.fn(),
}));
vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined),
  illustrationUnapprove: vi.fn(async () => undefined),
  illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined),
  illustrationCancel: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async () => () => undefined),
}));

import App from '@/App';
import { publishPagePhotos } from '@/services/publish';
import { illustrationsList } from '@/services/illustrations';
import { classifyPhoto, deletePhoto, getSessionView } from '@/services/photos';

/** CR22 IA3: the lane's request id `<page>-<n>`. */
const REQUEST = expect.stringMatching(/^[a-z0-9]{8}-\d+$/);

const S = 5;
const OTHER = 6;
const M1 = 11, M2 = 12, M3 = 13, U1 = 14, K1 = 15;

/** A 2:1 band of the 2560 × 1707 frame (P33's split default): 2414 × 1207 px at (73, 250). */
const SPLIT_W_PX = Math.sqrt(1707 * 1707 * 2);
const SPLIT: Rect = { x: 0.5 - SPLIT_W_PX / 2560 / 2, y: 0.5 - SPLIT_W_PX / 2 / 1707 / 2, w: SPLIT_W_PX / 2560, h: SPLIT_W_PX / 2 / 1707 };

/** Session S: Main M1 (plain), M2 (framed, a failed upload), M3 (split); unreviewed U1; condition K1. */
function photosOfS(u1: Photo['classification'] = 'unreviewed'): Photo[] {
  return [
    photo(M1, 'main', { position: 1, adjusted_preview_path: null, composition: composition(M1, { rect: null, frame: null }) }),
    photo(M2, 'main', { position: 2, upload_state: 'failed', composition: composition(M2, { shape: '4:5', rect: { x: 0.3, y: 0, w: 0.4, h: 1 }, origin: 'user', revision: 2 }) }),
    photo(M3, 'main', { position: 3, composition: composition(M3, { kind: 'split', rect: SPLIT, origin: 'user', revision: 1 }) }),
    photo(U1, u1, { position: u1 === 'main' ? 4 : null }),
    photo(K1, 'condition', { position: 1 }),
  ];
}
const sessionS = (u1: Photo['classification'] = 'unreviewed') => view(photosOfS(u1), S);

const pageButton = () => screen.queryByRole('button', { name: 'Page view' });
const pageView = () => document.querySelector<HTMLElement>('[data-testid="page-view"]');
const cells = () => [...pageView()!.querySelectorAll<HTMLElement>('[data-photo-id]')];
const cellIds = () => cells().map(cell => Number(cell.getAttribute('data-photo-id')));
const cell = (id: number, half?: 1 | 2) => pageView()!.querySelector<HTMLElement>(`[data-photo-id="${id}"]${half ? `[data-half="${half}"]` : ''}`)!;
const workspaceRoot = () => document.querySelector<HTMLElement>('main.workspace')!;
const panelTile = (id: number) => document.querySelector<HTMLElement>(`.photo-panel .photo-tile[data-photo-id="${id}"]`)!;
const press = (key: string, init: KeyboardEventInit = {}) => act(() => { fireEvent.keyDown(window, { key, ...init }); });

const strip: IllustrationCard = {
  illustration_id: 21, view_id: 1, name: 'Front', shot: 1, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false, reason: null,
  webp_path: '/data/illustrations/ab/ab12.webp', other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 3,
  source_photo_id: null, style_note: null,
};

async function openS() {
  await openWorkspace([sessionS()]);
}
async function pageOn() {
  await act(async () => { fireEvent.click(pageButton()!); });
  await waitFor(() => expect(cells().length).toBe(5));
}

beforeEach(() => {
  window.localStorage.clear();
  window.localStorage.setItem('compose.hintShown', '1');
  vi.mocked(publishPagePhotos).mockImplementation(async sessionId => (sessionId === S ? [M1, M2, M3, U1] : [21]));
  vi.mocked(illustrationsList).mockResolvedValue({ needs_approval: true, item_type: 'Chairs', cards: [strip] });
});

describe('C2 the toggle', () => {
  it('cr27_c2a the button switches the panel to the page grid and back', async () => {
    await openS();
    await waitFor(() => expect(screen.getByRole('region', { name: 'Dimensions' })).toBeInTheDocument());
    expect(pageButton()).toHaveAttribute('aria-pressed', 'false');
    expect(pageView()).toBeNull();
    await pageOn();
    expect(pageButton()).toHaveAttribute('aria-pressed', 'true');
    expect(pageView()).not.toBeNull();
    expect(screen.queryByRole('region', { name: 'Main images' })).toBeNull();
    expect(screen.queryByRole('region', { name: 'Condition' })).toBeNull();
    expect(screen.queryByRole('region', { name: 'Dimensions' })).toBeNull();
    await act(async () => { fireEvent.click(pageButton()!); });
    expect(pageButton()).toHaveAttribute('aria-pressed', 'false');
    expect(pageView()).toBeNull();
    expect(screen.getByRole('region', { name: 'Main images' })).toBeInTheDocument();
    expect(screen.getByRole('region', { name: 'Condition' })).toBeInTheDocument();
    expect(screen.getByRole('region', { name: 'Dimensions' })).toBeInTheDocument();
  });

  it('cr27_c2b G toggles; G typed in a field and ⌘G change nothing', async () => {
    await openS();
    await press('g');
    expect(pageView()).not.toBeNull();
    expect(pageButton()).toHaveAttribute('aria-pressed', 'true');
    await press('g');
    expect(pageView()).toBeNull();
    // A text field of the workspace (the sessions panel's search, open beside the photos).
    await act(async () => { fireEvent.click(screen.getByRole('button', { name: 'Sessions' })); });
    const field = await screen.findByRole('textbox', { name: 'Search sessions' });
    field.focus();
    await act(async () => {
      fireEvent.keyDown(field, { key: 'g' });
      fireEvent.change(field, { target: { value: 'g' } });
    });
    expect(field).toHaveValue('g');
    expect(pageView()).toBeNull();
    expect(pageButton()).toHaveAttribute('aria-pressed', 'false');
    field.blur();
    await press('g', { metaKey: true });
    expect(pageView()).toBeNull();
    expect(pageButton()).toHaveAttribute('aria-pressed', 'false');
  });

  it('cr27_c2c the hint reads Page view with the key G', async () => {
    await openS();
    await act(async () => { pageButton()!.focus(); });
    await waitFor(() => expect(screen.getByRole('tooltip').textContent?.replace(/\s+/g, ' ').trim())
      .toBe('Page view · G — Shows the photos as the shop page will: two per row, in publish order'));
  });

  it('cr27_c2d the Unassigned session has no page view button and G changes nothing', async () => {
    await openWorkspace([view([photo(1, 'unreviewed', { session_id: 1 })], 1)], 1);
    expect(pageButton()).toBeNull();
    await press('g');
    expect(pageView()).toBeNull();
    expect(screen.getByRole('region', { name: 'Main images' })).toBeInTheDocument();
    expect(workspaceRoot()).not.toHaveAttribute('data-photos-view');
    expect(publishPagePhotos).not.toHaveBeenCalled();
  });
});

describe('C3 the grid', () => {
  it('cr27_c3a cells follow the publish answer; a split is two cells; the framed photo is its composed picture', async () => {
    await openS();
    const m2Composed = panelTile(M2).querySelector('.tile-composed')!.outerHTML;
    expect(panelTile(M1).querySelector('.tile-composed')).toBeNull();
    await pageOn();
    expect(publishPagePhotos).toHaveBeenCalledWith(S);
    expect(cellIds()).toEqual([M1, M2, M3, M3, U1]);
    expect(cellIds()).not.toContain(K1);
    expect(cell(M2).querySelector('.tile-composed')!.outerHTML).toBe(m2Composed);
    expect(cell(M1).querySelector('.tile-composed')).toBeNull();
    expect(cell(M1).querySelector<HTMLImageElement>('img.thumb-image')!.src).toBe(`asset:///previews/${M1}/thumb-1.jpg`);
  });

  it('cr27_c3b nothing but the pictures', async () => {
    await openS();
    // The normal view shows what the page view leaves out.
    expect(panelTile(M2).textContent).toContain('Uploading');
    expect(panelTile(M1).textContent).toContain('Cover');
    expect(panelTile(M1).textContent).toContain('Processing');
    await pageOn();
    const page = pageView()!;
    for (const selector of ['.tile-number', '.tile-cover', '.tile-processing', '.tile-review', '.tile-crop-mark', '.tile-unreviewed', '.tile-differs', '.composed-split', 'input[type="checkbox"]', '[role="checkbox"]', 'h3', 'button']) {
      expect(page.querySelector(selector), selector).toBeNull();
    }
    for (const text of ['Cover', 'Processing', 'Uploading', 'Not uploaded', 'On Shopify', 'Re-frame', 'Main images', 'Condition', '01']) {
      expect(page.textContent, text).not.toContain(text);
    }
  });

  it('cr27_c3c two columns', async () => {
    await openS();
    await pageOn();
    expect(pageView()!.style.gridTemplateColumns).toBe('repeat(2, minmax(0, 1fr))');
  });

  it('cr27_c3d a split photo is its first half then its second, each a composed picture of that half', async () => {
    await openS();
    await pageOn();
    const [first, second] = cells().filter(node => node.getAttribute('data-photo-id') === String(M3));
    expect(first.getAttribute('data-half')).toBe('1');
    expect(second.getAttribute('data-half')).toBe('2');
    const frameOf = (node: HTMLElement) => {
      const frame = node.querySelector<HTMLElement>('.tile-composed .composed-frame')!;
      return [frame.style.width, frame.style.height, frame.style.left, frame.style.top];
    };
    // Each half is a 1207 px square of the 2414 × 1207 band at (73, 250): the left one, then the right one.
    expect(first.querySelector<HTMLElement>('.tile-composed')!.style.aspectRatio).toBe('1207 / 1207');
    expect(second.querySelector<HTMLElement>('.tile-composed')!.style.aspectRatio).toBe('1207 / 1207');
    expect(frameOf(first)).toEqual(['212.0961%', '141.425%', '-6.0481%', '-20.7125%']);
    expect(frameOf(second)).toEqual(['212.0961%', '141.425%', '-106.0481%', '-20.7125%']);
    expect(first.querySelector('.composed-split')).toBeNull();
    expect(second.querySelector('.composed-split')).toBeNull();
  });
});

describe('C4 the width and the remembered choice', () => {
  it('cr27_c4a the workspace carries data-photos-view="page" while the page view shows', async () => {
    await openS();
    expect(workspaceRoot()).not.toHaveAttribute('data-photos-view');
    await pageOn();
    expect(workspaceRoot()).toHaveAttribute('data-photos-view', 'page');
    await act(async () => { fireEvent.click(pageButton()!); });
    expect(workspaceRoot()).not.toHaveAttribute('data-photos-view');
  });

  it('cr27_c4b the choice is stored under photos.view and removed when off', async () => {
    await openS();
    await pageOn();
    expect(window.localStorage.getItem('photos.view')).toBe('page');
    await act(async () => { fireEvent.click(pageButton()!); });
    expect(window.localStorage.getItem('photos.view')).toBeNull();
  });

  it('cr27_c4c a stored choice shows the page view at first render and holds in another session', async () => {
    window.localStorage.setItem('photos.view', 'page');
    vi.mocked(getSessionView).mockImplementation(async id => (id === OTHER ? view([photo(21, 'main', { position: 1 })], OTHER) : sessionS()));
    window.location.hash = `#/session/${S}`;
    render(<App />);
    await waitFor(() => expect(pageView()).not.toBeNull());
    expect(document.querySelector('.photo-panel .photo-tile')).toBeNull();
    await waitFor(() => expect(cellIds()).toEqual([M1, M2, M3, M3, U1]));
    await act(async () => { window.location.hash = `#/session/${OTHER}`; });
    await waitFor(() => expect(cellIds()).toEqual([21]));
    expect(publishPagePhotos).toHaveBeenLastCalledWith(OTHER);
    expect(pageButton()).toHaveAttribute('aria-pressed', 'true');
    expect(workspaceRoot()).toHaveAttribute('data-photos-view', 'page');
  });

  it('cr27_c4d storage that throws: the normal view, G still switches, no error', async () => {
    const denied = () => { throw new Error('storage denied'); };
    vi.spyOn(Storage.prototype, 'getItem').mockImplementation(denied);
    vi.spyOn(Storage.prototype, 'setItem').mockImplementation(denied);
    vi.spyOn(Storage.prototype, 'removeItem').mockImplementation(denied);
    await openS();
    expect(pageView()).toBeNull();
    await press('g');
    await waitFor(() => expect(cells().length).toBe(5));
    await press('g');
    expect(pageView()).toBeNull();
    expect(toast.error).not.toHaveBeenCalled();
    expect(screen.queryByRole('alert')).toBeNull();
  });
});

describe('C5 view only', () => {
  it('cr27_c5a a click on a cell shows that photo on the stage', async () => {
    await openS();
    await pageOn();
    await act(async () => { fireEvent.click(cell(M2)); });
    await waitFor(() => expect(document.querySelector<HTMLImageElement>('.stage-column img[alt="Adjusted"]')!.src).toBe(`asset:///previews/${M2}/adjusted-1.jpg`));
    await act(async () => { fireEvent.click(pageButton()!); });
    expect(panelTile(M2)).toHaveAttribute('aria-current', 'true');
  });

  it('cr27_c5b nothing sortable, ⌘-click selects nothing, A/C/⌫ act on the active photo', async () => {
    await openS();
    await pageOn();
    expect(pageView()!.querySelector('[aria-roledescription="sortable"]')).toBeNull();
    await act(async () => { fireEvent.click(cell(M3, 2), { metaKey: true }); });
    await act(async () => { fireEvent.click(cell(U1)); });
    await press('a');
    await waitFor(() => expect(classifyPhoto).toHaveBeenCalledWith(U1, 'main', REQUEST));
    await act(async () => { fireEvent.click(cell(M2)); });
    await press('c');
    await waitFor(() => expect(classifyPhoto).toHaveBeenCalledWith(M2, 'condition', REQUEST));
    await act(async () => { fireEvent.click(cell(M1)); });
    await press('Backspace');
    await waitFor(() => expect(deletePhoto).toHaveBeenCalledWith(M1, REQUEST));
    await act(async () => { fireEvent.click(pageButton()!); });
    expect(document.querySelector('.photo-panel [data-selected]')).toBeNull();
  });

  it('cr27_c5c the list is read again when the photos change; a rejected read says so', async () => {
    await openS();
    await pageOn();
    expect(publishPagePhotos).toHaveBeenCalledTimes(1);
    // U1 classified Main on the Mac: the workspace's photos update and the page is read again.
    vi.mocked(getSessionView).mockResolvedValue(sessionS('main'));
    vi.mocked(publishPagePhotos).mockResolvedValue([M1, M2, M3, U1]);
    await act(async () => { announce({ kind: 'photo_changed', photo_id: U1, session_id: S }); });
    await waitFor(() => expect(publishPagePhotos).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(cellIds()).toEqual([M1, M2, M3, M3, U1]));
    // The next change, and a read that rejects.
    vi.mocked(getSessionView).mockResolvedValue(sessionS('condition'));
    vi.mocked(publishPagePhotos).mockRejectedValue({ code: 'internal', message: 'boom' });
    await act(async () => { announce({ kind: 'photo_changed', photo_id: U1, session_id: S }); });
    await waitFor(() => expect(within(pageView()!).getByText('The page could not be read.')).toBeInTheDocument());
    expect(cells()).toEqual([]);
  });
});
