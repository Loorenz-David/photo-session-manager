// CR25·U2 — the Mac's editor follows the photo's frame, and its saves say the frame they were made on
// (`plans/CR25_split_frame_and_rule_units.md` rows CR25·C6(a), C6(b); `master_plan_corrections.md` §5 FM6, FM7; book 10G
// §16 decision 2). The frames: Capture One's preview P = 2560 × 1707, the full photo M = 9504 × 6336.
import { announce, composition, compose, layoutStage, openWorkspace, photo, saved, SESSION, view } from './harness';
import { act, fireEvent, waitFor } from '@testing-library/react';
import { toast } from 'sonner';
import { expect, it, vi } from 'vitest';
import { validate } from '../geometry';
import { setComposition, type CompositionValues, type Rect } from '@/services/compositions';
import { getSessionView } from '@/services/photos';

const P = { w: 2560, h: 1707 };
const M = { w: 9504, h: 6336 };
/** CR22 IA3: the lane's request id `<page>-<n>`. */
const REQUEST = expect.stringMatching(/^[a-z0-9]{8}-\d+$/);

/** A split of the given frame: 0.9 of its width, centred (valid on that frame only). */
function splitOn(frame: { w: number; h: number }): Rect {
  const h = (0.9 * frame.w) / (2 * frame.h);
  return { x: 0.05, y: (1 - h) / 2, w: 0.9, h };
}
const SPLIT_P: CompositionValues = { kind: 'split', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: splitOn(P) };

it('cr25_c6a_the_editor_takes_the_full_photos_frame_and_saves_on_it', async () => {
  layoutStage();
  const onP = composition(1, { ...SPLIT_P, origin: 'user', revision: 3 });
  await openWorkspace([view([photo(1, 'main', { position: 1, composition: onP })])]);
  await compose();
  // The full photo arrived: the stored view gives photo 1 frame M at the same revision, its rect fitted to M.
  const onM = composition(1, { ...SPLIT_P, rect: splitOn(M), frame: M, frame_source: 'master', origin: 'user', revision: 3 });
  vi.mocked(getSessionView).mockResolvedValue(view([photo(1, 'main', { position: 1, composition: onM })]));
  await act(async () => announce({ kind: 'photo_changed', photo_id: 1, session_id: SESSION }));
  await waitFor(() => expect(getSessionView).toHaveBeenCalledTimes(2));
  await act(async () => {});
  fireEvent.keyDown(window, { key: 'ArrowRight' });
  await waitFor(() => expect(setComposition).toHaveBeenCalledTimes(1));
  const [photoId, values, requestId, madeOn] = vi.mocked(setComposition).mock.calls[0];
  expect([photoId, requestId, madeOn]).toEqual([1, REQUEST, { w: 9504, h: 6336 }]);
  expect(validate(values, M)).toBeNull();
});

it('cr25_c6b_s_after_the_full_photo_saves_a_split_made_on_the_preview_and_is_not_refused', async () => {
  layoutStage();
  await openWorkspace([view([photo(1, 'main', { position: 1 })])]);
  await compose();
  // The Mac stores photo 1 on M (its view not read again): a save that says its frame is fitted, one that does not is refused.
  vi.mocked(setComposition).mockImplementation(async (photoId, values, _requestId, madeOn) => {
    if (!madeOn) throw { code: 'composition_invalid', message: 'invalid split framing' };
    const fitted = { ...values, rect: values.kind === 'split' ? splitOn(M) : values.rect } as CompositionValues;
    return { ...saved(photoId, fitted, 1), frame: M, frame_source: 'master' };
  });
  fireEvent.keyDown(window, { key: 's' });
  await waitFor(() => expect(setComposition).toHaveBeenCalledTimes(1));
  const [photoId, values, requestId, madeOn] = vi.mocked(setComposition).mock.calls[0];
  expect([photoId, requestId, madeOn]).toEqual([1, REQUEST, { w: 2560, h: 1707 }]);
  expect(values.kind).toBe('split');
  expect(validate(values, P)).toBeNull();
  await act(async () => {});
  const notSaved = vi.mocked(toast.error).mock.calls.filter(([message]) => String(message).startsWith('Not saved'));
  expect(notSaved).toEqual([]);
});
