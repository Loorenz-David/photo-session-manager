/**
 * QC2, QC8 (`master_plan_corrections.md` §5 QC2, QC8, §4.26; book 11 rule 7 "All of the window's data, one
 * understanding"): every read of the window's data, as the query options of its key. A screen reads with
 * `useWindowQuery(reads.x(…))` (shown at once when kept, read when not), or `freshRead(reads.x(…))` where its answer
 * answers a person's step and must be fresh (QC7); it never calls a data-reading service itself (`cr30_read_guard`).
 * Two parts of the window showing the same thing build the same options, so they share one key and one read.
 */
import { keepPreviousData, queryOptions, skipToken, type FetchQueryOptions, type QueryKey } from '@tanstack/react-query';
import { commands } from '@/services/bindings';
import { measuringDrawingsGet, measuringGet, measuringProperties, tapeGet, tapeCandidates } from '@/services/measuring';
import { cameraFingerprintPending, cameraFtpAddress, cameraHelperLog, cameraFtpPasswordGet, cameraStatus, cameraSupportGet, cameraTakeBackAvailability, type CameraStatus } from '@/services/camera';
import type { SessionFilter } from '@/services/bindings';
import { integrationKind } from '@/services/export';
import { historyGet } from '@/services/history';
import { illustrationFrameGet, illustrationPointsGet } from '@/services/illustrations';
import { listItemTypes, searchItems } from '@/services/items';
import { getSessionView } from '@/services/photos';
import { notificationsList, publishActivity, publishPagePhotos, publishPreview } from '@/services/publish';
import { getRemote } from '@/services/remote';
import { activeSession, listSessions, sessionRow, sessionsPage, unwrap, type SessionList, type SessionPage } from '@/services/sessions';
import { conversationAttachable, conversationsCounts, conversationsList, conversationsSessionBadges, conversationsSettingsGet, conversationThread, type ConversationScope, type ConversationTab } from '@/services/conversations';
import { labelsList, labelsSummary, type LabelFilter } from '@/services/labels';
import { researchOverview, researchSecretsState, researchSpending, researchStatus, trustRecords } from '@/services/research';
import { getSettings, type ResearchSettings, type Settings } from '@/services/settings';
import { listStyles } from '@/services/styles';
import { getStorage } from '@/services/storage';
import { getRetentionDays } from '@/services/retention';
import { getTemplate, getTemplateView, listTemplates, type TemplateView } from '@/services/templates';
import { templateRuleFields, templateRuleKeys, templateRulesList } from '@/services/templateRules';
import { templateComparisonsList } from '@/services/templateComparisons';
import { dimensionGuideDimensionUsage, dimensionGuideFields, dimensionGuideGet, dimensionGuideSetGet, dimensionGuideShots, dimensionGuideDrawnAt } from '@/services/dimensionGuide';
import { illustratorExamples, illustratorRedoStatus, illustratorSettingsGet } from '@/services/illustrations';
import { viewExampleGet, viewExampleSources, viewExampleOutline, viewLinesOnExample, viewExampleCrossings, viewDrafts, viewAssistantStatus, viewTryCandidates } from '@/services/viewSetup';
import { phonePairingsList, phoneServerStatus } from '@/services/phone';
import { writerNote, writerSettingsGet, writerStatus } from '@/services/writer';
import { getForm, getPreset, listDefinitions, type Form, type Group } from '@/services/attributes';
import { itemStockGet, stockDefaultGet, stockLocations } from '@/services/stock';
import { getAppPaths, getHealth } from '@/services/health';
import { lensResults, researchMatches, savedPages, sourceField } from '@/services/search';
import { workItem, workSettingsGet, workState } from '@/services/work';
import { developControls, developGet, readinessGet } from '@/services/develop';
import { baselinesList, lookGet, looksList } from '@/services/looks';
import { cleanupGet, studioGet } from '@/services/studio';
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

/** P67: the latest read of each item's form; an older read answers the newest one's form (the latest read wins). */
const latestRead = new Map<number, { n: number; promise: Promise<Form> }>();

/** One read of the item's form; whatever answers first, every read in flight answers the newest one's result. */
export function readForm(itemId: number): Promise<Form> {
  const n = (latestRead.get(itemId)?.n ?? 0) + 1;
  const newest = (own: () => Promise<Form>) => {
    const latest = latestRead.get(itemId);
    return latest && latest.n !== n ? latest.promise : own();
  };
  const promise = Promise.resolve()
    .then(() => getForm(itemId))
    .then(form => newest(async () => form), error => newest(async () => { throw error; }));
  latestRead.set(itemId, { n, promise });
  return promise;
}

export const reads = {
  /** An item's stored form (CR29: `meta.session` names the session it is shown in, for the bridge). */
  form: (itemId: number, sessionId?: number) => queryOptions({ queryKey: qk.form(itemId), queryFn: () => readForm(itemId), meta: { session: sessionId } }),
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
  /** UCe: a drawing's stored framing and its unframed layer. */
  drawingFrame: (illustrationId: number) => queryOptions({ queryKey: qk.drawingFrame(illustrationId), queryFn: () => illustrationFrameGet(illustrationId) }),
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
  // CR30·U3 — settings, templates, health, the search window.
  settings: () => queryOptions({ queryKey: qk.settings(), queryFn: () => getSettings() }),
  styles: () => queryOptions({ queryKey: qk.styles(), queryFn: () => listStyles() }),
  storage: () => queryOptions({ queryKey: qk.storage(), queryFn: () => getStorage() }),
  retention: () => queryOptions({ queryKey: qk.retention(), queryFn: () => getRetentionDays() }),
  templates: () => queryOptions({ queryKey: qk.templates(), queryFn: () => listTemplates() }),
  template: (itemType: string) => queryOptions({ queryKey: qk.template(itemType), queryFn: () => getTemplate(itemType) }),
  rules: (templateId: number) => queryOptions({ queryKey: qk.rules(templateId), queryFn: () => templateRulesList(templateId) }),
  comparisons: (templateId: number) => queryOptions({ queryKey: qk.comparisons(templateId), queryFn: () => templateComparisonsList(templateId) }),
  ruleFields: (itemType: string) => queryOptions({ queryKey: qk.ruleFields(itemType), queryFn: () => templateRuleFields(itemType) }),
  ruleKeys: (itemType: string) => queryOptions({ queryKey: qk.ruleKeys(itemType), queryFn: () => templateRuleKeys(itemType) }),
  dimensionGuide: (itemType: string) => queryOptions({ queryKey: qk.dimensionGuide(itemType), queryFn: () => dimensionGuideGet(itemType) }),
  dimensionDrawnAt: (itemType: string, setId: number | null) => queryOptions({ queryKey: qk.dimensionDrawnAt(itemType, setId), queryFn: () => dimensionGuideDrawnAt(itemType, setId) }),
  dimensionFields: () => queryOptions({ queryKey: qk.dimensionFields(), queryFn: () => dimensionGuideFields() }),
  dimensionUsage: (dimensionId: number) => queryOptions({ queryKey: qk.dimensionUsage(dimensionId), queryFn: () => dimensionGuideDimensionUsage(dimensionId) }),
  dimensionSet: (itemType: string, setId: number) => queryOptions({ queryKey: qk.dimensionSet(itemType, setId), queryFn: () => dimensionGuideSetGet(itemType, setId) }),
  dimensionShots: (itemType: string) => queryOptions({ queryKey: qk.dimensionShots(itemType), queryFn: () => dimensionGuideShots(itemType) }),
  viewExample: (viewId: number, containerId: number) => queryOptions({ queryKey: qk.viewExample(viewId, containerId), queryFn: () => viewExampleGet(viewId, containerId) }),
  viewExampleSources: (itemType: string, viewId: number | null, containerId: number) => queryOptions({ queryKey: qk.viewExampleSources(itemType, viewId, containerId), queryFn: () => viewExampleSources(itemType, viewId, containerId) }),
  viewOutline: (viewId: number, containerId: number) => queryOptions({ queryKey: qk.viewOutline(viewId, containerId), queryFn: () => viewExampleOutline(viewId, containerId) }),
  viewLines: (viewId: number, setId: number | null) => queryOptions({ queryKey: qk.viewLines(viewId, setId), queryFn: () => viewLinesOnExample(viewId, setId) }),
  viewCrossings: (viewId: number, setId: number | null) => queryOptions({ queryKey: qk.viewCrossings(viewId, setId), queryFn: () => viewExampleCrossings(viewId, setId) }),
  viewDrafts: (viewId: number, setId: number | null) => queryOptions({ queryKey: qk.viewDrafts(viewId, setId), queryFn: () => viewDrafts(viewId, setId) }),
  viewAssistant: () => queryOptions({ queryKey: qk.viewAssistant(), queryFn: () => viewAssistantStatus() }),
  viewTryCandidates: (viewId: number, setId: number | null) => queryOptions({ queryKey: qk.viewTryCandidates(viewId, setId), queryFn: () => viewTryCandidates(viewId, setId) }),
  illustratorSettings: () => queryOptions({ queryKey: qk.illustratorSettings(), queryFn: () => illustratorSettingsGet() }),
  illustratorRedo: () => queryOptions({ queryKey: qk.illustratorRedo(), queryFn: () => illustratorRedoStatus() }),
  illustratorExamples: () => queryOptions({ queryKey: qk.illustratorExamples(), queryFn: () => illustratorExamples() }),
  pairings: () => queryOptions({ queryKey: qk.pairings(), queryFn: () => phonePairingsList() }),
  phoneServer: () => queryOptions({ queryKey: qk.phoneServer(), queryFn: () => phoneServerStatus() }),
  writerSettings: () => queryOptions({ queryKey: qk.writerSettings(), queryFn: () => writerSettingsGet() }),
  researchSecrets: () => queryOptions({ queryKey: qk.researchSecrets(), queryFn: () => researchSecretsState() }),
  definitions: () => queryOptions({ queryKey: qk.definitions(), queryFn: () => listDefinitions() }),
  preset: (itemType: string, group: Group) => queryOptions({ queryKey: qk.preset(itemType, group), queryFn: () => getPreset(itemType, group) }),
  stockLocations: () => queryOptions({ queryKey: qk.stockLocations(), queryFn: () => stockLocations() }),
  stockDefault: () => queryOptions({ queryKey: qk.stockDefault(), queryFn: () => stockDefaultGet() }),
  itemStock: (itemId: number) => queryOptions({ queryKey: qk.itemStock(itemId), queryFn: () => itemStockGet(itemId) }),
  /** KS2: Health shows its kept answer at once and reads again at each open (`refetchOnMount: 'always'`). */
  health: () => queryOptions({ queryKey: qk.health(), queryFn: () => getHealth(), refetchOnMount: 'always' }),
  appPaths: () => queryOptions({ queryKey: qk.appPaths(), queryFn: () => getAppPaths() }),
  helperLog: () => queryOptions({ queryKey: qk.helperLog(), queryFn: () => cameraHelperLog() }),
  savedPages: (itemId: number) => queryOptions({ queryKey: qk.savedPages(itemId), queryFn: () => savedPages(itemId) }),
  sourceField: (sessionId: number) => queryOptions({ queryKey: qk.sourceField(sessionId), queryFn: () => sourceField(sessionId) }),
  matches: (sessionId: number) => queryOptions({ queryKey: qk.matches(sessionId), queryFn: () => researchMatches(sessionId) }),
  lens: (sessionId: number, tab: number) => queryOptions({ queryKey: qk.lens(sessionId, tab), queryFn: () => lensResults(sessionId, tab) }),
  /** A session's stored view (QC4: never lowered by an older answer); the workspace's kept part. */
  sessionView: (sessionId: number) => queryOptions({ queryKey: qk.sessionView(sessionId), queryFn: revisioned(qk.sessionView(sessionId), () => getSessionView(sessionId)) }),
  /** A session's stored template view (QC4; `null`: none). */
  templateView: (sessionId: number) => queryOptions({
    queryKey: qk.templateView(sessionId),
    queryFn: revisioned<TemplateView | null>(qk.templateView(sessionId), async () => (await getTemplateView(sessionId)) ?? null),
  }),

  // CR30·U4 — CR29's keys, their reads moved here (the guard: a screen imports no READ).
  /**
   * The Sessions page's answer per question and page (KS1, KS4): every answer writes its rows to their `sessionRow`
   * keys and hands them to `onRows` (the covers loaded ahead). `range` is the time filter's token (the key), `createdFrom`
   * its timestamp (the read).
   */
  sessionsPage: (question: { filter: SessionFilter; query: string; range: string; createdFrom: number | null; onlyIds: number[] | null; page: number }, onRows?: (rows: SessionPage['groups'][number]['rows']) => void) => queryOptions({
    queryKey: qk.sessionsPage(question.filter, question.query, question.range, question.onlyIds, question.page),
    queryFn: async () => {
      const answer = await sessionsPage({ filter: question.filter, query: question.query || null, created_from: question.createdFrom, only_ids: question.onlyIds, page: question.page });
      const rows = answer.groups.flatMap(group => group.rows);
      rows.forEach(row => windowClient().setQueryData(qk.sessionRow(row.id), row));
      onRows?.(rows);
      return answer;
    },
  }),
  conversationBadges: () => queryOptions({ queryKey: qk.conversationBadges(), queryFn: () => conversationsSessionBadges() }),
  /** A session's research status (`undefined`: no session, nothing is read). */
  researchStatus: (sessionId: number | undefined) => queryOptions({
    queryKey: qk.researchStatus(sessionId ?? -1),
    queryFn: sessionId === undefined ? skipToken : () => researchStatus(sessionId),
  }),
  /** A session's writer status (`undefined`: no session, nothing is read). */
  writerStatus: (sessionId: number | undefined) => queryOptions({
    queryKey: qk.writerStatus(sessionId ?? -1),
    queryFn: sessionId === undefined ? skipToken : () => writerStatus(sessionId),
  }),
  /** "What research saw" for a session (W1). */
  writerNote: (sessionId: number) => queryOptions({ queryKey: qk.writerNote(sessionId), queryFn: () => writerNote(sessionId) }),
  /** The research overview of every session (`null`) or of one; `undefined`: nothing is read. */
  researchOverview: (sessionId: number | null | undefined) => queryOptions({
    queryKey: sessionId === undefined ? qk.noOverview() : qk.researchOverview(sessionId),
    queryFn: sessionId === undefined ? skipToken : () => researchOverview(sessionId),
  }),
  /** The shop's item types (asked while `active`). */
  itemTypes: (active: boolean) => queryOptions({ queryKey: qk.itemTypes(active), queryFn: () => listItemTypes() }),
  /** ID4: the dimension drawings field's status in the shop. */
  drawingsField: () => queryOptions({ queryKey: qk.drawingsField(), queryFn: async () => unwrap(await commands.dimensionDrawingsFieldStatus()) }),
  /** MT1: the measuring run, its Properties page, the tape and the tapes nearby. */
  measuring: () => queryOptions({ queryKey: qk.measuring(), queryFn: measuringGet }),
  measuringProperties: (sessionId: number) => queryOptions({ queryKey: qk.measuringProperties(sessionId), queryFn: () => measuringProperties(sessionId) }),
  tape: () => queryOptions({ queryKey: qk.tape(), queryFn: tapeGet }),
  tapeCandidates: () => queryOptions({ queryKey: qk.tapeCandidates(), queryFn: tapeCandidates }),
  /** MG2: Settings → Manager and the header's "Who's shooting?" (never the key: only whether one is stored). */
  workSettings: () => queryOptions({ queryKey: qk.workSettings(), queryFn: () => workSettingsGet() }),
  /** MG3: the time indicator's state (09D §6.4; `work_changed` marks it changed). */
  workState: () => queryOptions({ queryKey: qk.workState(), queryFn: () => workState() }),
  /** MG8 (09D §8): whether the session's time can be corrected (tracking configured and Manager knows the item). */
  workItem: (sessionId: number) => queryOptions({ queryKey: qk.workItem(sessionId), queryFn: () => workItem(sessionId) }),
  /** MTC2 (10I §Corrections 2): the run's drawings, read once per key; UCf (10I §13): `drawingsRev` moves when they change, the previous answer stays shown while the new key loads. */
  measuringDrawings: (runId: number, ruleId: number | null, drawingsRev: number) => queryOptions({ queryKey: qk.measuringDrawings(runId, ruleId, drawingsRev), queryFn: () => measuringDrawingsGet(runId), placeholderData: keepPreviousData }),
  /** UCj (08A §7B.2): the records of the fields a trust list shows, one read for the list (kept per list of keys). */
  trustRecords: (keys: readonly string[]) => queryOptions({ queryKey: qk.trustRecords(keys), queryFn: () => trustRecords([...keys]) }),
  /** NE5: a photo's source and its two Adjusted renderings (the source tag; `develop_changed` invalidates it). */
  develop: (photoId: number) => queryOptions({ queryKey: qk.develop(photoId), queryFn: () => developGet(photoId) }),
  /** NE8: the control registry for the sliders (unit, range, default; MC-ND8 §2). */
  developControls: () => queryOptions({ queryKey: qk.developControls(), queryFn: developControls }),
  readiness: () => queryOptions({ queryKey: qk.readiness(), queryFn: readinessGet }),
  /** NE10: Settings › Looks' list (where each look is used, its `matched` state). */
  looks: () => queryOptions({ queryKey: qk.looks(), queryFn: looksList }),
  /** NE10: one look and its reference photo's Before / After addresses (the pictures arrive by `develop_rendered`). */
  look: (id: number) => queryOptions({ queryKey: qk.look(id), queryFn: () => lookGet(id) }),
  /** NE10: each camera's newest baseline. */
  baselines: () => queryOptions({ queryKey: qk.baselines(), queryFn: baselinesList }),
  /** SC1: the studio (the active set, its wide plate, whether Retake wide plate is armed). */
  studio: () => queryOptions({ queryKey: qk.studio(), queryFn: studioGet }),
  /** SC4: a photo's clean-up status, reasons and found regions. */
  cleanup: (photoId: number) => queryOptions({ queryKey: qk.cleanup(photoId), queryFn: () => cleanupGet(photoId) }),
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

/**
 * QC7 (template edits announce no session change): a template write's answer is in; every kept session template view
 * is marked stale (`refetchType: 'none'`), so a session opened next reads its template view (the workspace reads a part
 * whose key is invalidated).
 */
export function templateWritten(): void {
  void windowClient().invalidateQueries({ predicate: query => query.queryKey[0] === 'session' && query.queryKey[2] === 'template', refetchType: 'none' });
}

/** QC7: a write answered with the key's shape: its answer is the kept one (cancels a read of the key in flight). */
export function writeAnswer<T>(key: QueryKey, answer: T): T {
  const client = windowClient();
  void client.cancelQueries({ queryKey: key, exact: true });
  client.setQueryData(key, answer);
  return answer;
}

/** A research save answers one block of the window's kept settings. */
export function researchSaved(saved: ResearchSettings): void {
  const client = windowClient();
  void client.cancelQueries({ queryKey: qk.settings(), exact: true });
  client.setQueryData<Settings>(qk.settings(), settings => settings ? { ...settings, research: saved } : settings);
}

/** QC7: a write whose answer is not the key's shape: the keys it changed are read again where shown (`'active'`). */
export function writeChanged(key: QueryKey): Promise<void> {
  return windowClient().invalidateQueries({ queryKey: key, refetchType: 'active' });
}

/**
 * UCj (08A §7B "every count and list"; D-R15): a trust switch was saved. The forms, the research statuses and the
 * research overviews (the sessions' counts and "Next to review") are marked changed and read again where shown; the
 * others read again when next shown. UCp (WV.3): the writer statuses too ("New facts since the texts were written").
 */
export function trustChanged(): Promise<void> {
  return Promise.all([['form'], ['research', 'status'], ['research', 'overview'], ['writer', 'status']].map(writeChanged)).then(() => undefined);
}
