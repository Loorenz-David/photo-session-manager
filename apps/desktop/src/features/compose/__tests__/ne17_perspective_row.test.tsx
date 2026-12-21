// NE17·C2 (`plans/NE17_perspective_compose.md`; book `10K` §Design 1, MC-ND13 §7): Composition keeps its rows in their
// order and gains, after them, a row "Perspective" with the button "4 points" and the hint "K"; on a photo Capture One
// develops the button is off and says why.
// The harness registers the service mocks; it must be evaluated before this file's own service imports.
import { compose, composition, layoutStage, openWorkspace, photo, view } from './harness';
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

vi.mock('@/services/develop', () => ({
  // Photo 1 is developed natively; photo 2 by Capture One.
  developGet: vi.fn(async (photoId: number) => ({
    photo_id: photoId,
    source: photoId === 1 ? 'native' : 'capture_one',
    native_preview: null,
    capture_one_preview: `/previews/${photoId}/adjusted-1.jpg`,
    render12: null,
    stale: false,
  })),
  onDevelopChanged: vi.fn(async () => () => undefined),
}));

const SOURCE = { w: 3000, h: 2000 };
const twoSources = () => view([
  photo(1, 'main', { position: 1, composition: composition(1, { frame: SOURCE, frame_source: 'native', rect: { x: 1 / 6, y: 0, w: 2 / 3, h: 1 } }) }),
  photo(2, 'main', { position: 2 }),
]);

const section = () => document.querySelector<HTMLElement>('.composition-section')!;
/** Each direct row of the section, named by what it holds. */
function rows(): string[] {
  return [...section().children].map(row => {
    if (row.matches('[aria-label="Kind"]')) return 'Kind';
    if (row.querySelector('#compose-shape')) return 'Shape';
    if (row.querySelector('#compose-overlay')) return 'Overlay';
    if (row.matches('.compose-degrees')) return 'Degrees · rotate · nudge';
    if (row.querySelector('input[aria-label="Straighten"], .compose-straighten') || row.matches('.compose-straighten')) return 'Straighten';
    if (row.matches('.output-preview, .split-previews')) return 'Output preview';
    if (row.matches('.compose-actions')) return 'Centre · Reset · Done';
    if (row.matches('.perspective-row')) return row.textContent ?? '';
    return row.className;
  });
}
const fourPoints = () => screen.getByRole('button', { name: '4 points' });

it('ne17_c2a_a_native_photo_has_the_perspective_row_after_the_existing_rows', async () => {
  layoutStage();
  await openWorkspace([twoSources()]);
  await compose();
  await waitFor(() => expect(fourPoints()).toBeEnabled());
  expect(rows()).toEqual(['Kind', 'Shape', 'Overlay', 'Straighten', 'Degrees · rotate · nudge', 'Output preview', 'Centre · Reset · Done', 'Perspective4 pointsK']);
  expect(section().querySelector('.perspective-row .perspective-key')).toHaveTextContent(/^K$/);
});

it('ne17_c2b_a_capture_one_photo_has_the_button_off_with_its_reason', async () => {
  layoutStage();
  await openWorkspace([twoSources()]);
  await compose();
  await waitFor(() => expect(fourPoints()).toBeEnabled());
  fireEvent.keyDown(window, { key: ']' });
  await waitFor(() => expect(fourPoints()).toBeDisabled());
  expect(fourPoints()).toHaveAttribute('title', 'Develop this photo natively to use the perspective');
  expect(rows().at(-1)).toBe('Perspective4 pointsK');
});
