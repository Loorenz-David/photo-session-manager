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
  /** QC5: an action's shown result for a subject (`session:<id>`, `form:<item>`). */
  shown: (subject: string) => ['shown', subject] as const,
};
