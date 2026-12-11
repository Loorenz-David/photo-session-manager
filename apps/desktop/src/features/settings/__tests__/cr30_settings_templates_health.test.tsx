/**
 * CR30·U3 — settings, templates, health through the window's one client (`plans/CR30_window_reads_one_client.md` rows
 * CR30·C9, C10, C12(b), C12(c); `master_plan_corrections.md` §5 QC2, QC5, QC7, QC8; KS2). The parts are mounted as their
 * suites mount them, with their services mocked; reads are counted on the mocked services. Rows C11(a) (the search
 * window) and C12(a) (definitions with Details) sit beside their parts' suites (`features/search`, `features/form`).
 */
import '@testing-library/jest-dom/vitest';
// @ts-expect-error The frontend tsconfig omits Node types; Vitest runs this test in Node.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Settings } from '@/services/settings';
import type { Template, TemplateView } from '@/services/templates';
import type { SessionView } from '@/services/photos';

vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn(async () => ({ user: [], built_in: [] })) }));
vi.mock('@/services/storage', () => ({ getStorage: vi.fn(), setMinFreeGb: vi.fn() }));
vi.mock('@/services/retention', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/retention')>()), getRetentionDays: vi.fn(async () => 30), setRetentionDays: vi.fn(),
}));
vi.mock('@/services/health', () => ({ getHealth: vi.fn(), getAppPaths: vi.fn() }));
vi.mock('@/services/templates', () => ({
  addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), getTemplate: vi.fn(), listTemplates: vi.fn(),
  pickExampleFiles: vi.fn(), removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(),
  setShootingOrder: vi.fn(), setLabel: vi.fn(), getTemplateView: vi.fn(), templateDrop: vi.fn(), templateBack: vi.fn(), templateShiftBack: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({
  templateRulesList: vi.fn(async () => []), templateRuleAdd: vi.fn(), templateRuleDelete: vi.fn(), templateRulesReorder: vi.fn(),
  templateRuleNameSet: vi.fn(), templateRuleConditionsSet: vi.fn(), templateRuleShotSet: vi.fn(), templateRuleShotAdd: vi.fn(),
  templateRuleShotRemove: vi.fn(), templateRuleShotExampleSet: vi.fn(), templateRuleShotPresetsSet: vi.fn(),
  templateRuleShotLabelSet: vi.fn(), templateRuleShotsOrderSet: vi.fn(), templateRuleFields: vi.fn(async () => []), templateRuleKeys: vi.fn(),
  templateRuleOrderReset: vi.fn(),
}));
vi.mock('@/services/templateComparisons', () => ({
  templateComparisonsList: vi.fn(async () => []), templateComparisonSet: vi.fn(), templateComparisonRemove: vi.fn(),
}));
vi.mock('@/services/dimensionGuide', () => ({
  dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(async () => []), dimensionGuideDimensionUsage: vi.fn(), dimensionGuideSetGet: vi.fn(),
  dimensionGuideShots: vi.fn(async () => []),
}));
vi.mock('@/services/stock', () => ({
  stockLocations: vi.fn(), stockDefaultGet: vi.fn(async () => null), stockDefaultSet: vi.fn(), itemStockGet: vi.fn(), itemStockSet: vi.fn(),
}));
vi.mock('@/services/items', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/items')>()), listItemTypes: vi.fn(async () => []) }));
vi.mock('@/services/photos', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/photos')>()), getSessionView: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), previewUrl: (path: string) => `asset:${path}` }));
vi.mock('../CameraSection', () => ({ CameraSection: () => <h2>Camera</h2> }));
vi.mock('../PricingSection', () => ({ PricingSection: () => <h2>Pricing</h2> }));
vi.mock('../PhoneSection', () => ({ PhoneSection: () => <h2>Phone</h2> }));
vi.mock('../DrawingsFieldPill', () => ({ DrawingsFieldPill: () => null }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));
vi.mock('@/features/health/HelperLog', () => ({ HelperLog: () => null }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));

import { HealthPage } from '@/features/health/HealthPage';
import { StockFields } from '@/features/form/StockFields';
import { ComparePicker } from '../ComparePicker';
import { SettingsPage } from '../SettingsPage';
import { StockSection } from '../StockSection';
import { TemplatesSection } from '../TemplatesSection';
import { useWorkspaceState } from '@/features/workspace/useWorkspaceState';
import { qk, useShown, windowClient } from '@/lib/query';
import { dimensionGuideGet } from '@/services/dimensionGuide';
import { getAppPaths, getHealth } from '@/services/health';
import { getSessionView } from '@/services/photos';
import { getSettings } from '@/services/settings';
import { itemStockGet, stockLocations } from '@/services/stock';
import { getStorage, setMinFreeGb, type Storage } from '@/services/storage';
import { addContainer, getTemplate, getTemplateView, listTemplates, pickExampleFiles, setPresets } from '@/services/templates';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>(done => { resolve = done; });
  return { promise, resolve };
}
async function settle(ms = 30) {
  await act(() => new Promise(resolve => setTimeout(resolve, ms)));
}

// ---- fixtures ----
const SETTINGS = {
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 }, document_id: '/tmp/session', effective_document_id: '/tmp/session',
  default_document_id: '/Users/me/Pictures/Session Manager', preview_recipe: 'PSM Preview', output_format: { long_edge: 2048, quality: 90 }, style_name: 'PSM House',
  default_shape: '1:1', master_recipe: 'PSM Master', export_folder: '/tmp/export', preview_delay_s: 15, effective_preview_delay_s: 15, theme: 'light', sku_prefix: null,
  integration: null,
} as unknown as Settings;
const storage = (minFree: number): Storage => ({
  computed: true, disk: 'Macintosh HD', free_bytes: 50e9, raws_bytes: 1e9, duplicates_bytes: 0, preview_exports_bytes: 0, preview_cache_bytes: 0, masters_bytes: 0,
  warning: null, min_free_gb: minFree,
} as unknown as Storage);
const health = (detail: string) => ({ items: [{ code: 'nudge_listening', ok: true, detail }] });
const PATHS = { data_dir: '/tmp/psm', database: '/tmp/psm/session_manager.db', settings: '/tmp/psm/settings.json' };
const presets = () => ({ split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 } });
const container = (id: number, name: string) => ({ id, final_no: id, shoot_no: id, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(), name, description: null as string | null });
const ARMCHAIRS = (): Template => ({ id: 8, item_type: 'Armchairs', containers: [container(1, 'Front'), container(2, 'Side'), container(3, 'Detail')] });
const SUMMARIES = [{ id: 8, item_type: 'Armchairs', container_count: 3 }];
const S = 5;
function templateViewOf(rev: number, ruleName: string): TemplateView {
  return { rev, templated: true, template_id: 8, containers: [], photos: [], differs: 0, can_shift_back: false, next_shot: null, rule_name: ruleName, item_type: 'Armchairs', incoming: [] } as unknown as TemplateView;
}
function sessionViewOf(rev: number): SessionView {
  return {
    rev,
    session: { id: S, item_id: null, published_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0, arranged_at: null, photo_count: 0, unreviewed_count: 0, main_count: 0, condition_count: 0, publish: null, changes: null },
    item: null,
    photos: [],
  } as unknown as SessionView;
}

beforeEach(() => {
  vi.mocked(getSettings).mockResolvedValue(SETTINGS);
  vi.mocked(getStorage).mockResolvedValue(storage(10));
  vi.mocked(getAppPaths).mockResolvedValue(PATHS);
  vi.mocked(listTemplates).mockResolvedValue(SUMMARIES);
  vi.mocked(getTemplate).mockImplementation(async () => ARMCHAIRS());
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.clearAllMocks();
});

// ---- CR30·C9 settings and health ----
describe('CR30·C9 settings and health', () => {
  it('cr30_c9a_settings_opened_again_shows_at_once_and_reads_nothing', async () => {
    const first = render(<SettingsPage />);
    expect(await screen.findByLabelText('Preview recipe')).toHaveValue('PSM Preview');
    first.unmount();
    // Sessions shown meanwhile (nothing of Settings mounted), then Settings again.
    render(<SettingsPage />);
    expect(screen.getByLabelText('Preview recipe')).toHaveValue('PSM Preview');
    await settle();
    expect(getSettings).toHaveBeenCalledTimes(1);
  });

  it('cr30_c9b_a_saves_answer_is_shown_without_reading_settings_again', async () => {
    vi.mocked(setMinFreeGb).mockResolvedValue(storage(25));
    render(<SettingsPage />);
    await screen.findByLabelText('Preview recipe');
    const section = screen.getByRole('region', { name: 'Storage' });
    const input = within(section).getByLabelText('Minimum free space (GB)');
    await waitFor(() => expect(input).toHaveValue(10));
    fireEvent.change(input, { target: { value: '25' } });
    fireEvent.click(within(section).getByRole('button', { name: 'Save minimum' }));
    await waitFor(() => expect(setMinFreeGb).toHaveBeenCalledWith(25));
    await waitFor(() => expect(within(section).getByLabelText('Minimum free space (GB)')).toHaveValue(25));
    expect(windowClient().getQueryData<Storage>(qk.storage())?.min_free_gb).toBe(25);
    expect(getSettings).toHaveBeenCalledTimes(1);
  });

  it('cr30_c9c_health_shows_its_kept_answer_then_the_new_one', async () => {
    vi.mocked(getHealth).mockResolvedValueOnce(health('H1'));
    const first = render(<HealthPage />);
    await screen.findByText('H1');
    first.unmount();
    const again = deferred<ReturnType<typeof health>>();
    vi.mocked(getHealth).mockImplementationOnce(() => again.promise);
    render(<HealthPage />);
    // H1 at the first render (no empty page) while the new read is pending.
    expect(screen.getByText('H1')).toBeInTheDocument();
    expect(screen.getByRole('region', { name: 'System status' }).querySelectorAll('[data-slot="skeleton"]')).toHaveLength(0);
    expect(getHealth).toHaveBeenCalledTimes(2);
    await act(async () => { again.resolve(health('H2')); });
    expect(await screen.findByText('H2')).toBeInTheDocument();
    expect(screen.queryByText('H1')).toBeNull();
  });
});

// ---- CR30·C10 templates ----
async function openArmchairs() {
  const view = render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  await screen.findByTestId('template-card-1');
  return view;
}

describe('CR30·C10 templates', () => {
  it('cr30_c10a_templates_the_compare_picker_and_dimensions_read_one_list', async () => {
    const templates = render(<TemplatesSection />);
    await waitFor(() => expect(listTemplates).toHaveBeenCalledTimes(1));
    templates.unmount();
    const picker = render(<ComparePicker open itemType="Armchairs" ruleId={null} containerId={1} onOpenChange={() => undefined} onChoose={() => undefined} />);
    expect(await screen.findByRole('button', { name: 'Armchairs' })).toBeInTheDocument();
    picker.unmount();
    // VA2: Dimensions is in the Settings shell; its drawer and its Measurements page read the same kept list.
    vi.mocked(dimensionGuideGet).mockResolvedValue({ item_type: 'Armchairs', dimensions: [], views: [], lines: [], references: [] });
    render(<SettingsPage />);
    fireEvent.click(within(await screen.findByRole('navigation', { name: 'Settings sections' })).getByRole('button', { name: 'Dimensions' }));
    expect(await screen.findByRole('combobox', { name: 'Item type' })).toHaveTextContent('Armchairs');
    await settle();
    expect(listTemplates).toHaveBeenCalledTimes(1);
  });

  it('cr30_c10b_the_editors_shown_template_has_a_pending_container', async () => {
    const answer = deferred<Template>();
    vi.mocked(addContainer).mockImplementation(() => answer.promise);
    function Probe() {
      const shown = useShown<Template>('template:8');
      return <p data-testid="probe">{shown ? shown.containers.length : 'none'}</p>;
    }
    await openArmchairs();
    render(<Probe />);
    expect(screen.getByTestId('probe')).toHaveTextContent('3');
    fireEvent.click(screen.getByRole('button', { name: 'Add without a photo' }));
    await waitFor(() => expect(screen.getByTestId('probe')).toHaveTextContent('4'));
    expect(addContainer).toHaveBeenCalledWith(8, null);
    await act(async () => { answer.resolve({ ...ARMCHAIRS(), containers: [...ARMCHAIRS().containers, container(4, 'Back')] }); });
    await waitFor(() => expect(screen.getByTestId('probe')).toHaveTextContent('4'));
  });

  it('cr30_c10c_a_template_write_makes_a_kept_session_read_its_template_view', async () => {
    // S opened before: its parts kept at rev 3, no revision signalled since.
    windowClient().setQueryData(qk.sessionView(S), sessionViewOf(3));
    windowClient().setQueryData(qk.templateView(S), templateViewOf(3, 'Kept'));
    vi.mocked(setPresets).mockImplementation(async (id, next) => ({ ...ARMCHAIRS(), containers: ARMCHAIRS().containers.map(c => (c.id === id ? { ...c, presets: { ...next } } : c)) }));
    const editor = await openArmchairs();
    fireEvent.click(screen.getByRole('checkbox', { name: 'Split container 1' }));
    await waitFor(() => expect(setPresets).toHaveBeenCalledTimes(1));
    await settle();
    editor.unmount();
    const answer = deferred<TemplateView>();
    vi.mocked(getTemplateView).mockImplementation(() => answer.promise);
    vi.mocked(getSessionView).mockResolvedValue(sessionViewOf(3));
    function Session() {
      const state = useWorkspaceState(S);
      return <p data-testid="rule">{state.template?.rule_name ?? 'none'}</p>;
    }
    render(<Session />);
    // The kept template view at the first render, then the answer.
    expect(screen.getByTestId('rule')).toHaveTextContent('Kept');
    await settle();
    expect(getTemplateView).toHaveBeenCalledTimes(1);
    await act(async () => { answer.resolve(templateViewOf(3, 'After the edit')); });
    await waitFor(() => expect(screen.getByTestId('rule')).toHaveTextContent('After the edit'));
    expect(getTemplateView).toHaveBeenCalledTimes(1);
  });

  // Review r1 B1: a write answered after the picked type changed is kept under its own template's type.
  it.each([
    ['Add container', 'cr30_c10_add_answered_after_switching_types_leaves_each_types_kept_template_its_own'],
    ['Add without a photo', 'cr30_c10_add_without_a_photo_answered_after_switching_types_leaves_each_types_kept_template_its_own'],
  ])('%s: %s', async button => {
    const TABLES = (): Template => ({ id: 9, item_type: 'Tables', containers: [container(11, 'Top'), container(12, 'Leg')] });
    vi.mocked(listTemplates).mockResolvedValue([...SUMMARIES, { id: 9, item_type: 'Tables', container_count: 2 }]);
    vi.mocked(getTemplate).mockImplementation(async type => (type === 'Tables' ? TABLES() : ARMCHAIRS()));
    vi.mocked(pickExampleFiles).mockResolvedValue(['/tmp/4.jpg']);
    const answer = deferred<Template>();
    vi.mocked(addContainer).mockImplementation(() => answer.promise);
    await openArmchairs();
    fireEvent.click(screen.getByRole('button', { name: new RegExp(`^${button}`) }));
    await waitFor(() => expect(addContainer).toHaveBeenCalledTimes(1));
    // Tables picked while Armchairs' add is pending; then Armchairs' answer arrives.
    fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Tables' } });
    await screen.findByTestId('template-card-11');
    await act(async () => { answer.resolve({ ...ARMCHAIRS(), containers: [...ARMCHAIRS().containers, container(4, 'Back')] }); });
    await settle();
    const kept = (type: string) => windowClient().getQueryData<Template>(qk.template(type));
    expect(kept('Armchairs')?.containers.map(c => c.id)).toEqual([1, 2, 3, 4]);
    expect(kept('Tables')?.containers.map(c => c.id)).toEqual([11, 12]);
    // The editor still shows Tables' cards, not the answer.
    expect(screen.getByTestId('template-card-11')).toBeInTheDocument();
    expect(screen.queryByTestId('template-card-1')).toBeNull();
    // Each type picked again shows its own template, the added container included.
    fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
    await screen.findByTestId('template-card-4');
    expect(screen.queryByTestId('template-card-11')).toBeNull();
    fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Tables' } });
    await screen.findByTestId('template-card-11');
    expect(screen.queryByTestId('template-card-1')).toBeNull();
  });
});

// ---- CR30·C12 stock places, usePageData ----
describe('CR30·C12', () => {
  it('cr30_c12b_details_stock_fields_and_settings_stock_read_the_places_once', async () => {
    vi.mocked(stockLocations).mockResolvedValue({ locations: [{ id: 'gid://shopify/Location/1', name: 'Warehouse' }], missing_access: null } as never);
    vi.mocked(itemStockGet).mockResolvedValue({ new_item: true, choice: null } as never);
    render(<><StockFields itemId={7} /><StockSection /></>);
    await screen.findByRole('region', { name: 'Stock' });
    await screen.findByRole('button', { name: 'Save stock default' });
    await settle();
    expect(stockLocations).toHaveBeenCalledTimes(1);
  });

  it('cr30_c12c_no_file_exports_or_imports_usePageData', () => {
    // Vitest runs from `apps/desktop` (as `p23_tile_fit` reads `src/…`).
    const files: string[] = [];
    const walk = (dir: string) => {
      for (const name of readdirSync(dir) as string[]) {
        const path = `${dir}/${name}`;
        if (statSync(path).isDirectory()) walk(path);
        else if (/\.(ts|tsx)$/.test(name)) files.push(path);
      }
    };
    walk('src');
    expect(files.length).toBeGreaterThan(100);
    // An import or an export naming it (a comment recording its retirement is neither).
    const named = /(?:^|\n)\s*(?:import|export)\b[^;]*\busePageData\b/;
    const using = files.filter(path => named.test(readFileSync(path, 'utf8')));
    expect(using).toEqual([]);
  });
});
