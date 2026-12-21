// SC9·C4(a), C4(b) (`plans/SC9_cleanup_in_editor_and_shooting.md`; book `10L` §What the photographer gets 4, `10M`
// MC-SR9 §5): Mark roller in the editor — a box dragged on the picture becomes one `cleanupMarkRoller` with the box in
// source-frame fractions (also on a photo turned 90°); a mark's remove button sends `cleanupUnmark`; Escape leaves the
// mode with no call. The develop and studio services are mocked; the harness opens the workspace.
// The harness registers the service mocks; it must be evaluated before this file's own service imports.
import { compose, composition, layoutStage, openWorkspace, photo, view } from './harness';
import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { CleanupView } from '@/services/studio';

vi.mock('@/services/develop', () => ({
  developGet: vi.fn(async (photoId: number) => ({
    photo_id: photoId, source: 'native', native_preview: `/previews/${photoId}/native-u-abcdef012345.jpg`, capture_one_preview: null,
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
  cleanupGet: vi.fn(async (photoId: number): Promise<CleanupView> => ({
    photo_id: photoId, enabled: true, even_override: null, evening: false, status: 'none_found', reasons: [], found: [], summary: { rollers: 0, rebuilt: 0, unresolved: 0 },
  })),
  studioGet: vi.fn(async () => ({ set: { id: 1 }, sets: [], wide_plate: { state: 'present', taken_at: 1, preview_path: null }, armed: false, armed_session_id: null,
    roller_kinds: [{ id: 4, set_id: 1, name: 'Violet pad', role: 'roller', height_mm: 20, finders: ['colour'], params: {}, threshold: 0.8, rev: 1 }], contact_shadow: null })),
  cleanupMarkRoller: vi.fn(),
  cleanupUnmark: vi.fn(),
  onStudioChanged: vi.fn(async () => () => undefined),
}));

import { cleanupMarkRoller, cleanupUnmark } from '@/services/studio';
import { forgetMarks } from '../useCleanup';

afterEach(() => forgetMarks());

/** The native photos' source frame (3:2). */
const SOURCE = { w: 3000, h: 2000 };
/** Where the 3:2 picture is drawn on the 1000 × 700 stage: the largest 3:2 box inside it less 24 px on every side. */
const BOX = { left: 24, top: 24 + (652 - 952 / 1.5) / 2, width: 952, height: 952 / 1.5 };
const at = (x: number, y: number) => ({ clientX: BOX.left + x * BOX.width, clientY: BOX.top + y * BOX.height });

async function openEditor(quarterTurns = 0) {
  window.localStorage.removeItem('tools.sections');
  layoutStage();
  const first = photo(1, 'main', { position: 1, composition: composition(1, { frame: SOURCE, frame_source: 'native', rect: { x: 1 / 6, y: 0, w: 2 / 3, h: 1 }, quarter_turns: quarterTurns }) });
  await openWorkspace([view([first, photo(2, 'main', { position: 2 })])]);
  await compose();
  const look = [...document.querySelectorAll<HTMLElement>('aside.tools-panel .tools-section')].find(s => s.querySelector('.tools-section-title')?.textContent === 'Look')!;
  fireEvent.click(within(look).getByRole('button', { name: /^Look/ }));
  const block = await within(look).findByRole('group', { name: 'Clean-up' });
  const button = within(block).getByRole('button', { name: 'Mark roller' });
  await waitFor(() => expect(button).toBeEnabled());
  fireEvent.click(button);
  await waitFor(() => expect(surface()).not.toBeNull());
}

const surface = () => document.querySelector<HTMLElement>('[data-testid="mark-roller-surface"]');

function dragBox(from: [number, number], to: [number, number]) {
  const target = surface()!;
  fireEvent(target, new PointerEvent('pointerdown', { pointerId: 3, isPrimary: true, button: 0, bubbles: true, ...at(...from) }));
  fireEvent(target, new PointerEvent('pointermove', { pointerId: 3, isPrimary: true, bubbles: true, ...at(...to) }));
  fireEvent(target, new PointerEvent('pointerup', { pointerId: 3, isPrimary: true, bubbles: true, ...at(...to) }));
}

function expectBox(box: { x: number | null; y: number | null; w: number | null; h: number | null }, expected: [number, number, number, number]) {
  [box.x, box.y, box.w, box.h].forEach((value, i) => expect(Math.abs((value ?? NaN) - expected[i])).toBeLessThanOrEqual(0.005));
}

describe('SC9·C4(a) a dragged box becomes one mark in source-frame fractions', () => {
  for (const turns of [0, 1]) {
    it(`sc9_c4a_one_kind_box_030_070_to_040_080_quarter_turns_${turns}`, async () => {
      vi.mocked(cleanupMarkRoller).mockResolvedValue([{ kind_id: 4, bounds: { x: 0.3, y: 0.7, w: 0.1, h: 0.1 } }]);
      await openEditor(turns);
      dragBox([0.3, 0.7], [0.4, 0.8]);
      await waitFor(() => expect(cleanupMarkRoller).toHaveBeenCalledTimes(1));
      const [photoId, kindId, box] = vi.mocked(cleanupMarkRoller).mock.calls[0];
      expect([photoId, kindId]).toEqual([1, 4]);
      expectBox(box, [0.3, 0.7, 0.1, 0.1]);
      vi.mocked(cleanupMarkRoller).mockClear();
    });
  }
});

describe('SC9·C4(b) removing a mark; Escape', () => {
  it('sc9_c4b_the_marks_remove_button_sends_cleanup_unmark_0', async () => {
    vi.mocked(cleanupMarkRoller).mockResolvedValue([{ kind_id: 4, bounds: { x: 0.3, y: 0.7, w: 0.1, h: 0.1 } }]);
    vi.mocked(cleanupUnmark).mockResolvedValue([]);
    await openEditor();
    dragBox([0.3, 0.7], [0.4, 0.8]);
    fireEvent.click(await screen.findByRole('button', { name: 'Remove mark 1' }));
    await waitFor(() => expect(cleanupUnmark).toHaveBeenCalledTimes(1));
    expect(cleanupUnmark).toHaveBeenCalledWith(1, 0);
    await waitFor(() => expect(screen.queryByRole('button', { name: 'Remove mark 1' })).toBeNull());
  });

  it('sc9_c4b_escape_closes_the_mode_with_no_call', async () => {
    await openEditor();
    fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(() => expect(surface()).toBeNull());
    expect(cleanupMarkRoller).not.toHaveBeenCalled();
    expect(cleanupUnmark).not.toHaveBeenCalled();
    // The editor is still open (Escape did not leave Compose).
    expect(document.querySelector('.compose-stage')).not.toBeNull();
  });
});
