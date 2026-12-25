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
  /** UCe: a drawing's stored framing and its unframed layer (by its illustration id). */
  drawingFrame: (illustrationId: number) => ['illustration', illustrationId, 'frame'] as const,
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

  // CR30·U3 — settings, templates, health, the search window.
  /** The app's settings (`settings.json`). */
  settings: () => ['settings', 'app'] as const,
  /** Capture One's styles (`null`: unreadable). */
  styles: () => ['settings', 'styles'] as const,
  storage: () => ['settings', 'storage'] as const,
  retention: () => ['settings', 'retention'] as const,
  /** Every template's summary (item type, container count). */
  templates: () => ['templates', 'list'] as const,
  /** An item type's template (`null`: none); the read takes the item type. */
  template: (itemType: string) => ['templates', 'type', itemType] as const,
  /** A template's sets (code: rules). */
  rules: (templateId: number) => ['templates', 'rules', templateId] as const,
  comparisons: (templateId: number) => ['templates', 'comparisons', templateId] as const,
  /** The fields a set's conditions may use, per item type. */
  ruleFields: (itemType: string) => ['templates', 'rule-fields', itemType] as const,
  /** The attribute keys the type's sets test (the new-session properties step). */
  ruleKeys: (itemType: string) => ['templates', 'rule-keys', itemType] as const,
  dimensionGuide: (itemType: string) => ['dimensions', 'guide', itemType] as const,
  dimensionDrawnAt: (itemType: string, setId: number | null) => ['dimensions', 'drawnAt', itemType, setId] as const,
  dimensionFields: () => ['dimensions', 'fields'] as const,
  dimensionUsage: (dimensionId: number) => ['dimensions', 'usage', dimensionId] as const,
  dimensionSet: (itemType: string, setId: number) => ['dimensions', 'set', itemType, setId] as const,
  dimensionShots: (itemType: string) => ['dimensions', 'shots', itemType] as const,
  viewExample: (viewId: number, containerId: number) => ['view', 'example', viewId, containerId] as const,
  viewExampleSources: (itemType: string, viewId: number | null, containerId: number) => ['view', 'sources', itemType, viewId, containerId] as const,
  viewOutline: (viewId: number, containerId: number) => ['view', 'outline', viewId, containerId] as const,
  viewLines: (viewId: number, setId: number | null) => ['view', 'lines', viewId, setId] as const,
  /** XG9 (a) (CR40): under the `['view', 'lines', viewId]` prefix, so every line change reads it again. */
  viewCrossings: (viewId: number, setId: number | null) => ['view', 'lines', viewId, setId, 'crossings'] as const,
  viewDrafts: (viewId: number, setId: number | null) => ['view', 'drafts', viewId, setId] as const,
  viewAssistant: () => ['view', 'assistant'] as const,
  viewTryCandidates: (viewId: number, setId: number | null) => ['view', 'try-candidates', viewId, setId] as const,
  illustratorSettings: () => ['illustrator', 'settings'] as const,
  /** DS9: Redo published drawings, its progress and the sessions that need attention (`illustrator_redo_changed`). */
  illustratorRedo: () => ['illustrator', 'redo'] as const,
  illustratorExamples: () => ['illustrator', 'examples'] as const,
  pairings: () => ['phone', 'pairings'] as const,
  phoneServer: () => ['phone', 'server'] as const,
  writerSettings: () => ['writer', 'settings'] as const,
  /** Which research keys are saved (never the keys). */
  researchSecrets: () => ['research', 'secrets'] as const,
  /** Every attribute definition. */
  definitions: () => ['attributes', 'definitions'] as const,
  /** An item type's layout of one group of Details. */
  preset: (itemType: string, group: string) => ['attributes', 'preset', itemType, group] as const,
  stockLocations: () => ['stock', 'locations'] as const,
  stockDefault: () => ['stock', 'default'] as const,
  itemStock: (itemId: number) => ['stock', 'item', itemId] as const,
  health: () => ['health', 'report'] as const,
  appPaths: () => ['health', 'paths'] as const,
  helperLog: () => ['camera', 'helper-log'] as const,
  /** The search window: an item's saved pages. */
  savedPages: (itemId: number) => ['search', 'pages', itemId] as const,
  /** The search window: the field the session's text goes to. */
  sourceField: (sessionId: number) => ['search', 'source-field', sessionId] as const,
  /** The search window: the research's visual matches for the session. */
  matches: (sessionId: number) => ['search', 'matches', sessionId] as const,
  /** The search window: whether a tab's Lens results are there. */
  lens: (sessionId: number, tab: number) => ['search', 'lens', sessionId, tab] as const,

  // CR30·U4 — the reads the guard found around the client.
  /** Settings → Shopify: the dimension drawings field's status in the shop (ID4). */
  drawingsField: () => ['settings', 'drawings-field'] as const,
  /** "What research saw" for a session (W1). */
  writerNote: (sessionId: number) => ['writer', 'note', sessionId] as const,
  /** The research overview's key when no session is asked (nothing is read). */
  noOverview: () => ['research', 'overview', 'none'] as const,

  // MT1 — the measuring run and the tape (MC-MT11: written whole by the bridge).
  /** The one measuring run's snapshot (the highest `rev` kept). */
  measuring: () => ['measuring'] as const,
  /** The Properties page of the run's session (MC-MT12). */
  measuringProperties: (sessionId: number) => ['measuring', 'properties', sessionId] as const,
  /** The tape's whole state (MC-MT5). */
  tape: () => ['tape'] as const,
  /** The tapes found nearby while Settings › Tape scans. */
  tapeCandidates: () => ['tape', 'candidates'] as const,
  // MG2 — Manager (book 09D). Every key starts with `'work'`: `work_changed` marks the whole prefix changed.
  /** Settings → Manager: the addresses, the photographers, who is shooting, the connection (never the key). */
  workSettings: () => ['work', 'settings'] as const,
  /** MG3: what the time indicator shows (MG5 draws it). */
  workState: () => ['work', 'state'] as const,
  /** MG8: whether a session's ⋯ menu offers "Time on this item was wrong…" (09D §8). */
  workItem: (sessionId: number) => ['work', 'item', sessionId] as const,
  /** MTC2/UCf: the run's drawings (every view's item drawing or example and its placed lines), one read per run and drawings revision. */
  measuringDrawings: (runId: number, ruleId: number | null, drawingsRev: number) => ['measuring', 'drawings', runId, ruleId, drawingsRev] as const,
  /** UCj (08A §7B.2): the records ("a of n approved unchanged") of the listed fields, one read per list of keys. */
  trustRecords: (keys: readonly string[]) => ['research', 'trust-records', keys.join(',')] as const,
  /** NE5 (master plan §4.8): a photo's source and its two Adjusted renderings (`develop_changed` invalidates it). */
  develop: (photoId: number) => ['develop', photoId] as const,
  /** NE8: the control registry (`develop_controls`; fixed for the app's run). */
  developControls: () => ['develop', 'controls'] as const,
  readiness: () => ['develop', 'readiness'] as const,
  /** NE10 (master plan §4.8): Settings › Looks' list (`looks_changed` invalidates it). */
  looks: () => ['looks', 'list'] as const,
  /** NE10: one look with its reference photo's Before / After (`looks_changed` invalidates every kept one). */
  look: (id: number) => ['looks', 'look', id] as const,
  /** NE10: each camera's newest baseline. */
  baselines: () => ['looks', 'baselines'] as const,
  /** SC1 (master plan §4.8): the studio: the active set, its wide plate and the arm (`studio_changed` invalidates it). */
  studio: () => ['studio'] as const,
  /** SC4: a photo's clean-up as decided (`develop_changed {photo_id}` invalidates it, projection L18). */
  cleanup: (photoId: number) => ['cleanup', photoId] as const,
};
