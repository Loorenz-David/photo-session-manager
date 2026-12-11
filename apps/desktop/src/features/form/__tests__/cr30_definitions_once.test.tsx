/**
 * CR30·U3 row C12(a) — the attribute definitions are one kept answer of the window (`master_plan_corrections.md` §5 QC2):
 * Details' customize list, Settings → Writer and Settings → Research read them once. Details is mounted as
 * `p11_form_ui.test.tsx` mounts it; Writer and Research as their suites do. Reads are counted on the mocked services.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { Definition, Form, Group } from '@/services/attributes';
import type { Item } from '@/services/items';
import type { ResearchSettings } from '@/services/settings';

vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(), listDefinitions: vi.fn(), getPreset: vi.fn(async () => []), setPreset: vi.fn(),
}));
vi.mock('@/services/writer', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/writer')>()), writerSettingsGet: vi.fn() }));
vi.mock('@/services/research', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/research')>()), researchSecretsState: vi.fn(async () => ({ model: false, search: false, reader: false })),
}));
vi.mock('@/services/settings', () => ({ saveResearchSettings: vi.fn() }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { success: vi.fn(), error: vi.fn() }) }));

import { FormDialog } from '@/features/form/FormDialog';
import { ResearchSection } from '@/features/settings/ResearchSection';
import { WriterSection } from '@/features/settings/WriterSection';
import { getForm, listDefinitions } from '@/services/attributes';
import { writerSettingsGet } from '@/services/writer';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;

const ITEM: Item = { id: 7, sku: 'VF-0042', folder_key: 'VF-0042', barcode: null, item_type: 'Chair', title: 'Oak chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };
const def = (key: string, label: string): Definition => ({ integration: 'shopify', key, label, core_type: 'text', choices: [], validations: '{}', group: 'details', description: null, writable: true });
const FORM = {
  item_id: 7, item_type_from_integration: false,
  groups: (['details', 'condition', 'product'] as Group[]).map(group => ({ group, fields: [], filled: 0, total: 0 })),
} as unknown as Form;
const RESEARCH = {
  source_link_key: '', source_wait_seconds: 120, attribution_keys: ['beyo.designer'], fill_keys: [], extra_shop_hosts: [], detailed_condition: { key: '', levels: [] }, trusted_sites: [], web_search: false, max_pages: 10,
  stages: {}, max_cost_per_run: '0.50', max_cost_per_day: '15', prices: [], language: 'English', record_days: 30,
  call_timeout_seconds: { model: 180, other: 60 }, providers: { model: '', visual_search: '', page_reader: '' },
} as unknown as ResearchSettings;

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

it('cr30_c12a_details_writer_and_research_read_the_definitions_once', async () => {
  vi.mocked(getForm).mockResolvedValue(FORM);
  vi.mocked(listDefinitions).mockResolvedValue([def('custom.wood', 'Wood')]);
  vi.mocked(writerSettingsGet).mockImplementation(() => new Promise(() => undefined));
  const details = render(<FormDialog open onOpenChange={() => undefined} item={ITEM} photos={[]} onItemChanged={() => undefined} />);
  fireEvent.click(await screen.findByRole('button', { name: 'Customize fields' }));
  await act(() => new Promise(resolve => setTimeout(resolve, 30)));
  expect(listDefinitions).toHaveBeenCalledTimes(1);
  details.unmount();
  render(<WriterSection research={RESEARCH} active />);
  render(<ResearchSection research={RESEARCH} shopDomain="beyo-design.myshopify.com" />);
  await screen.findByRole('region', { name: 'Writer' });
  await act(() => new Promise(resolve => setTimeout(resolve, 30)));
  expect(listDefinitions).toHaveBeenCalledTimes(1);
});
