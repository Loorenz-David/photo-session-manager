// NE5 — the source tag on the Original / Adjusted pill (`plans/NE5_source_tag.md`; book `10K` §Design 3, §What the
// photographer gets 7; `10M` MC-ND10 §4): rows NE5·C2(a–c), C3(a–b) at the workspace `TogglePill` / `Stage` (DOM), and
// C6(a) at the commands the window sends (every service call goes through `commands`).
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Photo } from '@/services/photos';
import type { DevelopView } from '@/services/develop';

/** Every command the window sends, in order (the services' call log), and the develop views the Mac answers. */
const mac = vi.hoisted(() => ({ log: [] as string[], views: new Map<number, unknown>() }));
vi.mock('@/services/bindings', () => ({
  commands: new Proxy({}, {
    get: (_target, name: string) => async (...args: unknown[]) => {
      mac.log.push(name);
      if (name === 'developGet') return { status: 'ok', data: mac.views.get(args[0] as number) };
      return { status: 'ok', data: null };
    },
  }),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  previewUrl: (path: string) => `asset:${path}`,
}));

import { Stage } from '../Stage';
import { TogglePill } from '../TogglePill';
import { forgetShownSource, type SourceTag, type ViewMode } from '../useWorkspaceState';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

const CAPTURE_ONE = (id: number) => `/previews/${id}/adjusted-1.jpg`;
const NATIVE = (id: number) => `/previews/${id}/native-uid${id}-abcdef012345.jpg`;

function photo(id: number, position: number): Photo {
  return {
    id,
    session_id: 7,
    classification: 'main',
    position,
    captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`,
    adjusted_preview_path: CAPTURE_ONE(id),
    thumbnail_path: `/previews/${id}/thumb-1.jpg`,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1,
    source: 'capture',
    integrity: 'ok',
    upload_state: null,
    quick_preview_path: null,
    exposure_id: null,
  };
}

function developView(id: number, native: boolean): DevelopView {
  return {
    photo_id: id,
    source: 'capture_one',
    native_preview: native ? NATIVE(id) : null,
    capture_one_preview: CAPTURE_ONE(id),
    render12: native ? 'abcdef012345' : null,
    stale: false,
    by_hand: false,
    pin_state: 'following',
    controls: { global: {}, subject: {}, background: {} },
  };
}

const noop = () => undefined;

function renderStage(photos: Photo[], active: Photo, mode: ViewMode = 'adjusted') {
  const props = { photos, mode, onToggleMode: noop, onStep: noop, onAction: noop, onMenu: noop, onItemCard: noop };
  const view = render(<Stage {...props} active={active} />);
  return { rerender: (next: Photo, nextMode: ViewMode = mode) => view.rerender(<Stage {...props} active={next} mode={nextMode} />) };
}

const tag = () => document.querySelector<HTMLElement>('.source-tag');
/** The Adjusted image shown last (the newest layer: an older one fades out under it). */
const adjustedSrc = () => document.querySelector<HTMLImageElement>('.stage-adjusted[data-newest]')?.getAttribute('src');

beforeEach(() => {
  mac.log.length = 0;
  mac.views.clear();
  mac.views.set(1, developView(1, true));
  mac.views.set(2, developView(2, false));
});

afterEach(() => {
  cleanup();
  act(() => forgetShownSource());
});

const both: SourceTag = { label: 'Capture One', onSwitch: vi.fn() };

it('ne5_c2a_both_renderings_nothing_clicked_tag_reads_capture_one_and_is_a_button', async () => {
  const [one] = [photo(1, 1)];
  renderStage([one], one);
  await waitFor(() => expect(tag()).not.toBeNull());
  expect(tag()).toHaveTextContent(/^Capture One$/);
  expect(tag()!.tagName).toBe('BUTTON');
  expect(screen.getByRole('button', { name: 'Show the native rendering' })).toBe(tag());
});

it('ne5_c2b_only_capture_one_rendering_tag_reads_capture_one_and_is_not_a_button', async () => {
  const two = photo(2, 1);
  renderStage([two], two);
  await waitFor(() => expect(tag()).not.toBeNull());
  expect(tag()).toHaveTextContent(/^Capture One$/);
  expect(tag()!.tagName).not.toBe('BUTTON');
  expect(screen.queryByRole('button', { name: /Show the (native|Capture One) rendering/ })).toBeNull();
});

it('ne5_c2c_original_selected_tag_shown_dimmed_and_a_click_does_nothing', () => {
  const onSwitch = vi.fn();
  render(<TogglePill mode="original" processing={false} onToggle={noop} tag={{ ...both, onSwitch }} />);
  expect(tag()).toHaveTextContent('Capture One');
  expect(tag()).toHaveAttribute('aria-disabled', 'true');
  fireEvent.click(tag()!);
  expect(onSwitch).not.toHaveBeenCalled();
  expect(tag()).toHaveTextContent('Capture One');
});

it('ne5_c3a_click_the_tag_shows_the_native_preview_and_a_second_click_returns', async () => {
  const one = photo(1, 1);
  renderStage([one], one);
  await waitFor(() => expect(tag()).not.toBeNull());
  expect(adjustedSrc()).toBe(`asset:${CAPTURE_ONE(1)}`);
  fireEvent.click(tag()!);
  expect(adjustedSrc()).toBe(`asset:${NATIVE(1)}`);
  expect(tag()).toHaveTextContent(/^Native$/);
  expect(screen.getByRole('button', { name: 'Show the Capture One rendering' })).toBe(tag());
  fireEvent.click(tag()!);
  expect(adjustedSrc()).toBe(`asset:${CAPTURE_ONE(1)}`);
  expect(tag()).toHaveTextContent(/^Capture One$/);
});

it('ne5_c3b_native_chosen_a_photo_without_one_shows_its_capture_one_preview_and_back_shows_native', async () => {
  const [one, two] = [photo(1, 1), photo(2, 2)];
  const stage = renderStage([one, two], one);
  await waitFor(() => expect(tag()).not.toBeNull());
  fireEvent.click(tag()!);
  expect(adjustedSrc()).toBe(`asset:${NATIVE(1)}`);

  stage.rerender(two);
  await waitFor(() => expect(adjustedSrc()).toBe(`asset:${CAPTURE_ONE(2)}`));
  await waitFor(() => expect(tag()).toHaveTextContent(/^Capture One$/));
  expect(tag()!.tagName).not.toBe('BUTTON');

  stage.rerender(one);
  await waitFor(() => expect(adjustedSrc()).toBe(`asset:${NATIVE(1)}`));
  expect(tag()).toHaveTextContent(/^Native$/);
});

it('ne5_c6a_clicks_on_the_tag_send_no_command_but_the_develop_read', async () => {
  const [one, two] = [photo(1, 1), photo(2, 2)];
  const stage = renderStage([one, two], one);
  await waitFor(() => expect(tag()).not.toBeNull());
  mac.log.length = 0;
  fireEvent.click(tag()!);
  fireEvent.click(tag()!);
  fireEvent.click(tag()!);
  stage.rerender(two);
  await waitFor(() => expect(tag()).toHaveTextContent('Capture One'));
  stage.rerender(one);
  await waitFor(() => expect(tag()).toHaveTextContent('Native'));
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(mac.log.filter(name => name !== 'developGet')).toEqual([]);
  expect(mac.log).toEqual(['developGet']);
});
