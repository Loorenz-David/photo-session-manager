---
phase: DS9_publish_and_redo
title: A publish sends exported views only, brought up to date first; Redo published drawings puts published products on the sheet
difficulty: high
projection: yes
depends_on: [DS7_product_plan]
---
# DS9 — Publish and Redo (book `08D` MC-DI11 "Redo published drawings", MC-DI13 "What is sent", "Before freezing"; §32 points 11, 12)

**Tracker:** NOT_STARTED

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
