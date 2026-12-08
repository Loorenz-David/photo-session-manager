/**
 * QC2 (`master_plan_corrections.md` §5 QC2, §4.26): one key builder per read of the window. A key holds exactly the
 * read's arguments that change its answer, never a value computed from the clock (the Sessions page's `range` token, not
 * its timestamp). Two parts of the window that show the same thing use the same key, so they show the same answer and the
 * second reads nothing.
 */
export const qk = {
  /** The Sessions page's answer per question and page (`range` the `TimeRange` token). */
  sessionsPage: (filter: string, query: string, range: string, onlyIds: readonly number[] | null, page: number) =>
    ['sessions', 'page', filter, query, range, onlyIds, page] as const,
  /** The sessions list per filter and typed text (`''`: no text). */
  sessionsList: (filter: string, query: string) => ['sessions', 'list', filter, query] as const,
  /** A session's row as a list last answered it (the header shows it while the session's own row is on its way). */
  sessionRow: (sessionId: number) => ['session', sessionId, 'row'] as const,
  /** A session's stored view (with its `rev`, QC4). */
  sessionView: (sessionId: number) => ['session', sessionId, 'view'] as const,
  /** A session's stored template view (with its `rev`, QC4). */
  templateView: (sessionId: number) => ['session', sessionId, 'template'] as const,
  /** A session's drawings (IC4, DS1–DS3). */
  drawings: (sessionId: number) => ['session', sessionId, 'drawings'] as const,
  activeSession: () => ['session', 'active'] as const,
  researchOverview: (sessionId: number | null) => ['research', 'overview', sessionId] as const,
  researchStatus: (sessionId: number) => ['research', 'status', sessionId] as const,
  writerStatus: (sessionId: number) => ['writer', 'status', sessionId] as const,
  /** An item's stored form (query `meta: { session }`). */
  form: (itemId: number) => ['form', itemId] as const,
  itemTypes: (active: boolean) => ['items', 'types', active] as const,
  itemSearch: (query: string) => ['items', 'search', query] as const,
  conversationBadges: () => ['conversations', 'badges'] as const,
  labelsStatus: (ids: readonly number[]) => ['labels', 'status', ids.join(',')] as const,
  /** The covers the bridge heard of (`picture_ready` kind `cover`): session id → path. */
  covers: () => ['covers'] as const,
  /** The shop search results' pictures the bridge heard of (`picture_ready` kind `search`): external id → path. */
  searchPictures: () => ['pictures', 'search'] as const,
  /** QC5: an action's shown result for a subject (`session:<id>`, `form:<item>`, `template:<id>`). */
  shown: (subject: string) => ['shown', subject] as const,

  // CR30·U1 — lists, rows, the active session, camera status, per-session reads.
  /** The export / shop integration configured (`null`: none). */
  integration: () => ['settings', 'integration'] as const,
  cameraStatus: () => ['camera', 'status'] as const,
  cameraFtpAddress: () => ['camera', 'ftp-address'] as const,
  /** Why the camera cannot be taken back from Capture One now (`null`: it can). */
  takeBack: () => ['camera', 'take-back'] as const,
  history: (sessionId: number) => ['session', sessionId, 'history'] as const,
  remote: (sessionId: number) => ['session', sessionId, 'remote'] as const,
  /** A drawing's placed points (by its illustration id). */
  points: (illustrationId: number) => ['illustration', illustrationId, 'points'] as const,
  publishPage: (sessionId: number) => ['session', sessionId, 'publish-page'] as const,
  /** The camera support (Sony's SDK) installed (`null`: none). */
  cameraSupport: () => ['camera', 'support'] as const,
  /** The camera transfer's stored FTP password (`null`: none yet). */
  ftpPassword: () => ['camera', 'ftp-password'] as const,
  /** The camera fingerprint waiting for confirmation (`null`: none). */
  fingerprint: () => ['camera', 'fingerprint'] as const,

  // CR30·U2 — conversations, labels, research spending, publish.
  /** The publish history (the notifications drawer, the header's bell). */
  notifications: () => ['publish', 'notifications'] as const,
  /** The conversations panel's list per scope (a session's or all) and tab. */
  conversations: (scope: string, tab: string) => ['conversations', 'list', scope, tab] as const,
  /** The header's counts for the session on screen (`null`: every session). */
  conversationCounts: (sessionId: number | null) => ['conversations', 'counts', sessionId] as const,
  /** A product's thread (every question), by the conversation id it was opened at. */
  conversation: (id: string) => ['conversations', 'thread', id] as const,
  /** The photos a reply in that conversation may attach. */
  attachable: (id: string) => ['conversations', 'attachable', id] as const,
  /** Settings → Pricing: the conversations' sound, connection and labels access. */
  pricingSettings: () => ['conversations', 'settings'] as const,
  /** The Labels box's page per filter, typed text and cursor. */
  labelsList: (filter: string, query: string, cursor: string | null) => ['labels', 'list', filter, query, cursor] as const,
  /** The Sessions page's labels number (MC-L1.6). */
  labelsSummary: () => ['labels', 'summary'] as const,
  /** Settings → AI spending. */
  spending: () => ['research', 'spending'] as const,
  /** The publish confirmation's preview of the selected sessions. */
  publishPreview: (sessionIds: readonly number[]) => ['publish', 'preview', sessionIds.join(',')] as const,
  /** What a session's publish is doing now (P64). */
  publishActivity: (sessionId: number) => ['publish', 'activity', sessionId] as const,
};
