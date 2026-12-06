import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { SessionRow } from '@/services/sessions';

const mock = vi.hoisted(() => ({
  sessionRow: vi.fn(), arrangeNext: vi.fn(), integrationKind: vi.fn(), researchOverview: vi.fn(),
  onSessionsChanged: vi.fn(async (handler: () => void) => { mock.handlers.push(handler); return () => undefined; }),
  handlers: [] as (() => void)[],
  publishLabel: null as null | { kind: 'publishing'; value: number },
}));
vi.mock('@/services/sessions', () => ({ sessionRow: mock.sessionRow, arrangeNext: mock.arrangeNext }));
/** CR21 IA8: the window's one `session_rev` listener (`lib/instant/changes.ts`, made once per file); a change of a session is a signal. */
const revisions = vi.hoisted(() => ({ handlers: [] as ((event: { session_id: number; rev: number }) => void)[], next: 100 }));
vi.mock('@/services/events', () => ({ onSessionsChanged: mock.onSessionsChanged, onSessionRev: vi.fn(async (handler: (event: { session_id: number; rev: number }) => void) => { revisions.handlers.push(handler); return () => undefined; }) }));
vi.mock('@/services/research', () => ({ researchOverview: mock.researchOverview }));
vi.mock('@/services/export', () => ({ integrationKind: mock.integrationKind, onExportProgress: vi.fn(async () => () => undefined), openExportFolder: vi.fn(), runExport: vi.fn() }));
vi.mock('@/features/publish/usePublish', () => ({ usePublish: () => ({ failedCount: 0, label: mock.publishLabel, notifications: [], refresh: async () => undefined }) }));
vi.mock('@/features/publish/NotificationsDrawer', () => ({ NotificationsDrawer: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ DiskWarning: () => null }));
vi.mock('@/features/history/HistoryButtons', () => ({ HistoryButtons: () => null }));
vi.mock('@/features/shell/CameraDot', () => ({ CameraDot: () => null }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => null }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn(), loading: vi.fn() } }));
import { Header } from '../Header';

const row = (arranged: boolean, label: 'ready' | 'archived' = 'ready') => ({ id: 5, sku: 'S5', item_type: 'Chair', title: 'Chair', arranged, label: { kind: label }, changes: null } as SessionRow);
function pending<T>() { let resolve!: (value: T) => void; const promise = new Promise<T>(r => { resolve = r; }); return { promise, resolve }; }
function show() { return render(<Header sessionId={5} theme="light" onThemeChange={() => undefined} onNewSession={() => undefined} reviewQueue={{ left: 2, onNext: vi.fn() }} />); }
function slots() { return [...document.querySelectorAll('.header-actions > *')].map(el => el.getAttribute('data-header-slot')); }
function afterDetails() { const children = [...document.querySelector('.header-actions')!.children]; return children.slice(children.findIndex(el => el.getAttribute('data-header-slot') === 'details') + 1); }
beforeEach(() => { window.location.hash = '#/session/5'; mock.sessionRow.mockReset(); mock.integrationKind.mockReset(); mock.researchOverview.mockReset(); mock.publishLabel = null; mock.handlers.length = 0; });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('cr1_c2a_slots_stay_in_place_as_reads_finish', async () => {
  const identity = pending<SessionRow>(); const integration = pending<string | null>(); const research = pending<unknown[]>();
  mock.sessionRow.mockReturnValue(identity.promise); mock.integrationKind.mockReturnValue(integration.promise); mock.researchOverview.mockReturnValue(research.promise);
  show(); const first = slots(); expect(first.slice(-4)).toEqual(['details', 'arrange', 'output', 'menu']); expect(afterDetails()).toHaveLength(3);
  identity.resolve(row(true)); integration.resolve('shopify'); research.resolve([{ session_id: 5, state: 'done', position: null, to_review: 0, reason: null }]);
  await waitFor(() => expect(screen.getByText('Next to review (2 left)')).toBeInTheDocument());
  expect(slots()).toEqual(first); expect(afterDetails()).toHaveLength(3); expect(within(document.querySelector('[data-header-slot="output"]') as HTMLElement).getByText('Publish')).toBeInTheDocument();
});

it('cr1_c2b_archived_leaves_arrange_slot_empty', async () => {
  mock.sessionRow.mockResolvedValue(row(false, 'archived')); mock.integrationKind.mockResolvedValue(null); mock.researchOverview.mockResolvedValue([]);
  show(); const first = slots(); await waitFor(() => expect(mock.sessionRow).toHaveBeenCalledWith(5));
  await waitFor(() => expect(screen.getByText('Export')).toBeInTheDocument());
  expect(document.querySelector('[data-header-slot="arrange"] button')).toBeNull(); expect(slots()).toEqual(first);
});

it('cr1_c2c_output_slot_fills_with_export', async () => {
  const integration = pending<null>(); mock.sessionRow.mockResolvedValue(row(false)); mock.integrationKind.mockReturnValue(integration.promise); mock.researchOverview.mockResolvedValue([]);
  show(); expect(document.querySelector('[data-header-slot="output"]')?.textContent).toBe(''); integration.resolve(null);
  await waitFor(() => expect(screen.getByText('Export')).toBeInTheDocument());
});

it('cr1_c2e_slots_have_fixed_css_width_and_flex', async () => {
  // @ts-expect-error Node types are deliberately absent from the desktop UI tsconfig.
  const css: string = await import('node:fs/promises').then(fs => fs.readFile('src/styles/globals.css', 'utf8'));
  for (const name of ['arrange', 'output']) {
    const body = css.match(new RegExp(`\\.header-slot-${name}\\s*\\{([^}]*)\\}`))?.[1];
    expect(body).toBeDefined();
    const declarations = new Map(body!.split(';').map(declaration => {
      const [property, ...value] = declaration.split(':');
      return [property.trim(), value.join(':').trim()];
    }));
    expect(declarations.get('width')).toBeTruthy();
    expect(declarations.get('flex')).toBe('none');
  }
});

it('cr1_c2f_pending_arrange_cannot_be_clicked', () => {
  mock.sessionRow.mockReturnValue(new Promise(() => undefined)); mock.integrationKind.mockReturnValue(new Promise(() => undefined)); mock.researchOverview.mockReturnValue(new Promise(() => undefined));
  show(); const slot = document.querySelector('[data-header-slot="arrange"]') as HTMLElement;
  fireEvent.click(slot); expect(slot.querySelector('button')).toBeNull(); expect(mock.arrangeNext).not.toHaveBeenCalled();
});

it('cr1_c3a_single_row_resolves_while_full_list_never_does', async () => {
  mock.sessionRow.mockResolvedValue(row(false)); mock.integrationKind.mockResolvedValue(null); mock.researchOverview.mockResolvedValue([]);
  show(); await waitFor(() => expect(screen.getByText('Arranged — next')).toBeInTheDocument()); expect(mock.sessionRow).toHaveBeenCalledWith(5);
});

it('cr1_c2d_publish_progress_starts_the_action_group', async () => {
  mock.publishLabel = { kind: 'publishing', value: 42 };
  mock.sessionRow.mockResolvedValue(row(false)); mock.integrationKind.mockResolvedValue('shopify'); mock.researchOverview.mockResolvedValue([]);
  show(); await waitFor(() => expect(screen.getByText('Publish')).toBeInTheDocument());
  expect(document.querySelector('.header-actions')!.firstElementChild).toHaveTextContent('42');
  expect(afterDetails()).toHaveLength(3);
});

it('cr1_c3b_session_change_reloads_one_row', async () => {
  mock.sessionRow.mockResolvedValueOnce(row(false)).mockResolvedValueOnce(row(true));
  mock.integrationKind.mockResolvedValue(null); mock.researchOverview.mockResolvedValue([]);
  show(); await screen.findByText('Arranged — next');
  await waitFor(() => expect(revisions.handlers.length).toBeGreaterThan(0));
  revisions.handlers.forEach(handler => handler({ session_id: 5, rev: ++revisions.next }));
  await waitFor(() => expect(screen.getByText('Arranged ✓ — next')).toBeInTheDocument());
  expect(mock.sessionRow).toHaveBeenCalledTimes(2);
});
