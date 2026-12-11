---
phase: CR42_publish_approves_drawings
title: Confirming the publish approves the drawings — every drawing that is to check or needs check (with its WebP) is sent and, if not yet approved, approved by the confirmation in the same transaction that freezes it (approved_by 'publish'), whatever the approval setting; needs points, drawing, out of date, failed, removed and waiting are never approved by publishing and are counted as not ready; the Publish window says how many this publish approves, how many of those the check flagged and how many are not ready, with Check one click away; a resumed publish sends them without asking again; the card says "Approved by publishing" and Unapprove works on both
difficulty: high
projection: no
depends_on: [CR41_lines_reach_drawings]
blocked_on: none
---
# CR42 — Confirming the publish approves the drawings (changelog E25, book `08D` §25 rules 1–5)

**Tracker:** APPROVED (2026-12-11, opus: review r1 APPROVED_WITH_NOTES; perimeter `b6b96d82^..43a7a9d9` = the handoff's declared paths (41 files), no code change after the closing checkpoint; Review-mode commands green (core `mechanisms::illustrations` 1, testkit `cr42_` + `id4_publish::` 26, vitest publish + `cr42_card` 34); all 34 rows have a boundary test that fails on a wrong outcome; Review-mode reading checks hold (approval only inside `confirm`'s transaction, frozen = `kept`, no `approved=1` without `approved_by`, `put_illustration` does not name it, partition reads no setting, no re-derived ID4 test deleted, no provider call from `confirm`); implementer's full-suite stamp stands; H1–H8 hold; 3 notes in `backlog_corrections/CR42_publish_approves_drawings.md`.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/CR41_lines_reach_drawings.md`: APPROVED on branch `feature/settings-kit`.)

## Goal
`master_plan_corrections.md` §5 **PA** (PA1–PA8): what a publish sends no longer waits for a hand Approve (PA1); the
preview's four counts (PA2); the approval written inside the confirming transaction, agreeing with the frozen list
(PA3); the event and the log line after the commit (PA4); resume unchanged (PA5); who approved, stored and shown (PA6);
the Publish window's line, the Check button and the bridge (PA7).
**Not here:** the hand Approve and its allowed states (IS2, unchanged); the upload and update steps, the damage report,
condition photos, texts and every call (unchanged; no provider call is made); the writer's Accept (not the step, book
§25); the phone (it shows no drawings).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units. After each unit, run its **Unit test commands**, then make a `CHECKPOINT (not approved):`
commit of that unit's paths.
- **Row ids** are `CR42·C<n>(<row>)`, numbered once across both units. Tests are named after their row
  (`cr42_c1a_<slug>`), except the re-derived ID4 tests listed below, which keep their names.
- **Open details:** `master_plan_corrections.md` §5 **PA**, §4.37, §6 v27, §8 v27; `master_plan_illustrator.md` §5
  PB (PB.1–PB.6), IS (IS1, IS2), DI3; book `08D` §25, §10, §7.1; `07A` MC-10 (the frozen confirmation), MC-H3.6
  (details only); then the smallest option. Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. **Declared re-derivations** (the amended rule replaces the one they pinned; each is
  updated, never deleted, and listed in the handoff with its old and new outcome):
  - `crates/core/src/mechanisms/illustrations.rs` `id4_c6a_partition_of_every_state` (re-derived as C1).
  - `crates/testkit/tests/suite/illustrator/id4_publish.rs`: `id4_c7a`, `id4_c7b` (C2(a), C2(b)); `id4_c8a` (C3(a));
    `id4_c9a` (C6(a)); `id4_c9b` (C5(a)); `id4_c9c` (C3(e)); `id4_c10a` (C6(b)); `id4_c10c` (C6(d)); `id4_c11b` (the
    field names, C2(d)); `id4_c12b` (three earlier files, a fourth for the new Front); `id4_c12c` (C6(c)). Each test
    that asserted "a needs check drawing is never sent without Approve" now asserts it is sent **through an approval**:
    by hand or by the confirmation (M-DI2 as amended by book §25).
  - `crates/testkit/tests/suite/illustrator/ic2_sets.rs` ~1430, ~1490: `drawings_not_checked` → `drawings_not_ready`,
    values re-derived by PA1–PA2.
  - `apps/desktop/src/features/publish/__tests__/id4_publish_line.test.tsx` (re-derived as C7(a)–(e)) and the
    `drawings_not_checked: 0` of `apps/desktop/src/features/conversations/__tests__/cr30_conversations_labels_publish.
    test.tsx` (the new fields).
  - Every `IllustrationCard { … }` literal (`actions.rs` ~990, `commands/illustrations.rs` test `card` ~574) gains
    `approved_by_publish` (U2); `IllustratorPublishDrawings` (`crates/integrations/src/lib.rs` ~1899) loses
    `needs_approval` (U1).
- **CR32's plan check judges every new statement** (`cr32_query_plans`): the approval's read and update by
  `illustrations.id` (primary key); the card's `approved_by` read by `session_id` (the `UNIQUE(session_id, view_id)`
  index). Nothing is added to `ALLOWED`.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR42_publish_approves_drawings.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key: the
  risk is in Rust (the partition, the confirming transaction, resume); the window part is one line's words, a button's
  condition, one bridge entry and a pill.
  **`difficulty: high`:** every failure is silent and reaches the shop or the owner's trust: a needs-points drawing
  sent, an approval written for a publish that was refused, a frozen drawing shown unapproved (or the reverse), a
  resumed publish that asks again or sends nothing, a hand approval shown as a publish one.
- **Never in the suite:** the network, the shop (the fake shop of the testkit), Capture One, a real model.
- **The fixtures** (testkit, `crates/testkit/tests/suite/illustrator/id4_publish.rs`, copied into the new test file
  where a row is new; the re-derived tests keep theirs):
  - **`setup(views, needs_approval)`, `Pub::draw`, `front_side_preview`, `three_views`, `published_three_views`,
    `Pub::{preview, confirm, drain, publish, latest, card, id, webp_sha, links, webp_staged, shop_list, writes_of,
    remote_value, jpeg_staged, condition_photo, notification}`** = id4_publish.rs's.
  - **`by(p, i)`** = `SELECT approved, approved_by FROM illustrations WHERE session_id=?1 AND view_id=?2` for view `i`.
  - **`state(p, i, s)`** = `UPDATE illustrations SET state=?3 WHERE session_id=?1 AND view_id=?2` on a drawn row (its
    WebP kept), so the stored state is the only reason for the outcome.
  - **`counts(item)`** = `(drawings_sent, drawings_approved_now, drawings_flagged_now, drawings_not_ready)`.
  - **the log** = `ic2_sets.rs` `logged` (copied).
  - **"no call"** = `SELECT COUNT(*) FROM research_calls` unchanged.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | What is sent and counted (PA1–PA2), the approval at confirmation (PA3), the event and log (PA4), resume (PA5), `approved_by` written (PA6 storage), the wire and the Publish window's line and bridge (PA7) | 7 | 28 | yes (core mechanism, domain, port, publish service; infra ensure step and `StoreTx`; research `set_approved`; integrations wiring; desktop DTO and bindings; window publish line and bridge) |
| U2 | The card says who approved (PA6 reading): `approved_by_publish` on the card, its DTO and the pill; the guide | 2 | 6 | yes (research card, desktop DTO and bindings, window `DimensionCard.tsx`, guide) |
| **Total** | | **9** | **34** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **PA**, §4.37, §6 v27, §8 v27, the v27 notes; §5 **PD** (PD2: what records a
  session change), **QC** (QC3, the bridge's table).
- `master_plan_illustrator.md` §5 PB, IS; book `08D` §25 (rules 1–5), §10, §7.1, §6 step 4; `07A` MC-10.
- Code: `crates/core/src/mechanisms/illustrations.rs`; `crates/core/src/services/publish.rs` (`PublishDrawings` ~56,
  `effective_illustrations` ~311, `drawing_partition` ~331, `frozen_drawings` ~361, `preview` ~804, `confirm` ~908,
  `upload_drawings` ~1888); `crates/core/src/domain/publish.rs` (`PublishPreviewItem` ~170, `FrozenIllustration`,
  `PublishIllustration` ~209); `crates/core/src/ports/store.rs` (`StoreTx` ~62, `publish_illustrations` ~772);
  `crates/infra/src/sqlite/{ensure.rs (ensure_illustrator_tables ~102), store.rs (impl StoreTx for SqliteTx ~1569,
  publish_illustrations ~5053)}`; `crates/research/src/illustrator/actions.rs` (`illustrations_list` ~880–1000,
  `set_approved` ~1047); `crates/research/src/store.rs` (`put_illustration` ~994); `crates/research/src/illustrator/
  api.rs` (`IllustrationCard` ~21); `crates/integrations/src/lib.rs` (`IllustratorPublishDrawings` ~1899);
  `apps/desktop/src-tauri/src/commands/{publish.rs (PreviewItemDto ~20–55, From ~95), illustrations.rs
  (IllustrationCardDto ~63, From ~119)}`; `apps/desktop/src/features/publish/PublishPopover.tsx` (`drawingsLine` ~20,
  the Check button ~80); `apps/desktop/src/lib/query/bridge.ts` (the table ~10–25, `research_changed` → publishPreview);
  `apps/desktop/src/features/workspace/DimensionCard.tsx` (`pillOf` ~30, `actionsOf` ~66).
- Tests to copy from: `crates/testkit/tests/suite/illustrator/id4_publish.rs` (all), `ic2_sets.rs` (`logged`);
  `apps/desktop/src/features/publish/__tests__/id4_publish_line.test.tsx`; the CR30 bridge test that drives
  `research_changed` over a kept `publishPreview` (`cr30_conversations_labels_publish.test.tsx`); the strip's tests
  (`features/workspace/__tests__/id3_strip*.test.tsx`).

## What planning found (verified in code on this branch, 2026-12-11, HEAD f519d706)
- **Today's rule.** `mechanisms::illustrations::sendable(state, approved, needs_approval)`: to_check needs Approve
  unless approval is off; needs_check needs Approve always (HD2 before §25). `not_checked` counts to_check, needs_check
  and needs_points that are not sendable. `drawing_partition` (`publish.rs` ~331) reads `needs_approval` through the
  `PublishDrawings` port and the rows through `Store::publish_illustrations` (core already reads `illustrations`).
- **The frozen list is read before the confirming transaction** (`confirm` ~933: `self.preview(..)` again, then
  `drawing_partition` per session) and written inside it (`frozen_illustrations` ~1056). Upload and update read
  `frozen_illustrations` only (`frozen_drawings` ~361), never the approval: a resume already sends what was frozen.
- **Approve by hand** (`actions.rs` `set_approved` ~1047): allowed in to_check / needs_check with a drawing; writes
  `approved` and `changed_at` through `put_illustration` (`DrawingChange::Redrawn`, which records no session change when
  the WebP is the same), then `IllustrationsChanged`. Nothing else records an approval: no log line, no history row.
  `put_illustration`'s upsert names its columns, so a new column it does not name is kept by every research write.
- **The core may write the row.** The `illustrations` table is made by infra (`ensure_illustrator_tables`); infra
  already reads it for publishing and deletes it for retention (KG.3). `SqliteTx` is the only `StoreTx`; the research
  transaction and the store transaction share the app's one connection (book 11 rule 7).
- **The window.** `drawingsLine` reads `drawings_sent` / `drawings_not_checked`; Check shows when `not_checked > 0`.
  The bridge re-reads a kept `publishPreview` on `session_rev` and `research_changed` of its sessions, not on
  `illustrations_changed`. The card's pill is "Approved" for any approved to_check / needs_check card (`pillOf`).

## Unit 1 — Confirming approves and sends

**Unit id:** `CR42·U1` · **Rows:** CR42·C1–C7 · **Changes app files:** yes

### Goal
PA1–PA5, PA6's storage and PA7: the amended partition and counts, the approval inside the confirming transaction, the
event and the log line, `approved_by` written by both approvals, the preview DTO, the Publish window's line and Check,
the bridge entry.

### Files
New: `crates/testkit/tests/suite/illustrator/cr42_publish_approves.rs` (and `mod cr42_publish_approves;` in
`crates/testkit/tests/suite/illustrator/mod.rs`), `apps/desktop/src/features/publish/__tests__/
cr42_publish_bridge.test.tsx`. Edited: `crates/core/src/mechanisms/illustrations.rs`, `crates/core/src/domain/
publish.rs`, `crates/core/src/ports/store.rs`, `crates/core/src/services/publish.rs`, `crates/infra/src/sqlite/
{ensure.rs, store.rs}`, `crates/research/src/illustrator/actions.rs` (`set_approved`), `crates/integrations/src/
lib.rs`, `apps/desktop/src-tauri/src/commands/publish.rs`, `apps/desktop/src/services/bindings.ts` (regenerated),
`apps/desktop/src/features/publish/PublishPopover.tsx`, `apps/desktop/src/lib/query/bridge.ts`, the declared
re-derived tests.

### Core mechanisms
- `mechanisms::illustrations::{sendable, not_ready}` (PA1) — C1 (input → output on the real functions).
- `StoreTx::illustrations_approve_for_publish` (PA3) — C4 (the real SQLite store through `Store::transaction`).

### Ordered tasks
1. Core (PA1, PA2): `sendable(state, has_webp)`, `not_ready(state, has_webp)`; `PublishDrawings` keeps `webp_path`
   only; `drawing_partition` returns the sent list and the three counts; `PublishPreviewItem` gets
   `drawings_approved_now`, `drawings_flagged_now`, `drawings_not_ready`, loses `drawings_not_checked`.
2. Infra (PA3, PA6): the ensure-step column `illustrations.approved_by TEXT`; `StoreTx::illustrations_approve_for_
   publish` and `PublishApprovals` (§4.37) in `SqliteTx`.
3. Core (PA3, PA4): `confirm` calls it per item inside its transaction and freezes `kept`; after the commit, the event
   and the log line per session with `approved_now` non-empty.
4. Research (PA6): `set_approved(true)` writes `approved_by='hand'` in the same research transaction.
5. Integrations: `IllustratorPublishDrawings::needs_approval` removed.
6. Desktop (PA2): `PreviewItemDto`'s three new fields (left out when 0, `is_zero`), `drawings_not_checked` removed;
   bindings regenerated.
7. Window (PA7, §6 v27): `drawingsLine`, the Check button's condition; the bridge's `illustrations_changed {s}` entry
   also re-reads the kept `publishPreview` keys holding `s` (as `research_changed`), and its header table row.
8. Tests (C1–C7) and the declared re-derivations.

### Criteria (7 criteria, 28 rows)
Boundary for C1: the functions of `mechanisms/illustrations.rs`. Boundary for C2, C3, C5, C6: the wired `TestApp` with
research and the fake shop (`PublishService::preview`, `confirm` / `confirm_as_shown`, the runner ticks, the shop's
records, the `illustrations` rows), the fixtures of "How to work this plan". Boundary for C4: `SqliteStore` through
`Store::transaction` (a `TestApp`'s store), rows inserted with `psm_research::store::put_illustration` (one session,
one view each; B's `approved_by` set by SQL, since `put_illustration` never names that column). Boundary for C7:
the rendered `PublishPopover` with `@/services/publish` mocked (as `id4_publish_line.test.tsx`), and the window's
bridge with the event source mocked (as CR30's bridge tests).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR42·C1(a) | ready drawings are sent, approved or not | `sendable` / `not_ready` for state `to_check` and `needs_check`, `has_webp` true | `sendable` true, `not_ready` false, for both states (the functions take no approval and no setting) | PA1, book §25 rule 2 |
| CR42·C1(b) | without a WebP | `to_check`, `needs_check` with `has_webp` false | `sendable` false, `not_ready` true | PA1 (PB.1: a row without a WebP is never sent) |
| CR42·C1(c) | never approved by publishing | `drawing`, `needs_points`, `out_of_date`, `failed`, each with `has_webp` true and false | `sendable` false, `not_ready` true, all eight cases | PA1, book §25 rule 4 |
| CR42·C1(d) | removed counts as nothing | `removed` with `has_webp` true and false | `sendable` false, `not_ready` false | PA1 (removed is the owner's choice) |
| CR42·C2(a) | approval on, one approved by hand | `front_side_preview(true)`; Front approved by hand; `p.preview()` (re-derived `id4_c7a`) | `counts` = (2, 1, 1, 0) | PA2, §25 rule 3 |
| CR42·C2(b) | approval off | `front_side_preview(false)`, nothing approved; `p.preview()` (re-derived `id4_c7b`) | `counts` = (2, 2, 1, 0) | PA2, §25 rule 5 (approval off: needs check sent too) |
| CR42·C2(c) | not ready, removed and waiting | `setup(&["Front","Side","Back","Top"], true)`; Front, Side, Back drawn from clean checks (`to_check`); `state(p, 1, "needs_points")`; Back removed (`api().remove`); Top never shot; `p.preview()` | `counts` = (1, 1, 0, 1) | PA1, PA2 (waiting and removed not counted) |
| CR42·C2(d) | no drawings key | `three_views()`; `set_drawings_key("")`; `p.preview()` (re-derived `id4_c11b`'s preview) | `counts` = (0, 0, 0, 0) | PA2 (all 0 without a key) |
| CR42·C3(a) | the confirmation approves the flagged one and freezes all | `three_views()` (Front, Back approved by hand; Side `needs_check`); captured: `p.confirm()` (re-derived `id4_c8a`) | `frozen_illustrations` = Front, Side, Back with their WebP SHAs, in view order; `by(p,1)` = (true, `publish`); `by(p,0)` = `by(p,2)` = (true, `hand`); the log has `publish.drawings_approved session=<s> approved=1 flagged=1`; `api().list(s)`'s Side card `approved` true | PA3, PA4, §25 rule 2 |
| CR42·C3(b) | approval off, nothing approved by hand | `setup(&["Front"], false)`, Front drawn `to_check`; `p.confirm()` | `by(p,0)` = (true, `publish`); frozen = [Front]; the log line `approved=1 flagged=0` | PA3 (with approval off the same rows are approved) |
| CR42·C3(c) | not ready and removed stay out | C2(c)'s world; `p.confirm()` | frozen = [Front]; `by(p,0)` = (true, `publish`); `by(p,1)`, `by(p,2)` `approved` false | PA3, §25 rule 4 |
| CR42·C3(d) | a refused confirmation approves nothing | `front_side_preview(true)`, nothing approved; `confirm(&[s], "Publish images", &[ShownSuggestions { session_id: s, n_withheld: 1, conflict_keys: vec![] }])` | `Err(SuggestionsChanged)`; `by(p,0)`, `by(p,1)` `approved` false; no `publish_items` row; no `publish.drawings_approved` line | PA3 (the transaction), §25 rule 5 ("when the owner confirms") |
| CR42·C3(e) | details only approves and sends the same way | re-derived `id4_c9c`: `setup(&["Front"], true)`, Front drawn; a first publish (Front approved by it and sent); `api().unapprove(Front)`; the item archived (`item_retention` row); `p.preview()`; then `p.publish()` | the preview is `details_only` with `counts` (1, 1, 0, 0); the item `details_only`, `Done`; `by(p,0)` = (true, `publish`); no photo staged; the shop list = [Front's link] | PA3, PA8, §25 rule 2 (10H) |
| CR42·C4(a) | the store's approval: what is kept | one session's rows: A `to_check` not approved (WebP `a`), B `needs_check` approved with `approved_by='hand'` (WebP `b`), C `to_check` now WebP `c2`, D `out_of_date` (WebP `d`), and an id E with no row; captured: in one `store.transaction`, `tx.illustrations_approve_for_publish(&[A:a, B:b, C:c1, D:d, E:e], 77)` | `kept` = [A:a, B:b] in that order; `approved_now` = [A]; `flagged_now` 0 | PA3 (the per-entry rule) |
| CR42·C4(b) | the rows written | C4(a) after the commit | A: `approved` 1, `approved_by` `publish`, `changed_at` 77; B: `approved` 1, `approved_by` `hand`, `changed_at` unchanged; C, D: `approved` 0, every column unchanged | PA3, PA6 |
| CR42·C4(c) | it is the caller's transaction | C4(a)'s rows; in one `store.transaction`, the call then `Err(Error::InvalidData("stop"))` returned by the op | the transaction is `Err`; A `approved` 0, `approved_by` NULL | PA3 (written only when the confirmation commits) |
| CR42·C5(a) | a resumed publish sends without asking again | re-derived `id4_c9b`: `three_views()`; the shop hook panics before the second drawing is staged; `p.confirm()`; drain (panics); `p.a.kill_and_restart()`; drain | the item `Done`; staged once each, in order: Front, Side, Back (`<sku>-dim-01/02/03-<12 hex>.webp`); one value written; the shop list = [Front, Side, Back]'s links; one `publish_items` row for the session; `by(p,1)` = (true, `publish`) | PA5, §25 rule 5, H4 |
| CR42·C6(a) | the shop gets the three drawings | re-derived `id4_c9a`: `three_views()`; `p.publish()` | three WebP staged (image/webp), three `file_create`, three `ready` links with role `attribute:<key>` | PA3, M-DI5 |
| CR42·C6(b) | the field and the damage report | re-derived `id4_c10a`: `published_three_views()` | the shop's list and its readback = [Front, Side, Back]'s links; the damage report holds the condition photo alone and was written once | PA8, M-DI5 |
| CR42·C6(c) | Unapprove works on a publishing approval | re-derived `id4_c12c`: `published_three_views()`; `api().unapprove(Side)`; `by(p,1)` read; then `p.publish()` | after Unapprove `approved` false; after the publish `by(p,1)` = (true, `publish`) again, the frozen list = [Front, Side, Back], no new WebP staged, no new value written | PA6, §25 rule 2 ("Unapprove still works"; the next confirmation approves it again) |
| CR42·C6(d) | a removed drawing stays out | re-derived `id4_c10c`: `setup(&["Front"], true)`, Front drawn; the product exists with an earlier list; `api().remove(Front)`; `p.preview()`; `p.publish()` | preview `counts` (0, 0, 0, 0); the item `Done`, `frozen_illustrations` empty; no value written; the shop keeps its earlier list | PA1, PA8 |
| CR42·C6(e) | no call | `three_views()`; captured: `p.publish()` | `research_calls` count equal before and after; no new `illustrate` run | PA8, §25 rule 5 |
| CR42·C7(a) | the line, flagged | `item({drawings_sent: 2, drawings_approved_now: 1, drawings_flagged_now: 1})` (6 main, 2 condition) | the text `Dimension drawings: 2 sent, 1 approved by this publish (1 flagged by the check)`; a `Check` button that sets `#/session/9` and closes; the button `Publish 6 + 2 + 2` | PA7, §6 v27, §25 rule 3 |
| CR42·C7(b) | all approved by hand | `drawings_sent: 2`, the rest 0 | `Dimension drawings: 2 sent`; no `Check` | PA7, §6 v27 |
| CR42·C7(c) | approved now and not ready | `drawings_sent: 1, drawings_approved_now: 1, drawings_not_ready: 1` | `Dimension drawings: 1 sent, 1 approved by this publish · 1 not ready, not sent`; `Check` shown | PA7, §6 v27, §25 rule 4 |
| CR42·C7(d) | nothing sent, one not ready | `drawings_not_ready: 1`, the rest 0 | `Dimension drawings: 0 sent · 1 not ready, not sent`; `Check` shown; the button `Publish 8 images` | PA7, §6 v27 |
| CR42·C7(e) | no drawings | every drawing field absent | no text containing `Dimension drawings`; no `Check`; `Publish 8 images` | PA7 (unchanged without drawings) |
| CR42·C7(f) | the window re-reads its counts | the bridge started; a kept `publishPreview([9])` shown; the event `illustrations_changed {session_id: 9}` | `publishPreview` called again with `[9]` (once); a kept `publishPreview([4])` not read again | PA7 (bridge), QC3 |

### Unit test commands
`cargo test -p psm-core --lib mechanisms::illustrations` · `cargo test -p psm-testkit --test suite --
illustrator::cr42_ illustrator::id4_publish:: illustrator::ic2_sets:: cr32_query_plans::` ·
`cd apps/desktop && npm run build`, then `cargo test -p psm-desktop export_bindings` ·
`npx vitest run src/features/publish src/features/conversations src/lib/query` · `npm run typecheck`

## Unit 2 — The card says who approved

**Unit id:** `CR42·U2` · **Rows:** CR42·C8–C9 · **Changes app files:** yes

### Goal
PA6's reading: `IllustrationCard.approved_by_publish`, `IllustrationCardDto.approved_by_publish`, the pill "Approved by
publishing", Unapprove on it; the guide.

### Files
New: `apps/desktop/src/features/workspace/__tests__/cr42_card.test.tsx`. Edited: `crates/research/src/illustrator/
{api.rs, actions.rs}`, `apps/desktop/src-tauri/src/commands/illustrations.rs`, `apps/desktop/src/services/
bindings.ts` (regenerated), `apps/desktop/src/features/workspace/DimensionCard.tsx`,
`crates/testkit/tests/suite/illustrator/cr42_publish_approves.rs` (C8), the guide files below.

### Core mechanisms
None.

### Ordered tasks
1. Research (PA6): the list reads `approved_by` of the session's rows; `approved_by_publish` = `approved` and
   `approved_by = 'publish'`.
2. Desktop: `IllustrationCardDto.approved_by_publish: bool`; bindings regenerated.
3. Window (§6 v27): `pillOf` gives `Approved by publishing` (tone `ok`) for such a card; `actionsOf` unchanged (Unapprove
   offered as for any approved card).
4. Tests (C8–C9); the guide.

### Criteria (2 criteria, 6 rows)
Boundary for C8: the wired `TestApp` (`api().list(s)`'s cards) with U1's fixtures. Boundary for C9: the rendered strip
card (`DimensionCard`) with `@/services/illustrations` mocked, as the `id3_strip` tests render it.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR42·C8(a) | the card after a confirmation | `three_views()`; `p.confirm()`; `api().list(s)` | Side's card `approved` true, `approved_by_publish` true; Front's and Back's `approved` true, `approved_by_publish` false | PA6 |
| CR42·C8(b) | a hand approval after Unapprove | C8(a); `api().unapprove(Side)`; `api().approve(Side)`; `api().list(s)` | Side's card `approved` true, `approved_by_publish` false | PA6 (`set_approved` writes `hand`) |
| CR42·C8(c) | a no-call redraw keeps who approved | C8(a); the Height value changed (`set_width`'s pattern on `custom.height`, all three views redrawn with no call); `api().list(s)` | Side's WebP differs; its card `approved` true, `approved_by_publish` true | PA6 (put_illustration keeps the column), 08D §6 step 5 |
| CR42·C9(a) | the pill | a card `{state: 'needs_check', approved: true, approved_by_publish: true}` | the pill's text `Approved by publishing`; an `Unapprove` action offered | PA6, §6 v27 |
| CR42·C9(b) | a hand approval reads as today | `{state: 'to_check', approved: true, approved_by_publish: false}` | the pill's text `Approved` | PA6, §6 v27 |
| CR42·C9(c) | Unapprove on it | C9(a)'s card (id 5); click `Unapprove` | `illustrationUnapprove` called once with `5` | PA6, IS2 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- illustrator::cr42_` · `cd apps/desktop && npm run build`, then
`cargo test -p psm-desktop export_bindings` · `npx vitest run src/features/workspace` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` (per crate when one command exceeds 10 minutes, each run listed in the handoff;
`master_plan_settings.md` §10 v8, v10) · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. Known: three Vision cut-out tests
(`ic4_c4c`, `ic4_c4d`, `id1_c2b`) fail on a Mac whose Apple model file does not load (CR35 Review log); the sandbox may
refuse `/bin/ps` for `cr18_smooth_updates` (CR38 Review log); list them, do not fix them.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Publish, item **2b. Dimension drawings**: `preview` counts `drawings_sent` /
  `drawings_approved_now` / `drawings_flagged_now` / `drawings_not_ready` (`mechanisms/illustrations.rs` `sendable` /
  `not_ready`, PA1); the wiring hands `PublishService::set_drawings` the WebP folder only; `confirm` approves inside its
  transaction what it freezes (`StoreTx::illustrations_approve_for_publish`, `approved_by='publish'`), then emits
  `IllustrationsChanged` and logs `publish.drawings_approved`. §Dimension illustrator, **Illustrations**: the
  `approved_by` column (`hand` / `publish`, read only while approved).
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: replace "a needs-check drawing becomes sendable
  only by Approve" with **A drawing reaches the shop only through an approval: by hand, or by the publish confirmation,
  which approves in its own transaction exactly what it freezes** (E25, book `08D` §25; CR42); needs points, drawing,
  out of date, failed and removed are never approved by publishing.
- `docs/guide/04_change_impact.md`: a new row — **The publish confirmation ↔ `illustrations.approved` /
  `approved_by` (CR42 PA3, PA6): a publish now writes an illustrator row** — `PublishService::confirm`,
  `StoreTx::illustrations_approve_for_publish` (`SqliteTx`), research `set_approved` (writes `hand`) and
  `put_illustration` (must not name `approved_by`), the card's `approved_by_publish`, `PublishPopover.tsx`
  `drawingsLine`, the bridge's `illustrations_changed` → `publishPreview` entry; what breaks: a needs-points drawing
  sent, a frozen drawing shown unapproved, a refused publish leaving approvals, a hand approval shown as a publish one;
  tests `cargo test -p psm-testkit --test suite illustrator::cr42_ illustrator::id4_publish::` · `npx vitest run
  src/features/publish src/features/workspace`. And in the row of the drawings field (`integration.dimension_
  illustrations_key`): the partition no longer reads `illustrator.needs_approval`.

## Review mode
The reviewer runs, once: `cargo test -p psm-core --lib mechanisms::illustrations` · `cargo test -p psm-testkit --test
suite -- illustrator::cr42_ illustrator::id4_publish::` · `cd apps/desktop && npx vitest run src/features/publish
src/features/workspace/__tests__/cr42_card.test.tsx`. The implementer's full-suite stamp stands. Only B1–B4 block.
Also check, by reading: the approval is written only inside `confirm`'s `store.transaction` and the frozen list is its
`kept`; no other path sets `approved=1` without `approved_by`; `put_illustration`'s column list does not name
`approved_by`; `drawing_partition` reads no setting; every re-derived ID4 test still asserts that a needs-check drawing
is sent only with an approval (by hand or by the confirmation), none was deleted; no provider call is reachable from
`confirm`.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data and Shopify connected.
1. Open an unpublished session with two drawings: one To check, one Needs check (flagged by the check); approve
   neither.
2. Review & publish: the window says "Dimension drawings: 2 sent, 2 approved by this publish (1 flagged by the
   check)", with a Check button beside it.
3. Click Check: the session opens on its drawings; nothing is required there. Open Review & publish again and confirm.
4. Both drawings show "Approved by publishing"; the shop's dimension drawings field has both.
5. A session with a drawing that still needs points: the window says "… · 1 not ready, not sent"; after the publish
   that drawing is not approved and not in the shop.
6. Unapprove one of the drawings: it goes back to To check (or Needs check). Approve it by hand: it says "Approved".
7. Remove a drawing, publish again: it is not sent; the others stay.

## Review log

### 2026-12-11 — implement r1 (codex, finished on Claude Opus)
**What was built.** Confirming a publish now approves the dimension drawings it sends. `sendable(state, has_webp)` /
`not_ready(state, has_webp)` replace the approval-based rule (PA1); the preview counts sent / approved by this
publish / flagged by the check / not ready (PA2). Inside the confirming transaction,
`StoreTx::illustrations_approve_for_publish` re-reads each partition entry by id, drops it when the row is gone, has
another WebP or left to check / needs check, keeps an approved row unchanged, and otherwise writes `approved=1,
approved_by='publish', changed_at=at`; its `kept` is the frozen list (PA3). After the commit: `IllustrationsChanged`
and `publish.drawings_approved session=<id> approved=<n> flagged=<m>` per session that approved any (PA4). Upload and
update still read only `frozen_illustrations` (PA5). `illustrations.approved_by` (ensure-step column); research
`set_approved(true)` writes `hand` in the same research transaction; the card reads `approved_by_publish` (PA6). The
Publish window's line and Check follow §6 v27; the bridge's `illustrations_changed {s}` also re-reads the kept
`publishPreview` keys holding `s` (PA7). The card pill reads "Approved by publishing"; Unapprove unchanged. Guide
files updated (§7A).
**How the run went.** Codex (Sol) built both units and made the two unit checkpoints (`b6b96d82`, `43740692`), then
stopped at capacity during the closing gate; Codex was then out of usage and the runner finished the session on
Claude Opus. The Opus session re-read both checkpoints against PA1–PA8, strengthened the tests so each row asserts its
whole outcome (C3(a) WebP SHAs and Front/Back `hand`, C3(b) the log line `flagged=0`, C3(c) Front `publish`, C3(d) on
`front_side_preview(true)` with both views and no log line, C4(b) every column of C and D unchanged, C5(a) one
`publish_items` row and Side `publish`, C3(e) all four counts and Front `publish`, C6(c) on Side as the row says,
C6(d) all four counts, C6(e) also no new `illustrate` run), wrote `drawing_partition` as one match on the WebP, and ran
the closing gate.
**Assumptions.** (1) C4's row B is approved through `api().approve` (which writes `hand`) rather than by SQL; same
stored outcome. (2) `cr42_c2c` also carries C3(c) (same world, the confirmation after the preview); `cr42_c4a_c4b`
carries C4(a) and C4(b). (3) C8(c) changes Height through the attributes service and one research turn (the
`set_width` pattern on `custom.height`). (4) The `by` fixture also returns `changed_at` (C4(b) needs it).
**Deviations.** (1) Two pinned schema lists outside the declared perimeter gained `approved_by` (the new column, not a
behaviour change): `illustrator/id2_guide.rs` `id2_c1a` and `p01_storage_identity.rs` `c1a`. (2) Re-derived
`id4_c12c` was renamed `id4_c12c_unapproved_later_is_approved_by_publish_again` (the old name said the drawing is
left out, which is now false; the `id4_c12c` prefix is kept); `id4_c9b`'s panic text says Side. (3) `id4_publish.rs`
fixtures made `pub(super)` so the new file reuses them; the new file's `by` is `pub(super)` for the re-derived tests.
**Observations.** This run the three Vision tests and `cr18_smooth_updates` passed (no known failure appeared).

### 2026-12-11 — review r1 (opus): APPROVED_WITH_NOTES
**Gate.** Tracker `IMPLEMENTED`; checkpoints `b6b96d82` (U1), `43740692` (U2), `43a7a9d9` (closing) exist on
`feature/settings-kit`; `git diff 43a7a9d9 HEAD` touches pipeline files only (handoff, prompt, state).
**Perimeter.** `git diff --stat b6b96d82^ 43a7a9d9` = 41 paths, exactly the handoff's list (U1, U2, closing). Beyond the
plan's Files: 12 workspace vitest fixtures (`approved_by_publish: false`, forced by the new DTO field) and the two
pinned schema lists (`id2_c1a`, `p01 c1a`); declared as deviations, no behaviour; note 2.
**Checks (Review mode, once).** `cargo test -p psm-core --lib mechanisms::illustrations` 1 passed;
`cargo test -p psm-testkit --test suite -- illustrator::cr42_ illustrator::id4_publish::` 26 passed;
`npx vitest run src/features/publish src/features/workspace/__tests__/cr42_card.test.tsx` 8 files, 34 passed. The
implementer's full-suite stamp (closing gate) stands; the tree is unchanged since.
**Verified correct.**
- PA1: `sendable(state, has_webp)` / `not_ready` match PA1 exactly; C1's test enumerates the 7 stored states and waiting × WebP (16 cases)
  against the row table. `drawing_partition` reads only the drawings key and the rows; `needs_approval` is gone from
  the port and the wiring.
- PA2: approved_now = sendable ∧ ¬approved, flagged_now ⊆ it with `needs_check`, not_ready from `not_ready`; all 0
  without a key (C2(d)).
- PA3: partition read before the transaction; `illustrations_approve_for_publish` called per item inside
  `store.transaction`, after every refusal check of that item; its per-entry rule = PA3 (b) (gone / other WebP / other
  state → dropped; approved → kept unchanged; else UPDATE `approved=1, approved_by='publish', changed_at=at`);
  `frozen_illustrations = approved.kept`. `NeedsReview` returns before the transaction; `SuggestionsChanged` and
  "preview changed" return inside it (rolled back, C4(c) proves rollback at the store). `approvals` is cleared at the
  top of the closure.
- PA4: event + log line after the commit, only for sessions with `approved_now` non-empty; the UPDATE records no
  session change (no `change_seq` / `session_changes` write).
- PA5: upload/update unchanged (`frozen_drawings` reads `frozen_illustrations` only); C5(a) asserts one `publish_items`
  row and Side `publish` after the kill and resume.
- PA6: ensure-step column with `has_column` guard; `set_approved(true)` writes `hand` in the same research transaction;
  `put_illustration`'s upsert does not name `approved_by`; the only `approved=1` writers are `set_approved` (→ `hand`)
  and the store method (→ `publish`); card `approved_by_publish = approved ∧ approved_by='publish'`.
- PA7: `drawingsLine` and the Check condition match §6 v27 word for word; the bridge's `illustrations_changed` also
  calls `previewsChanged(s)` (the `research_changed` path); header table row amended.
- Rows → tests: every row C1–C9 has a test at its boundary asserting the exact outcome; none couples to internals.
  Re-derived ID4 tests: none deleted; `id4_c8a`, `id4_c9b`, `id4_c12c` now send Side (needs check) only through the
  confirmation's approval, asserted by `by(p,1)` = (true, `publish`) or the frozen list; `id4_c7a` keeps the hand
  approval of Front distinct (approved_now 1).
- No provider call from `confirm` (store + events only); C6(e) confirms the count.
- H1 (approval only at the recorded confirmation), H4 (resume), H7 (`illustrations` is a core-neutral table; the shop
  stays in the adapter), H8 (commands map fields only); H2, H3, H5, H6 untouched. Guide 02/03/04 updated (§7A).
**Assumptions.** (1)–(4) are test-fixture choices; none contradicts book `08D` §25 or PA; reported to the owner in
plain words.
**Findings.** None blocking (B1–B4).
**Notes** (`backlog_corrections/CR42_publish_approves_drawings.md`): (1) `approved_by` read/written by inline SQL in
`actions.rs` rather than through `research::store`; (2) plan perimeter did not list the forced fixture/schema-list
edits (planning lesson); (3) `drawing_partition`'s duplicated `has_webp` / `webp_sha` match (cosmetic).
