// NE9·C1, C2, C6, C7, C8 (`plans/NE9_look_section.md`; book `10K` §Design 1–3, §What the photographer gets 2, MC-ND9,
// PC-2): the Look section in the editor's Tools panel, the picker, the photo's actions, Capture One photos, and the
// editor's keys while a slider's number field has focus.
// The harness registers the service mocks; it must be evaluated before this file's own service imports.
import { compose, layoutStage, openWorkspace, photo, stage, transformOf, twoPhotos, view } from './harness';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { DevelopView } from '@/services/develop';

const develop = vi.hoisted(() => ({ views: new Map<number, unknown>() }));

vi.mock('@/services/develop', () => ({
  developGet: vi.fn(async (photoId: number) => develop.views.get(photoId) ?? {
    photo_id: photoId, source: 'capture_one', native_preview: null, capture_one_preview: `/previews/${photoId}/adjusted-1.jpg`, render12: null,
    stale: false, look: null, by_hand: false, pin_state: 'following', controls: { global: {}, subject: {}, background: {} },
  }),
  developControls: vi.fn(async () => [
    { id: 'exposure', unit: '1/100 EV', min: -500, max: 500, default: 0 },
    { id: 'temperature', unit: 'K', min: 2000, max: 15000, default: null },
    { id: 'tint', unit: '1/10', min: -1500, max: 1500, default: null },
    { id: 'contrast', unit: 'step', min: -100, max: 100, default: 0 },
    { id: 'highlights', unit: 'step', min: -100, max: 100, default: 0 },
    { id: 'shadows', unit: 'step', min: -100, max: 100, default: 0 },
    { id: 'saturation', unit: 'step', min: -100, max: 100, default: 0 },
  ]),
  developAdjust: vi.fn(async () => ({})),
  developBackToLook: vi.fn(async () => []),
  developSetLook: vi.fn(async () => []),
  developCopyTo: vi.fn(async () => []),
  developSaveAsLook: vi.fn(async () => ({})),
  developInteractive: vi.fn(async () => ({ url: 'psm-img://photo/1/000000000000', render12: '000000000000' })),
  onDevelopChanged: vi.fn(async () => () => undefined),
  onDevelopRendered: vi.fn(async () => () => undefined),
  onLooksChanged: vi.fn(async () => () => undefined),
}));

import { developBackToLook, developCopyTo, developSaveAsLook, developSetLook } from '@/services/develop';
import { forgetShownSource } from '@/features/workspace/useWorkspaceState';
import { LookSection } from '../LookSection';

function nativeView(photoId: number, over: Partial<DevelopView> = {}): DevelopView {
  return {
    photo_id: photoId, source: 'capture_one', native_preview: `/previews/${photoId}/native-u-abcdef012345.jpg`,
    capture_one_preview: `/previews/${photoId}/adjusted-1.jpg`, render12: 'abcdef012345', stale: false,
    look: { id: 3, name: 'Main shot', origin: 'template_shot', shot_name: 'Front' }, by_hand: false, pin_state: 'following',
    controls: { global: {}, subject: {}, background: {} },
    ...over,
  };
}

afterEach(() => {
  act(() => forgetShownSource());
  develop.views.clear();
  window.localStorage.removeItem('tools.sections');
});

const sections = () => [...document.querySelectorAll<HTMLElement>('aside.tools-panel .tools-section')];
const lookSection = () => sections().find(section => section.querySelector('.tools-section-title')?.textContent === 'Look')!;
const toolbarTag = () => document.querySelector<HTMLElement>('.editor-toolbar .source-tag');

/** Opens the editor on photo 1 with its develop view and waits for the Look header to read the look. */
async function openEditor(first: DevelopView, photos = twoPhotos()) {
  develop.views.set(first.photo_id, first);
  window.localStorage.removeItem('tools.sections');
  layoutStage();
  await openWorkspace([photos]);
  await compose();
  await waitFor(() => expect(lookSection()?.querySelector('.tools-section-summary')?.textContent).not.toBe(''));
}

/** Opens the disclosure (it stays as the window last left it, so it is clicked only when closed). */
async function openDisclosure() {
  const disclosure = await within(lookSection()).findByRole('button', { name: 'Adjust this photo…' });
  if (disclosure.getAttribute('aria-expanded') !== 'true') fireEvent.click(disclosure);
}

/** Opens the Look section and its disclosure. */
async function openAdjust() {
  fireEvent.click(within(lookSection()).getByRole('button', { name: /^Look/ }));
  await openDisclosure();
}

describe('NE9·C1 the folded Look section', () => {
  it('ne9_c1a_composition_then_look_folded_with_the_look_name_and_no_dot', async () => {
    await openEditor(nativeView(1));
    expect(sections().map(section => section.querySelector('.tools-section-title')?.textContent)).toEqual(['Composition', 'Look']);
    const [composition, look] = sections();
    expect(composition.getAttribute('data-open')).toBe('true');
    expect(composition.querySelector('#compose-shape')).not.toBeNull();
    expect(look.getAttribute('data-open')).toBe('false');
    expect(look.querySelector('.tools-section-body')).toBeNull();
    await waitFor(() => expect(look.querySelector('.tools-section-summary')).toHaveTextContent(/^Main shot$/));
    expect(within(look).queryByRole('img', { name: 'This photo has its own changes' })).toBeNull();
  });

  it('ne9_c1b_own_changes_show_the_dot_with_its_label', async () => {
    await openEditor(nativeView(1, { by_hand: true }));
    await waitFor(() => expect(within(lookSection()).getByRole('img', { name: 'This photo has its own changes' })).toBeInTheDocument());
  });
});

describe('NE9·C2 the look picker', () => {
  const look = (origin: NonNullable<DevelopView['look']>['origin'], shot: string | null = null) => nativeView(1, { source: 'native', look: { id: 3, name: 'Main shot', origin, shot_name: shot } });
  const origin = () => document.querySelector('.look-origin')?.textContent;

  it('ne9_c2a_the_origin_line_reads_where_the_look_came_from', () => {
    const props = { looks: [], nativeShown: true, tag: null, others: [] };
    const { rerender } = render(<LookSection view={look('template_shot', 'Front')} {...props} />);
    expect(origin()).toBe("From the template's Front shot");
    rerender(<LookSection view={look('settings_main')} {...props} />);
    expect(origin()).toBe("Settings' main look");
    rerender(<LookSection view={look('picked')} {...props} />);
    expect(origin()).toBe('Chosen for this photo');
    cleanup();
  });

  it('ne9_c2b_choosing_another_look_is_one_set_look_call', () => {
    render(<LookSection view={look('template_shot', 'Front')} looks={[{ id: 3, name: 'Main shot' }, { id: 8, name: 'Detail' }]} nativeShown tag={null} others={[]} />);
    fireEvent.change(screen.getByLabelText('Look'), { target: { value: '8' } });
    expect(developSetLook).toHaveBeenCalledTimes(1);
    expect(developSetLook).toHaveBeenCalledWith([1], 8);
    expect(developBackToLook).not.toHaveBeenCalled();
    expect(developCopyTo).not.toHaveBeenCalled();
    expect(developSaveAsLook).not.toHaveBeenCalled();
    cleanup();
  });
});

describe('NE9·C6 the photo actions', () => {
  it('ne9_c6a_back_to_look_disabled_without_own_changes_and_one_call_with_them', async () => {
    develop.views.set(2, nativeView(2, { source: 'native', by_hand: false }));
    await openEditor(nativeView(1, { source: 'native', by_hand: true }));
    await openAdjust();
    fireEvent.click(await screen.findByRole('button', { name: 'Back to look' }));
    expect(developBackToLook).toHaveBeenCalledTimes(1);
    expect(developBackToLook).toHaveBeenCalledWith([1]);
    fireEvent.keyDown(window, { key: ']' });
    await waitFor(() => expect(document.querySelector('.stage-place')).toHaveTextContent('2 of 2'));
    await waitFor(() => expect(screen.getByRole('button', { name: 'Back to look' })).toBeDisabled());
  });

  it('ne9_c6b_three_selected_copy_to_the_other_two', async () => {
    const photos = view([photo(1, 'main', { position: 1 }), photo(2, 'main', { position: 2 }), photo(3, 'main', { position: 3 })]);
    develop.views.set(1, nativeView(1, { source: 'native', by_hand: true }));
    window.localStorage.removeItem('tools.sections');
    layoutStage();
    await openWorkspace([photos]);
    const tiles = [...document.querySelectorAll<HTMLElement>('.photo-panel [data-photo-id]')];
    tiles.forEach(tile => fireEvent.click(tile, { metaKey: true }));
    await compose();
    await openAdjust();
    const copy = await screen.findByRole('button', { name: 'Copy to 2 selected' });
    fireEvent.click(copy);
    expect(developCopyTo).toHaveBeenCalledTimes(1);
    const [source, targets] = vi.mocked(developCopyTo).mock.calls[0];
    expect(source).toBe(1);
    expect([...targets].sort()).toEqual([2, 3]);
  });

  it('ne9_c6c_save_as_look_names_it_and_enter_confirms_an_empty_name_cannot', async () => {
    await openEditor(nativeView(1, { source: 'native' }));
    await openAdjust();
    fireEvent.click(await screen.findByRole('button', { name: 'Save as look…' }));
    const name = screen.getByLabelText('New look name');
    expect(screen.getByRole('button', { name: 'Save' })).toBeDisabled();
    fireEvent.change(name, { target: { value: '   ' } });
    expect(screen.getByRole('button', { name: 'Save' })).toBeDisabled();
    fireEvent.keyDown(name, { key: 'Enter' });
    expect(developSaveAsLook).not.toHaveBeenCalled();
    fireEvent.change(name, { target: { value: 'Oak' } });
    fireEvent.keyDown(name, { key: 'Enter' });
    expect(developSaveAsLook).toHaveBeenCalledTimes(1);
    expect(developSaveAsLook).toHaveBeenCalledWith(1, 'Oak');
    expect(stage()).not.toBeNull();
  });
});

describe('NE9·C7 a Capture One photo', () => {
  it('ne9_c7a_on_capture_one_the_section_points_to_native_and_show_native_switches_the_tag', async () => {
    await openEditor(nativeView(1));
    await waitFor(() => expect(toolbarTag()).toHaveTextContent(/^Capture One$/));
    fireEvent.click(within(lookSection()).getByRole('button', { name: /^Look/ }));
    const body = lookSection().querySelector<HTMLElement>('.tools-section-body')!;
    expect(body).toHaveTextContent('Adjustments apply to the native rendering');
    expect(body.querySelector('input[type="range"]')).toBeNull();
    expect(within(body).queryByRole('button', { name: 'Adjust this photo…' })).toBeNull();
    fireEvent.click(within(body).getByRole('button', { name: 'Show Native' }));
    expect(toolbarTag()).toHaveTextContent(/^Native$/);
    await openDisclosure();
    await waitFor(() => expect(lookSection().querySelectorAll('input[type="range"]').length).toBe(7));
  });
});

describe('NE9·C8 the editor keys and a slider field', () => {
  it('ne9_c8a_arrows_r_and_escape_stay_in_the_field_escape_leaves_it_first', async () => {
    await openEditor(nativeView(1, { source: 'native' }));
    await openAdjust();
    const field = await screen.findByLabelText('Contrast value');
    const before = transformOf();
    act(() => field.focus());
    for (const key of ['ArrowLeft', 'ArrowUp', 'ArrowRight', 'ArrowDown', 'r', 'R']) fireEvent.keyDown(field, { key });
    expect(transformOf()).toEqual(before);
    expect(stage()).not.toBeNull();
    fireEvent.keyDown(field, { key: 'Escape' });
    expect(document.activeElement).not.toBe(field);
    expect(stage()).not.toBeNull();
    expect(transformOf()).toEqual(before);
  });
});
