import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { AttributeValue, Definition, Form, FormField } from '@/services/attributes';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';
import type { Item } from '@/services/items';
import type { ResearchStatus } from '@/services/research';

vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(),
  listDefinitions: vi.fn(),
  setAttributeValue: vi.fn(),
  clearAttribute: vi.fn(),
  acceptAllSuggestions: vi.fn(),
  acceptSuggestion: vi.fn(),
  resolveConflict: vi.fn(),
}));
vi.mock('@/services/research', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/research')>()),
  researchStatus: vi.fn(),
  runResearch: vi.fn(),
}));
vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined), illustrationNotOnPiece: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(() => new Promise(() => undefined)), illustrationPointsSet: vi.fn(), illustrationPointsReset: vi.fn(),
  illustrationSendBack: vi.fn(), illustrationKeepAsGuide: vi.fn(() => new Promise(() => undefined)), illustrationTapPiece: vi.fn(),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/features/sessions/reviewQueue', async importOriginal => ({
  ...(await importOriginal<typeof import('@/features/sessions/reviewQueue')>()),
  requestTexts: vi.fn(),
}));
vi.mock('@/services/events', () => ({ onResearchChanged: vi.fn(async () => () => undefined), onSessionsChanged: vi.fn(async () => () => undefined) }));
vi.mock('@/features/form/ItemTypePicker', () => ({ ItemTypePicker: () => null, useItemTypes: () => ({ types: [], failed: false }) }));
vi.mock('@/features/form/StockFields', () => ({ StockFields: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { FormDialog, type FormFieldJump } from '@/features/form/FormDialog';
import { DimensionsStrip } from '@/features/workspace/DimensionsStrip';
import { DIMENSION_STAGE_ROOT } from '@/features/workspace/DimensionStage';
import { getForm } from '@/services/attributes';
import { illustrationApprove, illustrationRedraw, illustrationsList } from '@/services/illustrations';
import { researchStatus } from '@/services/research';
import { requestTexts } from '@/features/sessions/reviewQueue';
import { windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

const SESSION = 7;
const ITEM: Item = { id: 3, sku: 'VF-0042', folder_key: 'VF-0042', barcode: null, item_type: 'Chair', title: 'Oak chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };

function def(key: string, label: string, group: Definition['group'] = 'details'): Definition {
  return { integration: 'shopify', key, label, core_type: 'text', choices: [], validations: '{}', group, description: null, writable: true };
}
function ai(key: string, value: string, extra: Partial<AttributeValue> = {}): AttributeValue {
  return { item_id: ITEM.id, key, value: JSON.stringify(value), valid: true, provenance: 'ai', ai_confidence: 'high', ai_status: 'suggested', ai_reason: null, ai_sources: null, ai_prior: null, updated_at: 1, conflict: false, waits_for_review: true, ...extra };
}
function field(definition: Definition, value: AttributeValue | null = null): FormField {
  return { definition, value, is_default: false, is_severity: false, selected: null, default: null, saved: [] };
}
function form(details: FormField[]): Form {
  const g = (group: Definition['group'], fields: FormField[]) => ({ group, fields, filled: fields.filter(f => f.value).length, total: fields.length });
  return { item_id: ITEM.id, item_type_from_integration: false, groups: [g('details', details), g('condition', []), g('product', [])] };
}
/** Two suggestions waiting. */
const suggesting = () => form([field(def('designer', 'Designer'), ai('designer', 'Hans J. Wegner')), field(def('maker', 'Maker'), ai('maker', 'Carl Hansen'))]);
/** Every AI value checked (one accepted). */
const checked = () => form([field(def('designer', 'Designer'), ai('designer', 'Hans J. Wegner', { ai_status: 'accepted' })), field(def('notes', 'Notes'))]);
/** No AI value at all. */
const plain = () => form([field(def('designer', 'Designer')), field(def('notes', 'Notes'))]);

function status(extra: Partial<ResearchStatus> = {}): ResearchStatus {
  return { reason: null, run: { id: 1, cost_micro_usd: 0, state: 'finished', trigger: 'arranged', stage_reached: null, error: null }, steps: [], fields_filled: 0, to_review: 0, can_run: true, wait_ends_at: null, queue: null, ...extra };
}

function card(name: string, view_id: number, state: string, extra: Partial<IllustrationCard> = {}): IllustrationCard {
  const drawn = state !== 'waiting' && state !== 'removed' && state !== 'queued';
  return {
    illustration_id: state === 'waiting' ? null : 100 + view_id, view_id, name, shot: view_id, detail_of: null, state, approved: false, approved_by_publish: false,
    reason: state === 'failed' || state === 'needs_check' ? 'A reason' : null, webp_path: drawn ? `/data/illustrations/${name}.webp` : null,
    other_attempt: false, unplaced: state === 'needs_points' ? ['Width'] : [], corrections_today: 0, max_corrections: 5, source_photo_id: null, style_note: null, ...extra,
  };
}
/** C1's ten cards, in view order. */
const TEN = () => [
  card('A', 1, 'needs_points'), card('B', 2, 'needs_check'), card('C', 3, 'needs_check', { approved: true }), card('D', 4, 'failed'),
  card('E', 5, 'to_check'), card('F', 6, 'queued'), card('G', 7, 'drawing'), card('H', 8, 'out_of_date'), card('I', 9, 'removed'), card('J', 10, 'waiting'),
];
const view = (cards: IllustrationCard[], needs_approval = false): IllustrationsView => ({ needs_approval, item_type: 'Chair', cards });

/** The session's drawings key holds `drawings` (as the strip left it), and a new read answers the same. */
function seed(drawings: IllustrationsView) {
  windowClient().setQueryData(qk.drawings(SESSION), drawings);
  vi.mocked(illustrationsList).mockResolvedValue(drawings);
}

const onOpenChange = vi.fn();
function renderForm(opts: { reviewFirst?: boolean; field?: FormFieldJump | null; review?: boolean } = {}) {
  return render(
    <FormDialog open onOpenChange={onOpenChange} item={ITEM} photos={[]} sessionId={SESSION} onItemChanged={() => undefined}
      reviewFirst={opts.reviewFirst} field={opts.field ?? null} review={opts.review ? { left: 0, onNext: () => undefined } : undefined} />,
  );
}
async function openReviewTab() {
  fireEvent.click(await screen.findByRole('tab', { name: /AI review/ }));
  return screen.findByRole('region', { name: 'AI review' });
}
const listedNames = (section: HTMLElement) => within(section).queryAllByRole('article').map(article => article.getAttribute('aria-label'));
const count = () => document.querySelector('[data-review-count]')?.textContent;

beforeEach(() => {
  vi.mocked(researchStatus).mockResolvedValue(status());
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  document.getElementById(DIMENSION_STAGE_ROOT)?.remove();
});

it('ucd_c1a_lists_needs_points_needs_check_not_approved_and_failed_in_view_order', async () => {
  vi.mocked(getForm).mockResolvedValue(suggesting());
  seed(view(TEN(), false));
  renderForm();
  await openReviewTab();
  const section = await screen.findByRole('region', { name: 'Drawings' });
  expect(listedNames(section)).toEqual(['A', 'B', 'D']);
  // The same cards as the strip: the strip shows them under the same labels.
  const formCards = within(section).getAllByRole('article').map(article => article.outerHTML);
  cleanup();
  render(<DimensionsStrip sessionId={SESSION} />);
  const strip = await screen.findByRole('region', { name: 'Dimensions' });
  const stripCards = within(strip).getAllByRole('article').filter(article => ['A', 'B', 'D'].includes(article.getAttribute('aria-label')!)).map(article => article.outerHTML);
  expect(formCards).toEqual(stripCards);
});

it('ucd_c1b_to_check_not_approved_is_listed_only_while_approval_is_on', async () => {
  vi.mocked(getForm).mockResolvedValue(suggesting());
  seed(view(TEN(), true));
  renderForm();
  await openReviewTab();
  const section = await screen.findByRole('region', { name: 'Drawings' });
  expect(listedNames(section)).toEqual(['A', 'B', 'D', 'E']);
});

/** The tab panel's last element is the Drawings section, after `branch`. */
function expectSectionLast(panel: HTMLElement, branch: Element) {
  const section = within(panel).getByRole('region', { name: 'Drawings' });
  expect(within(section).getByRole('heading', { name: 'Drawings' })).toBeInTheDocument();
  expect(panel.lastElementChild).toBe(section);
  expect(branch.compareDocumentPosition(section) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
}

it('ucd_c2a_the_section_ends_the_suggestions_list', async () => {
  vi.mocked(getForm).mockResolvedValue(suggesting());
  seed(view([card('A', 1, 'needs_points')]));
  renderForm();
  const panel = await openReviewTab();
  await within(panel).findByRole('heading', { name: 'Drawings' });
  expectSectionLast(panel, within(panel).getByRole('list', { name: 'Suggestions to confirm' }));
});

it('ucd_c2b_the_section_ends_all_checked', async () => {
  vi.mocked(getForm).mockResolvedValue(checked());
  seed(view([card('A', 1, 'needs_points')]));
  renderForm({ review: true });
  const panel = await openReviewTab();
  await within(panel).findByRole('heading', { name: 'Drawings' });
  expectSectionLast(panel, within(panel).getByText('All checked ✓'));
});

it('ucd_c2c_the_section_ends_nothing_to_confirm', async () => {
  vi.mocked(getForm).mockResolvedValue(plain());
  seed(view([card('A', 1, 'needs_points')]));
  renderForm();
  const panel = await openReviewTab();
  await within(panel).findByRole('heading', { name: 'Drawings' });
  expectSectionLast(panel, within(panel).getByText('Nothing to confirm'));
});

it('ucd_c2d_no_listed_drawing_no_section', async () => {
  vi.mocked(getForm).mockResolvedValue(suggesting());
  seed(view([card('C', 3, 'needs_check', { approved: true }), card('E', 5, 'to_check'), card('H', 8, 'out_of_date')], false));
  renderForm();
  const panel = await openReviewTab();
  await within(panel).findByRole('list', { name: 'Suggestions to confirm' });
  expect(within(panel).queryByRole('heading', { name: 'Drawings' })).toBeNull();
  expect(screen.queryByRole('region', { name: 'Drawings' })).toBeNull();
});

/** Presses Redraw on D, Place points on A, Approve on B inside `scope`; what the services received and what opened. */
async function pressThree(scope: () => HTMLElement) {
  const inCard = (name: string) => within(within(scope()).getByRole('article', { name }));
  fireEvent.click(inCard('D').getByRole('button', { name: 'Redraw' }));
  await waitFor(() => expect(illustrationRedraw).toHaveBeenCalled());
  await waitFor(() => expect(inCard('B').getByRole('button', { name: 'Approve' })).toBeEnabled());
  fireEvent.click(inCard('B').getByRole('button', { name: 'Approve' }));
  await waitFor(() => expect(illustrationApprove).toHaveBeenCalled());
  await waitFor(() => expect(inCard('A').getByRole('button', { name: 'Place points' })).toBeEnabled());
  fireEvent.click(inCard('A').getByRole('button', { name: 'Place points' }));
  const stage = await screen.findByRole('dialog', { name: 'A drawing' });
  const placing = within(stage).queryByRole('group', { name: 'Place points' }) !== null;
  return { redraw: vi.mocked(illustrationRedraw).mock.calls, approve: vi.mocked(illustrationApprove).mock.calls, placingOn: placing ? 'A' : null };
}

it('ucd_c3_the_section_cards_act_as_the_strip_cards', async () => {
  const cards = [card('A', 1, 'needs_points'), card('B', 2, 'needs_check'), card('D', 4, 'failed')];
  vi.mocked(getForm).mockResolvedValue(suggesting());
  seed(view(cards));
  renderForm();
  await openReviewTab();
  await screen.findByRole('region', { name: 'Drawings' });
  const fromForm = await pressThree(() => screen.getByRole('region', { name: 'Drawings' }));
  expect(fromForm).toEqual({ redraw: [[104]], approve: [[102]], placingOn: 'A' });

  cleanup();
  vi.clearAllMocks();
  seed(view(cards));
  render(<DimensionsStrip sessionId={SESSION} />);
  await screen.findByRole('region', { name: 'Dimensions' });
  const fromStrip = await pressThree(() => screen.getByRole('region', { name: 'Dimensions' }));
  expect(fromForm).toEqual(fromStrip);
});

it('ucd_c4_the_badge_and_header_count_suggestions_plus_listed_drawings', async () => {
  vi.mocked(getForm).mockResolvedValue(suggesting());
  seed(view([card('A', 1, 'needs_points'), card('B', 2, 'needs_check'), card('D', 4, 'failed'), card('H', 8, 'out_of_date')]));
  renderForm();
  await waitFor(() => expect(count()).toBe('5'));
  expect(screen.getByRole('button', { name: '5 to review' })).toBeInTheDocument();

  cleanup();
  vi.mocked(getForm).mockResolvedValue(plain());
  seed(view([card('D', 4, 'failed'), card('C', 3, 'needs_check', { approved: true })]));
  renderForm();
  await waitFor(() => expect(count()).toBe('1'));
  expect(screen.getByRole('button', { name: '1 to review' })).toBeInTheDocument();
});

it('ucd_c5a_a_listed_drawing_lands_the_form_on_ai_review', async () => {
  vi.mocked(getForm).mockResolvedValue(plain());
  seed(view([card('A', 1, 'needs_points')]));
  renderForm({ reviewFirst: true });
  await waitFor(() => expect(screen.getByRole('tab', { name: /AI review/ })).toHaveAttribute('aria-selected', 'true'));
});

it('ucd_c5b_nothing_waiting_opens_on_the_first_step', async () => {
  vi.mocked(getForm).mockResolvedValue(plain());
  seed(view([card('H', 8, 'out_of_date')]));
  renderForm({ reviewFirst: true });
  await screen.findByRole('region', { name: 'Details fields' });
  expect(screen.getByRole('tab', { name: /Details/ })).toHaveAttribute('aria-selected', 'true');
  expect(screen.getByRole('tab', { name: /AI review/ })).toHaveAttribute('aria-selected', 'false');
});

it('ucd_c5c_a_field_position_wins_over_a_listed_drawing', async () => {
  vi.mocked(getForm).mockResolvedValue(plain());
  seed(view([card('A', 1, 'needs_points')]));
  renderForm({ reviewFirst: true, field: { key: 'designer', n: 1 } });
  await screen.findByRole('region', { name: 'Details fields' });
  expect(screen.getByRole('tab', { name: /Details/ })).toHaveAttribute('aria-selected', 'true');
  expect(screen.getByRole('tab', { name: /AI review/ })).toHaveAttribute('aria-selected', 'false');
});

it('ucd_c6_listed_drawings_never_hold_back_all_checked_or_the_writer', async () => {
  vi.mocked(getForm).mockResolvedValue(checked());
  seed(view([card('A', 1, 'needs_points'), card('D', 4, 'failed')]));
  renderForm({ review: true });
  const panel = await openReviewTab();
  const done = await within(panel).findByText('All checked ✓');
  await within(panel).findByRole('heading', { name: 'Drawings' });
  expectSectionLast(panel, done);
  // Closing the form asks the writer for the texts once, as with no drawing.
  fireEvent.click(within(screen.getByRole('dialog', { name: /Chair/ })).getAllByRole('button', { name: 'Close' })[0]);
  await waitFor(() => expect(onOpenChange).toHaveBeenCalledWith(false));
  expect(vi.mocked(requestTexts).mock.calls).toEqual([[SESSION, 'all_checked']]);
});

it('ucd_c7_the_large_view_opens_over_the_form_media_column', async () => {
  // The workspace's own stage root is there behind the form; the section's view does not go to it.
  const workspaceRoot = document.createElement('div');
  workspaceRoot.id = DIMENSION_STAGE_ROOT;
  document.body.appendChild(workspaceRoot);
  vi.mocked(getForm).mockResolvedValue(suggesting());
  seed(view([card('A', 1, 'needs_points')]));
  renderForm();
  await openReviewTab();
  const section = await screen.findByRole('region', { name: 'Drawings' });
  fireEvent.click(within(section).getByRole('button', { name: 'Open A' }));
  const stage = await screen.findByRole('dialog', { name: 'A drawing' });
  const container = document.querySelector('[data-drawings-stage]')!;
  expect(container).toContainElement(stage);
  expect(workspaceRoot).not.toContainElement(stage);
  expect(stage.parentElement).not.toBe(document.body);
  expect(screen.getByRole('dialog', { name: /Chair/ })).toContainElement(stage);

  fireEvent.click(within(stage).getByRole('button', { name: 'Close' }));
  await waitFor(() => expect(screen.queryByRole('dialog', { name: 'A drawing' })).toBeNull());
  expect(screen.getByRole('tab', { name: /AI review/ })).toHaveAttribute('aria-selected', 'true');
  expect(onOpenChange).not.toHaveBeenCalled();

  // Esc closes the large view, not the form.
  fireEvent.click(within(screen.getByRole('region', { name: 'Drawings' })).getByRole('button', { name: 'Open A' }));
  const again = await screen.findByRole('dialog', { name: 'A drawing' });
  fireEvent.keyDown(again, { key: 'Escape' });
  await waitFor(() => expect(screen.queryByRole('dialog', { name: 'A drawing' })).toBeNull());
  expect(screen.getByRole('region', { name: 'AI review' })).toBeInTheDocument();
  expect(onOpenChange).not.toHaveBeenCalled();
});
