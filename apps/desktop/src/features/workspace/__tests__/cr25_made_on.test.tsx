// CR25·U2 — the grid's Split / Normal and Apply framing say the frame each photo's framing was made on
// (`plans/CR25_split_frame_and_rule_units.md` rows CR25·C7(a), C7(b); `master_plan_corrections.md` §5 FM7).
// The compose harness registers the service mocks; it must be evaluated before this file's own service imports.
import { composition, openWorkspace, photo, tile, view } from '@/features/compose/__tests__/harness';
import { act, fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { copyComposition, refitClipboard } from '@/features/compose/useClipboardComposition';
import { applyComposition, setComposition, type CompositionValues } from '@/services/compositions';

/** CR22 IA3: the lane's request id `<page>-<n>`. */
const REQUEST = expect.stringMatching(/^[a-z0-9]{8}-\d+$/);
const E = { w: 1616, h: 1080 };
const panelTile = (id: number) => tile(id, document.querySelector('.photo-panel, .folded-strip')!);

it('cr25_c7a_split_from_the_grid_menu_says_the_photos_view_frame', async () => {
  await openWorkspace([view([photo(1, 'main', { position: 1 }), photo(2, 'main', { position: 2 })])]);
  fireEvent.contextMenu(panelTile(2));
  fireEvent.click(await screen.findByRole('menuitem', { name: 'Split S' }));
  await waitFor(() => expect(setComposition).toHaveBeenCalledTimes(1));
  const [photoId, values, requestId, madeOn] = vi.mocked(setComposition).mock.calls[0];
  expect([photoId, requestId, madeOn]).toEqual([2, REQUEST, { w: 2560, h: 1707 }]);
  expect(values.kind).toBe('split');
});

it('cr25_c7b_apply_framing_says_each_photos_view_frame', async () => {
  const onE = composition(3, { frame: E, rect: { x: 0.1, y: 0.1, w: 0.5, h: 0.5 }, shape: 'free' });
  await openWorkspace([view([photo(1, 'main', { position: 1 }), photo(2, 'main', { position: 2 }), photo(3, 'main', { position: 3, composition: onE })])]);
  const copied: CompositionValues = { kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: { x: 0.2, y: 0, w: 1707 / 2560, h: 1 } };
  act(() => copyComposition(copied));
  await act(async () => { fireEvent.click(panelTile(2), { metaKey: true }); });
  await act(async () => { fireEvent.click(panelTile(3), { metaKey: true }); });
  vi.mocked(applyComposition).mockResolvedValue({ applied: [2, 3], refused: [], rev: 0 });
  fireEvent.contextMenu(panelTile(2));
  fireEvent.click(await screen.findByRole('menuitem', { name: 'Apply composition to selected' }));
  await waitFor(() => expect(applyComposition).toHaveBeenCalledTimes(1));
  expect(vi.mocked(applyComposition).mock.calls[0][0]).toEqual([
    { photo_id: 2, values: refitClipboard(copied, { w: 2560, h: 1707 }), made_on: { w: 2560, h: 1707 } },
    { photo_id: 3, values: refitClipboard(copied, E), made_on: { w: 1616, h: 1080 } },
  ]);
});
