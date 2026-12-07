---
phase: CR1_quick_fixes
title: Three quick corrections from daily use — the session header never moves under the pointer (its state is read for that one session and its buttons keep their places from the first frame); "Review & publish N" goes straight to the photo confirmation for all N; and Settings shows what the AI has cost (today, this month, total; by research, writer and search window; by stage; costliest sessions), with each research run's cost in its panel
difficulty: medium
projection: no
depends_on: []
blocked_on: none
---
# CR1 — Quick fixes (changelog A35 (9), (8), (7))

**Tracker:** APPROVED (2026-11-28, opus) — re-review r2: F1 and F2 resolved as corrected, perimeter = the two allowed files; UI tests, typecheck, clippy, fmt green; 7 r1 notes stay in `backlog_corrections/CR1_quick_fixes.md`.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Changelog **A35** (owner 2026-11-28) corrections (9), (8), (7):
(U1) the session header's right group does not move when the session's state arrives: the state comes from one
session's row, and every button that depends on it has a fixed place from the first frame (contract HD).
(U2) "Review & publish N" opens the publish confirmation for all N at once; the walk through the forms goes (BP).
(U3) every AI call's cost is kept for good in a small ledger, Settings → AI spending reports it, and the research panel
shows its run's cost (SP).
**Not here:** the search window (CR2); the form's photos, mentions and evidence (CR3); any change to what a publish
writes (MC-10's one transaction is unchanged); the day cap and run cap rules (MC-A8 unchanged; only reported).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 3 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `CR1·C<n>(<row>)`; tests named after their row (`cr1_c4a_<slug>`). Open details:
A35 first, then `master_plan_corrections.md` §5 and §6, then the smallest option; recorded under **Assumptions** in the
handoff. Reviewer notes: `docs/implementation/backlog_corrections/CR1_quick_fixes.md` (new folder). Implementer: the
runner default (Codex).

**Continuation (orchestrator, 2026-11-28, after implement r1 BLOCKED — read before anything else).** Units 1 and 2 are
built and checkpointed (`f0d3395e`, `b6230099`) and Unit 3 is built except C9 (`d68047a1`); do **not** redo them. Finish
only: (1) **C9(a–d)** the run's cost (`RunView.cost_micro_usd`; also edit `crates/research/src/writer/api.rs`, the other
`RunView` initialiser, as master plan §3 Perimeter rule allows). (2) **HD1 session-only reads**: `row` must read the
remote picture inputs and the cleared flag for that one session, not through `RemoteService::row_pictures()` /
`retention::cleared_sessions()` over all sessions; add one-session variants (Files: also
`crates/core/src/services/remote.rs`, `crates/core/src/services/retention.rs`, and the store port/SQLite methods they
need); C1's rows must still hold (row == list's row for that id). (3) The two out-of-list tests broken by declared
additions: `crates/testkit/tests/suite/p01_storage_identity.rs` (add `research_call_costs` to its exact table set) and
`apps/desktop/src/features/workspace/__tests__/p09_export_action.test.tsx` (add `sessionRow` to its sessions mock);
assertions otherwise unchanged. (4) The closing gate in full, once (workspace suite, whole-workspace clippy and fmt,
`cd apps/desktop && npm test`, typecheck, build). One `CHECKPOINT (not approved):` commit per item or one for all;
then the handoff with the whole milestone's rows (r1's evidence for U1–U3 stands; re-run only what you touch).
**Cut session (16:06–16:08):** a continuation session started on these four items and was cut by Codex's usage limit
after two minutes, leaving **uncommitted edits** in the tree (ResearchPanel, p09 test, store port, remote, retention,
sessions, SQLite store, research api/runs, writer/api). Read `git diff` first: keep what serves items (1)–(3), finish it.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The header that does not move: one session's row (HD1), fixed slots (HD2) | 3 | 12 | yes (Rust, TypeScript, CSS, guide) |
| U2 | Publish a selection straight to the confirmation (BP1, BP2) | 2 | 6 | yes (Rust DTO, TypeScript, guide) |
| U3 | AI spending: the cost ledger, the report, Settings → AI spending, the run's cost (SP1–SP6) | 4 | 19 | yes (Rust, TypeScript, guide) |
| **Total** | | **9** | **37** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_corrections.md` §3, §4.1, **§5 HD, BP, SP**, §6, §8, §9 ·
changelog A35 (7), (8), (9) · book `07` §Publish and `07A` MC-10 (the A35 amendment lines), `04` S-H, `08B` MC-A8,
MC-A9, MC-A11 · guide `docs/guide/02_architecture.md` §Publish, §Research (Storage), `04_change_impact.md` (publish row,
research rows).

## What planning found (the causes; each unit fixes its own)
- **(9) The header moves.** `features/shell/Header.tsx` `useSessionIdentity` (lines 45–81) sets the identity to null on
  every session change and fills it only after `listSessions({filter:'all'})` returns the **whole** list
  (`sessions_list` → `SessionsService::list`, `crates/core/src/services/sessions.rs:457–600`, which runs
  `session_list_records`: about eight queries per session on the one `Mutex<Connection>`,
  `crates/infra/src/sqlite/store.rs:2510–2545`). Details (line 227) is followed in the same right-anchored group
  (`.app-header` `justify-content: space-between`, `.header-actions` flex, `styles/globals.css:185,187`) by the
  arrange button (rendered only once `identity` exists, lines 228–246), the Export/Publish button (rendered only once
  `integrationKind` answered, lines 247–253) and `PublishProgress` (only once `usePublish`'s own full-list read answered,
  line 252). Each of the three appearing pushes Details left. The arrange text then swaps again when the research
  overview and the review queue arrive (`reviewQueue.ts:42–44`, `ResearchPill.tsx:132–160` clears it on open). There is
  no one-session row read today: `sessions_page`'s `only_ids` filters the whole list after computing it
  (`sessions.rs:609–622`).
- **(8) The batch walks the forms.** `BatchBar` → `SessionsPage.tsx:302–306` → `features/publish/BatchQueue.tsx` (one
  `FormDialog` per session, "Confirm & next", "Publish N confirmed") → `PublishPopover modal`. The confirmed list is
  React state only; every safeguard is in `PublishPopover`/`PublishService::confirm`
  (`crates/core/src/services/publish.rs:782–940`), which already take a list. The popover's item blocks carry no name
  (`PublishPreviewItem`, `crates/core/src/domain/publish.rs:146–163`), so N blocks cannot be told apart.
- **(7) Costs are recorded but not kept or shown.** Every AI call, including the writer (`write` runs), Ask AI and visual
  search (`browse` runs, `crates/research/src/browse.rs` header), goes through the gateway, which writes the call's
  `cost_micro_usd` in `research_calls` and adds it to `research_runs.cost_micro_usd` (`store::add_run_cost`, three sites
  in `gateway.rs`). **Nothing is unrecorded.** But retention deletes call records after `record_days` (default 30, min 2;
  `retention.rs`), so "this month", "total" and "by stage" cannot be summed from `research_calls`; the run's cost
  survives without its stage or date split. The UI shows only the writer's cost (`WriterPanel.tsx:79`).

## Shared for all units
- **UI boundary:** the component rendered with `@/services/*` mocked (`vi.mock`), as the existing tests in each folder
  do (`features/shell/__tests__/r11_arranged_button.test.tsx` is the header's precedent). A read "pending" is a mocked
  promise that never resolves until the test resolves it.
- **Rust boundary:** a service call on a `TestApp` (testkit) or the research `Harness`
  (`crates/research/tests/engine/harness.rs`), asserting returned values and stored rows.
- **Core mechanisms** (the only unit tests, flow §4): `psm_research::spending::report` (U3), inline in `spending.rs`,
  one case per rule line of SP4–SP5.

## Unit 1 — The header that does not move (A35 (9); HD1, HD2)

**Unit id:** `CR1·U1` · **Rows:** CR1·C1–C3 · **Changes app files:** yes

### Goal
HD1: `Store::session_list_record(id)`, `SessionsService::row(id)`, command `session_row`, TS `sessionRow`; the header and
`usePublish`'s label read it. HD2: the action group's fixed sequence of children from the first frame, the two
fixed-width slots, `PublishProgress` first.

### Read first
`features/shell/Header.tsx`, `features/shell/PageHeader.tsx`, `features/publish/usePublish.ts`,
`features/sessions/reviewQueue.ts`, `styles/globals.css` (`.app-header`, `.header-actions`), `crates/core/src/services/sessions.rs`
(`list`, `page`), `crates/infra/src/sqlite/store.rs` (`session_list_records`), `apps/desktop/src-tauri/src/commands/sessions.rs`
(`sessions_list`, `session_get`), tests `features/shell/__tests__/{r11_arranged_button.test.tsx, a11_header_review.test.tsx}`,
`crates/testkit/tests/suite/{p03_session_state_list.rs, a10_arrival_and_published_changes.rs, h2_row_pictures.rs}` (how
rows with labels, published changes and remote pictures are built).

### Files
Edited: `crates/core/src/ports/store.rs`, `crates/infra/src/sqlite/store.rs`, `crates/core/src/services/sessions.rs`,
`apps/desktop/src-tauri/src/commands/sessions.rs` (+ `lib.rs` registration), `apps/desktop/src/services/bindings.ts`
(regenerated), `apps/desktop/src/services/sessions.ts`, `features/shell/Header.tsx`, `features/publish/usePublish.ts`,
`styles/globals.css`, `features/shell/__tests__/{r11_arranged_button.test.tsx, a11_header_review.test.tsx}` (their
`listSessions` mock becomes a `sessionRow` mock; assertions unchanged). New: `crates/testkit/tests/suite/cr1_session_row.rs`
(+ `mod` line), `features/shell/__tests__/cr1_header_steady.test.tsx`. Guide: see §Guide files.

### Core mechanisms
None (HD1 is proven at the service; HD2 at the rendered header).

### Ordered tasks
1. One private per-record function in `store.rs` used by `session_list_records` and the new `session_list_record`.
2. One private per-row function in `SessionsService` used by `list` and `row`; `row` reads the remote inputs and the
   cleared flag for that session only.
3. Command, bindings, TS wrapper; `useSessionIdentity` and `usePublish`'s label on `sessionRow` (re-read on
   `sessions_changed` and publish progress, as today).
4. Slots and CSS (HD2); `PublishProgress` first.
5. Tests for the rows; the two existing header tests' mocks; guide.

### Criteria (3 criteria, 12 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR1·C1(a) | `SessionsService::row` | an arranged session with a Main photo (p03's way of building one) | `row(id)` == the `SessionRow` of `list(ListFilter::All, None)` for `id` (struct equality, every field) | HD1 |
| CR1·C1(b) | same | a published session changed after publishing (a10's late photo) | `row(id)` == the list's row; its `changes` is `Some` and equal | HD1 |
| CR1·C1(c) | same | a shop-only remote item (h2_row_pictures' remote row) | `row(id)` == the list's row (label `Archived`, status `Published`, the remote cover) | HD1, MC-H3.7A |
| CR1·C1(d) | same | `row(1)`; `row(999_999)` | both `Ok(None)` | HD1 |
| CR1·C2(a) | `Header` (session 5) | first render with `sessionRow`, `researchOverview` and `integrationKind` pending; then all resolve (arranged, research `done`, `reviewQueue.left` 2, integration `"shopify"`) | the `data-header-slot` values of `.header-actions`'s children are equal before and after (`…, "details", "arrange", "output", "menu"`) and after Details there are exactly 3 children both times; after: the arrange slot holds "Next to review (2 left)", the output slot "Publish" | HD2, A35 (9) |
| CR1·C2(b) | same | an archived row (label `archived`) | after the reads: the arrange slot exists and contains no button; the slot sequence equals the first render's | HD2 |
| CR1·C2(c) | same | `integrationKind` resolves `null` | the output slot (present and empty at first render) then holds "Export" | HD2 |
| CR1·C2(d) | same | the row's label `{kind: "publishing", value: 42}` | `PublishProgress` is the first child of `.header-actions`; the children after Details are still exactly 3 | HD2 |
| CR1·C2(e) | `styles/globals.css` | the stylesheet text | rules for `.header-slot-arrange` and `.header-slot-output` each declare a `width:` (not only `min-width`) and `flex: none` | HD2 |
| CR1·C2(f) | `Header` | first render, `sessionRow` pending; a click on the arrange slot | no button inside the slot; `arrangeNext` not called | HD2, A35 (9) (the mistaken click) |
| CR1·C3(a) | `Header` | `listSessions` never resolves; `sessionRow(5)` resolves `{arranged: false, …}` | "Arranged — next" shows; `sessionRow` was called with 5 | HD1 ("read for that one session") |
| CR1·C3(b) | `Header` | then `sessionRow` resolves `{arranged: true}` and `sessions_changed` fires | `sessionRow` called again; "Arranged ✓ — next" shows | HD1 |

### Delegated choices
The slots' widths (fit "Next to review (99 left)" and "Publish"/"Export" in the design's button size) · whether the
loading arrange slot shows nothing or a skeleton of the slot's size (never a button) · how `usePublish` combines its
list read (bell count) with the row read (label).

### Notes
- `sessions_page` and the Sessions page are unchanged; `useReviewQueue` keeps its full-list read (the queue needs the
  order of every session); it only changes text inside the fixed arrange slot.
- The left (identity) group may still fill in late; A35 (9) is about the right group.

### Unit test commands
`cargo test -p psm-testkit --test suite cr1_session_row::` · `cd apps/desktop && npm run build` (once, for the desktop
crate) · `cargo test -p psm-desktop export_bindings` · `cd apps/desktop && npx vitest run src/features/shell src/features/publish` ·
`npm run typecheck`

## Unit 2 — Publish a selection straight to the confirmation (A35 (8); BP1, BP2)

**Unit id:** `CR1·U2` · **Rows:** CR1·C4–C5 · **Changes app files:** yes

### Goal
BP1: `SessionsPage`'s "Review & publish N" opens `PublishPopover modal` with the selected ids; Confirm clears the
selection and reloads; Cancel keeps it. BP2: `PublishPreviewItem.name`, `sku`, and the per-item heading. `BatchQueue`
and FormDialog's queue props go.

### Read first
`features/sessions/{BatchBar.tsx, SessionsPage.tsx}`, `features/publish/{PublishPopover.tsx, BatchQueue.tsx}`,
`features/form/FormDialog.tsx` (`queueStrip`, `queueConfirm`, `publishSlot`), `crates/core/src/services/publish.rs`
(`preview`, around line 700–770), `crates/core/src/domain/publish.rs` (`PublishPreviewItem`), tests
`features/publish/__tests__/p15_publish_ui.test.tsx`, `features/form/__tests__/p67_form_values_ui.test.tsx`,
`features/sessions/__tests__/` (how `SessionsPage` is rendered with `sessionsPage` mocked).

### Files
Edited: `crates/core/src/domain/publish.rs`, `crates/core/src/services/publish.rs`, the publish command DTO in
`apps/desktop/src-tauri/src/commands/` that carries `PublishPreviewItem` (+ bindings), `features/sessions/SessionsPage.tsx`,
`features/publish/PublishPopover.tsx` (heading), `features/form/FormDialog.tsx` (queue props removed). Removed:
`features/publish/BatchQueue.tsx`. Tests changed because A35 (8) changed the behaviour they encoded: in
`p15_publish_ui.test.tsx` the two queue tests `C5(a) publishes only the first two confirmed sessions…` and `C5(b) marks a
confirmed queue item…` (and their `queueFixtures` helper) are removed; in `p67_form_values_ui.test.tsx` the test that
renders `BatchQueue` (line ~172) is removed (list each in the handoff with the rule it encoded). New:
`crates/testkit/tests/suite/cr1_batch_preview.rs` (+ `mod` line), `features/sessions/__tests__/cr1_batch_publish.test.tsx`.

### Core mechanisms
None.

### Ordered tasks
1. `name`, `sku` on the preview item; DTO and bindings.
2. SessionsPage wiring; heading in the popover; remove `BatchQueue` and the queue props.
3. Tests for the rows; the listed removals; guide.

### Criteria (2 criteria, 6 rows)
Boundary C4: `SessionsPage` with `sessionsPage` resolving one group of three selectable rows (ids 4, 5, 6), `publishPreview`
and `publishConfirm` mocked; rows selected by their check boxes in the order 4, 5, 6.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR1·C4(a) | SessionsPage | press "Review & publish 3" | a dialog named "Review publish" is open; `publishPreview` called once with `[4, 5, 6]`; `getForm` and `getSessionView` not called; no element named "Confirm & next" | BP1, A35 (8) |
| CR1·C4(b) | the dialog | the preview's three items (names "Chair", "Table", "Lamp"; SKUs `S4`, `S5`, `S6`; item 5 with `n_withheld: 2`, item 6 `researching: true`) | three blocks in order with headings "Chair · S4", "Table · S5", "Lamp · S6"; block 5 shows `withheldLine(2)`; block 6 shows "Research is still running for this item. Its suggestions are not in this publish unless you wait." | BP1, BP2, MC-A10 |
| CR1·C4(c) | the dialog | press the confirm button ("Publish <count> images") | `publishConfirm` called exactly once with `([4, 5, 6], <summary>, shownOf(preview))`; then no "Review publish" dialog, no "Selected sessions" toolbar, `sessionsPage` called again | BP1, MC-10 |
| CR1·C4(d) | the dialog | press "Cancel" | `publishConfirm` not called; the dialog is gone; the toolbar still reads "3 selected" | BP1 |
| CR1·C5(a) | `PublishService::preview` | two sessions asked in the order (b, a): a with item type "Chair", b with no item type and title "Oak table" | items in the order (b, a); b: `name` "Oak table", `sku` b's SKU; a: `name` "Chair", `sku` a's SKU | BP2 |
| CR1·C5(b) | same | one session (the single-session path) | its item carries `name` and `sku` the same way; every other field equal to what `preview` returned before for the same fixture (the existing `p13`/`p15` expectations hold) | BP2, BP1 (single publish unchanged) |

### Delegated choices
The heading's style (the popover's existing text styles) · the dialog's width for N items (the existing `modal`
dialog, scrolling).

### Notes
- The header's and the row's single-session Publish are untouched (`PublishPopover sessionIds={[id]}`).

### Unit test commands
`cargo test -p psm-testkit --test suite -- cr1_batch_preview:: p13_publish_runs::` · `cargo test -p psm-desktop
export_bindings` · `cd apps/desktop && npx vitest run src/features/sessions src/features/publish src/features/form` ·
`npm run typecheck`

## Unit 3 — AI spending (A35 (7); SP1–SP6)

**Unit id:** `CR1·U3` · **Rows:** CR1·C6–C9 · **Changes app files:** yes

### Goal
SP1–SP2: the ledger table, its backfill and its write beside every cost write. SP3–SP5: `spending::report` and
`ResearchApi::spending`, the command. SP6: Settings → AI spending; `RunView.cost_micro_usd` and the panel's cost line.

### Read first
`crates/research/src/{store.rs (TABLES, add_run_cost, call_costs), schema.rs, gateway.rs (the three add_run_cost
sites), retention.rs, runs.rs (today_spend), rules/cost.rs (day_spend), api.rs (RunView, ResearchApi), api_impl.rs,
domain.rs (RunTrigger, Stage)}`, `crates/research/tests/engine/{harness.rs, gateway.rs}` (how calls with usage and
fallbacks are scripted), `apps/desktop/src-tauri/src/commands/research.rs`, `apps/desktop/src/services/research.ts`,
`features/settings/{SettingsNav.tsx, SettingsPage.tsx, WriterSection.tsx}`, `features/form/{ResearchPanel.tsx,
WriterPanel.tsx}`.

### Files
Edited: `crates/research/src/{store.rs, schema.rs, gateway.rs, api.rs, api_impl.rs, lib.rs}`,
`apps/desktop/src-tauri/src/commands/research.rs` (+ registration, bindings), `apps/desktop/src/services/research.ts`,
`features/settings/{SettingsNav.tsx, SettingsPage.tsx}`, `features/form/{ResearchPanel.tsx, WriterPanel.tsx}`. New:
`crates/research/src/spending.rs`, `apps/desktop/src/lib/money.ts`, `features/settings/SpendingSection.tsx`,
`crates/research/tests/engine/cr1_spending.rs` (+ `mod` line in `engine/main.rs`),
`features/settings/__tests__/cr1_spending.test.tsx`, `features/form/__tests__/cr1_run_cost.test.tsx`.

### Core mechanisms
`spending::report` (pure; inline tests `cr1_c7…` cover SP4–SP5 line by line; the engine rows below prove the stored
side and the API).

### Ordered tasks
1. Ledger table, backfill, `record_call_cost` beside each `add_run_cost`.
2. `spending.rs` (`report` + the reads it needs), `ResearchApi::spending`, `RunView.cost_micro_usd`.
3. Command, bindings, TS wrapper; `lib/money.ts`; `SpendingSection`, nav entry, panel cost line.
4. Tests for the rows; guide.

### Criteria (4 criteria, 19 rows)
Boundary C6–C7: the research `Harness` (fake model with usage, manual clock); report asserted through
`ResearchApi::spending` unless a row names `report`. "Local" = `chrono::Local` on the test machine: fixtures place calls
relative to local midnight computed with it.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR1·C6(a) | ledger | an `arranged` run with an Observe call costing 1 200 and a Decide call costing 800 (usage priced by the run's table) | `research_call_costs` has exactly 2 rows, each equal to its call's `(id, run_id, stage, started_at, cost_micro_usd)`; the run's cost is 2 000 | SP1, SP2, MA15 |
| CR1·C6(b) | ledger | a call that times out after send (no usage) | its ledger row's cost = the call's fallback cost | SP2, MC-A8 |
| CR1·C6(c) | ledger | after (a), the clock moves past `record_days` and retention runs | `research_calls` has no row of that run; the ledger still has both; `spending().total.total_micro_usd` is still 2 000 | SP1, MC-A11 |
| CR1·C6(d) | `schema::ensure` | three `research_calls` rows and no ledger table (dropped before); `ensure` run twice | the ledger has exactly 3 rows equal to the calls | SP1 |
| CR1·C7(a) | `spending` | calls: `arranged` today 1 000, `write` today 300, `browse` today 200, `look` earlier this month 400, `arranged` last month 5 000 | `today.total` 1 500, `month.total` 1 900, `total.total` 6 900; `today.total` equals `day_spend` over `research_calls` | SP4, MC-A8 |
| CR1·C7(b) | same | same | `by_source` today `[Research 1 000, Writer 300, Search window 200]`; month `[1 400, 300, 200]` (`look` is Research); total `[6 400, 300, 200]` | SP3, SP5 |
| CR1·C7(c) | same | same, the stages: `arranged` today = observe 600 + decide 400; `write` = write; `browse` = read; `look` = condition | `today.by_stage` = `[observe 600, read 200, decide 400, write 300]` in that order (zero stages absent) | SP5 |
| CR1·C7(d) | same | a run with cost 7 000, no calls (retention deleted them before this version), `started_at` earlier this month, trigger `manual` | `month.earlier` 7 000 and `total.earlier` 7 000; `month.total` and Research rise by 7 000; no stage rises; `today` unchanged | SP4 |
| CR1·C7(e) | `report` | calls at 23:59:59.999 yesterday (local) and 00:00:00.000 today (local), 10 each | `today.total` 10 | SP4, MC-4 |
| CR1·C7(f) | `report` | session totals 9, 50, 50, 0, 30, 20, 10 (ids 1–7) | `sessions` ids `[2, 3, 5, 6, 7]` with those totals (ties by id, zero left out, five kept) | SP5 |
| CR1·C8(a) | Settings | research present; open "AI spending" | the nav lists "AI spending" after "Writer" (absent without research); `researchSpending` called once; Today / This month / Total show `money()` of the three totals | SP6, A35 (7) |
| CR1·C8(b) | Settings | a report with Research 1 200 000, Writer 5 000, Search window 0 for Today | rows "Research $1.20", "Writer < $0.01", "Search window $0.00" | SP5, SP6 |
| CR1·C8(c) | Settings | `by_stage` observe 600 000, decide 400 000; `earlier` 0, then 7 000 | rows "Look at photos $0.60", "Decide $0.40"; "Earlier runs (not split by stage)" absent, then "< $0.01" | SP5, SP6 |
| CR1·C8(d) | Settings | `sessions` `[{id 12, name "Chair", sku "C1-281126", 2 500 000}]`; click it | the "Costliest sessions" row reads "Chair · C1-281126 $2.50"; `window.location.hash` = `#/session/12` | SP5 |
| CR1·C8(e) | Settings | an all-zero report | "No AI costs yet" | SP6 |
| CR1·C9(a) | `ResearchApi::status` | a finished run whose cost is 120 000 | `status.run.cost_micro_usd` = 120 000 | SP6 |
| CR1·C9(b) | ResearchPanel | `status.run.cost_micro_usd` 120 000 | the element `[data-run-cost]` reads "Cost $0.12" | SP6, A35 (7) |
| CR1·C9(c) | ResearchPanel | 5 000 | "Cost < $0.01" | SP6 |
| CR1·C9(d) | ResearchPanel | `status.run` null | no `[data-run-cost]` | SP6 |

### Delegated choices
Where the section sits in Settings' layout (a section like Writer's, the existing table/row styles) · whether
`report` takes the reads already grouped or raw rows (it stays pure) · the session name for a session whose item has
no type and no title (its SKU).

### Notes
- The day cap check (`runs.rs::today_spend`) keeps reading `research_calls` (MC-A8 unchanged); C7(a) proves both agree.
- Spending is read on opening the section; no live refresh is required.

### Unit test commands
`cargo test -p psm-research --lib spending::` · `cargo test -p psm-research --test engine cr1_spending::` ·
`cargo test -p psm-research --test engine gateway::` · `cargo test -p psm-desktop export_bindings` ·
`cd apps/desktop && npx vitest run src/features/settings src/features/form` · `npm run typecheck`

## Guide files (flow §7A)
U1: `docs/guide/02_architecture.md` (§Persistence or the sessions flow: `session_row`, the header reads one row),
`04_change_impact.md` (a row: "the session header's right group" → keep the slots and the one-row read; tests
`cr1_header_steady.test.tsx`, `cr1_session_row::`). U2: `01_product.md` (publishing a selection goes straight to the
confirmation), `02_architecture.md` §Publish (no batch queue), `04_change_impact.md` publish row (the batch path).
U3: `01_product.md` §Research assistant (AI spending in Settings; the run's cost), `02_architecture.md` §Research →
Storage (`research_call_costs`, kept by retention), `04_change_impact.md` research rows (every cost write also writes
the ledger), `01_product.md` §Book pending updates (the ledger, 08B MC-A8/MC-A11).

## Closing gate (once, after the last unit)
`cd apps/desktop && npm run build` (first) · `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D
warnings` · `cargo fmt --all -- --check` · `tools/sidecar/build.sh --stub --test` · `cd apps/desktop && npm run
typecheck` · `npm test`. One command at a time.

## Review mode
The reviewer reads the units in order and runs, once: `cargo test -p psm-testkit --test suite -- cr1_session_row::
cr1_batch_preview::` · `cargo test -p psm-research --test engine cr1_spending::` · `cargo test -p psm-research --lib
spending::` · `cd apps/desktop && npx vitest run src/features/shell src/features/sessions src/features/publish
src/features/settings src/features/form` · `npm run typecheck`. Only B1–B4 block. Also check, by reading: `row` and
`list` share one per-row function and one per-record store function (HD1 cannot drift); nothing in the header waits on
`sessions_list`; the slots and `PublishProgress`'s place are as HD2; `BatchQueue` and the queue props are gone and the
single-session publish path is unchanged; every place that sets a call's cost also writes its ledger row (SP2);
retention does not touch `research_call_costs`; the removed tests are exactly those listed. Notes go to
`docs/implementation/backlog_corrections/CR1_quick_fixes.md`.

## Manual try-out (the narrative is built from this)
On this Mac, the app built from this branch, with the real data:
1. Open a session from the sessions list and, at once, move the pointer onto **Details** and click: the form opens.
   Watch the header while it opens: nothing on its right side moves; "Arranged — next" (or "Next to review") fills a
   place that was already there.
2. Open an archived session: the header's buttons stand where they stand for any session.
3. In the sessions list, tick three sessions and press **Review & publish 3**: the confirmation opens at once with the
   three products named, their photos, details counts and any withheld suggestions or conflicts. Press **Cancel**: the
   three stay ticked. Open it again and confirm when ready.
4. Open **Settings → AI spending**: today, this month and total, split by research, writer and search window and by
   stage, and the costliest sessions; click one to open it.
5. Open a researched session's form, research panel: "Cost $…" under the run.

## Review log

- 2026-11-28, codex, implement r1: U1 built the one-row session read and fixed header slots; U2 replaced the batch queue with the publish confirmation; U3 built the retained call-cost ledger, spending report/API, and Settings display. Assumptions: the smallest existing Settings section layout; SKU as fallback session name; spending refreshes on section open. Deviations: U3 cannot satisfy C9(a–d) within the declared file perimeter because adding `RunView.cost_micro_usd` requires updating its constructor in `crates/research/src/writer/api.rs`; `cargo check -p psm-research` reported E0063 at line 334. The full Rust suite has one exact-schema expectation in `crates/testkit/tests/suite/p01_storage_identity.rs` that omits `research_call_costs`; the desktop suite has two `p09_export_action.test.tsx` failures because its sessions mock omits `sessionRow`. Both test files are outside the declared perimeter. U1's `row` uses the shared row builder but still obtains remote pictures and cleared sessions from whole-list reads, so the plan's session-only read requirement remains open. The milestone is blocked and the tracker remains planned. Closing checks: desktop build, sidecar, typecheck pass; affected-crate clippy passes after fixing three borrows; workspace suite, whole-workspace clippy, initial format check, and desktop full test run were red as recorded in the handoff.
- 2026-11-28, codex, implement r1 continuation: finished C9 with `RunView.cost_micro_usd` through both research and writer status DTOs and the Research panel, plus boundary tests; HD1 now reads remote cover and cleared state by session id using a session-keyed SQLite query. Updated the exact-schema and sessions mock tests identified above; other typed UI fixtures gained the required zero-cost field without changed assertions. Assumptions carried from the first run: existing Settings layout, SKU fallback name, spending refresh on section open. Deviations: compiler-required writer API/DTO and existing typed test fixtures outside the initial U3 file list, allowed by corrections master plan §3. Closing gate: desktop build, workspace suite, workspace clippy (after a type alias fix), format check, stub sidecar tests, typecheck, and desktop tests (1,255) pass. A post-gate refinement made the one-session SQL predicate indexable; its four row tests, infra clippy and fmt check pass.
- 2026-11-28, opus, review r1: **CHANGES_REQUESTED.** Gate passed (checkpoints `f0d3395e`, `b6230099`, `d68047a1`, `6e991530`). Perimeter: all declared paths present; the extras are perimeter-rule fixture/mock/borrow edits with unchanged assertions (U1–U3 extras not listed in the handoff: note). Review-mode checks green (6 + 9 + 2 Rust, 396 UI, typecheck); implementer's full stamp stands. Verified correct: HD1 `row`/`list` share `row_from_record` and the store's `session_list_record(conn, …)`, `row` reads `remote_cover(id)` / `session_cleared(id)` only; HD2 four fixed slots from the first frame, `PublishProgress` first, `width` + `flex: none`; nothing in the header waits on `sessions_list`; BP1/BP2 popover path, Cancel keeps the selection, `BatchQueue` and the queue props gone, single publish unchanged, removed tests exactly those listed; SP2 every `end_call` site writes the ledger in the same transaction; retention never touches `research_call_costs`; SP3–SP5 report rules; H1–H8 hold; assumptions consistent with the book. Findings: **F1 (B1, production)** `SpendingSection.tsx` stage names `Find`/`Read`/`Write` ≠ §6 "Visual search"/"Read pages"/"Write texts". **F2 (B2, production/test)** `cr1_c2e` regex lets `min-width:` satisfy `width:` (checked by running the regex in node), so the row's "not only min-width" cannot fail. Fix scope: those two files; `npx vitest run src/features/settings src/features/shell`, typecheck. Notes (7) in `docs/implementation/backlog_corrections/CR1_quick_fixes.md`, incl. a plan gap: a deleted session's spending leaves every total (SP4 "total always" vs "today = day cap").
- 2026-11-28, codex, fix r2: F1 now uses the exact §6 labels; F2 parses declarations in each named slot rule and requires a `width` property plus `flex: none`, so `min-width` alone cannot satisfy C2(e). Targeted Settings/shell UI tests (35 files, 192 tests), workspace clippy, workspace fmt check and desktop typecheck pass. No Rust production code changed, so the workspace suite was not rerun. Tracker → IMPLEMENTED (fix 1).
- 2026-11-28, opus, re-review r2: **APPROVED.** Gate: tracker IMPLEMENTED with fix note; fix checkpoint `599d216a` (committed by the orchestrator) exists. Perimeter: `git show --stat 599d216a` = `SpendingSection.tsx` + `cr1_header_steady.test.tsx` only, exactly the files F1/F2 allowed; `ced03243..HEAD` otherwise holds only pipeline docs (prompts, fix handoff, tracker, state). F1 resolved: `stageNames` is now the eight §6 texts exactly (find "Visual search", read "Read pages", write "Write texts"; the other five unchanged). F2 resolved: C2(e) takes the first `.header-slot-<n> {…}` body, splits it into declarations and requires property `width` (truthy value) and `flex` = `none`; a rule with only `min-width` yields no `width` key and fails; the `> *` rule on line 190 cannot be the match (needs `{` straight after the class). Checks on clean tree `2653a05c`: `npx vitest run src/features/settings src/features/shell` 35 files / 192 passed; `npm run typecheck` exit 0; `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0 (pre-run line: fix stamp lacked tree identity and prompt directs these once). No Rust file changed, so no cargo test. Triage: no blocking item left. No new notes; r1's seven notes stay in `docs/implementation/backlog_corrections/CR1_quick_fixes.md`. No probes, no production edits.
