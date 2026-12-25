import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { GuideSetView } from '@/services/dimensionGuide';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';
import type { Rule } from '@/services/templateRules';

// DS10·C1–C3 (plan DS10_illustrator_screens; book 08D MC-DI10, MC-DI12, §29, §32 points 3 and 4): what a card says while
// its view waits, the way from "Set up this view…" to that view in Settings › Views, and what is counted. The commands
// are mocked at the services; Settings answers from the pretend Mac of the Views page's tests (`va3b_fixture.tsx`).

vi.mock('@/services/dimensionGuide', async () => (await import('@/features/settings/__tests__/va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('@/features/settings/__tests__/va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(), illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async () => () => undefined), onIllustratorRedoChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));
vi.mock('@/features/settings/LegacyPages', () => ({ LegacyPages: () => null }));
vi.mock('@/features/settings/dimensions/useStageSize', () => ({ useStageSize: () => ({ width: 800, height: 520 }) }));
vi.mock('@/features/measuring/TapeButton', () => ({ TapeButton: () => null }));
vi.mock('@/features/form/FormPhotos', () => ({ useFormPhotos: () => [] }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { illustrationsList } from '@/services/illustrations';
import { ReviewDrawings, useReviewDrawingsCount } from '@/features/form/ReviewDrawings';
import { SettingsPage } from '@/features/settings/SettingsPage';
import { TYPE, guide, install, installDrawnAt, stubStage, view, world } from '@/features/settings/__tests__/va3b_fixture';
import { DimensionCard, type DimensionHandlers } from '../DimensionCard';
import { DimensionStage } from '../DimensionStage';
import { DimensionsStrip } from '../DimensionsStrip';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

const SESSION = 7;
const card = (view_id: number, name: string, state: string, extra: Partial<IllustrationCard> = {}): IllustrationCard => ({
  illustration_id: null, view_id, name, shot: 2, detail_of: null, state, approved: false, approved_by_publish: false, reason: null, webp_path: null,
  other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: null, style_note: null, ...extra,
});
const drawings = (cards: IllustrationCard[]): IllustrationsView => ({ needs_approval: true, item_type: TYPE, cards });
const handlers: DimensionHandlers = { sessionId: SESSION, needsApproval: true, busy: false, run: vi.fn(), onRemove: vi.fn(), reload: vi.fn(), onPlace: vi.fn(), onSetUp: vi.fn() };

let stage: ReturnType<typeof stubStage>;
beforeEach(() => { window.location.hash = '#/session/7'; install(); stage = stubStage(); });
afterEach(() => { cleanup(); stage.mockRestore(); vi.clearAllMocks(); window.location.hash = ''; });

// ── C1: the sentence of each wait, and nothing that would be refused ──────────────────────────────────────

/** The card and its large view, each with a drawing already delivered, say `sentence` and offer nothing that draws or approves. */
function expectWaits(waiting: IllustrationCard, sentence: string) {
  const delivered = { ...waiting, illustration_id: 21, webp_path: '/side.png', source_photo_id: 11 };
  for (const shown of [waiting, delivered]) {
    const { unmount } = render(<DimensionCard card={shown} handlers={handlers} onOpen={() => undefined} />);
    const article = screen.getByRole('article', { name: 'Side' });
    expect(within(article).getByText(sentence)).toBeInTheDocument();
    expect(within(article).queryByRole('button', { name: /^(Draw|Redraw|Approve)$/ })).toBeNull();
    unmount();

    const large = render(<DimensionStage card={shown} index={1} total={1} photoUrl="/photo.jpg" handlers={handlers} placing={false} onPlacing={() => undefined} onClose={() => undefined} />);
    const dialog = screen.getByRole('dialog', { name: 'Side drawing' });
    expect(within(dialog).getByText(sentence)).toBeInTheDocument();
    fireEvent.click(within(dialog).getByRole('button', { name: 'Photo' }));
    expect(within(dialog).queryByRole('button', { name: /^(Draw|Redraw|Approve|Tap the piece)$/ })).toBeNull();
    large.unmount();
  }
}

it('ds10_c1a_not_set_up', () => {
  expectWaits(card(2, 'Side', 'not_set_up'), 'Set up this view in Settings › Views');
});
it('ds10_c1b_waiting_for_its_shot', () => {
  expectWaits(card(2, 'Side', 'waiting'), 'Waiting for shot 2');
});
it('ds10_c1c_waiting_for_measurements', () => {
  expectWaits(card(2, 'Side', 'waiting_values', { reason: 'Depth' }), 'Waiting for measurements: Depth');
});
it('ds10_c1d_too_many_lines', () => {
  expectWaits(card(2, 'Side', 'too_many_lines', { reason: 'Too many lines to fit the sheet' }), 'Too many lines to fit the sheet');
});
it('ds10_c1e_a_view_without_a_size_does_not_offer_another_shot', () => {
  for (const state of ['not_set_up', 'waiting_values']) {
    render(<DimensionCard card={card(2, 'Side', state)} handlers={handlers} onOpen={() => undefined} />);
    expect(screen.queryByRole('button', { name: 'Use another shot' })).toBeNull();
    cleanup();
  }
});

// ── C2: from the card to that view in Settings › Views ────────────────────────────────────────────────────

const OWN = 1_000_000_005;
/** The Original has Front and Side; the set `2 ext` (id 7) also has a view of its own, Extended. */
function withSet() {
  const original = guide({ views: [view(3, 'Front', 1), view(4, 'Side', 2)] });
  const set: GuideSetView = {
    set_id: 7, set_name: '2 ext', guide: guide({ views: [...original.views, view(OWN, 'Extended', 3)] }),
    marks: [{ entity: 'view', id: OWN, mark: 'added' }], left_out: guide({ dimensions: [], views: [], lines: [] }),
  };
  install(world({ guide: original, set, rules: [{ id: 7, display_name: '2 ext', sentence: 'Extensions is 2' } as unknown as Rule] }));
  installDrawnAt();
}
/** The session's strip with the card; its sentence pressed; then what the window shows at the new address. */
async function pressLink(shown: IllustrationCard) {
  vi.mocked(illustrationsList).mockResolvedValue(drawings([shown]));
  const strip = render(<DimensionsStrip sessionId={SESSION} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Set up this view in Settings › Views' }));
  await waitFor(() => expect(window.location.hash).toBe('#/settings'));
  strip.unmount();
  render(<SettingsPage />);
  return screen.findByRole('navigation', { name: 'Settings sections' });
}
const pageTitle = () => document.querySelector('.sk-page-title')?.textContent;

it('ds10_c2a_a_sets_own_view_opens_in_its_set', async () => {
  withSet();
  const nav = await pressLink(card(OWN, 'Extended', 'not_set_up'));
  await waitFor(() => expect(pageTitle()).toBe('Extended'));
  expect(await within(nav).findByRole('button', { name: /^Extended/ })).toHaveAttribute('aria-current', 'page');
  expect(within(nav).getByRole('combobox', { name: 'Item type' })).toHaveTextContent(TYPE);
  expect(screen.getByRole('combobox', { name: 'Set' })).toHaveTextContent('2 ext');
});
it('ds10_c2b_a_view_of_the_original_opens_in_the_original', async () => {
  withSet();
  const nav = await pressLink(card(4, 'Side', 'not_set_up'));
  await waitFor(() => expect(pageTitle()).toBe('Side'));
  expect(await within(nav).findByRole('button', { name: /^Side/ })).toHaveAttribute('aria-current', 'page');
  expect(screen.getByRole('combobox', { name: 'Set' })).toHaveTextContent('Original');
});

// ── C3: a waiting view is neither failed nor needs check ──────────────────────────────────────────────────

const THREE = () => [
  card(1, 'Front', 'to_check', { illustration_id: 21, approved: true, webp_path: '/front.png' }),
  card(2, 'Side', 'waiting_values', { reason: 'Depth' }),
  card(3, 'Top', 'needs_check', { illustration_id: 23, webp_path: '/top.png', reason: 'A leg is missing' }),
];

it('ds10_c3a_the_strips_badge_counts_the_needs_check_drawing_only', async () => {
  vi.mocked(illustrationsList).mockResolvedValue(drawings(THREE()));
  render(<DimensionsStrip sessionId={SESSION} />);
  const strip = await screen.findByRole('region', { name: 'Dimensions' });
  expect(within(strip).getByText('1 to check')).toBeInTheDocument();
  const side = within(strip).getByRole('article', { name: 'Side' });
  expect(within(side).getByText('Waiting for measurements: Depth')).toBeInTheDocument();
  expect(within(side).queryByText(/Failed|Needs check/)).toBeNull();
});
it('ds10_c3b_the_review_form_lists_and_counts_the_needs_check_drawing_only', async () => {
  vi.mocked(illustrationsList).mockResolvedValue(drawings(THREE()));
  function Form() {
    return <><output>{useReviewDrawingsCount(SESSION)}</output><ReviewDrawings sessionId={SESSION} /></>;
  }
  render(<Form />);
  const section = await screen.findByRole('region', { name: 'Drawings' });
  expect(within(section).getAllByRole('article').map(article => article.getAttribute('aria-label'))).toEqual(['Top']);
  expect(document.querySelector('output')).toHaveTextContent(/^1$/);
});
