import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { SessionView } from '@/services/photos';
import type { Form } from '@/services/attributes';
import type { Item } from '@/services/items';

vi.mock('@/services/screens', () => ({ screenShown: vi.fn() }));
vi.mock('@/services/photos', () => ({ getSessionView: vi.fn(), classifyPhoto: vi.fn(), reorderPhoto: vi.fn(), deletePhoto: vi.fn(), movePhotos: vi.fn(), copyPhotos: vi.fn(), importPhotos: vi.fn(), assignUnassigned: vi.fn(), pickImportFiles: vi.fn() }));
vi.mock('@/services/sessions', async original => ({ ...(await original<typeof import('@/services/sessions')>()), listSessions: vi.fn(), sessionsPage: vi.fn(), activeSession: vi.fn(), activateSession: vi.fn(), deactivateSession: vi.fn(), previewUrl: (p: string) => `asset://${p}` }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn(), searchItemsShop: vi.fn(async () => []), nextSku: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), listItemTypes: vi.fn(async () => []), refreshItem: vi.fn() }));
vi.mock('@/services/camera', () => ({ cameraStatus: vi.fn(), cameraRetry: vi.fn() }));
vi.mock('@/services/events', () => ({ onSessionRev: vi.fn(async () => () => undefined), onSessionsChanged: vi.fn(async () => () => undefined), onCameraStatus: vi.fn(async () => () => undefined), onWorkspaceEvents: vi.fn(async () => () => undefined), onPhotoAdded: vi.fn(async () => () => undefined), onFileDrop: vi.fn(async () => () => undefined) }));
vi.mock('@/services/history', () => ({ historyGet: vi.fn(async () => ({ undo: null, redo: null })), historyUndo: vi.fn(), historyRedo: vi.fn(), editMenuSet: vi.fn(async () => undefined), onHistoryChanged: vi.fn(async () => () => undefined), onEditMenu: vi.fn(async () => () => undefined) }));
vi.mock('@/services/attributes', async original => ({ ...(await original<typeof import('@/services/attributes')>()), getForm: vi.fn(), listDefinitions: vi.fn(async () => []), setAttributeValue: vi.fn(), clearAttribute: vi.fn() }));

import App from '@/App';
import { SessionsPage } from '@/features/sessions/SessionsPage';
import { FormDialog } from '@/features/form/FormDialog';
import { getSessionView } from '@/services/photos';
import { listSessions, sessionsPage, activeSession, activateSession, deactivateSession } from '@/services/sessions';
import { getForm } from '@/services/attributes';
import { cameraStatus } from '@/services/camera';
import { screenShown } from '@/services/screens';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;

const item: Item = { id: 401, sku: 'CR28-401', folder_key: 'CR28-401', barcode: null, item_type: 'Chair', title: 'Oak chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };
function view(): SessionView {
  return {
    rev: 1,
    session: { id: 402, item_id: 401, published_at: null, arranged_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0, photo_count: 1, unreviewed_count: 1, main_count: 0, condition_count: 0, publish: null, changes: null },
    item,
    photos: [{ id: 403, session_id: 402, classification: 'unreviewed', position: 1, captured_at: 1, original_preview_path: null, adjusted_preview_path: null, thumbnail_path: null, composition: { photo_id: 403, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 }, orientation: null, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null }],
  };
}
beforeEach(() => {
  window.location.hash = '#/';
  vi.mocked(listSessions).mockResolvedValue({ groups: [], counts: { open: 0, published: 0, all: 0 }, unassigned_count: 0 });
  vi.mocked(activeSession).mockResolvedValue(null);
  vi.mocked(activateSession).mockResolvedValue();
  vi.mocked(deactivateSession).mockResolvedValue();
  vi.mocked(cameraStatus).mockResolvedValue({ kind: 'connected', name: 'Sony', link: 'cable' });
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('cr28_c3d_workspace_reports_after_tiles_first_read_then_kept', async () => {
  vi.mocked(getSessionView).mockResolvedValue(view());
  window.location.hash = '#/session/402';
  render(<App />);
  await waitFor(() => expect(document.querySelector('.photo-panel [data-photo-id="403"]')).not.toBeNull());
  await waitFor(() => expect(screenShown).toHaveBeenCalledWith('session', 402, expect.any(Number), 'read'));
  expect(screenShown).toHaveBeenCalledTimes(1);
  cleanup();
  vi.mocked(screenShown).mockClear();
  render(<App />);
  await waitFor(() => expect(document.querySelector('.photo-panel [data-photo-id="403"]')).not.toBeNull());
  await waitFor(() => expect(screenShown).toHaveBeenCalledWith('session', 402, expect.any(Number), 'kept'));
  expect(screenShown).toHaveBeenCalledTimes(1);
});

it('cr28_c3e_sessions_reports_after_rows', async () => {
  vi.mocked(sessionsPage).mockResolvedValue({ page: 1, pages: 1, total: 2, counts: { open: 2, published: 0, all: 2 }, unassigned_count: 0, groups: [{ label: 'Today', total: 2, rows: [1, 2].map(id => ({ id, sku: `CR28-${id}`, item_type: 'Chair', title: `Chair ${id}`, main_count: 1, condition_count: 0, unreviewed_count: 0, status: 'in_progress' as const, label: { kind: 'in_progress' as const, value: 0 }, progress: null, last_activity_at: 0, created_at: 0, cover_preview_path: null, cover_pending: false, arranged: false, publish: null, changes: null })) }] });
  render(<SessionsPage navigate={() => undefined} />);
  await screen.findByTestId('session-row-1');
  expect(screen.getByTestId('session-row-2')).toBeInTheDocument();
  await waitFor(() => expect(screenShown).toHaveBeenCalledWith('sessions', null, expect.any(Number), 'read'));
  expect(screenShown).toHaveBeenCalledTimes(1);
});

it('cr28_c3f_details_reports_after_fields', async () => {
  const form: Form = { item_id: 401, item_type_from_integration: false, groups: ['details', 'condition', 'product'].map(group => ({ group: group as 'details' | 'condition' | 'product', fields: [], filled: 0, total: 0 })) };
  vi.mocked(getForm).mockResolvedValue(form);
  render(<FormDialog open onOpenChange={() => undefined} item={item} photos={[]} onItemChanged={() => undefined} />);
  await screen.findByText('No fields in this step. Use Customize fields to add some.');
  await waitFor(() => expect(screenShown).toHaveBeenCalledWith('details', 401, expect.any(Number), 'read'));
  expect(screenShown).toHaveBeenCalledTimes(1);
});
