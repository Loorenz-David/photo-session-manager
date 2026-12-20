// NE5·C4(a) (`plans/NE5_source_tag.md`; book `10K` §Design 3, MC-ND13 §1): the editor opened on a photo with both
// renderings has the source tag in its toolbar; a click shows the native preview under the same framing.
// The harness registers the service mocks; it must be evaluated before this file's own service imports.
import { compose, image, layoutStage, openWorkspace, stage, transformOf, twoPhotos } from './harness';
import { act, fireEvent, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { setComposition } from '@/services/compositions';
import { forgetShownSource } from '@/features/workspace/useWorkspaceState';

const NATIVE = '/previews/1/native-uid1-abcdef012345.jpg';
vi.mock('@/services/develop', () => ({
  developGet: vi.fn(async (photoId: number) => ({
    photo_id: photoId,
    source: 'capture_one',
    native_preview: photoId === 1 ? '/previews/1/native-uid1-abcdef012345.jpg' : null,
    capture_one_preview: `/previews/${photoId}/adjusted-1.jpg`,
    render12: photoId === 1 ? 'abcdef012345' : null,
    stale: false,
  })),
  onDevelopChanged: vi.fn(async () => () => undefined),
}));

afterEach(() => act(() => forgetShownSource()));

const editorImage = () => stage()!.querySelector('.compose-image img');
const toolbarTag = () => document.querySelector<HTMLElement>('.editor-toolbar .source-tag');
/** Every handle's place on the stage, in order. */
const handles = () => [...document.querySelectorAll('.compose-handle')].map(h => `${h.getAttribute('data-handle')}@${h.getAttribute('x')},${h.getAttribute('y')}`);

it('ne5_c4a_editor_tag_switches_the_picture_to_native_framing_unchanged', async () => {
  layoutStage();
  await openWorkspace([twoPhotos()]);
  await compose();
  await waitFor(() => expect(toolbarTag()).not.toBeNull());
  expect(toolbarTag()).toHaveTextContent(/^Capture One$/);
  expect(editorImage()).toHaveAttribute('src', 'asset:///previews/1/adjusted-1.jpg');
  const placed = transformOf();
  const before = handles();
  expect(before.length).toBeGreaterThan(0);
  const shape = document.querySelector('.compose-image')!.getAttribute('style');

  fireEvent.click(toolbarTag()!);

  expect(editorImage()).toHaveAttribute('src', `asset://${NATIVE}`);
  expect(toolbarTag()).toHaveTextContent(/^Native$/);
  expect(transformOf(image())).toEqual(placed);
  expect(handles()).toEqual(before);
  expect(document.querySelector('.compose-image')!.getAttribute('style')).toBe(shape);
  expect(setComposition).not.toHaveBeenCalled();
});
