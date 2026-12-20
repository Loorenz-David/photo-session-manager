// NE9·C5 (`plans/NE9_look_section.md`; book `10K` NS7, MC-ND10 §2, MC-ND15 §2): `develop_rendered` writes the editor's
// picture for the photo it has open, and only for that photo.
// The harness registers the service mocks; it must be evaluated before this file's own service imports.
import { compose, layoutStage, openWorkspace, photo, stage, view } from './harness';
import { act, fireEvent, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import type { DevelopRendered } from '@/services/develop';

const rendered = vi.hoisted(() => ({ handlers: [] as ((event: DevelopRendered) => void)[] }));

vi.mock('@/services/develop', () => ({
  developGet: vi.fn(async (photoId: number) => ({
    photo_id: photoId, source: 'native', native_preview: `/previews/${photoId}/native-u-000000000000.jpg`,
    capture_one_preview: null, render12: '000000000000', stale: false,
    look: { id: 3, name: 'Main shot', origin: 'template_shot', shot_name: 'Front' }, by_hand: false, pin_state: 'following',
    controls: { global: {}, subject: {}, background: {} },
  })),
  developControls: vi.fn(async () => []),
  onDevelopChanged: vi.fn(async () => () => undefined),
  onDevelopRendered: vi.fn(async (handler: (event: DevelopRendered) => void) => {
    rendered.handlers.push(handler);
    return () => { rendered.handlers.splice(rendered.handlers.indexOf(handler), 1); };
  }),
}));

const editorImage = () => stage()!.querySelector('.compose-image img');
const send = (event: DevelopRendered) => act(() => { rendered.handlers.forEach(handler => handler(event)); });
const RENDER = 'abc123def456';

async function openOnSeven() {
  layoutStage();
  await openWorkspace([view([photo(7, 'main', { position: 1 }), photo(8, 'main', { position: 2 })])]);
  await compose();
  await waitFor(() => expect(rendered.handlers.length).toBeGreaterThan(0));
  await waitFor(() => expect(editorImage()).toHaveAttribute('src', 'asset:///previews/7/native-u-000000000000.jpg'));
}

describe('NE9·C5 the live picture', () => {
  it('ne9_c5a_an_interactive_image_of_the_open_photo_becomes_the_editor_picture', async () => {
    await openOnSeven();
    send({ photo_id: 7, render12: RENDER, url: `psm-img://photo/7/${RENDER}` });
    expect(editorImage()).toHaveAttribute('src', `psm-img://photo/7/${RENDER}`);
  });

  it('ne9_c5b_images_of_another_photo_or_arriving_after_the_editor_moved_on_change_nothing', async () => {
    await openOnSeven();
    send({ photo_id: 8, render12: RENDER, url: `psm-img://photo/8/${RENDER}` });
    expect(editorImage()).toHaveAttribute('src', 'asset:///previews/7/native-u-000000000000.jpg');

    fireEvent.keyDown(window, { key: ']' });
    await waitFor(() => expect(editorImage()).toHaveAttribute('src', 'asset:///previews/8/native-u-000000000000.jpg'));
    send({ photo_id: 7, render12: RENDER, url: `psm-img://photo/7/${RENDER}` });
    expect(editorImage()).toHaveAttribute('src', 'asset:///previews/8/native-u-000000000000.jpg');
  });
});
