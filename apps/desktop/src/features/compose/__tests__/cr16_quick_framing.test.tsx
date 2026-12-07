// CR16·U3 — the Mac frames on the quick picture (master_plan_corrections §5 QF8, QP4 v9; book 10J LV-D24 (4) "framing
// opens on the quick picture at once, on the Mac"): rows CR16·C12–C14 at the workspace (the P31 harness: services
// mocked, the compose stage 1000 × 700, `previewUrl` = `asset://<path>`). The template view is the command's answer:
// containers A (final 1, shoot 2) and B (final 2, shoot 1); B's shot is on its way (exposure 51) with its quick picture
// `/q/51.jpg` and the framing V on the 1024 × 680 live frame at revision 0.
// The harness registers the service mocks; it must be evaluated before this file's own service imports.
import { compose, composition, delivered, layoutStage, openWorkspace, photo, SESSION, stage, view, announce } from './harness';
import { act, fireEvent, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { commands, type TemplateViewDto_Serialize } from '@/services/bindings';
import { setComposition, type CompositionValues } from '@/services/compositions';
import { getSessionView, type Photo } from '@/services/photos';

const NOTE = "Camera preview — Capture One's version is on its way";
const QUICK_FRAME = { w: 1024, h: 680 };
/** V: a 1:1 framing on the live frame, 0.4 high at (0.3, 0.1). */
const V: CompositionValues = { kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: { x: 0.3, y: 0.1, w: 0.4 * 680 / 1024, h: 0.4 } };
const B = 102;

const container = (id: number, final_no: number, shoot_no: number) => ({
  id, final_no, shoot_no, example_file: null, example_path: null,
  presets: { split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } }, name: null, description: null,
});
function templateView(framing: TemplateViewDto_Serialize['incoming'][number]['framing']): TemplateViewDto_Serialize {
  return {
    /** The fake Mac answers at the session's current revision, ≥ every signal it sent (IA8). */
    get rev() { return delivered.rev; },
    templated: true, template_id: 8, containers: [container(101, 1, 2), container(B, 2, 1)], photos: [], differs: 0, can_shift_back: false,
    next_shot: 2, rule_name: null, item_type: 'Chair',
    incoming: [{ exposure_id: 51, container_id: B, quick_preview_path: '/q/51.jpg', framing }],
  };
}
const framed = () => ({ frame: QUICK_FRAME, values: V, revision: 0 });

/** The workspace with one photo (1, an extra) and B's shot on its way with `framing`. */
async function workspace(framing: TemplateViewDto_Serialize['incoming'][number]['framing'] = framed(), later: Photo[][] = []) {
  layoutStage();
  vi.spyOn(commands, 'templateSessionView').mockResolvedValue({ status: 'ok', data: templateView(framing) });
  vi.spyOn(commands, 'exposureCompositionSet').mockResolvedValue({ status: 'ok', data: { revision: 1, rev: 0 } });
  await openWorkspace([view([photo(1, 'main', { position: 1 })]), ...later.map(photos => view(photos))]);
  await waitFor(() => expect(document.querySelector('[data-container="2"][data-incoming="true"]')).not.toBeNull());
}
const containerB = () => document.querySelector<HTMLElement>('[data-container="2"]')!;
const editorImage = () => stage()!.querySelector('.compose-image img');
/** The overlay's frame rect. */
function frameRect() {
  const rect = document.querySelector('.compose-frame')!;
  return { x: Number(rect.getAttribute('x')), y: Number(rect.getAttribute('y')), width: Number(rect.getAttribute('width')), height: Number(rect.getAttribute('height')) };
}
const near = (actual: number, expected: number, tolerance = 1e-6) => expect(Math.abs(actual - expected)).toBeLessThanOrEqual(tolerance);
const key = (name: string) => act(async () => { fireEvent.keyDown(window, { key: name }); });
/** One screen pixel as a fraction of the frame's width, read from the frame drawn for V. */
const pixel = () => V.rect.w / frameRect().width;

describe('CR16·C12 Compose opens on a waiting container', () => {
  it('cr16_c12a_a_click_on_a_waiting_container_opens_compose_on_its_quick_picture', async () => {
    await workspace();
    fireEvent.click(containerB());
    await waitFor(() => expect(stage()).not.toBeNull());
    expect(editorImage()).toHaveAttribute('src', 'asset:///q/51.jpg');
    // Its frame is V's: 1:1, its left and top edges at V's fractions of the picture.
    const frame = frameRect();
    near(frame.width, frame.height, 0.5);
    const picture = stage()!.querySelector<HTMLElement>('.compose-image')!;
    const width = Number.parseFloat(picture.style.width);
    near(frame.width / width, V.rect.w, 1e-3);
  });

  it('cr16_c12b_without_a_framing_a_click_opens_nothing', async () => {
    await workspace(null);
    fireEvent.click(containerB());
    await act(async () => undefined);
    expect(stage()).toBeNull();
    expect(containerB().querySelectorAll('.photo-wait[data-over]')).toHaveLength(1);
    expect(containerB().querySelector('img')).toHaveAttribute('src', 'asset:///q/51.jpg');
  });
});

describe('CR16·C13 the saves follow the subject', () => {
  it('cr16_c13a_a_nudge_saves_to_the_exposure', async () => {
    await workspace();
    fireEvent.click(containerB());
    await waitFor(() => expect(stage()).not.toBeNull());
    const px = pixel();
    await key('ArrowRight');
    expect(commands.exposureCompositionSet).toHaveBeenCalledTimes(1);
    const [exposure, revision, values] = vi.mocked(commands.exposureCompositionSet).mock.calls[0];
    expect([exposure, revision]).toEqual([51, 0]);
    near(values.rect.x ?? Number.NaN, V.rect.x + px);
    expect([values.rect.y, values.rect.w, values.rect.h]).toEqual([V.rect.y, V.rect.w, V.rect.h]);
    expect(setComposition).not.toHaveBeenCalled();
  });

  it('cr16_c13b_once_the_photo_is_in_the_workspace_the_editor_is_on_it', async () => {
    const moved = (px: number): CompositionValues => ({ ...V, rect: { ...V.rect, x: V.rect.x + px } });
    // Photo 9 of exposure 51: its quick picture, the moved framing at revision 6 on the camera frame.
    const nine = (px: number) => photo(9, 'main', { position: 2, adjusted_preview_path: null, original_preview_path: null, thumbnail_path: null,
      quick_preview_path: '/q/51.jpg', exposure_id: 51,
      composition: composition(9, { ...moved(px), frame: QUICK_FRAME, frame_source: 'camera', origin: 'user', revision: 6 }) });
    await workspace();
    fireEvent.click(containerB());
    await waitFor(() => expect(stage()).not.toBeNull());
    const px = pixel();
    await key('ArrowRight');
    expect(commands.exposureCompositionSet).toHaveBeenCalledTimes(1);
    vi.mocked(getSessionView).mockResolvedValue(view([photo(1, 'main', { position: 1 }), nine(px)]));
    await act(async () => announce({ kind: 'photo_added', photo_id: 9, session_id: SESSION }));
    await waitFor(() => expect(document.querySelector('[data-photo-id="9"]')).not.toBeNull());
    expect(editorImage()).toHaveAttribute('src', 'asset:///q/51.jpg');
    await key('ArrowRight');
    expect(setComposition).toHaveBeenCalledTimes(1);
    const [photoId, values] = vi.mocked(setComposition).mock.calls[0];
    expect(photoId).toBe(9);
    near(values.rect.x, V.rect.x + 2 * px);
    expect(commands.exposureCompositionSet).toHaveBeenCalledTimes(1);
  });
});

describe('CR16·C14 the picture Compose shows', () => {
  const quickPhoto = (adjusted: string | null) => photo(1, 'main', { position: 1, adjusted_preview_path: adjusted, quick_preview_path: '/q/51.jpg',
    original_preview_path: '/o.jpg', thumbnail_path: null, composition: composition(1, { frame: QUICK_FRAME, frame_source: adjusted ? 'preview' : 'camera', rect: V.rect }) });

  it('cr16_c14a_a_photo_on_its_quick_picture_composes_on_it', async () => {
    layoutStage();
    await openWorkspace([view([quickPhoto(null)])]);
    await compose();
    expect(editorImage()).toHaveAttribute('src', 'asset:///q/51.jpg');
    expect(screen.getByText(NOTE)).toBeVisible();
  });

  it('cr16_c14b_capture_ones_preview_comes_first', async () => {
    layoutStage();
    await openWorkspace([view([quickPhoto('/a.jpg')])]);
    await compose();
    expect(editorImage()).toHaveAttribute('src', 'asset:///a.jpg');
    expect(screen.queryByText(NOTE)).toBeNull();
  });
});
