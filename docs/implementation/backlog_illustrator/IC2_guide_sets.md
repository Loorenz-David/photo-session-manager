# Backlog — IC2_guide_sets (reviewer notes; none blocks)

- **2026-12-07 r1 · C3(f)'s "a shot Wide leaves out" input is a deleted shot.**
  - `ic2_c3f` removes the added shot with `rule_shot_remove`, so the second input is a shot that no longer exists
    anywhere. The left-out predicate is therefore not discriminated.
  - Production is right: `set_valid_source` uses `mechanisms::template::effective`, which drops left-out shots.
  - The UI never offers such a shot: C9(a) proves a left-out shot is not in its set's group.
  - Cheap to tighten: leave out shot 2 with `rule_shot_set(.., left_out: true)` (as C9(a) does), then set Side → shot 2.
- **2026-12-07 r1 · the publish order is not discriminated.**
  - In C8(a), Front and Top are created in id order, and the effective order is the same. ID4's C8(a) has the same
    property.
  - Reordering by the effective guide is structurally right: `effective_illustrations` iterates `guide.views`.
  - No test would notice ordering by illustration id instead. Reorder the views after drawing them to make the order
    the only reason.
- **2026-12-07 r1 · C4(b) does not check that the added views' illustrations are deleted.**
  - `set_delete` does delete them (read).
  - An orphan would never be listed or sent, because cards and publish read the effective guide, so this is low risk.
- **2026-12-07 r1 · C2(f) uses `contains`; C2(e) starts from a single change.**
  - C2(f): "everything else `original`" is checked for Front only. A duplicate or contradictory mark for another entry
    would stay green.
  - C2(e) starts from one spec change rather than from (d)'s whole set.
  - Both are low risk: `marked` emits exactly one mark per entity (read).
- **2026-12-07 r1 · H4: the snapshot is written before the `place` run is queued.**
  - In `redraw_lines`, the snapshot write and the queue are two transactions.
  - After a crash between them the view is never queued again: the snapshot now equals the guide. Redraw recovers it.
  - Swapping the order would risk a second queue instead. One transaction for both would be exact.
- **2026-12-07 r1 · a missing drawing file aborts the whole session scan.**
  - When lines differ, `redraw_lines` reads the stored drawing PNG with `?`. If that file is gone, `scan_session`
    returns an error, logs a warning, and skips the rest of that session's scan, the trigger included.
  - The same is true of `redraw_values` today. Guide edits (card 1) make it reachable for old sessions.
  - Skipping the row (`continue`) would contain it.
- **2026-12-07 r1 · process: the closing `cargo test --workspace` ran in the background.**
  - The implementer recorded the reason: the session's 10-minute foreground limit is shorter than the suite.
  - flow §4A says "never in the background". The orchestrator may want to align the runner's limit or the rule.
- **2026-12-07 r1 · `mutate_set` reads and writes in two separate store calls.**
  - It reads the set's differences with `dimension_guide_set_get`, then writes them back with
    `dimension_guide_set_replace`.
  - Two edits of one set at the same moment could lose one. With a single operator this is low risk.
- **2026-12-07 r1 · plan lesson: GS.7's lines comparison does not know why the lines changed.**
  - It fires on Original guide edits for every item type, sets or not (reviewer probe). Existing drawings are
    recomposed and published items become "Changed after publishing".
  - Owner card 1 in the r1 review handoff.
- **2026-12-07 r2 · C4(a)'s `dimension_guide_set_lines` count has no non-zero before-count.**
  - The plan's input gives "Wide" no set lines on the removed view or dimension, so the count asserts 0 with no
    before-count.
  - The row already discriminates through the change rows (3 → 0). A set line on Side in the fixture would make the
    lines half bite too.
