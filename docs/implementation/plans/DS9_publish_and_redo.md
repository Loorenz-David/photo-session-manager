---
phase: DS9_publish_and_redo
title: A publish sends exported views only, brought up to date first; Redo published drawings puts published products on the sheet
difficulty: high
projection: done (r0 2026-12-25 AMENDMENTS_REQUIRED, no owner cards; L1–L22 folded in Amendments v2 by the orchestrator; no new round)
depends_on: [DS7_product_plan]
---
# DS9 — Publish and Redo (book `08D` MC-DI11 "Redo published drawings", MC-DI13 "What is sent", "Before freezing"; §32 points 11, 12)

**Tracker:** APPROVED | 2026-12-25 | opus | review r1 APPROVED_WITH_NOTES: perimeter = the 39 committed paths (`387a94ad`); research 361 + 836 + 1, core, infra, integrations and desktop green, suite `sheet:: illustrator:: cr32_query_plans:: publish` 544/544; clippy, fmt, typecheck ok; five notes in `backlog.md`; handoff `handoff_DS9_publish_and_redo_review_r1.md`.

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of `plans/DS7_product_plan.md` reads APPROVED.)

## Goal
A publish never sends a drawing with an old number, never sends a detail view, and never takes an old drawing out of the
shop by accident. One action redoes the drawings of all published products and says which need attention.
**Not here:** the button and its list on screen (DS10); sending the redone drawings by itself (the owner publishes).

## Read first
`master_plan_sheet.md` §4.1, §4.3, §4.5, §7 (UNPROBED) · book `08D` MC-DI11, MC-DI12 "Exception", MC-DI13, §18, §25, §32 points
11–12 · book `07A` (freezing), `07B` · `crates/core/src/services/publish.rs` (`PublishDrawings`, `effective_illustrations`,
`drawing_partition`, `upload_drawings`), `crates/core/src/mechanisms/illustrations.rs`, `crates/integrations/src/lib.rs`
(`IllustratorPublishDrawings`), `crates/research/src/illustrator/{sheet_plan.rs, trigger.rs, actions.rs}`,
`apps/desktop/src-tauri/src/commands/illustrations.rs`, `crates/testkit/tests/suite/illustrator/{id4_publish.rs,
cr42_publish_approves.rs, uco_publish.rs}`.

## Files expected to change
`crates/research/src/illustrator/redo.rs` (new), `crates/research/src/illustrator/{mod.rs, api.rs, trigger.rs, sheet_plan.rs,
actions.rs}`, `crates/research/src/store.rs`, `crates/core/src/services/publish.rs`, `crates/core/src/mechanisms/illustrations.rs`,
`crates/core/src/events.rs`, `crates/infra/src/sqlite/store.rs`, `crates/integrations/src/lib.rs`,
`apps/desktop/src-tauri/src/commands/illustrations.rs`, `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/services/{bindings.ts, illustrations.ts, events.ts}`, `apps/desktop/src/lib/query/{keys.ts, reads.ts,
readGuard.ts, bridge.ts}`, `crates/research/tests/engine/main.rs`, `crates/research/tests/engine/ds9_redo.rs` (new),
`crates/testkit/tests/suite/sheet/{mod.rs, ds9_publish.rs}` (`ds9_publish.rs` new),
`docs/guide/{02_architecture.md, 04_change_impact.md}`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms/illustrations.rs`: `sendable`, `not_ready`.

## Tasks (in order)
1. `PublishDrawings::bring_up_to_date`, called before the freeze and outside any store transaction. It recomposes what differs,
   except on a published session still on the old layout.
2. `sendable` and `not_ready`: exported views only, in guide order; a drawing whose key differs, or whose view waits, is not
   sent and counts as not ready.
3. `RedoPublished`: one background pass over the published sessions with a drawing whose key differs; one session at a time
   through `recompose_session`; a session with a view that is not set up or is waiting is skipped whole and listed.
4. Commands, event, bindings, read guard. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| DS9·C1 | publish run with the fake shop | height changed, publish pressed at once, before any scan | the frozen and sent file shows the new height; zero model calls | MC-DI13, M-DI15 |
| DS9·C2 | same | guide order front, side, top, plus a detail view not yet ready | three files in guide order; the detail view neither sent nor counted | MC-DI13, §32 11, M-DI15 |
| DS9·C3 | preview and publish | one view whose depth was cleared | the confirmation counts it as not ready; it is not sent; the others are | MC-DI12, M-DI15 |
| DS9·C4 | publish of a changed price | a published session on the old layout, views not confirmed | its old WebP files are sent unchanged, nothing recomposed | MC-DI12 "Exception", M-DI15 |
| DS9·C5 | Redo (service, fakes) | three published sessions on the old layout, approved; one unpublished | the three on the sheet, zero calls, approval kept, "changed after publishing"; the unpublished one not in the count | MC-DI11, §32 12, M-DI13 |
| DS9·C6 | same | one of the three has an unconfirmed view, one lacks a depth | "1 redone, 2 need attention", each named with what it needs; no file of those two changed | MC-DI11, M-DI13 |
| DS9·C7 | same | pressed twice; stopped after one session, then pressed again; a session with a publish under way | the second press changes nothing; it goes on with the rest; that session is left as it is and redone by a later press | MC-DI11, M-DI13 |

## Delegated choices
- How a session under way is reported in the list (its name and "Publishing now").

## Manual try-out
After DS10 for Redo. **On the test store, once, with this build:** publish a product with a sheet, open its picture on a coloured
background and check that the background shows through (MC-DI13, UNPROBED). Write the result in `STATUS_sheet.md`.

## Guide files
`02_architecture.md` (publishing item 2b, Redo), `04_change_impact.md` (`PublishDrawings` ↔ the illustrator's plan).

## Notes
- The freeze must see the recomposed rows: recompose, commit, then freeze.
- Redo status is not stored. After a restart nothing runs, and a press goes on with what is left.

- (From DS7 projection, 2026-12-25) `sha_in_use` does not look at frozen publish lists, so a recomposition after a **failed**
  publish may delete a file that a retry still wants. Check and fix here.

## Review log

- **2026-12-25 implement r1 (Claude Opus, `pipeline-implementer`; the prompt named `codex`).** Built: `SheetWork.purpose`
  (`Change`, `Scan`, `Publish`, `Redo`), `bring_up_to_date` before preview and confirmation, exported views only, `redo.rs` with its two
  commands and event, frozen files kept for a retry. Assumptions: in A3 only a drawing that could be sent ends the old-layout
  exception; `Publish` leaves a view alone only where the scan may ask the model for its line, else the line goes unplaced as in the
  scan; Redo leaves a session whose view without a shot would stop being sent. Deviations: `domain/publish.rs`
  (`PublishIllustration.on_sheet`) and `cr32_query_plans.rs` (one declared full read) are outside the perimeter; a drawing replaced
  while a first publish is unfinished now counts as a session change (`put_illustration`), which C8 needs. Older tests re-derived: in
  the handoff. No red baseline was captured.

- **2026-12-25 review r1 (Claude Opus, `pipeline-reviewer`): APPROVED_WITH_NOTES.** Verified by reading and by the runs in the Tracker
  line: preview and confirmation bring the drawings to the present plan outside the transaction, and the change number is read inside it,
  after that; ids still stale are held back; a drawing replaced in between refuses the whole confirmation; exported views only, in guide
  order; the old-layout exception ends for the whole product on a value or drawing change; Redo writes a session whole or not at all;
  a file frozen by an unfinished publish stays. C1 to C8 each have a test at their boundary that fails on a wrong outcome. The new entry
  in `cr32_query_plans.rs` is justified (one read per press). No assumption contradicts the book. Notes: `backlog.md`.

## Amendments v2 (projection r0, 2026-12-25; orchestrator; these win over the text above where they differ)
Source: `handoffs/reviewer/handoff_DS9_publish_and_redo_projection_r0.md`. Each entry takes the projection's recommended routing.

**Perimeter added:** `crates/research/src/illustrator/sizes.rs`, `crates/research/src/api_impl.rs`,
`crates/testkit/tests/suite/sheet/fixtures.rs`, the test fake in `apps/desktop/src-tauri/src/lib.rs` (~7207), and the older
tests named in A23 (each declared with old and new outcome).

- **A1 (L1)** `SheetWork` gets a purpose in place of `scan: bool`: `Scan` (as today), `Publish`, `Redo`. `Publish` and `Redo`
  plan a published session in full. Neither ever queues a run.
- **A2 (L2)** `Publish` on an old-layout session asks the scan's question (`published_asks`). No → nothing recomposed, files sent
  as they are. Yes → the whole product goes onto the sheet. New **C4(b)**: height changed on an old-layout published session,
  publish pressed at once → all its drawings on the sheet, the new height sent.
- **A3 (L3)** `Publish` treats a delivered file not in `SessionSizes.sent` as "asked": the whole product goes onto the sheet.
- **A4 (L4)** `bring_up_to_date(session_id) -> Result<HashSet<i64>>`: ids whose file is still not what the plan says; empty for
  an exempt session. `drawing_partition` holds back `waiting ∪ that set`. An error stops preview and confirm.
- **A5 (L5)** Called at the start of `drawing_partition` (preview and confirm both). In `confirm` the partition is the last read
  before the transaction. `IllustrationsChanged` is emitted only when a row changed.
- **A6 (L6)** In `confirm`, if a session keeps fewer drawings than were partitioned, refuse with the existing "publish preview
  changed; review again" and write nothing. The store function stays (`cr42_c4a_c4b`).
- **A7 (L7)** In `Publish`, a view whose line needs the model's answer is left untouched, returned as stale (not ready), and the
  session is noted for the scan. Others are composed. Zero calls.
- **A8 (L8)** `Publish` ignores open runs (composes from what is stored; the run's result is planned again later under the
  `total_changes()` guard). A publish already under way still holds. `Redo` waits on open runs: the session is listed "Drawing now".
- **A9 (L9)** `Redo` plans first. If any drawing that can be sent now could not be sent afterwards (`too_many:`, or `to_check` /
  `needs_check` → `needs_points`), or a layer cannot be read, nothing of the session is written and it is listed with that need. A
  drawing already `needs_points` does not block.
- **A10 (L10)** Redo's skip looks at views with a drawing that takes part (`SheetRow::takes_part`), detail views excepted.
- **A11 (L11) New task + row.** A sha is also in use while a `publish_items` row whose step is neither `done` nor `cancelled`
  names it in `frozen_illustrations`. **DS9·C8:** publish fails, height changes, scan, retry → the frozen file is uploaded byte for
  byte; the session stays "changed after publishing". A file kept this way may stay on disk afterwards (backlog).
- **A12 (L12)** Redo: a queue in `IllustratorLive`, one session per research runner turn (wake 250 ms), after the scan. "Stopped"
  = the service is relaunched (C7 uses the harness's `relaunch`).
- **A13 (L13)** `total` = published sessions with a differing drawing found at the start of the pass, attention included;
  progress = `redone + attention.len()`. A press while running does nothing. A press after the end starts a new pass. In memory.
- **A14 (L14) C6 fixture:** the unconfirmed product has its own item type (or a guide set); the one without a depth may share
  the first's type. C6 gains (b): a view with too many lines is listed and keeps its file.
- **A15 (L15, L19)** Book MC-DI13 amended: an old-layout published session keeps sending files a publish already sent (detail
  views included) until Redo or a change; then detail views are no longer sent. A view without a container from a chosen shot is
  not sent and counts as not ready.
- **A16 (L16)** Held item settled after confirmation: out of DS9; recorded in MC-DI13 as a known exception and in the backlog.
- **A17 (L17)** One mutex in the service around `recompose`, from the first read to the clean-up, never held while a caller's
  store transaction is open.
- **A18 (L18)** The exported-views filter goes in `drawing_partition` only (`drawing_size::exported_views`); not in
  `effective_illustrations`.
- **A19 (L20)** `RedoAttention.needs: Vec<String>`, one per view, "`<view>: <the card's sentence>`"; also "Publishing now",
  "Drawing now", "Could not be redone" (logged; the pass goes on). `title` = the item's title, its type when empty.
- **A20 (L21)** Delegated: method names, where the queue's state lives, log lines (suggested `illustrator.redo.done redone=
  attention= ms=`), how often `IllustratorRedoChanged` is sent (suggested: start, each session, end).
- **A21 (L22)** DS7 r1 backlog notes 1 and 2 stay in the backlog.
- **A22 Criteria restated.** C1: the frozen sha is the row's new sha, the staged bytes are that file, its piece box has the new
  height. C2 split: (a) a **ready** detail view is not sent; (b) a not-ready one is not counted. C3: the product is front + side.
  C4: "sent unchanged" = same frozen shas and format, same shop list, no new upload. C5: `total` is 3; do not assert the
  unpublished session unchanged (the start-up scan moves it). C7: three cases: (a) second press; (b) relaunch after one session;
  (c) under way (a `publish_items` row at `upload`), then ended, then pressed again. One C3 case serves M-DI15's "never a drawing
  whose key differs" (a stale view from A7 is not sent).
- **A23 Re-derivations declared:** `sheet/ds5_files.rs` C1a, C3a, C4a (confirm first, then put the WebP into the frozen entry and
  the row); `illustrator/uco_publish.rs` C7a, C7b; `illustrator/ic2_sets.rs` near 1401 (`sheet_key=NULL`). `readGuard.ts`:
  `publishPreview` now also brings drawings up to date; say so in its comment.
