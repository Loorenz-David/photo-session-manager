---
plan: CR42_publish_approves_drawings
role: implement
round: 1
state: DONE
date: 2026-12-11
actor: codex
---
# CR42 — Confirming the publish approves the drawings — implement r1

The run started on Codex (Sol). Sol built both units and made the two unit checkpoints, then stopped at capacity
during the closing gate. Codex then ran out of usage, and the runner finished the session on Claude Opus. The Opus
session re-checked both checkpoints against PA1–PA8, made the tests assert each row's whole outcome, ran the closing
gate and closed the phase.

## What was built
- **Publishing no longer waits for Approve.** A drawing that is To check or Needs check and has its WebP is sent.
  Neither the approval nor the approval setting changes that (`mechanisms::illustrations::sendable(state, has_webp)`, PA1).
  Drawing, Needs points, Out of date and Failed are never sent and count as **not ready**. So does a To check or
  Needs check row without a WebP (`not_ready`). Removed views and views still waiting count as nothing.
- **The confirmation approves what it sends.** This happens inside the same transaction that freezes the publish
  (`StoreTx::illustrations_approve_for_publish`, `SqliteTx`, PA3). Each entry is read again by id:
  - dropped when the row is gone, has another WebP, or is no longer To check / Needs check;
  - kept unchanged when it is already approved;
  - otherwise approved (`approved=1, approved_by='publish', changed_at=<confirmation time>`).

  The kept list becomes `frozen_illustrations`. A refused confirmation writes nothing.
- **After the commit,** for each session that approved anything: the `IllustrationsChanged` event and the log line
  `publish.drawings_approved session=<id> approved=<n> flagged=<m>` (PA4). No session change is recorded.
- **Resume is unchanged** (PA5): upload and update read only the frozen list.
- **Who approved** (PA6): a new column `illustrations.approved_by` (ensure step). An approval by hand writes `hand`
  (research `set_approved`). The card has `approved_by_publish`, and the pill reads **"Approved by publishing"**.
  Unapprove works as before.
- **Publish window** (PA7): `Dimension drawings: 2 sent, 1 approved by this publish (1 flagged by the check)` /
  `… · 1 not ready, not sent`. Check shows when this publish approves any drawing or any drawing is not ready. A
  change to the drawings re-reads the open Publish window's counts (bridge `illustrations_changed` → kept
  `publishPreview`).
- The illustrator's `needs_approval` is no longer read by publishing (`IllustratorPublishDrawings::needs_approval`
  removed). The guide files were updated (02, 03, 04).

## Tests → criterion rows
| Row | Test | Shape |
|---|---|---|
| C1(a)–(d) | `psm-core` `mechanisms::illustrations::tests::id4_c6a_partition_of_every_state` (re-derived) | every state × WebP, exact `sendable`/`not_ready` |
| C2(a) | `id4_publish::id4_c7a_preview_counts_with_approval_on` | counts (2,1,1,0) |
| C2(b) | `id4_publish::id4_c7b_preview_counts_with_approval_off` | counts (2,2,1,0) |
| C2(c) | `cr42_publish_approves::cr42_c2c_not_ready_removed_and_waiting` (preview part) | counts (1,1,0,1) |
| C2(d) | `id4_publish::id4_c11b_no_key_no_drawing_no_message` | counts (0,0,0,0) |
| C3(a) | `cr42_c3a_confirmation_approves_only_side` (+ re-derived `id4_c8a`) | frozen = Front, Side, Back with their SHAs; Side (true, publish), Front/Back (true, hand); log line; Side card approved; event |
| C3(b) | `cr42_c3b_approval_setting_off_still_approves` | (true, publish); frozen [Front]; log `approved=1 flagged=0` |
| C3(c) | `cr42_c2c_not_ready_removed_and_waiting` (confirm part) | frozen [Front]; Front (true, publish); Side, Back not approved |
| C3(d) | `cr42_c3d_refused_confirmation_writes_no_approval` | `SuggestionsChanged`; both unapproved; no `publish_items` row; no log line |
| C3(e) | `id4_publish::id4_c9c_details_only_item_publishes_its_drawing` | details_only, counts (1,1,0,0), Done, Front (true, publish), no JPEG staged, list [Front] |
| C4(a), C4(b) | `cr42_c4a_c4b_store_rechecks_and_writes_only_kept` | kept [A,B], approved_now [A], flagged 0; A (1, publish, 77); B unchanged; C, D every column unchanged |
| C4(c) | `cr42_c4c_store_approval_rolls_back_with_caller` | Err; A approved 0, approved_by NULL |
| C5(a) | `id4_publish::id4_c9b_resume_after_a_kill_between_the_two_drawings` | Done; staged Front, Side, Back once each; one value; list; one `publish_items` row; Side (true, publish) |
| C6(a) | `id4_publish::id4_c9a_two_webp_uploads_two_files_two_ready_links` | 3 WebP, 3 `file_create`, 3 ready links |
| C6(b) | `id4_publish::id4_c10a_field_holds_front_then_back_and_the_damage_report_is_unchanged` | list = 3 links; damage report unchanged |
| C6(c) | `id4_publish::id4_c12c_unapproved_later_is_approved_by_publish_again` | Side unapproved → false; after publish (true, publish), frozen [F,S,B], no new WebP, no new value |
| C6(d) | `id4_publish::id4_c10c_no_sendable_drawing_leaves_the_shop_list` | counts (0,0,0,0); Done; frozen empty; nothing written; earlier list kept |
| C6(e) | `cr42_c6e_publish_makes_no_research_call` | `research_calls` and `illustrate` runs unchanged |
| C7(a) | `id4_publish_line.test.tsx` `id4_c7c_drawings_line_with_check_and_the_three_part_count` | exact text, Check → `#/session/9` + close, `Publish 6 + 2 + 2` |
| C7(b) | `id4_c7c_all_checked_shows_no_check_button` | `Dimension drawings: 2 sent`, no Check |
| C7(c) | `cr42_c7c_approved_now_and_not_ready` | exact text, Check |
| C7(d) | `cr42_c7d_only_not_ready` | exact text, Check, `Publish 8 images` |
| C7(e) | `id4_c7c_without_drawings_nothing_changes` | no line, no Check, `Publish 8 images` |
| C7(f) | `cr42_publish_bridge.test.tsx` `cr42_c7f_illustrations_change_refreshes_only_the_kept_matching_preview` | `[9]` read once more, `[4]` not |
| C8(a) | `cr42_c8a_card_reports_the_confirmation_approval` | Side approved + by publish; Front/Back approved, not by publish |
| C8(b) | `cr42_c8b_hand_approval_after_unapprove` | Side approved, not by publish (`hand`) |
| C8(c) | `cr42_c8c_no_call_redraw_preserves_approval_origin` | Side WebP differs; approved + by publish |
| C9(a)–(c) | `cr42_card.test.tsx` `cr42_c9a_…`, `cr42_c9b_…`, `cr42_c9c_…` | pill text/tone, Unapprove offered; `Approved`; `illustrationUnapprove(5)` once |

Every test in the new files maps to a row. The re-derived ID4 tests still assert that a Needs check drawing reaches
the shop only through an approval: Side is approved by the confirmation in `cr42_c3a`, `id4_c9b` and `id4_c12c`.

## Assumptions
1. C4's row B is approved through `api().approve`, which writes `hand`, instead of by SQL. The stored outcome is the same.
2. `cr42_c2c` carries C2(c) and C3(c) (same world, confirmation after the preview). `cr42_c4a_c4b` carries C4(a) and C4(b).
3. C8(c) changes Height through the attributes service plus one research turn (the `set_width` pattern on `custom.height`).
4. The `by(p, i)` fixture also returns `changed_at`, because C4(b) needs it.

## Deviations
1. Two pinned schema lists outside the declared perimeter gained the new `approved_by` column. This adds a column
   and changes no behaviour: `illustrator/id2_guide.rs` `id2_c1a` and `p01_storage_identity.rs` `c1a` (the closing
   gate found the second).
2. The re-derived test `id4_c12c` was renamed to `…_unapproved_later_is_approved_by_publish_again`, because the old
   name said "left out", which is now false. The `id4_c12c` prefix is kept.
3. The `id4_publish.rs` fixtures are now `pub(super)` so the new file can reuse them.

Re-derivations (old → new outcome):
- `id4_c6a`: approval-based partition → WebP-based.
- `id4_c7a`: (1 sent, 1 unchecked) → (2,1,1,0).
- `id4_c7b`: (1,1) → (2,2,1,0).
- `id4_c8a`: frozen [Front, Back] → [Front, Side, Back].
- `id4_c9a`: 2 WebP / 2 links → 3 / 3.
- `id4_c9b`: Front, Back → Front, Side, Back, plus Side approved by publish.
- `id4_c9c`: approved by hand → unapproved after the first publish, then approved again by the details-only confirmation.
- `id4_c10a`: list [F, B] → [F, S, B].
- `id4_c10c`: Front waiting for Approve → Front removed.
- `id4_c11b`: two counts → four.
- `id4_c12b`: 3 staged → 4.
- `id4_c12c`: an unapproved drawing left out → approved again and sent.
- `ic2_sets` ~1430/~1490: `drawings_not_checked` → `drawings_not_ready`, still 0.

## Files changed
- **U1 (`b6b96d82`):**
  - `apps/desktop/src-tauri/src/commands/publish.rs`
  - `apps/desktop/src/features/conversations/__tests__/cr30_conversations_labels_publish.test.tsx`
  - `apps/desktop/src/features/publish/PublishPopover.tsx`
  - `apps/desktop/src/features/publish/__tests__/cr42_publish_bridge.test.tsx`
  - `apps/desktop/src/features/publish/__tests__/id4_publish_line.test.tsx`
  - `apps/desktop/src/lib/query/bridge.ts`
  - `apps/desktop/src/services/bindings.ts`
  - `crates/core/src/domain/publish.rs`
  - `crates/core/src/mechanisms/illustrations.rs`
  - `crates/core/src/ports/store.rs`
  - `crates/core/src/services/publish.rs`
  - `crates/infra/src/sqlite/ensure.rs`
  - `crates/infra/src/sqlite/store.rs`
  - `crates/integrations/src/lib.rs`
  - `crates/research/src/illustrator/actions.rs`
  - `crates/testkit/tests/suite/illustrator/{cr42_publish_approves.rs, ic2_sets.rs, id4_publish.rs, mod.rs}`
- **U2 (`43740692`):**
  - `apps/desktop/src-tauri/src/commands/illustrations.rs`
  - `apps/desktop/src/features/workspace/DimensionCard.tsx`
  - `apps/desktop/src/features/workspace/__tests__/cr42_card.test.tsx`
  - 12 workspace test fixtures, each given `approved_by_publish: false`: `cr27_page_view`, `cr29_views_in_client`,
    `cr34_parts_points`, `cr35_frame_shown`, `cr37_not_on_this_piece`, `ic1_large_view`,
    `ic4_drawings_with_session`, `ic4_place_points`, `ic4_tap_piece`, `id2_dimensions_strip`,
    `id3_place_send_keep`, `id3_strip`
  - `apps/desktop/src/services/bindings.ts`
  - `crates/research/src/illustrator/{actions.rs, api.rs}`
  - `crates/testkit/tests/suite/illustrator/cr42_publish_approves.rs`
  - `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`
- **Closing (`43a7a9d9`):**
  - `crates/core/src/services/publish.rs` (`drawing_partition` written as one match; same behaviour)
  - `crates/testkit/tests/suite/illustrator/{cr42_publish_approves.rs, id4_publish.rs, id2_guide.rs}`
  - `crates/testkit/tests/suite/p01_storage_identity.rs`
  - `docs/implementation/plans/CR42_publish_approves_drawings.md` (tracker line, Review log)
- This handoff (committed by the runner).
- No mutation probes. No architecture-graph delta.

## Checkpoint SHA
1. U1: `b6b96d82410505c52139c5795a19326c34e3d90a`
2. U2: `43740692acd4e4d6b57f2baef9af2af316aeb2b8`
3. Closing: `43a7a9d9` (on a clean tree for the declared paths)

## Stamp
- `cargo test -p psm-core --lib mechanisms::illustrations`: 1 passed.
- `cargo test -p psm-testkit --test suite -- illustrator::cr42_ illustrator::id4_publish:: illustrator::ic2_sets:: cr32_query_plans:: illustrator::id2_guide::`: 88 passed.
- `cd apps/desktop && npm run build`: passed. `cargo test -p psm-desktop export_bindings`: passed, `bindings.ts` unchanged.
- `npx vitest run src/features/publish src/features/conversations src/lib/query src/features/workspace`: 431 passed.
- **Closing gate** (one command at a time; the full suite was split per crate group to stay under the 10-minute limit):
  - `cargo test --workspace --no-fail-fast --exclude psm-testkit`: 0 failed, 5 min 53 s. The three Vision tests passed this time.
  - `cargo test -p psm-testkit --no-fail-fast`: 2,328 passed, 1 failed (`p01_storage_identity::c1a_open_creates_all_domain_columns`, a pinned column list missing `approved_by`), 7 min 48 s. `cr18_smooth_updates` passed.
  - After the fix, `cargo test -p psm-testkit --test suite -- p01_storage_identity::`: 20 passed.
  - `cargo clippy --workspace --all-targets -- -D warnings`: clean.
  - `cargo fmt --all -- --check`: clean.
  - `npm run typecheck`: clean.
  - `npm test`: 294 files, 2,113 passed.

## Manual try-out
On the work Mac, with real data and Shopify connected:
1. Open an unpublished session with two drawings, one To check and one Needs check. Approve neither.
2. Open Review & publish. The window says "Dimension drawings: 2 sent, 2 approved by this publish (1 flagged by the
   check)", with a Check button.
3. Click Check: the session opens on its drawings. Open Review & publish again and confirm.
4. Both drawings show "Approved by publishing". The shop's dimension drawings field has both.
5. On a session with a drawing that still needs points, the window says "… · 1 not ready, not sent". After the
   publish, that drawing is not approved and not in the shop.
6. Unapprove a drawing: it goes back to To check (or Needs check). Approve it by hand: it says "Approved".
7. Remove a drawing and publish again: it is not sent, and the others stay.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
