---
phase: CR30_window_reads_one_client
title: The whole window reads one client — every other read of the window's data (session lists and rows, the active session, camera and phone status, history, the remote item, the page view, conversations, labels, research spending, publish, settings, templates, health, the search window) goes through the window's TanStack Query client; two parts showing the same thing read the same kept answer and a panel that shows data already brought reads nothing again; the change messages update those answers once for the window; a write's own answer updates what it changed; usePageData is retired; a suite check refuses a screen that reads the app's data around the client
difficulty: medium
projection: no
depends_on: [CR29_screens_kept_in_the_window]
blocked_on: none
---
# CR30 — The window reads one client (changelog E14, third amendment; book 11 rule 7 "All of the window's data, one understanding")

**Tracker:** APPROVED (2026-12-09, opus: re-review r3, APPROVED_WITH_NOTES; CR30-R2-B4 resolved as corrected (test-only wait for the expected image); no blocking item left; open notes in `backlog_corrections/CR30_window_reads_one_client.md`; handoff `handoffs/reviewer/handoff_CR30_window_reads_one_client_review_r3.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Book 11 rule 7's last bullet for the Mac window (`master_plan_corrections.md` §5 **QC2, QC3, QC5, QC7, QC8**, v17), on
the client CR29 built: (U1) the shared lists, rows and statuses; (U2) research spending, conversations, labels and
publish; (U3) settings, templates (with the template editor's shown result in the client), health and the search
window, and `usePageData` retired; (U4) **the read guard**: a suite test that fails when a file of the window imports a
data-reading service outside the client layer, with an allow-list where each entry carries its reason, and a
classification of every exported service function.
**Not here:** the phone (CR31); anything in Rust; a change of what is stored, published or written (writes stay on the
existing commands, lanes and `useAction`; QC7 only says what a write's answer updates in the client).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 4 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR30·C<n>(<row>)`. Tests are named after their row (`cr30_c1a_<slug>`).
- **Open details:** book `11` rule 7 (last two bullets), changelog E14's third amendment, `master_plan_corrections.md`
  §5 QC (all), KS, §4.26, §8 (v17); then the smallest option. Record each under **Assumptions**.
- **The inventory below is the perimeter.** Each file listed moves its reads onto keys of `lib/query/keys.ts`; a read
  found that the inventory missed moves too (named in the handoff) — U4's guard finds any left.
- §3's Perimeter rule applies. Expected: tests that expected a read at every mount of a panel, dialog or page this
  milestone moves (the kept answer now shows and, for keys without `refetchOnMount: 'always'`, nothing is read) are
  re-derived (each named in the handoff with the row that changed it).
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR30_window_reads_one_client.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** Shopify, Capture One, the camera, the phone, OpenAI, the network. A fresh client per test
  (`forgetViews()` in `src/test/setup.ts`, CR29).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Lists, rows, the active session, camera status, per-session reads (QC2, QC3, QC7) | 4 | 11 | yes (workspace, shell, sessions, conversations visit bar, publish conflicts, App; vitest) |
| U2 | Conversations, labels, research spending, publish (QC2, QC3, QC7) | 4 | 9 | yes (conversations, labels, settings spending, publish, sessions page's label number; vitest) |
| U3 | Settings, templates and the template editor's shown result, health, the search window; `usePageData` retired (QC2, QC5, QC7) | 4 | 10 | yes (settings, health, search, form, sessions new-session dialog, lib/pending; vitest) |
| U4 | The read guard and the classification of every service function (QC8) | 2 | 9 | yes (one test and its allow-list) |
| **Total** | | **14** | **39** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v17), **§4.26, §5 QC (QC1–QC8), KS**, §8 (v17); the CR29 plan's Review log.
- Book `11` rule 7; changelog E14 (third amendment).
- TanStack Query v5 guides as CR29 lists them, and "Updates from Mutation Responses" (`setQueryData` from a write's
  answer). The TypeScript compiler API (`typescript` 5.9.3, a devDependency): `ts.createSourceFile`, `ImportDeclaration`
  (`NamedImports`, `NamespaceImport`), `ExportKeyword` on function declarations and `const` arrow functions.
- Guide: `02_architecture.md` §Frontend structure (CR29's `lib/query/`), `04_change_impact.md` (CR29's bridge row).

## What planning found: the inventory (verified in code on this branch, 2026-12-08)
The window's files that call a data-reading service today (CR29 moves the Sessions page's rows and side reads, the
workspace's views, drawings and rows, and Details; everything else is here). By unit:
- **U1:** `listSessions` — `workspace/SessionsPanel.tsx`, `workspace/PickerDialogs.tsx`, `conversations/VisitBar.tsx`,
  `sessions/reviewQueue.ts`, `publish/usePublish.ts`; `sessionRow` — `shell/Header.tsx`, `publish/usePublish.ts`;
  `activeSession` — `App.tsx`, `conversations/VisitBar.tsx`, `shell/usePhoneFollow.ts`; `integrationKind` —
  `shell/Header.tsx`; `cameraStatus` — `shell/CameraDot.tsx`, `settings/CameraSection.tsx`, `settings/FingerprintBox.tsx`;
  `cameraFtpAddress` — `shell/CameraDot.tsx`, `settings/CameraSection.tsx`; `cameraTakeBackAvailability` —
  `shell/CameraCard.tsx`, `health/HealthPage.tsx`; `historyGet` — `history/useHistory.ts`; `getRemote` —
  `workspace/remote/useRemoteItem.ts`; `illustrationPointsGet` — `workspace/PlacePoints.tsx`; `publishPagePhotos` —
  `workspace/PageView.tsx`; `getSessionView` — `publish/ConflictList.tsx`; `searchItems` — `workspace/PickerDialogs.tsx`.
- **U2:** `conversationsList`, `conversationsSettingsGet` — `conversations/ConversationsPanel.tsx`;
  `conversationThread`, `conversationAttachable` — `conversations/ConversationView.tsx`; `conversationsCounts` —
  `conversations/useConversations.ts`; `conversationsSettingsGet` also — `labels/LabelMenuItem.tsx`, `labels/LabelsBox.tsx`,
  `labels/useLabelDialog.ts`, `settings/PricingSection.tsx`; `labelsList` — `labels/LabelsBox.tsx`; `labelsSummary` —
  `sessions/SessionsPage.tsx`; `researchSpending` — `settings/SpendingSection.tsx`; `publishPreview` —
  `publish/PublishPopover.tsx`; `publishActivity` — `publish/PublishProgress.tsx`; `notificationsList` —
  `publish/usePublish.ts`.
- **U3:** `getSettings`, `listStyles` — `settings/SettingsPage.tsx` (through `usePageData`); `getSettings`,
  `getStorage`, `getRetentionDays` — `settings/StorageSection.tsx`; `getSettings` — `compose/ComposeMode.tsx`;
  `listTemplates`, `getTemplate`, `templateRulesList`, `templateComparisonsList` — `settings/TemplatesSection.tsx`;
  `listTemplates`, `getTemplate`, `templateRulesList` — `settings/ComparePicker.tsx`; `dimensionGuideGet`,
  `dimensionGuideFields`, `dimensionGuideDimensionUsage`, `dimensionGuideSetGet`, `dimensionGuideShots`, `listTemplates`,
  `getTemplate`, `templateRulesList` — `settings/DimensionsSection.tsx`; `templateRuleFields` — `settings/SetBar.tsx`;
  `templateRuleKeys`, `searchItems`, `getForm` — `sessions/NewSessionDialog.tsx`; `illustratorExamples`,
  `illustratorSettingsGet` — `settings/IllustratorSection.tsx`; `phonePairingsList`, `phoneServerStatus` —
  `settings/PhoneSection.tsx`; `writerSettingsGet`, `listDefinitions` — `settings/WriterSection.tsx`;
  `researchSecretsState`, `listDefinitions`, `searchItems` — `settings/ResearchSection.tsx`; `listDefinitions` —
  `form/FormDialog.tsx`; `getPreset` — `form/CustomizeMode.tsx`; `stockLocations`, `itemStockGet` —
  `form/StockFields.tsx`; `stockLocations`, `stockDefaultGet` — `settings/StockSection.tsx`; `cameraSupportGet`,
  `cameraFtpPasswordGet` — `settings/CameraSection.tsx`; `cameraFingerprintPending` — `settings/FingerprintBox.tsx`;
  `getHealth`, `getAppPaths` — `health/HealthPage.tsx` (through `usePageData`); `cameraHelperLog` —
  `health/HelperLog.tsx`; `getSessionView`, `getForm`, `savedPages`, `sourceField`, `researchMatches`, `lensResults` —
  `search/SearchWindow.tsx` (its own webview, its own client, QC1).
- **Change subscriptions** (`services/events.ts`, 14, plus `onIllustrationsChanged`, `onHistoryChanged`,
  `onPublishProgress`, `onExportProgress`, `onEditMenu`, `onSearchEvents`, `onOpenAiReview` beside their services),
  classified in §5 QC3's table: data → a bridge entry; a notice or a progress stream → stays at its consumer, with the
  reason written there.
- **`usePageData`** (`lib/pending.ts` :31–61) serves Settings and Health only (the publish confirmation reads with its
  own effect). Retired here (QC8 cannot see through an arbitrary loader); `useAction` stays.
- **A pre-existing staleness this milestone closes:** template edits announce no session change (CR28 plan, "What
  planning found"), so a session's kept template view stays as it was after an edit until its revision moves. QC7: a
  template write marks every kept template view stale and an open reads a stale part.

## Unit 1 — Lists, rows, the active session, camera status, per-session reads

**Unit id:** `CR30·U1` · **Rows:** CR30·C1–C4 · **Changes app files:** yes

### Goal
QC2, QC3, QC7 for the U1 inventory: one key per question (`qk.sessionsList(filter, query)`, `qk.sessionRow(s)`,
`qk.activeSession()`, `qk.integration()`, `qk.cameraStatus()`, `qk.cameraFtpAddress()`, `qk.takeBack()`,
`qk.history(s)`, `qk.remote(s)`, `qk.points(s, card)`, `qk.publishPage(s)`, `qk.itemSearch(q)`); the bridge's entries for
them; the window's own activate/deactivate and camera actions writing their answers.

### Files
New: `features/workspace/__tests__/cr30_lists_and_status.test.tsx`. Edited: the U1 files of the inventory,
`lib/query/{keys.ts, bridge.ts}`.

### Core mechanisms
None.

### Ordered tasks
1. The keys and reads of the U1 inventory through `useWindowQuery` (or `fetchQuery` where a read answers a person's
   step and must be fresh, QC7); `searchItems` with `gcTime: SEARCH_GC_MS`.
2. Bridge entries (QC3): `onSessionsChanged` → every kept `sessionsList` key and `activeSession` (one `revisionedLoad`
   each); `camera_status_changed` → `setQueryData(qk.cameraStatus(), payload)`; `history_changed {s}` → `qk.history(s)`;
   a session's revision → `qk.publishPage(s)`, `qk.remote(s)` (kept ones only); `picture_ready` kind `remote` →
   `qk.remote(s)`.
3. The per-mount listeners these reads had go (the notices stay: arrival toasts, `capture_not_taken`, file drop, bring
   back's progress, `phone_opened_session`'s follow — each keeps one line saying why it is not data).
4. `ConflictList` reads `qk.sessionView(s)` (the workspace's kept part; read when not kept).

### Criteria (4 criteria, 11 rows)
Boundary: the components named, rendered inside `WorkspacePage` / the App's shell as their suites render them,
`@/services/*` mocked, `listen` faked.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR30·C1(a) | one list, two parts | S open with the sessions panel shown; open the Move… picker (`PickerDialogs`) | one `listSessions({filter: 'all', query: null})` call in all; the picker lists the panel's sessions at its first render | QC2, rule 7 ("two parts of the window showing the same thing read the same kept answer") |
| CR30·C1(b) | kept current once | (a) mounted; emit `session_rev {T, 4}` | one more `listSessions` call; both show its answer | QC3 |
| CR30·C1(c) | the header's row | the Sessions page answered row S (CR29); open S with `sessionRow(S)` pending; open the publish popover | the header shows S's label at the first render; the popover's label is S's at its first render; `sessionRow(S)` called at most once | QC2 (`qk.sessionRow`) |
| CR30·C2(a) | the active session | the App mounted with the visit bar and the phone follow | one `activeSession()` call | QC2 |
| CR30·C2(b) | its change | after (a): activate T from the window (`activateSession(T)` answers) | `qk.activeSession()` holds T; no further `activeSession()` call | QC7 (a write's answer) |
| CR30·C3(a) | camera status, one read | the header's camera dot and Settings → Camera both shown | one `cameraStatus()` call | QC2 |
| CR30·C3(b) | camera status, pushed | after (a): emit `camera_status_changed` with a new status | both show it; still one `cameraStatus()` call | QC3 (the message carries the full status) |
| CR30·C3(c) | take back | the camera card and Health both shown | one `cameraTakeBackAvailability()` call | QC2 |
| CR30·C4(a) | the page view kept | in S press G, G, G (page view, normal, page view) | one `publishPagePhotos(S)` call; the page at the first render of the third | QC2 |
| CR30·C4(b) | the page view current | page view shown; emit `session_rev {S, 9}` | one more `publishPagePhotos(S)` call | QC3 |
| CR30·C4(c) | conflicts from the kept view | S's view kept (S opened); open the publish conflicts for S | no `getSessionView(S)` call; the conflicts list S's photos | QC2 (the workspace's kept part) |

### Unit test commands
`cd apps/desktop && npx vitest run src/lib src/features/workspace src/features/shell src/features/sessions
src/features/conversations src/features/publish src/features/history` · `npm run typecheck`

## Unit 2 — Conversations, labels, research spending, publish

**Unit id:** `CR30·U2` · **Rows:** CR30·C5–C8 · **Changes app files:** yes

### Goal
QC2, QC3, QC7 for the U2 inventory: `qk.conversations(filter…)`, `qk.conversationCounts(s|null)`,
`qk.conversation(id)`, `qk.attachable(id)`, `qk.pricingSettings()`, `qk.labelsList(filter, query, cursor)`,
`qk.labelsSummary()`, `qk.spending()`, `qk.publishPreview(ids)`, `qk.publishActivity()`, `qk.notifications()`.

### Files
New: `features/conversations/__tests__/cr30_conversations_labels_publish.test.tsx`. Edited: the U2 files of the
inventory, `lib/query/{keys.ts, bridge.ts}`.

### Core mechanisms
None.

### Ordered tasks
1. The keys and reads of the U2 inventory; `useConversationsChanged` becomes a bridge entry (`conversations_changed` →
   every kept conversations, counts, thread and badges key); its callers read keys.
2. Labels: `labels_changed` → `qk.labelsSummary()` (MC-L1.6's throttle `LABELS_REFRESH_MS` kept, outside the Labels box)
   and the kept `labelsList` keys (without refresh); the box's number shows the kept summary at once and asks on the
   page's open as today (`refetchOnMount: 'always'`, `refresh: true`).
3. Publish: `publish_progress` → `qk.publishActivity()`, `qk.notifications()`; a session's revision → every kept
   `publishPreview` key holding that session (refetch when shown, else stale).
4. `research_changed` → `qk.spending()` (stale; read when Settings → AI spending is shown).

### Criteria (4 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR30·C5(a) | a panel opened again | open the conversations panel (`conversationsList` answers two), close it, open it again | the two conversations at the first render; one `conversationsList` call in all | QC2, rule 7 ("opening a panel … that shows data already brought reads nothing again") |
| CR30·C5(b) | changed while closed | after (a), panel closed: emit `conversations_changed`; open the panel | one more `conversationsList` and one `conversationsCounts` call, both before the panel opens; the panel shows the new answer at its first render | QC3 |
| CR30·C5(c) | Pricing's settings, once | the Labels box, the label menu item and Settings → Pricing shown in one run | one `conversationsSettingsGet()` call | QC2 |
| CR30·C6(a) | the Labels box kept | the box on filter "missing", page 1 answered; switch to the sessions table and back to the box with `labelsList` pending | page 1's labels at the first render | QC2 |
| CR30·C6(b) | the box's number | the Sessions page outside the box; emit `labels_changed` five times within `LABELS_REFRESH_MS` | one `labelsSummary` call caused by them (MC-L1.6) | QC3, MC-L1.6 |
| CR30·C7(a) | publish activity | the progress view shown; emit `publish_progress {S}` twice while the first `publishActivity` call is pending | two `publishActivity` calls in all | QC3, IA8 |
| CR30·C7(b) | the confirmation kept | open "Review & publish 2" for A, B (`publishPreview` answers), close, open again | the preview at the first render; one `publishPreview` call | QC2 |
| CR30·C7(c) | the confirmation current | after (b), closed: emit `session_rev {A, 15}`; open again with `publishPreview` pending | the kept preview at the first render, then one `publishPreview` call | QC3 |
| CR30·C8(a) | spending | Settings → AI spending shown (`researchSpending` answers), leave Settings, emit `research_changed {S}`, open AI spending again | one more `researchSpending` call (two in all), made when AI spending is shown again | QC3 |

### Unit test commands
`cd apps/desktop && npx vitest run src/lib src/features/conversations src/features/labels src/features/publish
src/features/settings src/features/sessions` · `npm run typecheck`

## Unit 3 — Settings, templates, health, the search window

**Unit id:** `CR30·U3` · **Rows:** CR30·C9–C12 · **Changes app files:** yes

### Goal
QC2, QC5, QC7 for the U3 inventory; `usePageData` removed from `lib/pending.ts` and its two callers moved to keys; the
template editor's lane (`template:<id>`, `TemplatesSection.tsx`) publishes its shown template into the client; a template
write's answer becomes the kept template and marks every kept session template view stale; an open of a session reads
a stale template view; Health shows its kept answer at once and reads again (`refetchOnMount: 'always'`); the search
window reads through its own client.

### Files
New: `features/settings/__tests__/cr30_settings_templates_health.test.tsx`. Edited: the U3 files of the inventory,
`lib/pending.ts`, `features/workspace/useWorkspaceState.ts` (read a stale part on open), `lib/query/{keys.ts,
bridge.ts}`.

### Core mechanisms
None.

### Ordered tasks
1. Keys and reads of the U3 inventory (`qk.settings()`, `qk.styles()`, `qk.storage()`, `qk.retention()`,
   `qk.templates()`, `qk.template(id)`, `qk.rules(template)`, `qk.comparisons(template)`, `qk.ruleFields(…)`,
   `qk.ruleKeys(type)`, `qk.dimensionGuide(…)` family, `qk.illustratorSettings()`, `qk.illustratorExamples()`,
   `qk.pairings()`, `qk.phoneServer()`, `qk.writerSettings()`, `qk.researchSecrets()`, `qk.definitions()`,
   `qk.preset(…)`, `qk.stockLocations()`, `qk.stockDefault()`, `qk.itemStock(item)`, `qk.cameraSupport()`,
   `qk.ftpPassword()`, `qk.fingerprint()`, `qk.health()`, `qk.appPaths()`, `qk.helperLog()`; the search window's
   `qk.savedPages(s)`, `qk.sourceField(…)`, `qk.matches(…)`, `qk.lens(…)` and the shared `qk.sessionView`, `qk.form`).
2. QC7 for each write these screens make: the answer, when it is the kept shape, is written with `setQueryData`
   (`saveSettings` answers `Settings`); otherwise the keys it changed are invalidated (`refetchType: 'active'`). A
   `reload()` after a write becomes that invalidation. Template writes (every command KV5 counts) also mark every kept
   `qk.templateView(*)` stale (`refetchType: 'none'`); the workspace's open reads a part whose key is invalidated.
3. The template editor's lane publishes `qk.shown('template:<id>')` (QC5); its readers read it.
4. `NewSessionDialog`'s properties step reads the form with `fetchQuery({ staleTime: 0 })` (fresh after the item's
   refresh, SH1), which also refreshes `qk.form(item)`.
5. `usePageData` removed; `camera_fingerprint_pending` → `qk.fingerprint()` (bridge).

### Criteria (4 criteria, 10 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR30·C9(a) | Settings kept | open Settings (`getSettings` answers), go to Sessions, open Settings again | Settings' content at the first render; one `getSettings` call in all | QC2, rule 7 ("settings") |
| CR30·C9(b) | a save's answer | in Settings → Storage change the minimum free space (`saveSettings` answers the saved settings) | the section shows the saved value; no further `getSettings` call | QC7 |
| CR30·C9(c) | Health | open Health (`getHealth` answers H1), leave, open again with `getHealth` pending, then answering H2 | H1 at the first render (no empty page), then H2 | QC2, KS2 |
| CR30·C10(a) | one template list | Settings → Templates, then the Compare picker, then Dimensions | one `listTemplates()` call | QC2 |
| CR30·C10(b) | the editor's shown result | template T open in the editor; a probe reads `useShown('template:T')`; add a container with its command pending | the probe's template has the new container before the answer | QC5 |
| CR30·C10(c) | a template write and a kept session | S opened before (its template view kept at rev 3, no revision signalled since); in Settings set T's preset (answered); open S | one `getTemplateView(S)` call; S shows the kept template view at the first render, then the answer | QC7 (template edits announce no session change) |
| CR30·C11(a) | the search window | mount `SearchWindow` for S, photo P (`getSessionView`, `getForm`, `savedPages` answer); save the page (`savePage` answers) | one `savedPages(S)` call at mount and one after the save; the saved page is listed | QC1 (its own client), QC7 |
| CR30·C12(a) | definitions once | open Details for I, then Settings → Writer and Settings → Research | one `listDefinitions()` call | QC2 |
| CR30·C12(b) | stock places once | Details' stock fields for I and Settings → Stock shown in one run | one `stockLocations()` call | QC2 |
| CR30·C12(c) | `usePageData` gone | the source of `apps/desktop/src` | no file exports or imports `usePageData` | QC8 (the guard cannot see through an arbitrary loader) |

### Unit test commands
`cd apps/desktop && npx vitest run src/lib src/features/settings src/features/health src/features/search
src/features/form src/features/sessions src/features/workspace` · `npm run typecheck`

## Unit 4 — The read guard

**Unit id:** `CR30·U4` · **Rows:** CR30·C13–C14 · **Changes app files:** yes (a test, its allow-list and a scanner)

### Goal
§5 **QC8**: `src/lib/query/__tests__/cr30_read_guard.test.ts` with `src/lib/query/readGuard.ts` (`classify`,
`readsAround`, both pure over `{ path, text }[]`): every exported function of `services/*.ts` is classified exactly once
(READ, ON_DEMAND, ACTION, HELPER, EVENT); no file of the window outside `lib/query/`, `services/`, `phone/`, `test/` and
`__tests__/` imports a READ function (named, aliased or through a namespace import) or `commands` from
`services/bindings`, unless its `(file, name)` is in the allow-list with a reason. The scanner is proven on planted
sources (rule 15: a guard ships with proof that it can fail).

### Files
New: `apps/desktop/src/lib/query/readGuard.ts`, `lib/query/__tests__/cr30_read_guard.test.ts`.

### Core mechanisms
`classify`, `readsAround` (QC8) — C13, C14.

### Ordered tasks
1. `readGuard.ts`: parse with `ts.createSourceFile`; services' exports (function declarations and exported `const`
   arrow functions); importers' `ImportDeclaration`s from `@/services/<m>` and relative paths resolving into
   `src/services/`, and `import()` calls with such a literal.
2. The classification table (QC8): READ as §5 QC8 lists it; ON_DEMAND as listed there with its reason; the implementer
   files every other export as ACTION, HELPER or EVENT.
3. The allow-list (QC8's starting entries, each with its reason); any other entry needs a reason line too.
4. Guide 05: "a screen reads through `lib/query`; `cr30_read_guard` refuses any other read" (one paragraph).

### Criteria (2 criteria, 9 rows)
Boundary: `readsAround` / `classify` over the repository's own `src` (read with `fs` in the test) and over planted
`{ path, text }` arrays.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR30·C13(a) | the window as built | every `.ts`/`.tsx` under `apps/desktop/src` | no reads around the client; every allow-list entry still matches an import | QC8, rule 7 ("a check in the test suite refuses a screen that reads the app's data around the client") |
| CR30·C13(b) | a planted read | the repository plus `features/x/Y.tsx` = `import { getForm } from '@/services/attributes';` | exactly one finding: `features/x/Y.tsx getForm` | QC8, rule 15 |
| CR30·C13(c) | an alias | planted `import { getForm as read } from '@/services/attributes';` | one finding, `getForm` | QC8 |
| CR30·C13(d) | a namespace | planted `import * as a from '../../services/attributes';` in `features/x/Y.tsx` | one finding naming the module | QC8 |
| CR30·C13(e) | the raw commands | planted `import { commands } from '@/services/bindings';` in `features/x/Y.tsx` | one finding, `commands` | QC8 |
| CR30·C13(f) | allow-list rules | an allow-list entry with an empty reason; an entry whose import no longer exists | the test reports each (two findings) | QC8 (every exception has its reason; no stale exception) |
| CR30·C14(a) | complete classification | every export of `services/*.ts` | each is in exactly one class | QC8 |
| CR30·C14(b) | a new service read | planted `services/z.ts` = `export async function zGet() {}` | one finding: `zGet` unclassified | QC8, rule 15 |
| CR30·C14(c) | classified twice | a class table with `getForm` in READ and ACTION | one finding: `getForm` twice | QC8 |

### Unit test commands
`cd apps/desktop && npx vitest run src/lib` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.
(This milestone changes no Rust; the Rust commands of the gate run as every milestone's gate does, master plan §9.)

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Frontend structure: every read of the window through `lib/query` (the key families of
  §4.26), `usePageData` gone, the search window's own client.
- `docs/guide/04_change_impact.md`: the bridge row extended with this milestone's messages; a row "a write ↔ the keys its
  answer updates (QC7)"; a row "a new service read ↔ `cr30_read_guard`'s classification".
- `docs/guide/05_working.md`: §How to make an action instant — the template editor's shown result; the guard paragraph.

## Review mode
The reviewer runs, once: `cd apps/desktop && npx vitest run src/lib src/features` · typecheck. The implementer's
full-suite stamp stands. Only B1–B4 block. Also check, by reading: each allow-list reason is true of its file; no notice
listener was turned into a key (a toast or a progress stream stays at its consumer); no write takes a kept answer as its
input (KS5).

## Manual try-out (the narrative is built from this)
On the work Mac.
1. Open Settings, go to a session, come back to Settings: it shows at once. Save a setting: it shows the new value.
2. Open the conversations panel twice: the second time it is there at once; a new message from Pricing shows in it.
3. In a session press G twice and back: the page view shows at once.
4. Edit a template's preset in Settings, then open a session that uses it: the change shows.
5. The camera dot and Settings → Camera always agree.

## Review log

### 2026-12-09 — implement r1 (Claude Opus, as the implementer)
**Built.** U1 (`b20614a4`): `lib/query/reads.ts` (every read of the window as the query options of its key;
`freshRead`, `keptOrRead`, `activeSessionSwitched`); the sessions lists, rows, active session, integration, camera
status / FTP address / take-back / support / password / fingerprint, history, the remote item, a drawing's points, the
page view read by key; the bridge gains lists + active session + notifications on any session change, `publishPage`,
`remote`, previews on a revision, `camera_status_changed`, `history_changed`, `camera_fingerprint_pending`, `picture_ready`
kind `remote`; activate/deactivate write `qk.activeSession()`; `ConflictList` reads the kept session view. U2
(`b7afa6ae`): conversations (list, counts, thread, attachable, Pricing's settings) by key, `useConversationsChanged`
became a bridge entry; the Labels box's pages and the Sessions page's labels number by key (MC-L1.6's throttle in the
bridge, leading + one trailing); spending, the publish preview and activity by key. U3 (`8033ebbb`): settings, styles,
storage, retention, health (`refetchOnMount: 'always'`), app paths, templates / template / sets / comparisons, the
dimension guide family, illustrator, phone, writer, research keys, definitions, presets, stock, helper log and the
search window's reads go through `lib/query`; a save's answer is written to its key (`writeAnswer`), a list it changed
invalidated (`writeChanged`); template writes call `templateWritten()`; the template editor publishes
`qk.shown('template:<id>')` ("Add without a photo" now predicted); `usePageData` removed. U4 (`9f1fbffe`):
`lib/query/readGuard.ts` (`classify`, `readsAround`, `CLASSES`, `ALLOW`) and `cr30_read_guard.test.ts`; CR29's
remaining direct reads (Sessions page, badges, research status/overview, writer status, item types, the workspace's
views, the drawings field pill) and `ProductNote`'s moved into `reads.ts`; guide 02, 04, 05.
**Assumptions.** Keys hold the read's own arguments: `qk.template(itemType)`, `qk.points(illustrationId)`,
`qk.publishActivity(s)`, `qk.savedPages(item)`; `qk.activeSession()` holds `{ id } | null`. Reads the Mac changes
without a message are kept per key but read fresh at each open (`freshRead`: writer settings, research keys, pairings,
phone server, stock default and the item's stock, presets, the dimension guide, rule fields and keys, the helper log,
typed searches). The polls stay polls (`refetchInterval`: take-back 1 s, FTP address, storage 5 s / 30 s, Pricing
10 s, publish activity 1 s). C1(c) "the popover's label" = the header's publish label; C9(b) is Storage's own save
(`setMinFreeGb` answers `Storage`); C10(c)'s write is a card's Split (`setPresets`). Settings' form takes a newer kept
answer only while it holds no unsaved change.
**Deviations.** `test/setup.ts`: TanStack's notifications flushed on a microtask (inside `act`). QC3:
`history_changed` and `camera_fingerprint_pending` write their payload (the message is the whole answer) instead of a
refetch. QC8: `writerNote` filed READ (a read the list missed) and read through `lib/query`; one `ALLOW` entry beside
QC8's starting one: `illustrationsCache.ts illustrationsList` (the drawings key's own loader). Extra test files beside
their parts' suites: `shell/cr30_active_session`, `workspace/cr30_page_view_kept`, `search/cr30_search_window_client`,
`form/cr30_definitions_once`. CR29 files edited in U4 (listed above). Re-derived tests: `p51_camera_dot` (3 ×),
`c3_composer` c21d, `c1_pricing_settings` c20e/c20g, `a28_test_feedback` A28(d), `cr1_spending` c8a/c8c,
`id3_illustrator_section` c12a/c13b, `p18_pending_state` C2(a), `a12_search_window` saved pages.


### 2026-12-09 — review r1 (opus): CHANGES_REQUESTED
**Verified correct.** Gate (Tracker IMPLEMENTED; checkpoints `b20614a4`, `b7afa6ae`, `8033ebbb`, `9f1fbffe`, close
`87dd7d25` exist). Perimeter: `git diff --stat b20614a4^ 9f1fbffe` = the handoff's 82 declared paths exactly, the close
commit = handoff + plan. Review mode on clean `da1558b6`: `npx vitest run src/lib src/features` 217 files / 1446 tests
green; `npm run typecheck` clean; full-suite stamp stands (no Rust changed). Every row read against its production code
and test: C1–C14 observe their outcomes at the named boundaries and would fail on a wrong outcome (C10(c) depends on
`templateWritten()`: without it the kept template view is used and `getTemplateView` is called 0 times). Read guard:
`classify`/`readsAround` parse with the TS compiler API, cover named, aliased, namespace, `import()`, `commands` and
type-only imports, check the allow-list both ways; QC8's READ list is copied verbatim plus `writerNote`; both `ALLOW`
reasons are true of their files (ComposeMode's framing read is a save's input; `illustrationsCache` is the drawings
key's loader). No notice listener became a key (capture-not-taken, arrival, file drop, bring back, export progress,
edit menu, search events, open AI review, phone follow stay at their consumers). Bridge entries match QC3 (history and
fingerprint write their whole-answer payloads: equivalent outcome, declared). H1–H8 hold (frontend only, no new write
to a platform). No assumption contradicts the book.
**Findings.**
- **CR30-R1-B1 (B1, route: production).** `TemplatesSection.tsx` writes a template write's answer to
  `qk.template(itemTypeRef.current)` (lane `send`, `storeTemplate`), i.e. under the item type picked *when the answer
  arrives*, not the template's own `item_type`. Probe (scratch test, deleted): Armchairs picked, "Add container" with
  `addContainer` pending, switch to Tables, answer arrives → `qk.template('Tables')` holds the Armchairs template (3
  containers), `qk.template('Armchairs')` keeps 2; picking Armchairs and then Tables again shows Armchairs' cards under
  Tables and never the added container, with no new read (`keptOrRead`), for the life of the window; Dimensions and the
  Compare picker read the same keys. Authority: QC2 (a key holds exactly the read's arguments), book 11 rule 7 ("one
  understanding"). Correction: key every answer by the answer's own `item_type` (delete: the deleted template's type),
  and let the editor take an answer as its shown template only when that type is the one picked. Files:
  `apps/desktop/src/features/settings/TemplatesSection.tsx`, one boundary test in
  `features/settings/__tests__/cr30_settings_templates_health.test.tsx`.
**Notes** → `backlog_corrections/CR30_window_reads_one_client.md` (4).

### 2026-12-09 — fix r2 (Claude Opus, fix 1)
**Fixed.** CR30-R1-B1: `TemplatesSection.tsx` keeps a template write's answer under its own type (`keepTemplate`):
the answer's `item_type` in the lane's `send`, create and add photos; the deleted template's `item_type` for a delete.
The picked spelling of the same type (the service's `type_key`: trimmed, lower case) is kept too. The editor takes the
answer, or a failure's fresh read, as its shown template only while that type is still the picked one. Test:
`cr30_c10_add…_answered_after_switching_types_leaves_each_types_kept_template_its_own` (two cases: "Add container" and
"Add without a photo") in `cr30_settings_templates_health.test.tsx`. Both cases fail on the r1 code ([1,2,3] instead of
[1,2,3,4]) and pass on the fix.
**Checks.** `npm run build`, `npm run typecheck`, `npm test` 264 files / 1916 tests green; `cargo fmt --check`,
`cargo clippy --workspace --all-targets -D warnings` green. `cargo test --workspace` was not run: no Rust and no shared
code changed (flow §4A, fix). `cr15_quick_readers` c2b failed in 2 of 4 full UI runs and passed alone (3/3) and in the
last full run. It is a timing flake under load and is unrelated to templates.

### 2026-12-09 — re-review r2 (opus): CHANGES_REQUESTED (one MUST, after fix 1)
**Perimeter.** `git show --stat f6564bf7` = `TemplatesSection.tsx`, `cr30_settings_templates_health.test.tsx` (the
finding's two files) + this plan (Tracker, Review log). Commits after it: the fix handoff and the re-review prompt only.
**Checks** (tree `f972285d`, clean): `npx vitest run src/features/settings` 50 files / 306 tests green; `npm run
typecheck` clean; `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean.
**CR30-R1-B1 resolved.** `keepTemplate(type, answer, picked)` writes `qk.template(<the template's own item_type>)` at
every write site (lane `send`: `answer.item_type`; create: `made.item_type`; add photos: `latest.item_type`; delete: the
deleted template's `item_type` captured before the call, kept as `null`). The editor takes the answer only when that
type is the picked one by `type_key`. `failure` re-reads the click-time type and shows it only while it is still
picked. The lane's `refused` path re-reads the picked type, which is that read's own key (correct). The new `it.each`
bites on the r1 code: the kept-Armchairs assertion fails, and for "Add container" the shown-cards assertion fails too
(r1 `storeTemplate` showed the Armchairs answer under Tables). Declared judgment call (same type in another spelling
also written under the picked spelling): sound; it stops a regression against r1 and stays inside the finding's files.
**Finding (seen in passing, B4).**
- **CR30-R2-B4 (MUST, route: production/test re-derivation).** `components/photo/__tests__/cr15_quick_readers.test.tsx`
  › `cr15_c2b_the_pinned_photo_shows_the_quick_picture_then_the_adjusted_preview` fails in about half of the full
  `npm test` runs on this phase's tree. The fix handoff saw 2/4; this review saw 3/5 on `f972285d`. The failure is at
  `:111`: `getByRole('img')` finds nothing inside `pinned-photo`.
  - The same suite on the pre-CR30 tree (`git archive 0e3b20e3 apps/desktop` into /tmp, same `node_modules`) ran 5/5
    with this test green. That run's only failure was a copy artifact: `geometry.test.ts` imports
    `crates/core/…/composition_cases.json`, which the copy did not include.
  - Cause: `SearchWindow.tsx:605` renders `data-testid="pinned-photo"` empty until the view arrives. The test waits only
    for that container, then asserts the image at once.
  - U3 moved the search window's view read from a direct `getSessionView` call to `freshRead(reads.sessionView)`
    (TanStack `fetchQuery` + `revisioned`). This lengthens the async chain, so under parallel load the view often lands
    after the first `waitFor` check. The test was not re-derived with the other timing-coupled tests (implement r1,
    Deviation 1).
  - The product is unchanged: the window shows an empty frame, then the photo, as before. The suite is red about half
    the time, which is B4 and a triage MUST (red suite).
  - Correction (test only): in both renders, wait for the image with its expected `src` (`await waitFor(() =>
    expect(within(screen.getByTestId('pinned-photo')).getByRole('img')).toHaveAttribute('src', …))`).
  - File: `apps/desktop/src/components/photo/__tests__/cr15_quick_readers.test.tsx`.
  - Done when: the test passes in at least 3 consecutive full `npm test` runs.
**Notes** → `backlog_corrections/CR30_window_reads_one_client.md` (3 more).

FIX2_AUTHORISED: orchestrator 2026-12-09 — CR30-R2-B4 is test-only (cr15_quick_readers c2b waits for the image instead of asserting at once, as the re-review r2 correction says; file `apps/desktop/src/components/photo/__tests__/cr15_quick_readers.test.tsx` only); done when the file passes alone and c2b passes in 3 consecutive full `npm test` runs. Product unchanged.

### 2026-12-09 — fix 2 (Claude Opus, as the implementer; round 3)
**CR30-R2-B4 resolved as its correction says.** `components/photo/__tests__/cr15_quick_readers.test.tsx` › c2b: in
both renders the wait for the bare `pinned-photo` container plus the immediate image assertion became one
`waitFor` on `within(pinned-photo).getByRole('img')` having `src` `asset:/q/51.jpg` (first render) and `asset:/a.jpg`
(second render). The row's meaning is unchanged; no production file touched.
**Checks** (one after the other): the file alone 2/2 green; full `npm test` four times in a row — c2b green in all four;
runs 1, 2 and 4 264 files / 1916 tests green; run 3 failed only `p33_split_grid` C4(d) (the known flake, re-review r2
note 3, since 2026-11-05), which passed alone right after (7/7). `npm run typecheck`, `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets -- -D warnings` clean. `cargo test --workspace` not run: no Rust and no shared
code changed (flow §4A, fix).

### 2026-12-09 — re-review r3 (opus): APPROVED_WITH_NOTES (after fix 2)
**Gate.** Tracker IMPLEMENTED (fix 2) with `FIX2_AUTHORISED`; checkpoint `31b58bf0` exists.
**Perimeter.** `git show --stat 31b58bf0` = `cr15_quick_readers.test.tsx` (the finding's one file, 2 assertions → 2
`waitFor`) + this plan (Tracker, Review log "fix 2"). `git diff --stat 31b58bf0 HEAD` = the fix handoff and the r3
prompt (runner commits). Tree `3f75349a`, `git status --porcelain` empty before this entry.
**CR30-R2-B4 resolved as its correction said.** Both renders now `waitFor` the pinned photo's `img` with the exact
`src` (`asset:/q/51.jpg`, then `asset:/a.jpg`). The race is removed by construction: the assertion is retried until the
view lands instead of being evaluated once after the bare container appears (`SearchWindow.tsx:605` renders the
container empty until the view). The row still fails on a wrong outcome: any other `src` (original preview, or the
quick picture where the adjusted one is expected) keeps the `waitFor` red until its timeout. Row meaning unchanged.
**Checks** (one at a time): `npx vitest run src/components/photo/__tests__/cr15_quick_readers.test.tsx` 2/2;
`npm run typecheck` clean; `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets -- -D warnings`
clean. Full-suite evidence consumed, not re-run (app code at HEAD = `31b58bf0`; later commits are docs only): the fix's
four logs `/tmp/cr30_fix3_full_{1..4}.log` read — runs 1, 2, 4 264 files / 1916 tests green; run 3's only failure
`p33_split_grid` C4(d), the known pre-CR30 flake (backlog, r2 note 3).
**Triage.** No blocking item remains; nothing to classify. Open notes (r1: 4, r2: 3) stay in
`backlog_corrections/CR30_window_reads_one_client.md`; none added this round.
