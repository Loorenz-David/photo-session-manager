/**
 * NE19·C2–C5 (`plans/NE19_chart_card.md`; book `10M` MC-ND16 §A.1, §A.2, §A.5, MC-ND13 §2): the Calibrate from chart
 * dialog, opened from the Camera baseline card — choosing the chart photo, the four corners and the 24 sampling squares,
 * Measure, the result against the target, the 24 patches, Save as this camera's baseline, Place again and a refusal.
 * The services are mocked at their modules; the dialog reads through `lib/query`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/looks', () => ({ baselinesList: vi.fn(), chartMeasure: vi.fn(), chartConfirm: vi.fn() }));
vi.mock('@/services/develop', () => ({ developGet: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({
  ...await importOriginal<typeof import('@/services/sessions')>(), activeSession: vi.fn(), previewUrl: (path: string) => `asset:${path}`,
}));
vi.mock('@/services/photos', async importOriginal => ({ ...await importOriginal<typeof import('@/services/photos')>(), getSessionView: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { toast } from 'sonner';
import { developGet, type DevelopView } from '@/services/develop';
import { baselinesList, chartConfirm, chartMeasure, type Baseline, type ChartResult } from '@/services/looks';
import { getSessionView, type SessionView } from '@/services/photos';
import { ServiceError, activeSession, type Session } from '@/services/sessions';
import { BaselineCard } from '../looks/BaselineCard';

// jsdom has no PointerEvent (as in the editor's harness): a mouse event with the pointer's fields.
if (!('PointerEvent' in window)) {
  class PointerEventPolyfill extends MouseEvent {
    readonly pointerId: number;
    readonly isPrimary: boolean;
    readonly pointerType: string;
    constructor(type: string, init: PointerEventInit = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 1;
      this.isPrimary = init.isPrimary ?? true;
      this.pointerType = init.pointerType ?? 'mouse';
    }
  }
  Object.assign(window, { PointerEvent: PointerEventPolyfill });
}

type Pt = [number, number];
type Quad = [Pt, Pt, Pt, Pt];

/** The chart photo's preview is 3000 × 2000; the stage measures 500 × 320 at (10, 20) in the window. */
const SOURCE = { w: 3000, h: 2000 };
const STAGE = { left: 10, top: 20, width: 500, height: 320 };
/** Where the 3:2 preview is drawn in the stage: the largest 3:2 box inside 500 × 320, centred (480 × 320). */
const BOX = { left: 10, top: 0, width: 480, height: 320 };
/** A fraction of the picture → stage pixels. */
const inStage = ([x, y]: Pt): Pt => [BOX.left + x * BOX.width, BOX.top + y * BOX.height];

const IDENTITY: Baseline['matrix'] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const SAVED_AT = Date.UTC(2026, 11, 21, 10, 0, 0);

function photo(id: number, position: number) {
  return { id, session_id: 3, position, thumbnail_path: `/thumbs/${id}.jpg`, adjusted_preview_path: `/previews/${id}.jpg` };
}
function developView(photoId: number, source: 'native' | 'capture_one'): DevelopView {
  return {
    photo_id: photoId, source, native_preview: source === 'native' ? `/previews/native-${photoId}.jpg` : null,
    capture_one_preview: source === 'capture_one' ? `/previews/c1-${photoId}.jpg` : null, render12: null, stale: false,
    look: null, by_hand: false, pin_state: 'following', controls: {},
  } as unknown as DevelopView;
}

/** A measurement: mean, max, 24 per-patch values, the reference and the measured colours (linear sRGB). */
function result(mean: number, max: number, token = 'tok-1', over: Partial<ChartResult> = {}): ChartResult {
  return {
    token, camera_key: 'SONY|ILCE-7RM5', mean, max,
    per_patch: Array.from({ length: 24 }, (_, n) => n + 0.26),
    reference: Array.from({ length: 24 }, () => [0.18, 0.18, 0.18] as [number, number, number]),
    measured: Array.from({ length: 24 }, () => [1, 0, 0] as [number, number, number]),
    ...over,
  };
}

beforeEach(() => {
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    if (this.matches('.chart-stage')) {
      return { ...STAGE, right: STAGE.left + STAGE.width, bottom: STAGE.top + STAGE.height, x: STAGE.left, y: STAGE.top, toJSON: () => ({}) } as DOMRect;
    }
    return { left: 0, top: 0, width: 0, height: 0, right: 0, bottom: 0, x: 0, y: 0, toJSON: () => ({}) } as DOMRect;
  });
  vi.mocked(baselinesList).mockResolvedValue([]);
  vi.mocked(activeSession).mockResolvedValue({ id: 3 } as Session);
  vi.mocked(getSessionView).mockResolvedValue({ session: { id: 3 }, item: null, photos: [photo(101, 1), photo(102, 2), photo(103, 3)], rev: 1 } as unknown as SessionView);
  vi.mocked(developGet).mockImplementation(async (id: number) => developView(id, id === 103 ? 'capture_one' : 'native'));
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.resetAllMocks(); });

const dialog = () => screen.getByRole('dialog', { name: 'Calibrate from chart' });
const handles = () => [...document.querySelectorAll<HTMLElement>('.perspective-handle')];
const handlePlace = (element: HTMLElement): Pt => [parseFloat(element.style.left), parseFloat(element.style.top)];
const squares = () => [...document.querySelectorAll<SVGPolygonElement>('.chart-square')];
const squarePoints = (square: SVGPolygonElement): Pt[] => square.getAttribute('points')!.split(' ').map(pair => pair.split(',').map(Number) as Pt);

async function openDialog() {
  render(<BaselineCard />);
  fireEvent.click(await screen.findByRole('button', { name: 'Calibrate from chart…' }));
  await screen.findByRole('dialog', { name: 'Calibrate from chart' });
}

/** Opens the dialog, chooses photo `position` and loads its 3000 × 2000 preview, so the four handles show. */
async function placeOn(position = 1) {
  await openDialog();
  const choice = await screen.findByRole('listitem', { name: `Photo ${position}` });
  await waitFor(() => expect(choice).toBeEnabled());
  fireEvent.click(choice);
  const picture = await waitFor(() => {
    const image = document.querySelector<HTMLImageElement>('.chart-stage img');
    expect(image).not.toBeNull();
    return image!;
  });
  Object.defineProperty(picture, 'naturalWidth', { value: SOURCE.w, configurable: true });
  Object.defineProperty(picture, 'naturalHeight', { value: SOURCE.h, configurable: true });
  fireEvent.load(picture);
  await waitFor(() => expect(handles()).toHaveLength(4));
}

/** Drags handle `index` to `to` (a fraction of the picture). */
function drag(index: number, to: Pt) {
  const from = handlePlace(handles()[index]);
  const [x, y] = inStage(to);
  const client = (p: Pt) => ({ clientX: STAGE.left + p[0], clientY: STAGE.top + p[1] });
  fireEvent(handles()[index], new PointerEvent('pointerdown', { pointerId: 3, isPrimary: true, button: 0, ...client(from), bubbles: true }));
  fireEvent(handles()[index], new PointerEvent('pointermove', { pointerId: 3, isPrimary: true, ...client([x, y]), bubbles: true }));
  fireEvent(handles()[index], new PointerEvent('pointerup', { pointerId: 3, isPrimary: true, ...client([x, y]), bubbles: true }));
}
function placeCorners(corners: Quad) {
  corners.forEach((corner, i) => drag(i, corner));
}

/** The chart's 24 sampling squares, worked out from the corners as the book states them (MC-ND16 §A.1–§A.2). */
function expectedSquares([a, b, c, d]: Quad): Pt[][] {
  const at = (u: number, v: number): Pt => [0, 1].map(i => (1 - u) * (1 - v) * a[i] + u * (1 - v) * b[i] + u * v * c[i] + (1 - u) * v * d[i]) as Pt;
  return Array.from({ length: 24 }, (_, n) => {
    const row = Math.floor(n / 6);
    const column = n % 6;
    return [[0.3, 0.3], [0.7, 0.3], [0.7, 0.7], [0.3, 0.7]].map(([lu, lv]) => inStage(at((column + lu) / 6, (row + lv) / 4)));
  });
}
function expectSquares(corners: Quad) {
  const expected = expectedSquares(corners);
  const shown = squares();
  expect(shown).toHaveLength(24);
  shown.forEach((square, n) => {
    expect(square.getAttribute('data-patch')).toBe(String(n + 1));
    squarePoints(square).forEach((point, k) => {
      expect(point[0]).toBeCloseTo(expected[n][k][0], 6);
      expect(point[1]).toBeCloseTo(expected[n][k][1], 6);
    });
  });
}

/** A chart seen slightly turned: patch 1 top-left, then clockwise (patch 6, 24, 19). */
const CHART: Quad = [[0.3, 0.3], [0.72, 0.28], [0.74, 0.62], [0.28, 0.6]];

async function measured(answer: ChartResult) {
  vi.mocked(chartMeasure).mockResolvedValueOnce(answer);
  await placeOn();
  placeCorners(CHART);
  fireEvent.click(screen.getByRole('button', { name: 'Measure' }));
  await screen.findByRole('list', { name: 'Patches' });
}

describe('NE19·C2 choosing the photo, placing the corners, Measure', () => {
  it('ne19_c2a_native_photos_are_selectable_and_a_capture_one_photo_is_disabled_with_develop_it_natively_first', async () => {
    await openDialog();
    const first = await screen.findByRole('listitem', { name: 'Photo 1' });
    const third = screen.getByRole('listitem', { name: 'Photo 3' });
    await waitFor(() => expect(third).toBeDisabled());
    await waitFor(() => expect(first).toBeEnabled());
    expect(screen.getByRole('listitem', { name: 'Photo 2' })).toBeEnabled();
    expect(within(third).getByText('Develop it natively first')).toBeInTheDocument();
    expect(within(first).queryByText('Develop it natively first')).not.toBeInTheDocument();
    fireEvent.click(third);
    expect(document.querySelector('.chart-stage')).toBeNull();
  });

  it('ne19_c2b_the_24_squares_sit_in_a_4_by_6_grid_at_the_central_40_percent_of_each_cell_and_follow_the_handles', async () => {
    await placeOn();
    expect(screen.getByText("Put the four corners on the chart's outer corners. Start at the brown patch (dark skin), then go clockwise.")).toBeInTheDocument();
    const start: Quad = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]];
    expectSquares(start);
    placeCorners(CHART);
    handles().forEach((handle, i) => {
      const [x, y] = inStage(CHART[i]);
      expect(handlePlace(handle)[0]).toBeCloseTo(x, 6);
      expect(handlePlace(handle)[1]).toBeCloseTo(y, 6);
    });
    expectSquares(CHART);
    drag(2, [0.8, 0.7]);
    expectSquares([CHART[0], CHART[1], [0.8, 0.7], CHART[3]]);
  });

  it('ne19_c2c_measure_sends_one_chart_measure_with_the_corners_as_fractions_in_the_placed_order_and_edition_2014', async () => {
    vi.mocked(chartMeasure).mockResolvedValue(result(1.4, 3.2));
    await placeOn(2);
    // The chart lies turned a quarter: patch 1 (dark skin) is at the top right, and the person goes clockwise from it.
    const turned: Quad = [[0.7, 0.25], [0.72, 0.75], [0.3, 0.78], [0.28, 0.22]];
    placeCorners(turned);
    fireEvent.click(screen.getByRole('button', { name: 'Measure' }));
    await waitFor(() => expect(chartMeasure).toHaveBeenCalledTimes(1));
    const [photoId, corners, edition] = vi.mocked(chartMeasure).mock.calls[0];
    expect(photoId).toBe(102);
    expect(edition).toBe('2014');
    expect(corners).toHaveLength(4);
    corners.forEach((corner, i) => {
      expect(corner[0]).toBeCloseTo(turned[i][0], 9);
      expect(corner[1]).toBeCloseTo(turned[i][1], 9);
    });
  });
});

describe('NE19·C3 the result', () => {
  it('ne19_c3a_within_the_target_and_above_the_target_both_leave_save_enabled', async () => {
    await measured(result(1.4, 3.2));
    expect(within(dialog()).getByText('ΔE mean 1.4 · max 3.2')).toBeInTheDocument();
    expect(within(dialog()).getByText('Within the target (mean ≤ 2.0, max ≤ 4.0)')).toBeInTheDocument();
    expect(within(dialog()).queryByText('Above the target')).not.toBeInTheDocument();
    expect(screen.getByRole('button', { name: "Save as this camera's baseline" })).toBeEnabled();

    vi.mocked(chartMeasure).mockResolvedValueOnce(result(2.6, 5.0, 'tok-2'));
    fireEvent.click(screen.getByRole('button', { name: 'Place again' }));
    await waitFor(() => expect(handles()).toHaveLength(4));
    fireEvent.click(screen.getByRole('button', { name: 'Measure' }));
    await screen.findByText('ΔE mean 2.6 · max 5.0');
    expect(within(dialog()).getByText('Above the target')).toBeInTheDocument();
    expect(within(dialog()).queryByText('Within the target (mean ≤ 2.0, max ≤ 4.0)')).not.toBeInTheDocument();
    expect(screen.getByRole('button', { name: "Save as this camera's baseline" })).toBeEnabled();
  });

  it('ne19_c3a_a_max_over_4_alone_is_above_the_target', async () => {
    await measured(result(1.2, 4.3));
    expect(within(dialog()).getByText('Above the target')).toBeInTheDocument();
  });

  it('ne19_c3b_24_swatch_pairs_in_chart_order_each_with_its_delta_e_to_one_decimal', async () => {
    const reference = Array.from({ length: 24 }, () => [0.18, 0.18, 0.18] as [number, number, number]);
    reference[0] = [1, 1, 1];
    await measured(result(1.4, 3.2, 'tok-1', { reference }));
    const patches = within(screen.getByRole('list', { name: 'Patches' })).getAllByRole('listitem');
    expect(patches).toHaveLength(24);
    expect(patches[0]).toHaveAccessibleName('Patch 1 Dark skin');
    expect(patches[5]).toHaveAccessibleName('Patch 6 Bluish green');
    expect(patches[18]).toHaveAccessibleName('Patch 19 White 9.5');
    expect(patches[23]).toHaveAccessibleName('Patch 24 Black 2');
    patches.forEach((patch, n) => {
      expect(patch.querySelector('.chart-patch-delta')).toHaveTextContent(new RegExp(`^${n}\\.3$`));
      const swatches = [...patch.querySelectorAll<HTMLElement>('.chart-swatch-reference, .chart-swatch-measured')];
      expect(swatches.map(s => s.className)).toEqual(['chart-swatch-reference', 'chart-swatch-measured']);
      expect(swatches[0].style.background).toBe(n === 0 ? 'rgb(255, 255, 255)' : 'rgb(118, 118, 118)');
      expect(swatches[1].style.background).toBe('rgb(255, 0, 0)');
    });
  });
});

describe('NE19·C4 saving, or not', () => {
  it('ne19_c4a_save_confirms_the_token_once_closes_the_dialog_says_so_and_the_card_row_updates', async () => {
    const saved: Baseline = { camera_key: 'SONY|ILCE-7RM5', rev: 1, matrix: IDENTITY, chart_edition: '2014', delta_e_mean: 1.4, delta_e_max: 3.2, created_at: SAVED_AT };
    vi.mocked(chartConfirm).mockResolvedValue(saved);
    await measured(result(1.4, 3.2, 'tok-77'));
    fireEvent.click(screen.getByRole('button', { name: "Save as this camera's baseline" }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(chartConfirm).toHaveBeenCalledTimes(1);
    expect(chartConfirm).toHaveBeenCalledWith('tok-77');
    expect(toast.success).toHaveBeenCalledWith('Baseline saved. Unpublished photos of this camera follow it.');
    const date = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(SAVED_AT);
    const row = await screen.findByRole('listitem', { name: 'SONY ILCE-7RM5' });
    expect(within(row).getByText(`Calibrated ${date} · ΔE mean 1.4 · max 3.2`)).toBeInTheDocument();
  });

  it('ne19_c4b_closing_the_dialog_or_place_again_without_saving_confirms_nothing', async () => {
    await measured(result(1.4, 3.2));
    fireEvent.click(screen.getByRole('button', { name: 'Place again' }));
    await waitFor(() => expect(handles()).toHaveLength(4));
    expect(screen.queryByRole('list', { name: 'Patches' })).not.toBeInTheDocument();
    vi.mocked(chartMeasure).mockResolvedValueOnce(result(1.5, 3.3, 'tok-2'));
    fireEvent.click(screen.getByRole('button', { name: 'Measure' }));
    await screen.findByText('ΔE mean 1.5 · max 3.3');
    fireEvent.click(within(dialog()).getByRole('button', { name: 'Cancel' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(chartConfirm).not.toHaveBeenCalled();
    expect(toast.success).not.toHaveBeenCalled();
  });
});

describe('NE19·C5 a refused measurement', () => {
  it('ne19_c5a_perspective_invalid_says_the_points_do_not_form_a_usable_rectangle_and_shows_step_2_again', async () => {
    vi.mocked(chartMeasure).mockRejectedValue(new ServiceError({ code: 'perspective_invalid', message: 'perspective_invalid', data: {} }));
    await placeOn();
    fireEvent.click(screen.getByRole('button', { name: 'Measure' }));
    expect(await within(dialog()).findByRole('alert')).toHaveTextContent('Those four points do not form a usable rectangle');
    expect(handles()).toHaveLength(4);
    expect(squares()).toHaveLength(24);
    expect(screen.getByRole('button', { name: 'Measure' })).toBeEnabled();
    expect(screen.queryByRole('list', { name: 'Patches' })).not.toBeInTheDocument();
    expect(chartConfirm).not.toHaveBeenCalled();
  });
});
