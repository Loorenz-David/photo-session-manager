// CR14·U2 — the Mac shows the quick picture (`master_plan_corrections.md` §5 QP3, QP4, QP8; book 10J LV-D23 (3)
// "on the Mac"): rows CR14·C7–C9 at the photo panel (containers, grid), the stage's picture and the stylesheet.
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
// @ts-expect-error The frontend tsconfig omits Node types; Vitest runs this test in Node.
import { readFileSync } from 'node:fs';
import { afterEach, expect, it, vi } from 'vitest';
import type { Photo } from '@/services/photos';
import type { TemplateView } from '@/services/templates';

vi.mock('@/services/templates', () => ({ getTemplateView: vi.fn() }));
vi.mock('@/services/events', () => ({ onWorkspaceEvents: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  previewUrl: (path: string) => `asset:${path}`,
}));

import { PhotoPanel } from '../PhotoPanel';
import { StageImage } from '../StageImage';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

afterEach(() => { cleanup(); vi.clearAllMocks(); });

const B = 102;

function photo(id: number, paths: Partial<Pick<Photo, 'quick_preview_path' | 'original_preview_path' | 'adjusted_preview_path' | 'thumbnail_path'>>): Photo {
  return {
    id,
    session_id: 7,
    classification: 'main',
    position: 1,
    captured_at: id * 10,
    original_preview_path: null,
    adjusted_preview_path: null,
    thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1,
    source: 'capture',
    integrity: 'ok',
    upload_state: null,
    quick_preview_path: null,
    exposure_id: null,
    ...paths,
  };
}

const container = (id: number, final_no: number, shoot_no: number) => ({
  id, final_no, shoot_no, example_file: null, example_path: null,
  presets: { split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } }, name: null, description: null,
});

/** Template A (final 1), B (final 2), both empty; `incoming` the shutters on their way. */
function templated(incoming: TemplateView['incoming']): TemplateView {
  return {
    rev: 0,
    templated: true,
    template_id: 8,
    containers: [container(101, 1, 2), container(B, 2, 1)],
    photos: [],
    differs: 0,
    can_shift_back: false,
    next_shot: 2,
    rule_name: null,
    item_type: 'Chair',
    incoming,
  };
}
function untemplated(incoming: TemplateView['incoming']): TemplateView {
  return { rev: 0, templated: false, template_id: null, containers: [], photos: [], differs: 0, can_shift_back: false, next_shot: null, rule_name: null, item_type: '', incoming };
}

/** The photo panel; returns its Main section. */
function panel(photos: Photo[], view: TemplateView): HTMLElement {
  render(
    <PhotoPanel
      photos={photos}
      templateView={view}
      onFold={() => undefined}
      onImport={async () => undefined}
      sessionsOpen={false}
      onToggleSessions={() => undefined}
      activeId={photos[0]?.id ?? null}
      selection={new Set()}
      onOpen={() => undefined}
      onToggleSelected={() => undefined}
      onMenu={() => undefined}
    />,
  );
  return screen.getByRole('region', { name: 'Main images' });
}
const sources = (root: Element) => Array.from(root.querySelectorAll('img')).map(img => img.getAttribute('src'));

// ---- CR14·C7: the containers and the waiting tile (QP3, QP8) ----

it('cr14_c7a_a_container_whose_shot_is_on_its_way_shows_its_quick_picture_under_the_sweep', () => {
  const main = panel([], templated([{ exposure_id: 51, container_id: B, quick_preview_path: '/q/51.jpg', framing: null }]));
  const b = main.querySelector('[data-container="2"]')!;
  expect(sources(b)).toEqual(['asset:/q/51.jpg']);
  expect(b.querySelectorAll('.photo-wait[data-over]')).toHaveLength(1);
  // Container A has nothing on its way.
  const a = main.querySelector('[data-container="1"]')!;
  expect(a.querySelectorAll('.photo-wait')).toHaveLength(0);
});

it('cr14_c7b_without_a_quick_picture_the_container_shows_the_sweep_alone', () => {
  const main = panel([], templated([{ exposure_id: 51, container_id: B, quick_preview_path: null, framing: null }]));
  const b = main.querySelector('[data-container="2"]')!;
  expect(sources(b)).toEqual([]);
  const waits = b.querySelectorAll('.photo-wait');
  expect(waits).toHaveLength(1);
  expect(waits[0]).not.toHaveAttribute('data-over');
});

it('cr14_c7c_an_untemplated_session_shows_a_waiting_tile_at_the_end_of_main', () => {
  const main = panel([photo(1, { adjusted_preview_path: '/a1.jpg', thumbnail_path: '/t1.jpg' })],
    untemplated([{ exposure_id: 51, container_id: null, quick_preview_path: '/q/51.jpg', framing: null }]));
  const tiles = main.querySelectorAll('.photo-tile');
  expect(tiles).toHaveLength(2);
  const last = tiles[tiles.length - 1];
  expect(sources(last)).toEqual(['asset:/q/51.jpg']);
  expect(last.querySelectorAll('.photo-wait[data-over]')).toHaveLength(1);
  expect(tiles[0].querySelectorAll('.photo-wait')).toHaveLength(0);
});

// ---- CR14·C8: a photo on its quick picture, then Capture One's (QP4, QP8) ----

it('cr14_c8a_a_photo_shows_its_quick_picture_not_the_embedded_jpeg_in_the_grid_and_the_stage', () => {
  const p = photo(5, { quick_preview_path: '/q/51.jpg', original_preview_path: '/o.jpg' });
  const main = panel([p], untemplated([]));
  const tile = main.querySelector('[data-photo-id="5"]')!;
  expect(sources(tile)).toEqual(['asset:/q/51.jpg']);
  expect(tile.querySelectorAll('.photo-wait[data-over]')).toHaveLength(1);
  cleanup();
  const stage = render(<StageImage photo={p} mode="adjusted" />).container;
  expect(sources(stage)).toEqual(['asset:/q/51.jpg']);
  expect(stage.querySelectorAll('.photo-wait[data-over]')).toHaveLength(1);
});

it('cr14_c8b_capture_ones_preview_replaces_it_and_the_sweep_goes', () => {
  const p = photo(5, { original_preview_path: '/o.jpg', adjusted_preview_path: '/a.jpg', thumbnail_path: '/t.jpg' });
  const main = panel([p], untemplated([]));
  const tile = main.querySelector('[data-photo-id="5"]')!;
  expect(sources(tile)).toEqual(['asset:/t.jpg']);
  expect(tile.querySelectorAll('.photo-wait')).toHaveLength(0);
  cleanup();
  const stage = render(<StageImage photo={p} mode="adjusted" />).container;
  const adjusted = stage.querySelector('img[src="asset:/a.jpg"]')!;
  fireEvent.load(adjusted);
  expect(adjusted).toHaveAttribute('data-visible', 'true');
  expect(stage.querySelectorAll('.photo-wait')).toHaveLength(0);
});

// ---- CR14·C9: the Mac's sweep (QP8, SW3 in Mac tokens) ----

/** A stylesheet as shipped, without its comments. */
const read = (path: string): string => (readFileSync(path, 'utf8') as string).replace(/\/\*[\s\S]*?\*\//g, '');
const CSS = read('src/features/workspace/workspace.css');
const TOKENS = read('src/styles/tokens.css');
const MEDIA = /@media[^{]*\{(?:[^{}]*\{[^{}]*\})*\s*\}/g;
const ALWAYS = CSS.replace(MEDIA, '');
/** The declarations of the rule whose selector is exactly `selector` in `css`. */
function body(css: string, selector: string): string {
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  const bodies: string[] = [];
  for (let match = pattern.exec(css); match; match = pattern.exec(css)) if (match[1].trim() === selector) bodies.push(match[2]);
  expect(bodies).toHaveLength(1);
  return bodies[0];
}
const declared = (declarations: string, property: string): string | undefined =>
  new RegExp(`(?:^|[;\\s])${property}:\\s*([^;]+);`).exec(declarations)?.[1].trim();
/** The `:root` (light) value of a token, as `[r, g, b]` 0–255. */
function rootColour(token: string): number[] {
  const value = new RegExp(`${token}:\\s*([^;]+);`).exec(body(TOKENS, ':root, [data-theme="light"]'))![1].trim();
  const hex = /^#([0-9a-fA-F]{6})$/.exec(value);
  if (hex) return [0, 2, 4].map(at => parseInt(hex[1].slice(at, at + 2), 16));
  return /^rgb\((\d+),\s*(\d+),\s*(\d+)\)$/.exec(value)!.slice(1, 4).map(Number);
}
/** WCAG relative luminance. */
function luminance(rgb: number[]): number {
  const [r, g, b] = rgb.map(c => c / 255).map(c => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
const tokenOf = (value: string | undefined) => /var\((--[\w-]+)\)/.exec(value ?? '')![1];

it('cr14_c9a_the_macs_sweep_is_a_dark_base_with_a_white_band_and_none_over_a_picture', () => {
  const base = body(ALWAYS, '.photo-wait');
  const band = body(ALWAYS, '.photo-wait::before');
  expect(declared(base, 'pointer-events')).toBe('none');
  expect(luminance(rootColour(tokenOf(declared(base, 'background'))))).toBeLessThanOrEqual(0.65);
  const gradient = declared(band, 'background')!;
  expect(gradient.startsWith('linear-gradient(')).toBe(true);
  // The band's token is the Mac's white ground (the Mac has no pure-white token): light enough to read as white.
  expect(luminance(rootColour(tokenOf(gradient)))).toBeGreaterThanOrEqual(0.85);
  const animation = declared(band, 'animation')!;
  const seconds = Number(/ ([\d.]+)s\b/.exec(animation)![1]);
  expect(seconds).toBeGreaterThanOrEqual(1.2);
  expect(seconds).toBeLessThanOrEqual(1.6);
  expect(animation.split(/\s+/)).toContain('infinite');
  expect(declared(body(ALWAYS, '.photo-wait[data-over]'), 'background')).toBe('transparent');
  const reduced = (CSS.match(MEDIA) ?? []).filter((block: string) => block.includes('prefers-reduced-motion'));
  expect(reduced.some((block: string) => /\.photo-wait::before\s*\{[^}]*animation:\s*none/.test(block))).toBe(true);
});
