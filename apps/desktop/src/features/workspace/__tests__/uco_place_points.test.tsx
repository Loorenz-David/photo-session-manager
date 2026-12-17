import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { AttributeValue, Definition, Form, FormField } from '@/services/attributes';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';
import type { Item } from '@/services/items';
import type { ResearchStatus } from '@/services/research';

/**
 * UCo·C8–C9 (book 08D §31.1; master plan uc_1217 §4.6, CP.5, D18): a needs-check card with a line without a place says
 * both and offers Place points, in the strip, the large view and the AI review's Drawings section.
 */

vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(), listDefinitions: vi.fn(), setAttributeValue: vi.fn(), clearAttribute: vi.fn(),
  acceptAllSuggestions: vi.fn(), acceptSuggestion: vi.fn(), resolveConflict: vi.fn(),
}));
vi.mock('@/services/research', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/research')>()),
  researchStatus: vi.fn(), runResearch: vi.fn(),
}));
vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined), illustrationNotOnPiece: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(() => new Promise(() => undefined)), illustrationPointsSet: vi.fn(), illustrationPointsReset: vi.fn(),
  illustrationSendBack: vi.fn(), illustrationKeepAsGuide: vi.fn(() => new Promise(() => undefined)), illustrationTapPiece: vi.fn(),
  illustrationShowAgain: vi.fn(async () => undefined), illustrationShotFollow: vi.fn(async () => undefined),
  illustrationUrl: (path: string) => path,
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

import { FormDialog } from '@/features/form/FormDialog';
import { DIMENSION_STAGE_ROOT } from '@/features/workspace/DimensionStage';
import { getForm } from '@/services/attributes';
import { illustrationsList } from '@/services/illustrations';
import { researchStatus } from '@/services/research';
import { windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { DimensionCard, type DimensionHandlers } from '../DimensionCard';
import { DimensionStage } from '../DimensionStage';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

const REASON = "The drawing's position or size differs from the photo";
const SESSION = 7;

/** C8(a)'s card: flagged by the size check, the floor clearance not placed, not approved. */
const base: IllustrationCard = {
  illustration_id: 21, view_id: 3, name: 'Front', shot: 1, detail_of: null,
  state: 'needs_check', reason: REASON, webp_path: '/w.webp',
  approved: false, approved_by_publish: false, other_attempt: false, unplaced: ['Floor clearance'], corrections_today: 0,
  max_corrections: 5, source_photo_id: 11, style_note: null, captions: [],
};
const card = (partial: Partial<IllustrationCard> = {}) => ({ ...base, ...partial });
const onPlace = vi.fn();
const handlers: DimensionHandlers = {
  sessionId: SESSION, needsApproval: true, busy: false, run: action => { void action(); },
  onRemove: () => undefined, reload: () => undefined, onPlace,
};
const showCard = (shown: IllustrationCard) => render(<DimensionCard card={shown} handlers={handlers} onOpen={() => undefined} />);
const actionLabels = (root: ParentNode, selector: string) => Array.from(root.querySelectorAll<HTMLButtonElement>(`${selector} button`)).map(button => button.textContent);
const reasonText = () => document.querySelector('.dimension-card-reason')?.textContent;

beforeEach(() => {
  vi.mocked(researchStatus).mockResolvedValue({ reason: null, run: { id: 1, cost_micro_usd: 0, state: 'finished', trigger: 'arranged', stage_reached: null, error: null }, steps: [], fields_filled: 0, to_review: 0, can_run: true, wait_ends_at: null, queue: null } as ResearchStatus);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  document.getElementById(DIMENSION_STAGE_ROOT)?.remove();
});

it('uco_c8a_a_flagged_card_names_the_line_to_place_and_offers_place_points', () => {
  showCard(card());
  expect(reasonText()).toBe(`${REASON} · Floor clearance to place`);
  const labels = actionLabels(document, '.dimension-card-actions');
  for (const label of ['Approve', 'Place points', 'Send back']) expect(labels).toContain(label);
  expect(labels.indexOf('Approve')).toBeLessThan(labels.indexOf('Place points'));
  expect(labels.indexOf('Place points')).toBeLessThan(labels.indexOf('Send back'));
});

it('uco_c8b_several_lines_and_no_reason', () => {
  const shown = showCard(card({ unplaced: ['Floor clearance', 'Seat depth'] }));
  expect(reasonText()).toBe(`${REASON} · Floor clearance, Seat depth to place`);
  shown.rerender(<DimensionCard card={card({ reason: null })} handlers={handlers} onOpen={() => undefined} />);
  expect(document.querySelector('.dimension-card-reason, .dimension-card-state')?.textContent).toBe('Floor clearance to place');
});

it('uco_c8c_no_line_missing_is_todays_needs_check_card', () => {
  showCard(card({ unplaced: [] }));
  expect(reasonText()).toBe(REASON);
  expect(screen.queryByRole('button', { name: 'Place points' })).toBeNull();
});

it('uco_c8d_approved_by_hand_offers_unapprove_and_place_points', () => {
  showCard(card({ approved: true }));
  expect(document.querySelector('.dimension-pill')).toHaveTextContent('Approved');
  const labels = actionLabels(document, '.dimension-card-actions');
  expect(labels).toContain('Unapprove');
  expect(labels).toContain('Place points');
});

it('uco_c9a_place_points_opens_the_place_points_view', () => {
  const shown = card();
  showCard(shown);
  fireEvent.click(screen.getByRole('button', { name: 'Place points' }));
  expect(onPlace).toHaveBeenCalledExactlyOnceWith(shown);
});

it('uco_c9b_the_large_view_makes_place_points_the_dark_button', () => {
  render(<DimensionStage card={card()} index={1} total={1} photoUrl={null} handlers={handlers} placing={false} onPlacing={() => undefined} onClose={() => undefined} />);
  const dialog = screen.getByRole('dialog', { name: 'Front drawing' });
  expect(within(dialog).getByRole('button', { name: 'Place points' })).toHaveAttribute('data-primary');
  expect(within(dialog).getByRole('button', { name: 'Approve' })).not.toHaveAttribute('data-primary');
});

const ITEM: Item = { id: 3, sku: 'VF-0042', folder_key: 'VF-0042', barcode: null, item_type: 'Chair', title: 'Oak chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };
function suggesting(): Form {
  const definition: Definition = { integration: 'shopify', key: 'designer', label: 'Designer', core_type: 'text', choices: [], validations: '{}', group: 'details', description: null, writable: true };
  const value: AttributeValue = { item_id: ITEM.id, key: 'designer', value: JSON.stringify('Hans J. Wegner'), valid: true, provenance: 'ai', ai_confidence: 'high', ai_status: 'suggested', ai_reason: null, ai_sources: null, ai_prior: null, updated_at: 1, conflict: false, waits_for_review: true };
  const fields: FormField[] = [{ definition, value, is_default: false, is_severity: false, selected: null, default: null, saved: [] }];
  const g = (group: Definition['group'], list: FormField[]) => ({ group, fields: list, filled: list.filter(f => f.value).length, total: list.length });
  return { item_id: ITEM.id, item_type_from_integration: false, groups: [g('details', fields), g('condition', []), g('product', [])] };
}

it('uco_c9c_the_ai_review_offers_place_points', async () => {
  vi.mocked(getForm).mockResolvedValue(suggesting());
  const drawings: IllustrationsView = { needs_approval: false, item_type: 'Chair', cards: [card()] };
  windowClient().setQueryData(qk.drawings(SESSION), drawings);
  vi.mocked(illustrationsList).mockResolvedValue(drawings);
  render(<FormDialog open onOpenChange={() => undefined} item={ITEM} photos={[]} sessionId={SESSION} onItemChanged={() => undefined} reviewFirst={false} field={null} />);
  fireEvent.click(await screen.findByRole('tab', { name: /AI review/ }));
  const section = await screen.findByRole('region', { name: 'Drawings' });
  const article = within(section).getByRole('article', { name: 'Front' });
  expect(within(article).getByRole('button', { name: 'Place points' })).toBeInTheDocument();
});
