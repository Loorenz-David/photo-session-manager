import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { GuideSetView } from '@/services/dimensionGuide';
import type { Rule } from '@/services/templateRules';

// DS2·C4 (plan DS2_drawn_at_settings; book 08D §32B point 1, 10G §11): a view's Drawn at in a set is stored as a
// difference: "Same as the Original" while the set has none of its own, the set's own once changed, and back to the
// Original's with "Use the Original's size". At `<ViewsPage itemType="Tables" viewId={3} setId={7} />`; the commands are
// mocked at `services/dimensionGuide.ts` and `services/viewSetup.ts`.

vi.mock('@/services/dimensionGuide', async () => (await import('./va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('./va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn() }));

import { dimensionGuideSetViewDrawnAtSet, dimensionGuideViewDrawnAtSet } from '@/services/dimensionGuide';
import { Assistant, AssistantProvider } from '@/components/settings-kit';
import { ViewsPage } from '../dimensions/ViewsPage';
import { TYPE, chooseSide, drawnAtRow, guide, install, installDrawnAt, sideButton, view, world } from './va3b_fixture';

const sized = (horizontal: string[], vertical: string[]) => ({ horizontal, vertical });
const WIDTH_BY_HEIGHT = sized(['width'], ['height']);
const sides = () => `${sideButton('Horizontal').textContent} × ${sideButton('Vertical').textContent}`;

/** The Original's Front is confirmed as Width × Height; the set `2 ext` (id 7) keeps Front as the Original has it. */
beforeEach(() => {
  const front = { ...view(3, 'Front', 1), drawn_at: WIDTH_BY_HEIGHT };
  const set: GuideSetView = { set_id: 7, set_name: '2 ext', guide: guide({ views: [front] }), marks: [], left_out: guide({ dimensions: [], views: [], lines: [] }) };
  install(world({ guide: guide({ views: [front] }), set, rules: [{ id: 7, display_name: '2 ext', sentence: 'Extensions is 2' } as unknown as Rule] }));
  installDrawnAt({ 3: WIDTH_BY_HEIGHT });
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('ds2_c4_set_follows_the_original_then_has_its_own_vertical_side_then_goes_back', async () => {
  render(<AssistantProvider><ViewsPage itemType={TYPE} viewId={3} setId={7} /><Assistant /></AssistantProvider>);
  await screen.findByRole('group', { name: 'Drawn at' });
  // Following the Original: its sides, said so.
  await waitFor(() => expect(drawnAtRow()).toHaveTextContent('Same as the Original'));
  expect(sides()).toBe('Width × Height');
  expect(within(drawnAtRow()).queryByRole('button', { name: "Use the Original's size" })).toBeNull();

  // The vertical side changed: one set command with both new sides; shown as the set's change.
  await chooseSide('Vertical', 'Depth');
  await waitFor(() => expect(drawnAtRow()).toHaveTextContent('Changed in this set'));
  expect(sides()).toBe('Width × Depth');
  expect(drawnAtRow()).not.toHaveTextContent('Same as the Original');
  expect(vi.mocked(dimensionGuideSetViewDrawnAtSet).mock.calls).toEqual([[7, 3, sized(['width'], ['depth'])]]);

  // Back to the Original: one set command with `null`; the Original's sides and words again.
  fireEvent.click(within(drawnAtRow()).getByRole('button', { name: "Use the Original's size" }));
  await waitFor(() => expect(drawnAtRow()).toHaveTextContent('Same as the Original'));
  expect(sides()).toBe('Width × Height');
  expect(vi.mocked(dimensionGuideSetViewDrawnAtSet).mock.calls).toEqual([[7, 3, sized(['width'], ['depth'])], [7, 3, null]]);
  // The Original is never written from a set.
  expect(dimensionGuideViewDrawnAtSet).not.toHaveBeenCalled();
});
