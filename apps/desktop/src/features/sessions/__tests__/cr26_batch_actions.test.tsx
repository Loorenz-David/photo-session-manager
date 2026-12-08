import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { SessionPage } from '@/services/sessions';

vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), sessionsPage: vi.fn(), previewUrl: (path: string) => path }));
vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchOverview: vi.fn(async () => []), researchRunMany: vi.fn() }));
vi.mock('@/services/writer', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/writer')>()), writerRequestMany: vi.fn() }));
vi.mock('@/services/events', () => ({ onSessionsChanged: vi.fn(async (cb: (revision: number) => void) => { changed.push(cb); return () => undefined; }), onResearchChanged: vi.fn(async () => () => undefined) }));
vi.mock('@/features/sessions/HoverPreview', () => ({ HoverPreview: ({ children }: {children: React.ReactNode}) => children, Thumb: () => null }));
vi.mock('@/features/publish/PublishPopover', () => ({ PublishPopover: vi.fn(() => <div data-testid="publish-popover" />) }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn() }) }));

import { SessionsPage } from '../SessionsPage';
import { sessionsPage } from '@/services/sessions';
import { researchRunMany } from '@/services/research';
import { writerRequestMany } from '@/services/writer';
import { PublishPopover } from '@/features/publish/PublishPopover';
import { toast } from 'sonner';

let changed: Array<(revision: number) => void> = [];
const specs = [
  { id: 21, name: 'Sofa', status: 'in_progress' },
  { id: 22, name: 'Table', status: 'ready' },
  { id: 23, name: 'Lamp', status: 'failed' },
  { id: 24, name: 'Desk', status: 'publishing' },
  { id: 25, name: 'Chair', status: 'published' },
] as const;
function page(statuses?: Record<number, string>): SessionPage {
  const rows = specs.map(({id,name,status}) => ({ id, sku: `S${id}`, item_type: name, title: name, main_count:1, condition_count:0, unreviewed_count:0, status: statuses?.[id] ?? status, label:{kind:status}, progress:null, last_activity_at:Date.now(), created_at:Date.now(), cover_preview_path:null, cover_pending:false, arranged:false, publish:null, changes:null }));
  return { groups:[{label:'Today',rows}], counts:{open:4,published:1,all:5}, unassigned_count:0, page:1,pages:1,total:5 } as SessionPage;
}
beforeEach(() => {
  vi.mocked(sessionsPage).mockResolvedValue(page());
  vi.mocked(researchRunMany).mockResolvedValue({queued:[],skipped:[]});
  vi.mocked(writerRequestMany).mockResolvedValue({queued:[],skipped:[]});
});
afterEach(() => { cleanup(); vi.clearAllMocks(); changed=[]; });
async function open() {
  render(<SessionsPage navigate={() => undefined} />);
  await screen.findByRole('checkbox', {name:'Select Sofa'});
}
function tick(...names: string[]) { for (const name of names) fireEvent.click(screen.getByRole('checkbox', {name:`Select ${name}`})); }
async function menu(...names: string[]) {
  await open(); tick(...names);
  fireEvent.keyDown(screen.getByRole('button', {name:'More actions for the selected sessions'}), {key:'ArrowDown'});
}

it('cr26_c4a_every_unpublished_row_has_a_checkbox', async () => {
  await open();
  for (const name of ['Sofa','Table','Lamp','Desk']) expect(screen.getByRole('checkbox', {name:`Select ${name}`})).toBeInTheDocument();
  expect(screen.queryByRole('checkbox', {name:'Select Chair'})).not.toBeInTheDocument();
});
it('cr26_c4b_header_selects_and_clears_all_unpublished', async () => {
  await open(); const header=screen.getByRole('checkbox',{name:'Select all unpublished sessions'});
  fireEvent.click(header); expect(screen.getByRole('toolbar',{name:'Selected sessions'})).toHaveTextContent('4 selected');
  fireEvent.click(header); expect(screen.queryByRole('toolbar',{name:'Selected sessions'})).not.toBeInTheDocument();
});
it('cr26_c4c_published_row_drops_out_of_selection_on_refresh', async () => {
  await open(); tick('Sofa','Table');
  vi.mocked(sessionsPage).mockResolvedValue(page({21:'published'}));
  await waitFor(() => expect(changed.length).toBeGreaterThan(0));
  await act(async () => { changed.forEach(callback => callback(1)); });
  await waitFor(() => expect(sessionsPage).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(screen.getByRole('toolbar',{name:'Selected sessions'})).toHaveTextContent('1 selected'));
  expect(screen.getByRole('checkbox',{name:'Select Table'})).toBeChecked();
});
it('cr26_c5a_publish_counts_and_opens_only_publishable_selected_rows', async () => {
  await open(); tick('Sofa','Table','Lamp');
  fireEvent.click(screen.getByRole('button',{name:'Review & publish 2'}));
  expect(screen.getByTestId('publish-popover')).toBeInTheDocument();
  expect(vi.mocked(PublishPopover).mock.calls.at(-1)?.[0]).toMatchObject({sessionIds:[22,23], modal:true});
});
it('cr26_c5b_zero_publishable_disables_publish', async () => {
  await open(); tick('Sofa','Desk'); const button=screen.getByRole('button',{name:'Review & publish 0'});
  expect(button).toBeDisabled(); fireEvent.click(button); expect(screen.queryByTestId('publish-popover')).not.toBeInTheDocument();
});
it('cr26_c6a_more_menu_has_exactly_the_two_batch_requests', async () => {
  await menu('Sofa','Table','Lamp');
  const items=await screen.findAllByRole('menuitem');
  expect(items.map(item=>item.textContent)).toEqual(['Research again (3)','Write texts again (3)']);
});
it('cr26_c6b_research_uses_one_call_and_reports_engine_counts', async () => {
  vi.mocked(researchRunMany).mockResolvedValue({queued:[21,23],skipped:[{session_id:22,reason:'ResearchBusy'}]});
  await menu('Sofa','Table','Lamp'); fireEvent.click(await screen.findByRole('menuitem',{name:'Research again (3)'}));
  await waitFor(() => expect(toast).toHaveBeenCalledWith('Research again: 2 queued · 1 skipped'));
  expect(researchRunMany).toHaveBeenCalledExactlyOnceWith([21,22,23]);
  expect(screen.getByRole('toolbar',{name:'Selected sessions'})).toHaveTextContent('3 selected');
  expect(screen.queryByTestId('publish-popover')).not.toBeInTheDocument();
});
it('cr26_c6c_writer_uses_one_call_and_reports_all_queued', async () => {
  vi.mocked(writerRequestMany).mockResolvedValue({queued:[22,23,21],skipped:[]});
  await menu('Sofa','Table','Lamp'); fireEvent.click(await screen.findByRole('menuitem',{name:'Write texts again (3)'}));
  await waitFor(() => expect(toast).toHaveBeenCalledWith('Write texts again: 3 queued'));
  expect(writerRequestMany).toHaveBeenCalledExactlyOnceWith([21,22,23]);
});
it('cr26_c6d_rejection_reports_error_and_keeps_selection', async () => {
  vi.mocked(researchRunMany).mockRejectedValue({code:'research_unavailable',message:'Research is not available'});
  await menu('Sofa','Table','Lamp'); fireEvent.click(await screen.findByRole('menuitem',{name:'Research again (3)'}));
  await waitFor(() => expect(toast.error).toHaveBeenCalledWith('Could not queue: Research is not available'));
  expect(screen.getByRole('toolbar',{name:'Selected sessions'})).toHaveTextContent('3 selected');
});
it('cr26_c6e_zero_queued_reports_all_skipped', async () => {
  vi.mocked(writerRequestMany).mockResolvedValue({queued:[],skipped:[21,22,23].map(session_id=>({session_id,reason:'ResearchNotFinished'}))});
  await menu('Sofa','Table','Lamp'); fireEvent.click(await screen.findByRole('menuitem',{name:'Write texts again (3)'}));
  await waitFor(() => expect(toast).toHaveBeenCalledWith('Write texts again: 0 queued · 3 skipped'));
});
