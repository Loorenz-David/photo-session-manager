/**
 * MT2·C1 — the tape button (`plans/MT2_mac_measuring.md` U1; book 10I §What the photographer gets item 2, MC-MT6,
 * MC-MT12; `master_plan_tape.md` §6). The product form's header and the Dimensions strip's heading, services mocked.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { Form } from '@/services/attributes';
import type { Item } from '@/services/items';
import type { IllustrationsView } from '@/services/illustrations';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/dimensionGuide', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/dimensionGuide')>()),
  dimensionGuideGet: vi.fn(),
}));
vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(), listDefinitions: vi.fn(), setAttributeValue: vi.fn(), clearAttribute: vi.fn(), acceptAllSuggestions: vi.fn(),
  acceptSuggestion: vi.fn(), getPreset: vi.fn(), setPreset: vi.fn(), updateIdentity: vi.fn(),
}));
vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationsList: vi.fn(),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn() }) }));

import { toast } from 'sonner';
import { FormDialog } from '@/features/form/FormDialog';
import { DimensionsStrip } from '@/features/workspace/DimensionsStrip';
import { qk, windowClient } from '@/lib/query';
import { getForm } from '@/services/attributes';
import { dimensionGuideGet, type DimensionGuide } from '@/services/dimensionGuide';
import { illustrationsList } from '@/services/illustrations';
import { measuringOpen } from '@/services/measuring';
import { ServiceError } from '@/services/sessions';
import { TapeButton } from '../TapeButton';
import { MeasuringHost } from '../MeasuringHost';
import { snapshotOf } from './fixtures';
import { resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); });

const ITEM: Item = {
  id: 70, sku: '4412', folder_key: '4412', barcode: null, item_type: 'table', title: 'Dining table',
  origin: 'local', external_id: null, created_at: 0, updated_at: 0,
};
const FORM: Form = { item_id: 70, item_type_from_integration: false, groups: [{ group: 'details', fields: [], filled: 0, total: 0 }] };
const guide = (dimensions: number): DimensionGuide => ({
  item_type: 'table', views: [], lines: [], references: [],
  dimensions: Array.from({ length: dimensions }, (_, i) => ({ id: i + 1, attribute_key: `w${i}`, label: null, hint: null, required: false, field_missing: false })),
});

it('mt2_c1a_the_forms_header_button_opens_measuring_for_its_session', async () => {
  vi.mocked(getForm).mockResolvedValue(FORM);
  vi.mocked(dimensionGuideGet).mockResolvedValue(guide(2));
  vi.mocked(measuringOpen).mockResolvedValue(snapshotOf());
  render(<FormDialog open onOpenChange={() => undefined} item={ITEM} photos={[]} onItemChanged={() => undefined} sessionId={7} />);
  const button = await screen.findByRole('button', { name: 'Measure with the tape' });
  expect(button).toHaveTextContent('Measure');
  fireEvent.click(button);
  expect(measuringOpen).toHaveBeenCalledTimes(1);
  expect(measuringOpen).toHaveBeenCalledWith(7);
});

it('mt2_c1b_the_dimensions_strips_heading_holds_the_same_button', async () => {
  const view: IllustrationsView = {
    needs_approval: true, item_type: 'table',
    cards: [{ illustration_id: 21, view_id: 1, name: 'Front', shot: 1, detail_of: null, state: 'to_check', approved: false, approved_by_publish: false, reason: null,
      webp_path: '/d/f.webp', other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: null, style_note: null }],
  };
  vi.mocked(illustrationsList).mockResolvedValue(view);
  vi.mocked(dimensionGuideGet).mockResolvedValue(guide(2));
  vi.mocked(measuringOpen).mockResolvedValue(snapshotOf());
  render(<DimensionsStrip sessionId={9} />);
  const heading = await screen.findByRole('heading', { name: /Dimensions/ });
  const button = screen.getByRole('button', { name: 'Measure with the tape' });
  expect(heading).toContainElement(button);
  fireEvent.click(button);
  expect(measuringOpen).toHaveBeenCalledWith(9);
});

it('mt2_c1c_a_type_without_a_guide_says_so_and_still_opens', async () => {
  vi.mocked(dimensionGuideGet).mockResolvedValue(guide(0));
  vi.mocked(measuringOpen).mockResolvedValue(snapshotOf());
  render(<TapeButton sessionId={7} itemType="table" />);
  await waitFor(() => expect(windowClient().getQueryData(qk.dimensionGuide('table'))).toBeDefined());
  const button = screen.getByRole('button', { name: 'Measure with the tape' });
  act(() => button.focus());
  expect(await screen.findByRole('tooltip')).toHaveTextContent('No dimensions set for table');
  fireEvent.click(button);
  expect(measuringOpen).toHaveBeenCalledWith(7);
});

it('mt2_c1d_a_refused_open_is_a_toast_and_no_popup', async () => {
  vi.mocked(dimensionGuideGet).mockResolvedValue(guide(2));
  for (const [code, message] of [['session_changed', 'This session is not the active one'], ['nothing_to_measure', 'This session has no item to measure']]) {
    vi.mocked(measuringOpen).mockRejectedValueOnce(new ServiceError({ code, message, data: {} } as never));
    render(<><TapeButton sessionId={7} itemType="table" /><MeasuringHost /></>);
    fireEvent.click(screen.getByRole('button', { name: 'Measure with the tape' }));
    await waitFor(() => expect(toast.error).toHaveBeenCalledWith(message));
    expect(screen.queryByRole('dialog')).toBeNull();
    cleanup();
  }
});
