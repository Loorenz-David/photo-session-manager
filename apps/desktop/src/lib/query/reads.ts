/**
 * QC2, QC8 (`master_plan_corrections.md` §5 QC2, QC8, §4.26; book 11 rule 7 "All of the window's data, one
 * understanding"): every read of the window's data, as the query options of its key. A screen reads with
 * `useWindowQuery(reads.x(…))` (shown at once when kept, read when not), or `freshRead(reads.x(…))` where its answer
 * answers a person's step and must be fresh (QC7); it never calls a data-reading service itself (`cr30_read_guard`).
 * Two parts of the window showing the same thing build the same options, so they share one key and one read.
 */
import { queryOptions, type FetchQueryOptions, type QueryKey } from '@tanstack/react-query';
import { cameraFingerprintPending, cameraFtpAddress, cameraFtpPasswordGet, cameraStatus, cameraSupportGet, cameraTakeBackAvailability, type CameraStatus } from '@/services/camera';
import type { SessionFilter } from '@/services/bindings';
import { integrationKind } from '@/services/export';
import { historyGet } from '@/services/history';
import { illustrationPointsGet } from '@/services/illustrations';
import { searchItems } from '@/services/items';
import { getSessionView } from '@/services/photos';
import { notificationsList, publishActivity, publishPagePhotos, publishPreview } from '@/services/publish';
import { getRemote } from '@/services/remote';
import { activeSession, listSessions, sessionRow, type SessionList } from '@/services/sessions';
import { conversationAttachable, conversationsCounts, conversationsList, conversationsSettingsGet, conversationThread, type ConversationScope, type ConversationTab } from '@/services/conversations';
import { labelsList, labelsSummary, type LabelFilter } from '@/services/labels';
import { researchSpending } from '@/services/research';
import { windowClient } from './client';
import { qk } from './keys';
import { revisioned } from './revisions';

/** The session captures go to now (`null`: none, the Unassigned). The window needs only its id (QC7: a switch writes it). */
export type ActiveSession = { id: number } | null;

/** KS1: every list answer writes its rows to their `sessionRow` keys (the header shows a session's row from there). */
function rememberRows(list: SessionList): SessionList {
  const client = windowClient();
  list.groups.flatMap(group => group.rows).forEach(row => client.setQueryData(qk.sessionRow(row.id), row));
  return list;
}

export const reads = {
  /** The sessions list (all groups) for a filter and a typed text (`null` / `''`: none). */
  sessionsList: (filter: SessionFilter, query: string | null) => queryOptions({
    queryKey: qk.sessionsList(filter, query ?? ''),
    queryFn: async () => rememberRows(await listSessions({ filter, query: query || null })),
  }),
  /** One session's row (its label, name, SKU, changes); a list's answer writes it too. */
  sessionRow: (sessionId: number) => queryOptions({ queryKey: qk.sessionRow(sessionId), queryFn: () => sessionRow(sessionId) }),
  activeSession: () => queryOptions({
    queryKey: qk.activeSession(),
    queryFn: async (): Promise<ActiveSession> => {
      const session = await activeSession();
      return session ? { id: session.id } : null;
    },
  }),
  integration: () => queryOptions({ queryKey: qk.integration(), queryFn: () => integrationKind() }),
  cameraStatus: () => queryOptions({ queryKey: qk.cameraStatus(), queryFn: (): Promise<CameraStatus> => cameraStatus() }),
  cameraFtpAddress: () => queryOptions({ queryKey: qk.cameraFtpAddress(), queryFn: () => cameraFtpAddress() }),
  takeBack: () => queryOptions({ queryKey: qk.takeBack(), queryFn: () => cameraTakeBackAvailability() }),
  cameraSupport: () => queryOptions({ queryKey: qk.cameraSupport(), queryFn: () => cameraSupportGet() }),
  ftpPassword: () => queryOptions({ queryKey: qk.ftpPassword(), queryFn: () => cameraFtpPasswordGet() }),
  fingerprint: () => queryOptions({ queryKey: qk.fingerprint(), queryFn: () => cameraFingerprintPending() }),
  history: (sessionId: number) => queryOptions({ queryKey: qk.history(sessionId), queryFn: () => historyGet(sessionId) }),
  remote: (sessionId: number) => queryOptions({ queryKey: qk.remote(sessionId), queryFn: () => getRemote(sessionId) }),
  points: (illustrationId: number) => queryOptions({ queryKey: qk.points(illustrationId), queryFn: () => illustrationPointsGet(illustrationId) }),
  publishPage: (sessionId: number) => queryOptions({ queryKey: qk.publishPage(sessionId), queryFn: () => publishPagePhotos(sessionId) }),
  /** The local items matching a typed text (a search key: kept `SEARCH_GC_MS` unobserved). */
  itemSearch: (query: string) => queryOptions({ queryKey: qk.itemSearch(query), queryFn: () => searchItems(query) }),
  notifications: () => queryOptions({ queryKey: qk.notifications(), queryFn: () => notificationsList() }),
  conversations: (scope: ConversationScope, tab: ConversationTab) => queryOptions({
    queryKey: qk.conversations(scope.kind === 'session' ? `session:${scope.session_id}` : 'all', tab),
    queryFn: () => conversationsList(scope, tab),
  }),
  conversationCounts: (sessionId: number | null) => queryOptions({ queryKey: qk.conversationCounts(sessionId), queryFn: () => conversationsCounts(sessionId) }),
  conversation: (id: string) => queryOptions({ queryKey: qk.conversation(id), queryFn: () => conversationThread(id) }),
  attachable: (id: string) => queryOptions({ queryKey: qk.attachable(id), queryFn: () => conversationAttachable(id) }),
  pricingSettings: () => queryOptions({ queryKey: qk.pricingSettings(), queryFn: () => conversationsSettingsGet() }),
  labelsList: (filter: LabelFilter, query: string | null, cursor: string | null) => queryOptions({
    queryKey: qk.labelsList(filter, query ?? '', cursor),
    queryFn: () => labelsList({ filter, query: query || null, cursor }),
  }),
  /** MC-L1.6: the labels number, asked with `refresh` (the Mac keeps its count fresh for `COUNT_FRESH_MS`). */
  labelsSummary: () => queryOptions({ queryKey: qk.labelsSummary(), queryFn: () => labelsSummary({ refresh: true }) }),
  spending: () => queryOptions({ queryKey: qk.spending(), queryFn: () => researchSpending() }),
  publishPreview: (sessionIds: readonly number[]) => queryOptions({ queryKey: qk.publishPreview(sessionIds), queryFn: () => publishPreview([...sessionIds]) }),
  publishActivity: (sessionId: number) => queryOptions({ queryKey: qk.publishActivity(sessionId), queryFn: () => publishActivity(sessionId) }),
  /** A session's stored view (QC4: never lowered by an older answer); the workspace's kept part. */
  sessionView: (sessionId: number) => queryOptions({ queryKey: qk.sessionView(sessionId), queryFn: revisioned(qk.sessionView(sessionId), () => getSessionView(sessionId)) }),
};

/**
 * QC7: a read that answers a person's step and must be fresh (the kept answer is not enough): fetched now through the
 * client (a read of the key already in flight is shared), and its answer kept under the key.
 */
export function freshRead<T, K extends QueryKey>(options: FetchQueryOptions<T, Error, T, K>): Promise<T> {
  return windowClient().fetchQuery({ ...options, staleTime: 0 });
}

/** The kept answer when there is one, else read (a step that may use what the window already shows). */
export function keptOrRead<T, K extends QueryKey>(options: FetchQueryOptions<T, Error, T, K>): Promise<T> {
  return windowClient().fetchQuery(options);
}

/** QC7: the window's own switch of the active session answered: the key holds it (no read). */
export function activeSessionSwitched(sessionId: number | null): void {
  windowClient().setQueryData<ActiveSession>(qk.activeSession(), sessionId === null ? null : { id: sessionId });
}
