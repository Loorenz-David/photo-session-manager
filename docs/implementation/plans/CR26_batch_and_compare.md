---
phase: CR26_batch_and_compare
title: Batch actions and Compare within the item type — every unpublished session can be ticked; Review & publish counts only the publishable ones; a white ⋯ on the selection bar offers Research again and Write texts again for the selection, each queued or skipped by the same rules as a single request, with a toast that says exactly how many were queued and skipped; the Compare picker also offers the shots of the same item type (its Original and its sets), the item type being edited listed first, the card's own shot excluded
difficulty: medium
projection: no
depends_on: []
blocked_on: none
---
# CR26 — Batch actions and Compare within the item type (changelog E13 (1), (5); book 07 §Publish, 10G §12 rule 6)

**Tracker:** APPROVED — 2026-12-08, opus: re-review r2 APPROVED_WITH_NOTES. Fix 1 resolves F1 (h2_c9f_a green 3/3 runs) and F2 (Review & publish in selection order, C5(a) now discriminates); sessions+settings vitest 391/391, clippy/fmt/typecheck green; r1 notes N1–N3 carried in the backlog.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **batch requests in the engine** (`master_plan_corrections.md` §5 **BA1–BA4**): one call queues "Run again" for
each asked session or says why it skipped it, and one call asks the writer for each asked session whose research has
finished; both through the existing per-session paths, never a second rule. (U2) **the sessions list** (§5 **BA5–BA7**,
BP v15): every unpublished row can be ticked; "Review & publish N" counts only the publishable selected rows; a white ⋯
on the dark bar opens **Research again (n)** and **Write texts again (n)**; the toast reports the exact counts. (U3)
**Compare within the item type** (§5 **CP v15**): the service accepts any shot of the same template except the card's own
shot in its own set; the picker lists the item type being edited first and leaves out the card's own shot.
**Not here:** publishing anything from the ⋯ menu; a batch for other actions (archive, delete, labels); a failed run
restarting by itself (A19 stays: only the person's click queues); a new writer origin; any change to how one session's
Run again, Write texts or publish behaves; comparing with a photo from a real session or on the phone (10G §12 non-goals).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR26·C<n>(<row>)`. Tests are named after their row (`cr26_c1a_<slug>`, Rust and TypeScript).
- **Open details:** read changelog E13, book `07` §Publish (the 2026-12-08 amendment), `10G` §12 rule 6 (the 2026-12-08
  amendment), then `master_plan_corrections.md` §5 **BA**, **CP** (CP2, CP5 and their v15 amendment), **BP**, §4.24, §6
  (v15), §8 (v15); then the smallest option. Record each under **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR26_batch_and_compare.md`.
- **Implementer:** the runner default (Codex; the runner continues on Claude Opus when Codex is out, owner 2026-12-08).
  The plan sets no `implementer:` key.
- **Never in the suite:** OpenAI, SerpApi, Shopify, Capture One, the camera, the phone, the network. The research and
  writer rows use `TestApp::with_research()` and its fakes, as `research/w3_writer_wiring.rs` does.
- **Earlier rows this milestone re-derives (never deletes):** `cr11_comparisons.rs` `cr11_c14d_refusals_store_nothing`
  (its first refusal was "another shot of the same template"; it becomes the card's own shot in its own set, U3),
  `cr11_compare.test.tsx` `cr11_c18c_no_other_type_says_so` (the own type is now always listed, U3),
  `cr1_batch_publish.test.tsx` only if it relies on in-progress rows having no checkbox (U2).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Batch Run again and batch writer requests in the engine; commands and bindings (BA1–BA4) | 3 | 13 | yes (research, desktop commands, bindings; suite) |
| U2 | The sessions list: tick every unpublished row, Publish N, the ⋯ menu, the toasts (BA5–BA7, BP v15) | 3 | 10 | yes (sessions UI, services; vitest) |
| U3 | Compare within the item type (CP v15) | 2 | 6 | yes (core service; settings UI; suite, vitest) |
| **Total** | | **8** | **29** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v15 delta), **§4.24, §5 BA, CP (CP1–CP5a and the v15 amendment), BP**, §6 (v15), §8
  (v15).
- `master_plan_research.md` MC-A6 (Run again) and the prerequisites (`rules/run_rules.rs` `first_failing`,
  `Prerequisite::blocks_creation`); `master_plan_writer.md` §5 WC3 (the writer's request rules).
- Book `07` §Publish (2026-12-08 amendment), `08B` "Run again", `08C` (writer requests), `10G` §12 rule 6 and its
  2026-12-08 amendment; changelog E13, A19.
- Guide: `04_change_impact.md` (the research/writer rows), `02_architecture.md` §Research §App-side touchpoints,
  §Shooting templates (the comparison).

## What planning found (verified in code on df9b7e0d, 2026-12-08)
- **Selection.** `features/sessions/SessionRow.tsx` `isSelectable` = status `ready` or `failed` (P15); the row shows its
  checkbox only then; `SessionsPage.tsx` keeps the selection to visible selectable rows (:155–161) and the header box
  is "Select all publishable sessions" (:263); `BatchBar.tsx` has one action, "Review & publish {count}" (`onReview` →
  `setBatchIds([...selected])`, :307). Session statuses are `in_progress`, `ready`, `publishing`, `failed`, `published`
  (`SessionStatusResponse`); the Unassigned session is never a row (`UnassignedCard`).
- **Run again does not refuse a busy session.** `crates/research/src/runs.rs::run_again` (:393–424) returns
  `InvalidData(sentence)` only for a creation-blocking prerequisite; a queued run of the session becomes `manual`, and
  otherwise a `manual` run is queued **also beside a running one**. So the book's "the others are skipped" (research
  queued or running, no photos) is **not** today's per-session behaviour; the batch decides it before calling
  `run_again` (BA2). The day limit and offline do not block creation (`blocks_creation`): a queued run waits at start
  (`may_start`), exactly as a single Run again does.
- **The writer's request does not ask whether research finished.** `writer/run.rs::request_decision` (:164–192) refuses
  only `ResearchBusy` (a research run queued or running) and the writer blocks (`writer_block`: no integration, no model
  key, price missing, nothing to write). "Whose research has finished" (07 amendment) is decided by the batch (BA3) from
  the session's latest **research run** (the triggers `runs.rs::overview` counts: not `browse`, `look`, `write`,
  `illustrate`).
- **"Has photos"** = the session's research-eligible photos, `ResearchService::session_photos` (`runs.rs` :68), the set
  research itself reads.
- **One call per batch, in the engine** (the planning prompt left the choice open): a UI loop over `researchRun` cannot
  report the skips the book names (Run again never refuses a busy session) and would need the research rules in
  TypeScript; the engine call reuses `run_again` and `request` per session and returns the exact outcome.
- **Compare.** `features/settings/ComparePicker.tsx` lists `listTemplates()` minus the open type (:28);
  `TemplateComparisonsService::comparison_set` refuses `other.template_id == card.template_id` with `InvalidValue("compare
  with a shot of another item type")` (`crates/core/src/services/template_comparisons.rs` :174–178); storage
  (`template_comparisons`, CP1) already holds any pair, keyed by the card. `TemplatesSection.tsx` :607–613 hands the
  picker the open template's `item_type` and keeps the card (`comparing`: `ruleId`, `containerId`).

## Unit 1 — Batch Run again and batch writer requests in the engine

**Unit id:** `CR26·U1` · **Rows:** CR26·C1–C3 · **Changes app files:** yes (research, desktop commands, bindings; suite)

### Goal
§5 BA1–BA4: `ResearchApi::run_many`, `WriterApi::request_many` and their commands. Each session is decided on its own;
one session's skip never stops the others.

### Read first
§5 BA, §4.24 · `crates/research/src/{api.rs (ResearchApi, its impl), runs.rs (run_again, session_photos, overview's
latest research run), writer/api.rs (WriterApi), writer/run.rs (writer_request, Requested), rules/run_rules.rs}` ·
`apps/desktop/src-tauri/src/commands/{research.rs (research_run), writer.rs (writer_request)}`, `lib.rs`
(`specta_builder`) · `crates/testkit/tests/suite/research/w3_writer_wiring.rs` (the wired app, `writer(&a)`,
`research_run(…)` helper that stores a run in a given state, `photo(…)`).

### Files
New: `crates/testkit/tests/suite/research/cr26_batch_actions.rs` (registered in `suite/research/mod.rs`). Edited:
`crates/research/src/{api.rs, runs.rs, writer/api.rs, writer/run.rs}` (or the impl files of the two traits),
`apps/desktop/src-tauri/src/{commands/research.rs, commands/writer.rs, lib.rs}`, `apps/desktop/src/services/{research.ts,
writer.ts, bindings.ts (generated)}`.

### Core mechanisms (the only functions with unit tests)
None (BA's rules are the existing per-session rules applied in order; every row is at the App boundary).

### Ordered tasks
1. `BatchQueued`, `BatchSkip` (§4.24); `run_many` (BA2) and `request_many` (BA3) on the service, exposed on the two
   traits.
2. Commands `research_run_many(session_ids)`, `writer_request_many(session_ids)` (BA4); bindings regenerated; TS
   wrappers `researchRunMany`, `writerRequestMany`.
3. Tests.

### Criteria (3 criteria, 13 rows)
Boundary: the wired `TestApp::with_research()` (fake model and search, research settings under which every
prerequisite passes, `research_test_settings()`), through `a.app.handles().research` / `.writer` — the handles the
commands call — and the stored `research_runs` rows. Sessions S1…S5 each have an item and two Main photos with adjusted
previews unless a row says otherwise.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR26·C1(a) | `run_many` | [S1, S2]; S1's latest research run `failed` (stopped by the search's credit), S2 never researched | `queued` = [S1, S2], `skipped` = []; each session has exactly one new `queued` run of trigger `manual`; S1's failed run unchanged | BA2, 07 amendment, 08B Run again |
| CR26·C1(b) | `run_many` | [S1, S2, S3]: S1 has a `queued` `auto` research run, S2 a `running` one, S3 has no photo | `queued` = []; `skipped` = [S1 `ResearchBusy`, S2 `ResearchBusy`, S3 `NoPhotos`] in the asked order; S1's queued run keeps trigger `auto` (not made `manual`); no run inserted | BA2 |
| CR26·C1(c) | `run_many` | [S1, S4] with the model key removed from the secret store | `queued` = []; `skipped` = [S1 `NoModelKey`, S4 `NoModelKey`]; no run inserted | BA2, MC-A6 prerequisites |
| CR26·C1(d) | `run_many` | [S1] with the day limit reached (`max_cost_per_day` spent) | `queued` = [S1]; one `manual` run `queued` (it waits at start like a single Run again; not started by `research_tick`) | BA2, 07 amendment ("the day limit as a single Run again does") |
| CR26·C1(e) | `run_many` | [S1, S2] while S5 (not asked) has a `failed` research run | S5 has no new run; S1, S2 as (a) | A19, BA1 |
| CR26·C2(a) | `request_many` | [S1] whose latest research run is `finished`; then [S2] whose latest is `stopped_at_cap` | each `queued` = [the session]; one `write` run `queued` with origin `write_texts` in its snapshot | BA3, 08C |
| CR26·C2(b) | `request_many` | [S1, S2, S3]: S1's latest research run `failed`, S2 never researched, S3's latest `running` | `queued` = []; `skipped` = [S1, S2, S3] each `ResearchNotFinished`; no `write` run inserted | BA3, 07 amendment |
| CR26·C2(c) | `request_many` | [S1] researched (`finished`) with the integration removed | `skipped` = [S1 `NoIntegration`] (the writer's own block code); no run | BA3, WC3.3 |
| CR26·C2(d) | `request_many` | [S1] with a `write` run already `queued` (origin `all_checked`) | `queued` = [S1]; still one queued `write` run, its origin now `write_texts` (A24, as a single deliberate request) | BA3, WC3 |
| CR26·C2(e) | `request_many` then `run_many` | [S1, S2] | no `publish_runs` / `publish_items` row is written by either call | BA1 ("nothing is published") |
| CR26·C3(a) | commands (inline `#[cfg(test)]` in the desktop crate, or the suite through the same handle) | `research_run_many` and `writer_request_many` with no research engine (the App built without it) | each answers `research_unavailable`, as `research_run` does | BA4, HA4 |
| CR26·C3(b) | bindings | `cargo test -p psm-desktop export_bindings` | `bindings.ts` holds `researchRunMany(sessionIds: number[])`, `writerRequestMany(sessionIds: number[])` and `BatchQueuedDto {queued: number[], skipped: {session_id: number, reason: string}[]}`; `npm run typecheck` passes | BA4, §4.24 |
| CR26·C3(c) | `run_many` | an asked id that is the Unassigned session (1), and an id that does not exist | skipped `NoItem` each; the call itself answers `Ok` | BA2 |

### Delegated choices
Where the two methods live inside the research crate · whether `run_many` calls `run_again` or the same private steps
(the outcome must equal a single Run again's, BA2 step 5) · the DTO module.

### Unit test commands
`cargo test -p psm-testkit --test suite research::cr26_batch_actions::` · `cargo test -p psm-desktop export_bindings` ·
`cd apps/desktop && npm run typecheck` · `cargo clippy --workspace --all-targets -- -D warnings`

## Unit 2 — The sessions list: tick every unpublished row, Publish N, the ⋯ menu, the toasts

**Unit id:** `CR26·U2` · **Rows:** CR26·C4–C6 · **Changes app files:** yes (sessions UI, services; vitest)

### Goal
§5 BA5–BA7 and the BP v15 note: `isSelectable` = not published; `isPublishable` = ready or failed; the bar's Publish
counts the publishable selected rows; the ⋯ menu and its toasts. In the existing look (dark bar, white ⋯, the
`photo-menu` dropdown class `SessionActionsMenu` uses).

### Read first
§5 BA5–BA7, BP, §6 (v15) · `apps/desktop/src/features/sessions/{SessionsPage.tsx, SessionRow.tsx, BatchBar.tsx,
DeleteSession.tsx (SessionActionsMenu: `DropdownMenu` from Radix, class `photo-menu`)}` · `features/sessions/__tests__/
{cr1_batch_publish.test.tsx, a17_delete_session.test.tsx (opening a Radix menu in jsdom), h2_list_pages_and_pictures
.test.tsx, pageFromList.ts}` · `features/sessions/sessions.css` (or wherever `.batch-bar` is styled).

### Files
New: `apps/desktop/src/features/sessions/__tests__/cr26_batch_actions.test.tsx`. Edited:
`apps/desktop/src/features/sessions/{SessionsPage.tsx, SessionRow.tsx, BatchBar.tsx}`, the stylesheet holding
`.batch-bar` (the ⋯ button), `features/sessions/__tests__/cr1_batch_publish.test.tsx` only as the re-derivation above.

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. `isSelectable(row)` = `row.status !== 'published'`; `isPublishable(row)` = `ready` or `failed`; the header box's label
   (§6 v15); the selection rule of :155–161 keeps visible **selectable** rows (unchanged code, new predicate).
2. `BatchBar` gains `publishable` (count) and `onMore` actions; Publish shows and opens only the publishable selected ids,
   in selection order; disabled at 0.
3. The ⋯ button and menu (BA6), the calls and toasts (BA7); the selection is kept after a menu action.
4. Tests.

### Criteria (3 criteria, 10 rows)
Boundary: `SessionsPage` with Vitest and Testing Library; `services/sessions.ts` (`sessionsPage`), `services/research.ts`
(`researchRunMany`, `useResearchOverview`'s reads), `services/writer.ts` (`writerRequestMany`), `sonner`'s `toast` and
`PublishPopover` mocked as `cr1_batch_publish.test.tsx` mocks them. The page fixture has rows R1 `in_progress`, R2
`ready`, R3 `failed`, R4 `publishing`, R5 `published`, in that order.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR26·C4(a) | rows | the fixture page | R1–R4 each show a checkbox "Select <name>"; R5 shows none | BA5, 07 amendment |
| CR26·C4(b) | header box | click "Select all unpublished sessions" | the bar reads "4 selected"; clicking again clears it | BA5, §6 v15 |
| CR26·C4(c) | selection kept | R1 and R2 ticked; the next page answer shows R1 as `published` | the selection is [R2] ("1 selected") | BA5 |
| CR26·C5(a) | Publish N | R1, R2, R3 ticked (in that order) | the button reads "Review & publish 2"; clicking it renders `PublishPopover` with `sessionIds` = [R2, R3] and `modal` | BA5, BP v15, 07 amendment |
| CR26·C5(b) | Publish N | only R1 and R4 ticked | "Review & publish 0", disabled; clicking it renders no popover | BA5, BP v15 |
| CR26·C6(a) | ⋯ menu | R1, R2, R3 ticked; click the bar's "More actions for the selected sessions" | a menu with exactly two items, "Research again (3)" and "Write texts again (3)" | BA6, 07 amendment |
| CR26·C6(b) | Research again | as (a), then "Research again (3)"; `researchRunMany` resolves `{queued: [R1, R3], skipped: [{R2, ResearchBusy}]}` | `researchRunMany` called once with [R1, R2, R3]; toast "Research again: 2 queued · 1 skipped"; the selection is still 3; `PublishPopover` not rendered | BA7, §6 v15 |
| CR26·C6(c) | Write texts again | as (a), then "Write texts again (3)"; `writerRequestMany` resolves `{queued: [R2, R3, R1], skipped: []}` | `writerRequestMany` called once with [R1, R2, R3]; toast "Write texts again: 3 queued" | BA7, §6 v15 |
| CR26·C6(d) | refusal | `researchRunMany` rejects with `{code: "research_unavailable", message: "Research is not available"}` | `toast.error` "Could not queue: Research is not available"; the selection is kept | BA7, §6 v15 |
| CR26·C6(e) | nothing queued | `writerRequestMany` resolves `{queued: [], skipped: [R1, R2, R3 each ResearchNotFinished]}` | toast "Write texts again: 0 queued · 3 skipped" | BA7, §6 v15 |

### Delegated choices
The ⋯ icon (`MoreHorizontal`, as the row menu) · whether the menu is a separate component file · the toast's variant
(`toast` or `toast.success`; the text is fixed) · CSS of the white ⋯ on the dark bar (existing tokens only).

### Unit test commands
`cd apps/desktop && npx vitest run src/features/sessions src/features/labels` · `npm run typecheck`

## Unit 3 — Compare within the item type

**Unit id:** `CR26·U3` · **Rows:** CR26·C7–C8 · **Changes app files:** yes (core service; settings UI; suite, vitest)

### Goal
§5 CP v15: `comparison_set` refuses only the card's own shot in its own set; the picker lists the own item type first
and leaves the card's own shot out of its own set's shot list. Storage, quiet removal (CP3), the card's display (CP5,
CP5a) are unchanged.

### Read first
§5 CP (CP1–CP5a, v15) · `crates/core/src/services/template_comparisons.rs` · `crates/testkit/tests/suite/
cr11_comparisons.rs` (helpers `table`, `chair`, `r2`, `abc`, `card`, `listed`) · `apps/desktop/src/features/settings/
{ComparePicker.tsx, TemplatesSection.tsx (:600–613)}` · `features/settings/__tests__/cr11_compare.test.tsx`.

### Files
Edited: `crates/core/src/services/template_comparisons.rs`, `crates/testkit/tests/suite/cr11_comparisons.rs` (new rows
`cr26_c7*` beside the re-derived `cr11_c14d`; or a new `cr26_compare_same_type.rs` registered in `suite/main.rs`),
`apps/desktop/src/features/settings/{ComparePicker.tsx, TemplatesSection.tsx}`, `features/settings/__tests__/
cr11_compare.test.tsx` (re-derived `cr11_c18c`) and new `features/settings/__tests__/cr26_compare_same_type.test.tsx`,
`apps/desktop/src/services/templateComparisons.ts` (doc comment only).

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. `comparison_set`: the refusal becomes `other == card` (same template, same set, same shot) → `InvalidValue("compare
   with another shot")`; nothing stored (CP v15).
2. `ComparePicker` gains the card (`ruleId`, `containerId`): types = the own template first, then the others in
   `listTemplates()` order (the own type once); in the own type, the card's own set leaves out the card's shot; texts
   (§6 v15).
3. Tests; re-derive `cr11_c14d` and `cr11_c18c` (keep their names, change their inputs and outcomes as listed).

### Criteria (2 criteria, 6 rows)
Boundary: `TemplateComparisonsService` through the App's handle (testkit, as `cr11_comparisons.rs`) for C7; the
templates editor with Vitest (services mocked at `services/templates.ts`, `services/templateRules.ts`,
`services/templateComparisons.ts`, as `cr11_compare.test.tsx`) for C8. Fixture: Sideboards template T (shots A, B, C in
the Original) with set "Wide" (W) that adds shot D; Armchairs template H.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR26·C7(a) | `comparison_set` | card (T, Original, B) with other (T, Original, A); then card (T, W, D) with other (T, Original, B) | both stored; `comparisons(T)` lists them with `other_item_type` "Sideboards", `other_set_name` "Original", the compared shot's title | CP v15, 10G §12 rule 6 amended |
| CR26·C7(b) | `comparison_set` | card (T, W, B) with other (T, Original, B) (the same shot in another set) | stored; listed with `other_set_name` "Original" | CP v15 |
| CR26·C7(c) | `comparison_set` (`cr11_c14d` re-derived) | card (T, Original, B) with other (T, Original, B) | `InvalidValue("compare with another shot")`; `comparisons(T)` unchanged; the second refusal of `cr11_c14d` (an unknown container) unchanged | CP v15 |
| CR26·C8(a) | picker, item types | open Compare on T's card B (Original); `listTemplates()` answers [Armchairs, Sideboards] | the Item type step lists "Sideboards" first, then "Armchairs"; the description reads §6 v15's text | CP v15, 10G §12 rule 6 amended |
| CR26·C8(b) | picker, shots | in (a) choose Sideboards → Original; then Back → "Wide" | Original's shots: A, C (no B); Wide's shots: its shots without left-out ones, B included | CP v15 |
| CR26·C8(c) | picker, choice (`cr11_c18c` re-derived) | in (a) choose Sideboards → Original → A; `listTemplates()` answering only [Sideboards] in a second render | `templateComparisonSet(T.id, null, B, T.id, null, A)` called once; the dialog closes; with only Sideboards the Item type step shows "Sideboards" (no "No other item type" text) | CP v15 |

### Delegated choices
Whether the own type is marked (e.g. "Sideboards (this type)") — default: no mark, it is first · the test file split.

### Unit test commands
`cargo test -p psm-testkit --test suite cr11_comparisons::` (and the new stem if one is made) · `cd apps/desktop && npx
vitest run src/features/settings` · `npm run typecheck` · `cargo clippy --workspace --all-targets -- -D warnings`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`. (No sidecar change: `tools/sidecar/build.sh --stub --test` is not
needed.) A git `index.lock` refusal inside the sandbox is environmental: record it and retry the commit once.

## Guide files (flow §7A)
`docs/guide/04_change_impact.md`: a row "batch actions (`run_many`, `request_many`) ↔ the per-session rules: they call
`run_again` / the writer's `request` and add only the skips BA2–BA3 name; a change to a prerequisite or to the writer's
request rules changes the batch too" · `docs/guide/02_architecture.md` §Research §App-side touchpoints (the two batch
commands) and §Shooting templates (a comparison may name a shot of the same template, CP v15).

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite research::cr26_batch_actions::` · `cargo test -p
psm-testkit --test suite cr11_comparisons::` · `cd apps/desktop && npx vitest run src/features/sessions
src/features/settings` · clippy, fmt, typecheck. The implementer's full-suite stamp stands. Only B1–B4 block. Also
check, by reading: no research or writer rule is re-implemented in TypeScript (the UI shows the engine's counts); a
single session's Run again, Write texts and publish paths are unchanged; nothing in the ⋯ menu publishes. Notes go to
`docs/implementation/backlog_corrections/CR26_batch_and_compare.md`.

## Manual try-out (the narrative is built from this)
On the work Mac (Shopify connected, the model key set).
1. Sessions list: tick several sessions whose research stopped (5–7 Dec, the search's credit) — in-progress sessions can
   be ticked now. The dark bar shows "Review & publish N" counting only the ready ones.
2. Press the white ⋯ on the bar → **Research again (n)**. The toast says how many were queued and how many skipped
   (a session already researching, or without photos, is skipped). Their research pills show "Queued", then run one by
   one.
3. When some have finished: tick them → ⋯ → **Write texts again (n)**; the toast says how many were queued.
4. Settings → Shooting templates → Sideboards: on a card press Compare; Sideboards is listed first. Pick another
   Sideboards set's shot (or another Original shot): it shows beside the card, as comparisons with other types did.

## Review log

### Fix 1 — 2026-12-08 (codex)
Resolved review r1 findings F1 and F2. F1 now keeps every post-clamp page response consistent with the 30-session, two-page result and waits for the third `sessionsPage` request before checking that Page 3 is absent. F2 derives the publishable ids by filtering the selected-id order; C5(a) now selects Lamp before Table and expects `[23, 22]`, which differs from screen order. No divergence or additional assumption.

Checks: the two finding-named test files passed (22 tests); all Sessions feature tests passed (95 tests); `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, and `npm run typecheck` passed. No Rust production or test module changed, so the shared-code full-suite condition does not apply.

### Implement r1 — 2026-12-08 (codex)
Built the two batch engine requests and Tauri/TypeScript commands, selection and menu actions in the sessions list, and comparison with another shot of the same item type. Re-derived `cr11_c14d` and `cr11_c18c`, and updated the agent guide. Unit checkpoints: `74ec5746` (U1), `ecb22e79` (U2), `cefca8d7` (U3).

Assumptions: a missing session is `NoItem` (the same as Unassigned); the research photo check uses `session_photos`, including eligible photos still awaiting previews; repeated ids count at their first place; the item's own type has no visual mark in the picker. These are the smallest readings of BA1–BA3 and CP v15.

Deviations: no production contract deviation. The U2 broad test run and closing `npm test` have one existing `h2_c9f_a_clamped_answer_is_the_current_page` failure: that test's page-2 mock answers 3 pages after its page-3 mock clamped to 2, so the button returns. Page/pagination code was not changed by CR26. The closing Rust suite has one unrelated `psm-illustrate` Vision test failure: macOS subject-lifting fails to load its ANE model; the isolated test repeats it. Build, clippy, fmt and typecheck pass. These failures are carried as named pre-existing/environmental failures, with no change outside this phase's perimeter.

### 2026-12-08 — review r1 (Opus 5.5) — CHANGES_REQUESTED
**Gate.** Tracker IMPLEMENTED; checkpoints `74ec5746` (U1), `ecb22e79` (U2), `cefca8d7` (U3), record `79422eab` in
`git log`; tree clean at `ec3a5536`. **Perimeter.** `git diff --stat 74ec5746^ cefca8d7` = 26 paths, equal to the
handoff's Files changed (U1 12, U2 5, U3 9); `79422eab` adds only the plan and the handoff. `writer/run.rs` unchanged
(the plan allowed it, not needed). **Checks (Review mode, once each).** `research::cr26_batch_actions::` 11 passed;
`cr11_comparisons::` 13 passed; `cargo test -p psm-desktop cr26_c3` 2 passed; clippy, fmt, typecheck green;
`npx vitest run src/features/sessions src/features/settings` **66/67 files, 390/391: `h2_c9f_a` red** (F1).

**Findings (blocking).**
- **F1 (B4, route: production → fix session). The UI suite is red because of this phase.** The handoff calls
  `h2_list_pages_and_pictures.test.tsx` `h2_c9f_a_clamped_answer_is_the_current_page` pre-existing. It is not: on the
  parent `dc767747` (scratch worktree, removed) the file passes 3/3; on `cefca8d7` it fails 3/3. The cause is a race in
  the test, not a paging regression: after the clamped answer (page 3 → page 2 of 2) the page reads page 2 again
  (MC-H2.1, unchanged; calls `[1, 3, 2]` on the parent too), and the test's mock answers that read with `pages: 3`, so
  "Page 3" comes back. Before CR26 the assertion ran before that read landed; CR26 renders a checkbox on each of the 25
  `in_progress` rows, and now the read lands first. On the parent, a 150 ms wait before the assertion makes it fail the
  same way. Authority: flow.md §5 B4, §4 over-engineering test. **Correction:** make the test's mock consistent with a
  shrunken list: once page 3 has been answered as clamped, every later answer reports 2 pages (30 sessions). Then wait
  for the third `sessionsPage` call before asserting that "Page 3" is gone. The row's outcome stays the same. No
  production change. **Files:** `apps/desktop/src/features/sessions/__tests__/h2_list_pages_and_pictures.test.tsx`
  (this test only).
- **F2 (B1, route: production → fix session). Review & publish opens the publishable ids in screen order, not
  selection order.** `SessionsPage.tsx` builds `publishable` from `groups.flatMap(rows).filter(selected ∧
  isPublishable)`, so `setBatchIds(publishable)` follows the list's order. BA6 and BP v15 say "in selection order", and
  before CR26 the confirmation got `[...selected]`. `PublishService::preview` keeps the order of the ids it is given,
  so the confirmation lists the sessions in a different order than ticked. The same sessions are published. C5(a)
  ticks R1, R2, R3 in screen order, so it cannot tell the two orders apart. Authority: master_plan_corrections §5 BA6,
  v15 note BP. **Correction:** derive the ids from the selection,
  `[...selected].filter(id => <row of id> is publishable)` (count = its length). C5(a) may tick in a non-screen order
  (e.g. Lamp, Table, Sofa → `[23, 22]`) so the row can tell the orders apart. **Files:**
  `apps/desktop/src/features/sessions/SessionsPage.tsx`,
  `apps/desktop/src/features/sessions/__tests__/cr26_batch_actions.test.tsx`.

**Verified correct (by reading).**
- BA2 `run_many`, in the contract's order: dedupe at first place; `session_item` NotFound or `None` → `NoItem`
  (store errors propagate); `store::runs` (already excludes `browse`/`look`/`write`/`illustrate`) any `queued`/`running`
  → `ResearchBusy` with nothing touched; `session_photos` empty → `NoPhotos`; `first_failing(..).filter(blocks_creation)`
  → its `code()` (the same computation `run_again` refuses on, so `run_again` cannot `Err` on a prerequisite after it);
  otherwise `run_again` itself. Day limit `"0"` = reached (`today_spend >= cap`), so C1(d) does test the right case.
- BA3 `request_many`: `NoItem`; latest research run = `store::runs(..).pop()` (ordered by id, research triggers only)
  must be `finished`/`stopped_at_cap`, else `ResearchNotFinished`; then the writer's own `writer_request(id,
  WriteTexts)` unchanged, a refusal → its `WriterBlock` code, accepted (Insert or AlreadyQueued + A24 origin) → `queued`.
- BA4: the commands are one engine call each, `research_unavailable` without the engine (C3(a) through the Tauri mock
  runtime); the DTOs match §4.24; bindings and wrappers present.
- BA5–BA7: `isSelectable` = not published, `isPublishable` = ready/failed; header label; bar disabled at 0; ⋯ is a Radix
  `DropdownMenu` with class `photo-menu`, exactly two items with n = the selected count; one call with `[...selected]`;
  toast texts §6 v15 verbatim; error toast; selection kept; nothing opens.
- No research or writer rule in TypeScript (the toast counts are `queued.length`/`skipped.length` of the engine's
  answer). `run_again`, `writer_request`, `request_decision`, the single-session publish (`publishId`) and the row ⋯ are
  unchanged. Nothing in the ⋯ menu publishes (C2(e): no `publish_runs`/`publish_items`).
- CP v15: `comparison_set` refuses only `other == card` (derived `CardRef` equality = template, set, shot; a `Some(0)` set names no set and is refused
  earlier by `resolve`, so `None` ≡ 0 holds) with "compare with
  another shot"; the picker lists the own type first, then the others in `listTemplates()` order, and leaves out the
  card's own shot only in the card's own set (`set === ruleId`, Original = `null` on both sides); description §6 v15.
- Each of the 29 rows has a test at its boundary that fails on a wrong outcome (F2 aside); `cr11_c14d` and `cr11_c18c`
  re-derived under their names. Assumptions (missing id → `NoItem`; `session_photos` incl. pending previews; duplicates
  at first place; no badge) are all within BA1–BA3 / CP v15 and the plan's default. H1–H8 hold. Guide rows updated (§7A).
- The closing `cargo test --workspace` stop on `psm-illustrate` `id1_c2b_vision_cutout` (macOS Vision ANE model) is
  environmental: no CR26 path is in that crate.

**Notes** → `docs/implementation/backlog_corrections/CR26_batch_and_compare.md` (N1–N3).

### 2026-12-08 — re-review r2 (Opus 5.5) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED with the fix note; fix checkpoint `53ca60ca` in `git log`; tree clean at `54278d8a`
(the runner's prompt commit only). **Perimeter.** `git show --stat 53ca60ca` = 5 paths: `SessionsPage.tsx`,
`cr26_batch_actions.test.tsx`, `h2_list_pages_and_pictures.test.tsx` (all three allowed by F1/F2), this plan (tracker +
Review log) and the fix handoff. Nothing outside. **Checks (once each).** `npx vitest run src/features/sessions
src/features/settings` 67/67 files, 391/391; the two finding-named files 22/22 on three consecutive runs (r1 saw
`h2_c9f_a` fail 3/3); `npm run typecheck`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
warnings` green. No Rust file changed, so no cargo test (the implementer's full-suite stamp stands).
- **F1 resolved as corrected.** The mock sets `clamped` on the page-3 answer and answers every later read with 2 pages /
  30 sessions; the test waits for the third `sessionsPage` call (the MC-H2.1 re-read `[1, 3, 2]`) before asserting
  "Page 3" is absent. The row's outcome (`aria-current` on Page 2, no Page 3) is unchanged; no production change.
- **F2 resolved as corrected.** `publishable = [...selected].filter(id => row exists ∧ isPublishable(row))`; the count
  and `setBatchIds` both use it. `selected` is a `Set` (insertion order = tick order); the prune effect and `toggle`
  keep that order. C5(a) ticks Lamp, Sofa, Table and asserts `sessionIds [23, 22]` (screen order is `[22, 23]`), so the
  row now fails on screen order. The batch ⋯ actions still send `[...selected]` (unchanged).
- No divergence declared, none found. No new finding. **Triage:** no blocking item remains (empty table).
- **Carry-forward.** r1 notes N1 (verification → a later research-batch phase), N2 (environment → orchestrator), N3
  (process → orchestrator, implement prompt template) stay open in
  `docs/implementation/backlog_corrections/CR26_batch_and_compare.md`.
