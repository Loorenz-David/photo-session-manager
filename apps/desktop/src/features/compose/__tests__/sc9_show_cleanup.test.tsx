// SC9·C3(a), C3(b) (`plans/SC9_cleanup_in_editor_and_shooting.md`; book `10L` §Design, `10K` §Design 3, `10M` MC-SR12
// §2): Show clean-up (H) in the editor outlines each changed region from its fractions with its method, the toolbar
// button is pressed, H again removes them; a Check clean-up photo shows its reasons. Also the Look section's clean-up
// block in the editor. The develop and studio services are mocked; the harness opens the workspace.
// The harness registers the service mocks; it must be evaluated before this file's own service imports.
import { compose, composition, layoutStage, openWorkspace, photo, view } from './harness';
import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import type { CleanupView } from '@/services/studio';

const state = vi.hoisted(() => ({ cleanup: null as unknown, source: 'native' as string }));

vi.mock('@/services/develop', () => ({
  developGet: vi.fn(async (photoId: number) => ({
    photo_id: photoId, source: state.source, native_preview: `/previews/${photoId}/native-u-abcdef012345.jpg`, capture_one_preview: null,
    render12: 'abcdef012345', stale: false, look: { id: 3, name: 'Main shot', origin: 'settings_main', shot_name: null }, by_hand: false,
    pin_state: 'following', controls: { global: {}, subject: {}, background: {} },
  })),
  developControls: vi.fn(async () => []),
  onDevelopChanged: vi.fn(async () => () => undefined),
  onDevelopRendered: vi.fn(async () => () => undefined),
  onLooksChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/studio', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/studio')>()),
  cleanupGet: vi.fn(async (photoId: number) => ({ ...(state.cleanup as CleanupView), photo_id: photoId })),
  studioGet: vi.fn(async () => ({ set: { id: 1 }, sets: [], wide_plate: { state: 'present', taken_at: 1, preview_path: null }, armed: false, armed_session_id: null,
    roller_kinds: [{ id: 4, set_id: 1, name: 'Violet pad', role: 'roller', height_mm: 20, finders: ['colour'], params: {}, threshold: 0.8, rev: 1 }], contact_shadow: null })),
  onStudioChanged: vi.fn(async () => () => undefined),
}));

const SOURCE = { w: 3000, h: 2000 };

function cleanupOf(over: Partial<CleanupView> = {}): CleanupView {
  return {
    photo_id: 1, enabled: true, even_override: null, evening: false, status: 'applied', reasons: [],
    found: [
      { kind_id: 4, x: 0.3, y: 0.7, w: 0.05, h: 0.1, finders: ['colour', 'location'], confidence: 0.92, method: 'surround@1' },
      { kind_id: 4, x: 0.6, y: 0.72, w: 0.04, h: 0.08, finders: ['colour'], confidence: 0.88, method: 'surround@1' },
      { kind_id: 4, x: 0.1, y: 0.8, w: 0.06, h: 0.05, finders: ['mark'], confidence: 1, method: 'surround@1' },
    ],
    summary: { rollers: 3, rebuilt: 3, unresolved: 0 },
    ...over,
  };
}

async function openEditor(cleanupView: CleanupView, source = 'native') {
  state.cleanup = cleanupView;
  state.source = source;
  window.localStorage.removeItem('tools.sections');
  layoutStage();
  const first = photo(1, 'main', { position: 1, composition: composition(1, { frame: SOURCE, frame_source: 'native', rect: { x: 1 / 6, y: 0, w: 2 / 3, h: 1 } }) });
  await openWorkspace([view([first, photo(2, 'main', { position: 2 })])]);
  await compose();
}

const showButton = () => screen.getByRole('button', { name: 'Show clean-up' });
const regions = () => [...document.querySelectorAll<HTMLElement>('.compose-image .cleanup-region')];

it('sc9_c3a_h_outlines_the_three_regions_from_their_fractions_with_their_methods_and_h_again_removes_them', async () => {
  await openEditor(cleanupOf());
  await waitFor(() => expect(showButton()).not.toHaveAttribute('aria-disabled'));
  expect(showButton()).toHaveAttribute('aria-pressed', 'false');
  fireEvent.keyDown(window, { key: 'h' });
  await waitFor(() => expect(regions()).toHaveLength(3));
  expect(regions().map(r => [r.style.left, r.style.top, r.style.width, r.style.height].map(parseFloat)))
    .toEqual([[30, 70, 5, 10], [60, 72, 4, 8], [10, 80, 6, 5]]);
  expect(regions().map(r => r.textContent)).toEqual(['Surrounding floor', 'Surrounding floor', 'Marked by you']);
  expect(showButton()).toHaveAttribute('aria-pressed', 'true');
  fireEvent.keyDown(window, { key: 'h' });
  await waitFor(() => expect(regions()).toHaveLength(0));
  expect(showButton()).toHaveAttribute('aria-pressed', 'false');
});

it('sc9_c3b_a_check_photo_shows_its_reason', async () => {
  await openEditor(cleanupOf({ status: 'check', reasons: ['similar_colour'] }));
  await waitFor(() => expect(showButton()).not.toHaveAttribute('aria-disabled'));
  fireEvent.click(showButton());
  expect(await screen.findByText('Roller near a part of similar colour')).toBeInTheDocument();
});

it('sc9_c3_the_look_section_holds_the_clean_up_block_with_the_summary', async () => {
  await openEditor(cleanupOf());
  const look = [...document.querySelectorAll<HTMLElement>('aside.tools-panel .tools-section')].find(s => s.querySelector('.tools-section-title')?.textContent === 'Look')!;
  fireEvent.click(within(look).getByRole('button', { name: /^Look/ }));
  const block = await within(look).findByRole('group', { name: 'Clean-up' });
  await waitFor(() => expect(block).toHaveTextContent('3 rollers removed (surrounding floor)'));
  // Show changes is the same toggle as H.
  fireEvent.click(within(block).getByRole('button', { name: 'Show changes' }));
  await waitFor(() => expect(regions()).toHaveLength(3));
});
