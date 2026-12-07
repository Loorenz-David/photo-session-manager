// CR6·U2 — the loading sweep (master_plan_corrections §5 SW; changelog D23 (2)): rows CR6·C5–C6. Every photo container
// on the phone shows the moving placeholder from the shutter until its picture's `load`; a later version of a picture
// already shown is not a wait; the placeholder's look is a clearly visible sweep. Fixtures: helpers' chair session (B's
// photo 201, tile "02 · Back"), the waiting session (a photo on its way to "03 · Container 3"), LV10's composed session.
// @ts-expect-error The frontend tsconfig omits Node types; Vitest runs this test in Node.
import { readFileSync } from 'node:fs';
import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { advance, chairSession, composedSession, lift, macChanges, phoneEnv, press, startPhone, waitingSession } from './helpers';

const X_B = 44;
const Y = 742;
const dock = () => screen.getByTestId('dock');
const tile = (label: string, within_: Element = dock()) => within_.querySelector(`[aria-label="${label}"]`) as HTMLElement;
const tileB = () => tile('02 · Back');
const waits = (within_: Element) => within_.querySelectorAll('[data-testid="photo-wait"]');
const withPreview = (preview: string | null) => chairSession(s => {
  s.shots[0].photo = { photo_id: 201, revision: 3, ratio: 1, preview };
});

// ---- CR6·C5: from the shutter until the picture has loaded, in every container ----

test('cr6_c5a_the_dock_tile_sweeps_over_its_picture_until_it_loads', async () => {
  const env = phoneEnv();
  await startPhone(env, withPreview('k1'));
  const img = tileB().querySelector('img')!;
  expect(img.getAttribute('src')).toBe('/api/phone/v1/photos/201/preview?pair=T&v=k1');
  expect(waits(tileB())).toHaveLength(1);
  expect(waits(tileB())[0].hasAttribute('data-gave-up')).toBe(false);
  fireEvent.load(img);
  expect(waits(tileB())).toHaveLength(0);
  expect(tileB().querySelector('img')).not.toBeNull();
});

test('cr6_c5b_the_preview_and_its_photo_row_sweep_until_their_own_pictures_load', async () => {
  const env = phoneEnv();
  await startPhone(env, withPreview('k1'));
  press(dock(), X_B, Y);
  lift(dock(), X_B, Y);
  await advance(0);
  const viewport = screen.getByTestId('preview-viewport');
  expect(screen.getByTestId('preview-photo')).toBeTruthy();
  expect(waits(viewport)).toHaveLength(1);
  expect(screen.getByTestId('preview').textContent).not.toContain('Preparing preview…');
  const stripTile = tile('02 · Back', screen.getByTestId('preview-strip'));
  expect(waits(stripTile)).toHaveLength(1);
  fireEvent.load(screen.getByTestId('preview-photo'));
  expect(waits(viewport)).toHaveLength(0);
  expect(waits(stripTile)).toHaveLength(1);
  fireEvent.load(stripTile.querySelector('img')!);
  expect(waits(stripTile)).toHaveLength(0);
});

test('cr6_c5c_a_composed_picture_sweeps_until_it_loads', async () => {
  const env = phoneEnv();
  await startPhone(env, composedSession());
  expect(tileB().querySelector('[data-testid="composed-frame"]')).not.toBeNull();
  expect(waits(tileB())).toHaveLength(1);
  fireEvent.load(tileB().querySelector('[data-testid="composed-frame"] img')!);
  expect(waits(tileB())).toHaveLength(0);
});

test('cr6_c5d_a_new_version_of_a_picture_already_shown_is_not_a_wait', async () => {
  const env = phoneEnv();
  await startPhone(env, withPreview('k1'));
  fireEvent.load(tileB().querySelector('img')!);
  await macChanges(env, withPreview('k2'));
  const img = tileB().querySelector('img')!;
  expect(img.getAttribute('src')!.endsWith('&v=k2')).toBe(true);
  expect(waits(tileB())).toHaveLength(0);
  fireEvent.load(img);
  expect(waits(tileB())).toHaveLength(0);
});

test('cr6_c5e_the_sweep_runs_from_the_shutter_until_the_picture_is_drawn', async () => {
  const env = phoneEnv();
  await startPhone(env, waitingSession());
  const shotC = () => tile('03 · Container 3');
  expect(waits(shotC())).toHaveLength(1);
  const arrived = (preview: string | null) => waitingSession(s => {
    s.shots[2].photo = { photo_id: 209, revision: 1, ratio: 1, preview };
    s.shots[2].incoming = false;
  });
  await macChanges(env, arrived(null));
  expect(waits(shotC())).toHaveLength(1);
  await macChanges(env, arrived('k1'));
  expect(waits(shotC())).toHaveLength(1);
  expect(shotC().querySelector('img')!.getAttribute('src')).toBe('/api/phone/v1/photos/209/preview?pair=T&v=k1');
  fireEvent.load(shotC().querySelector('img')!);
  expect(waits(shotC())).toHaveLength(0);
});

// ---- CR6·C6: the sweep is clearly visible ----

/** The phone's stylesheet as shipped, without its comments, and without its `@media` blocks. */
const CSS = readFileSync('src/phone/phone.css', 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
const ALWAYS = CSS.replace(/@media[^{]*\{(?:[^{}]*\{[^{}]*\})*\s*\}/g, '');
/** The declarations of the rule whose selector is exactly `selector` (outside `@media`). */
function body(selector: string): string {
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  const bodies: string[] = [];
  for (let match = pattern.exec(ALWAYS); match; match = pattern.exec(ALWAYS)) if (match[1].trim() === selector) bodies.push(match[2]);
  expect(bodies).toHaveLength(1);
  return bodies[0];
}
const declared = (declarations: string, property: string): string | undefined =>
  new RegExp(`(?:^|[;\\s])${property}:\\s*([^;]+);`).exec(declarations)?.[1].trim();
/** WCAG relative luminance of a `#rrggbb` colour. */
function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map(at => parseInt(hex.slice(at, at + 2), 16) / 255)
    .map(c => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

test('cr6_c6a_the_placeholder_is_a_dark_enough_grey_with_a_white_band_crossing_it_every_1_2_to_1_6_s', () => {
  const base = body('.ph-photo-wait');
  const band = body('.ph-photo-wait::before');
  const token = /^var\((--ph-[\w-]+)\)$/.exec(declared(base, 'background') ?? '')![1];
  const value = new RegExp(`${token}:\\s*(#[0-9a-fA-F]{6});`).exec(body(':root'))![1];
  expect(luminance(value)).toBeLessThanOrEqual(0.65);
  const gradient = declared(band, 'background')!;
  expect(gradient.startsWith('linear-gradient(')).toBe(true);
  expect(gradient).toContain('var(--ph-white)');
  const opacity = declared(band, 'opacity');
  if (opacity !== undefined) expect(Number(opacity)).toBeGreaterThanOrEqual(0.9);
  const animations = [declared(base, 'animation'), declared(band, 'animation')].filter(a => a !== undefined) as string[];
  expect(animations).toHaveLength(1);
  const seconds = Number(/ ([\d.]+)s\b/.exec(animations[0])![1]);
  expect(seconds).toBeGreaterThanOrEqual(1.2);
  expect(seconds).toBeLessThanOrEqual(1.6);
  expect(animations[0].split(/\s+/)).toContain('infinite');
});
