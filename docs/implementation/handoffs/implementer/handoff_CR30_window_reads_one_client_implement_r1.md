---
plan: CR30_window_reads_one_client
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: codex
---

# CR30 — The window reads one client · implement r1

## What was built
- **Everything the window shows now comes from one place.** CR29 moved the Sessions page, the workspace and Details
  into the window's TanStack Query client. CR30 moves everything else there too:
  - the sessions panel and pickers, the header's row, the active session, the camera dot and Settings → Camera;
  - history, the remote item, the page view, conversations, labels, AI spending and publishing;
  - Settings, templates, Health and the search window.
  Two parts that show the same thing now share one answer. A panel or dialog opened again shows what it already had
  and reads nothing.
- **Opening things again is instant.** This covers:
  - the conversations panel, the publish confirmation, Settings and the page view (G);
  - Health, which shows its last result at once and then refreshes.
  If something changed while a panel was closed (a Pricing message, a session revision, a research run), it is
  already up to date when the panel opens.
- **The camera dot and Settings → Camera always agree.** They read one camera status, and the Mac's status message
  updates both.
- **A save shows its own answer everywhere.** Examples: Settings' save, Storage's minimum, retention, stock default,
  illustrator settings and the template editor's writes. A template edit now marks every session's template stale, so
  the next time you open a session that uses it, the change shows. Before, a session could keep the old template until
  something else changed it.
- **The template editor's in-progress result is shared.** Other parts can read it (`template:<id>`).
  "Add without a photo" now shows the new container at once.
- **A guard in the test suite.** `cr30_read_guard` fails when any screen reads the app's data around the client.
  Every service function is filed in exactly one class (READ, ON_DEMAND, ACTION, HELPER, EVENT). An exception needs
  an allow-list entry with a reason.
- `usePageData` is gone.

## Tests → criterion rows
New test files:
- `apps/desktop/src/features/workspace/__tests__/cr30_lists_and_status.test.tsx`: CR30·C1(a)–(c) (one sessions list
  for the panel and the picker, one more read on `session_rev`, the header's row), C3(a)–(c) (one camera status, pushed
  by `camera_status_changed`, one take-back read).
- `apps/desktop/src/features/shell/__tests__/cr30_active_session.test.tsx`: C2(a)–(b) (one active-session read; a
  switch writes the key).
- `apps/desktop/src/features/workspace/__tests__/cr30_page_view_kept.test.tsx`: C4(a)–(c) (G, G, G reads the page once;
  `session_rev` reads it again; conflicts from the kept view).
- `apps/desktop/src/features/conversations/__tests__/cr30_conversations_labels_publish.test.tsx`: C5(a)–(c), C6(a)–(b),
  C7(a)–(c), C8(a).
- `apps/desktop/src/features/settings/__tests__/cr30_settings_templates_health.test.tsx`: C9(a)–(c), C10(a)–(c),
  C12(b), C12(c).
- `apps/desktop/src/features/search/__tests__/cr30_search_window_client.test.tsx`: C11(a).
- `apps/desktop/src/features/form/__tests__/cr30_definitions_once.test.tsx`: C12(a).
- `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts`: C13(a)–(f) (plus a dynamic-import / type-import
  check), C14(a)–(c).

Re-derived existing tests (the behaviour each checks is unchanged):

| Test | Row behind the change | Why |
|---|---|---|
| `features/shell/__tests__/p51_camera_dot.test.tsx` (3 places) | C3(b), QC3 | the status after an unmount arrives by `camera_status_changed` (the bridge), no longer by a re-read at mount |
| `features/conversations/__tests__/c3_composer.test.tsx` c3_c21d | C5, QC2 | `forgetViews()` between two renders with different fixtures (the thread is kept) |
| `features/settings/__tests__/c1_pricing_settings.test.tsx` c20e, c20g | C5(c), QC2 | `forgetViews()` between two renders with different Pricing settings |
| `features/settings/__tests__/a28_test_feedback.test.tsx` A28(d) | C5(c), QC2 | the same |
| `features/settings/__tests__/cr1_spending.test.tsx` c8c | C8(a), QC3 | marks `qk.spending()` stale before showing it again (what `research_changed` does) |
| `features/settings/__tests__/cr1_spending.test.tsx` c8a | C9(a), QC2 | `forgetViews()` before rendering Settings with other settings |
| `features/settings/__tests__/id3_illustrator_section.test.tsx` c12a, c13b | C9(a), QC2 | `forgetViews()` before rendering with other settings |
| `features/pending/__tests__/p18_pending_state.test.tsx` C2(a) | C12(c), QC8 | `usePageData` is retired; the same rule (skeletons only before the first result, content kept while reloading) is checked on Health's kept answer |
| `features/search/__tests__/a12_search_window.test.tsx` a12_saved_pages… | C11(a), QC7 | a save reads the saved pages again; the fixture's second answer lists the saved page |

## Assumptions
1. Keys hold only the read's own arguments (QC2): `qk.template(itemType)` (the read takes the type),
   `qk.points(illustrationId)`, `qk.publishActivity(s)`, `qk.savedPages(item)`. `qk.activeSession()` holds `{ id } | null`.
2. Some reads change on the Mac without any message: writer settings, which research keys are saved, phone pairings
   and server, the stock default and an item's stock, Details' presets, the dimension guide, its fields, shots and
   sets, rule fields and keys, the helper log, and the typed searches. These are kept under their keys but read again
   at each open (`freshRead`). Definitions, stock places, templates, sets, comparisons and illustrator settings are
   read once and kept (`keptOrRead`). The window's own writes keep them current.
3. Polls stay polls, now through `refetchInterval`:
   - take-back: 1 s while asked;
   - FTP address: 5 s;
   - storage: 5 s in Settings, 30 s for the header warning;
   - Pricing: 10 s;
   - publish activity: 1 s.
4. How some rows were read:
   - C1(c): "the popover's label" is the header's publish label.
   - C9(b): the test uses Storage's own save. `setMinFreeGb` answers `Storage`, and that answer is written to
     `qk.storage()`. The plan's wording names `saveSettings`, but the minimum is saved by `setMinFreeGb`.
     `saveSettings` answers are written to `qk.settings()` (Settings' save, "Prepare masters", the phone server).
   - C10(c): the template write is a card's Split checkbox (`setPresets`).
5. Settings' form takes a newer kept answer (for example another section's save) only while it has no unsaved
   changes.
6. MC-L1.6's throttle sits in the bridge with its old timing: the first `labels_changed` asks at once, and one more
   ask follows at the end of the window. C6(b) checks one call caused by five changes within the window.
7. "Add without a photo" now has a prediction: a new last container with the default presets. C10(b) asks for the
   shown template to hold the new container before the answer, and the old write had no prediction.
8. Pricing settings follow `conversations_changed` (every `['conversations']` key). `research_changed` also refreshes
   the shown publish previews.

## Deviations
1. `apps/desktop/src/test/setup.ts`: TanStack's `notifyManager` now flushes on a microtask, so the client's
   notifications land inside `act`. With the default `setTimeout(0)`, several older timing-sensitive tests flaked. The
   master plan's perimeter names `setup.ts`.
2. QC3 table: `history_changed` and `camera_fingerprint_pending` write their payload (`cancelQueries` +
   `setQueryData`) instead of a refetch. Each message carries the whole answer, and the existing p41 and p51 tests
   depend on the payload.
3. QC8: `writerNote` is filed READ. QC8's list missed it: it is the "What research saw" read, and filing it ACTION
   would blind the guard. `ProductNote` reads it through `reads.writerNote(s)`. Besides QC8's starting `ALLOW` entry
   there is one more: `features/workspace/illustrationsCache.ts illustrationsList`. That file is the drawings key's own
   loader (IC4: one read in flight per session, newest wins, answer written to `qk.drawings(s)`), with the reason
   recorded beside it.
4. Extra test files outside the plan's list, each beside the suite of the part it mounts: `cr30_active_session`
   (shell), `cr30_page_view_kept` (workspace), `cr30_search_window_client` (search), `cr30_definitions_once` (form).
5. Some files outside a unit's own list were edited:
   - U1: `FingerprintBox` and `CameraSection` (camera support, password and fingerprint; U3 inventory) were moved in
     U1 with the camera status.
   - U4: CR29 files (`SessionsPage`, `SessionBadge`, `FormDialog`, `ItemTypePicker`, `WriterBlock`, `ResearchPill`,
     `useWorkspaceState`, `DrawingsFieldPill`), plus `ProductNote` and `useFormState`, whose `readForm` moved into
     `reads.ts`. Their reads now come from `reads.ts`; the keys and behaviour are unchanged.
6. `PageView` no longer reads again whenever the photo order changes. That extra read would break C4(a) (one read for
   G, G, G) and CR27's `cr27_c5c`. The page view is now `qk.publishPage(s)`, refreshed by the bridge on the
   session's revision; a reorder moves the revision.

## Files changed
Code (`apps/desktop/src/`):
- `App.tsx`
- `lib/`: `pending.ts`; `query/` `bridge.ts`, `client.ts`, `index.ts`, `keys.ts`, `reads.ts`, `readGuard.ts`
- `test/setup.ts`
- `features/compose/ComposeMode.tsx`
- `features/conversations/`: `ConversationView.tsx`, `ConversationsPanel.tsx`, `SessionBadge.tsx`, `VisitBar.tsx`,
  `useConversations.ts`
- `features/form/`: `CustomizeMode.tsx`, `FormDialog.tsx`, `ItemTypePicker.tsx`, `ProductNote.tsx`, `StockFields.tsx`,
  `WriterBlock.tsx`, `useFormState.ts`
- `features/health/`: `HealthPage.tsx`, `HelperLog.tsx`
- `features/history/useHistory.ts`
- `features/labels/`: `LabelMenuItem.tsx`, `LabelsBox.tsx`, `useLabelDialog.ts`
- `features/publish/`: `ConflictList.tsx`, `PublishPopover.tsx`, `PublishProgress.tsx`, `usePublish.ts`
- `features/search/SearchWindow.tsx`
- `features/sessions/`: `NewSessionDialog.tsx`, `ResearchPill.tsx`, `SessionsPage.tsx`, `reviewQueue.ts`
- `features/settings/`: `CameraSection.tsx`, `ComparePicker.tsx`, `DimensionsSection.tsx`, `DrawingsFieldPill.tsx`,
  `FingerprintBox.tsx`, `IllustratorSection.tsx`, `PhoneSection.tsx`, `PricingSection.tsx`, `ResearchSection.tsx`,
  `SetBar.tsx`, `SettingsPage.tsx`, `SpendingSection.tsx`, `StockSection.tsx`, `StorageSection.tsx`,
  `TemplatesSection.tsx`, `WriterSection.tsx`
- `features/shell/`: `CameraCard.tsx`, `CameraDot.tsx`, `Header.tsx`, `usePhoneFollow.ts`
- `features/workspace/`: `PageView.tsx`, `PickerDialogs.tsx`, `PlacePoints.tsx`, `SessionsPanel.tsx`,
  `remote/useRemoteItem.ts`, `useWorkspaceState.ts`

Tests (new):
- `lib/query/__tests__/cr30_read_guard.test.ts`
- `features/conversations/__tests__/cr30_conversations_labels_publish.test.tsx`
- `features/form/__tests__/cr30_definitions_once.test.tsx`
- `features/search/__tests__/cr30_search_window_client.test.tsx`
- `features/settings/__tests__/cr30_settings_templates_health.test.tsx`
- `features/shell/__tests__/cr30_active_session.test.tsx`
- `features/workspace/__tests__/cr30_lists_and_status.test.tsx`
- `features/workspace/__tests__/cr30_page_view_kept.test.tsx`

Tests (re-derived):
- `features/conversations/__tests__/c3_composer.test.tsx`
- `features/pending/__tests__/p18_pending_state.test.tsx`
- `features/search/__tests__/a12_search_window.test.tsx`
- `features/settings/__tests__/`: `a28_test_feedback.test.tsx`, `c1_pricing_settings.test.tsx`, `cr1_spending.test.tsx`,
  `id3_illustrator_section.test.tsx`
- `features/shell/__tests__/p51_camera_dot.test.tsx`

Docs:
- `docs/guide/02_architecture.md` (§Frontend structure)
- `docs/guide/04_change_impact.md` (bridge row extended; rows "a write ↔ the keys its answer updates", "a new service
  read ↔ the guard")
- `docs/guide/05_working.md` (the template editor's shown result; the guard paragraph)
- `docs/implementation/plans/CR30_window_reads_one_client.md` (Tracker line, Review log)
- this handoff

No Rust, no schema, no wire, no dependency change. No archgraph delta. No mutation-probe files (flow: no mutation regime).

## Checkpoint SHA
1. U1 `b20614a4` — lists, rows, the active session, camera status, per-session reads
2. U2 `b7afa6ae` — conversations, labels, spending, publish
3. U3 `8033ebbb` — settings, templates and the editor's shown result, health, the search window; `usePageData` retired
4. U4 `9f1fbffe` — the read guard; the remaining reads moved; guide 02, 04, 05
5. Close: the commit holding this handoff, the Tracker line and the Review log (`CHECKPOINT (not approved): CR30 close …`)

## Stamp
The closing gate ran once, on `9f1fbffe`, one command after the other:
- `cd apps/desktop && npm run build`: green. Vite's usual chunk-size warning only.
- `cargo test --workspace`: green, every suite ok (the testkit suite 2208 passed).
- `cargo clippy --workspace --all-targets -- -D warnings`: green.
- `cargo fmt --all -- --check`: green.
- `cd apps/desktop && npm run typecheck`: green.
- `npm test`: 264 files, 1914 tests passed.

## Manual try-out
On the work Mac:
1. Open Settings, go to a session, come back to Settings: it shows at once. Save a setting: it shows the new value.
2. Open the conversations panel twice: the second time it is there at once. A new message from Pricing shows in it.
3. In a session press G twice and back: the page view shows at once.
4. Edit a template's preset in Settings, then open a session that uses it: the change shows.
5. The camera dot and Settings → Camera always agree.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
