---
plan: IC2_guide_sets
role: review
round: 1
verdict: CHANGES_REQUESTED
state: OWNER_DECISIONS_PENDING
date: 2026-12-07
actor: opus
---
# Review: IC2 guide sets, round 1

**Verdict: CHANGES_REQUESTED.** Three blocking findings, all small:
- **B1-1:** an assumption contradicts 08D §5.2.
- **B2-1:** one criterion test cannot fail when its outcome is wrong.
- **B4-1:** the workspace suite is red from a test that has been failing since IC1.

The production code is otherwise correct: storage, `effective`/`marked`, set edits, cascades, `for_session`, the
illustrator and publish reads, GS.7 and the Settings screen all hold against the plan. One owner card is pending. It
concerns a contract-level consequence of GS.7 and is not a defect of the implementer.

Gate passed. The plan's Tracker line read `IMPLEMENTED`. Checkpoints `44943711` (U1), `173a1725` (U2), `f1d1e45b` (U3),
`6410660d` (close) and `73935203` (handoff SHA) are all in `git log`. Reviewed tree: `b3a3c8a2` (`73935203` plus the
runner's review prompt), with `git status --porcelain` clean before and after.

## ⚠ OWNER DECISIONS REQUIRED (1)

**Card 1: Should editing the guide redraw drawings that already exist?**
- **Question:** When you change a line in Settings → Dimensions, should drawings already made in other sessions follow
  the edit?
- **Story:** You move Width to the second row on Sideboards. The next time the app starts, every Sideboard drawing made
  since this update is redrawn with the new row, at no cost, and stays approved. That includes items already in the
  shop, which now show "Changed after publishing", and the next publish replaces their drawings. If the edit adds a
  "top of the back" line, each of those drawings makes one small spots call (about $0.003).
- **Branches:**
  - **(a)** Yes, everywhere. This is how it works now.
  - **(b)** Only items not yet published follow. Published ones stay as sent until you press Redraw.
  - **(c)** No. Edits apply to new drawings and to Redraw. Only a change of the set in use redraws, as the book says.
- **Recommendation:** (b). The drawings you are working on stay right, and the shop is never changed behind your back.
- **On silence:** (a) stays as built. The gate holds for any change.
- **Trace:** master plan illustrator §5 GS.7 (b); plan IC2 "An item type without sets behaves exactly as today";
  08D §16 item 6 last bullet; §6.5.

## Checks (run once, on `b3a3c8a2`, one cargo command at a time)

| Command | Result |
|---|---|
| `cargo test -p psm-core --lib dimension_guide` | 10 passed (C2(a)–(f) and IC1's). |
| `cargo test -p psm-testkit --test suite -- illustrator:: p01_storage_identity:: cr8_ cr10_set_orders cr20_set_photos` | 169 passed. This covers the template-rules stems that `rule_delete` and the set shots touch. |
| `cargo test -p psm-research --lib illustrator::` | 5 passed. |
| `cd apps/desktop && npx vitest run src/features/settings` | 47 files, 292 tests passed. |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0. |
| `cargo fmt --all -- --check` | Exit 0. |

The implementer's full-suite stamp stands for everything else. It ran on `6410660d`, and the code there is identical
to this tree. That stamp is red on `id2_after::id2_c27c` (B4-1). Typecheck, build and `npm test` are taken from that
stamp.

## Perimeter

`git show --stat` was run for each checkpoint and compared with the handoff's "Files changed". They match exactly: 11,
12, 15, 4 and 1 paths. The paths outside a unit's file list are all declared under Deviations, each with its reason:
- `infra/sqlite/guide.rs`;
- `domain/publish.rs` (`view_id`);
- `shot_groups` in core for U3;
- the `lib.rs` test `id2_c29c`;
- `id2_guide.rs` and `p01` (column lists);
- `l1_c13f` and `l3_c8c` (the `label` allowlists, with the same reasoning as ID2's entry).

There are no undeclared paths.

## Verified correct

- **Storage, GS.1:**
  - the four tables have exactly §4.9's columns;
  - the `sqlite_sequence` rows are seeded once at `GUIDE_SET_ID_BASE − 1`;
  - `lines_snapshot` is added by `ALTER … DEFAULT ''` when it is missing. A fresh open goes through the ALTER path
    too, because `ensure_illustrator_tables` creates `illustrations` without the column, so C1(a)'s fresh-dir test
    covers the upgrade path;
  - added ids are ≥ 2^40.
- **`effective` / `marked`, GS.2:**
  - left-out filtering, changed shot and spec, set additions after the Original's highest positions, and lines
    dropped when their view or dimension is not effective;
  - references follow the effective views;
  - a line hidden only through its view or dimension is not listed in `left_out` (C2(f) asserts this).
- **A set stores differences only.** `set_replace` writes change rows and added rows, never an Original row.
  `set_dimension_add` on a left-out Original dimension clears the change instead of adding a row.
- **Set edits, GS.3, GS.4:**
  - Original view rename in a set → `invalid_value`;
  - setting the Original's shot or spec clears the change;
  - SL.2, SL.3 and SL.4 are applied over the effective view;
  - the set's shot validity uses `mechanisms::template::effective(base, Some(rule))`, which drops left-out shots;
  - in the Original, a set-added shot is accepted;
  - a set of another item type → `invalid_value` (in `set_get`).
- **Cascades, GS.8:**
  - `dimension_guide::replace` deletes change rows on removed dimensions, lines and views, set lines on removed
    views and dimensions, and clears `detail_of`;
  - `template_rule_rows_delete` → `guide::set_delete` runs inside the `rule_delete` and `template_delete`
    transactions only. It never runs on `template_rule_save`, so editing a set never drops its guide changes;
  - set-added views' illustrations are deleted.
  - Probe: with the cascade, a new Original dimension that reuses a removed id is marked `original` in the set.
- **No second set choice.** `for_session` reads `session_view(..).rule_id`, and `rule_id` is filled from
  `template.rule`, the template's own choice. Nothing in the guide or the illustrator matches conditions.
- **Every illustrator guide read goes through `for_session`:** trigger, run, `illustrations_list`, Draw, Place points
  (set and reset), render, and the value and line redraws. The only direct read left is `reference_render` (a Settings
  reference drawing, not session-scoped). That is correct.
- **Publish, PB.1 and PB.3 amended.** `publish_illustrations` returns every illustration of the session.
  `effective_illustrations` keeps those of effective views, in effective view order. `drawing_partition` and
  `frozen_drawings` share it, so the confirmation and the upload agree. C8(a) proves that an added view is sent, and
  C8(b) proves that a left-out view is neither sent nor counted as "not checked".
- **GS.7:**
  - (a) reuses DI5.6 over the effective containers (C7(a));
  - (b) recomposes with no call and keeps approval, logging `reason=lines calls=0` (C7(b));
  - (c) a spots line with no answer queues one `place` run and writes the snapshot, and is not queued again
    (C7(c), two tests);
  - a `''` snapshot is left alone (C7(d));
  - the values path skips views outside the effective guide and rows whose lines differ.
- **Commands, U3.** The nine §4.6 commands are thin and registered in `specta_builder`, and `id2_c29c` covers
  `research_unavailable`. `dimension_guide_shots` puts the Original first, then the sets in priority order; a left-out
  shot is not in its set's group, and a replaced photo shows in the set's group (C9(a)).
- **Screen, U3:**
  - the set bar appears only with sets;
  - Changed and Added marks; faded Left out with Bring back;
  - × in a set calls Leave out with no dialog, while the Original keeps ID3's confirmation;
  - "Use the Original's" for shots and lines;
  - drag and move are hidden in a set;
  - the picker shows every group in the Original and only the set's own group in a set.

  The C10–C12 tests read the rendered screen and the service calls.
- **Assumptions** (other than B1-1) are consistent with the book and the plan. They go into the narrative at approval.
- **H1–H8:**
  - H1: publishing still requires confirmation;
  - H2, H5, H6: no change;
  - H3: only the existing illustrator compose is used;
  - H4: each set edit is one transaction (see the note on the place-run queue);
  - H7: the set tables follow the guide tables' existing pattern;
  - H8: the commands are thin.

  Tests use fakes only, and no secrets were seen. The guide (`02_architecture`, `04_change_impact`) is updated.

## Findings

**B1-1 · route: production · the GS.7 `place` run is queued even when automatic drawing is off.**
- **What is wrong.** The handoff's Assumptions say "The GS.7 `place` run for a new named spot is queued whatever the
  `auto` setting". `redraw_lines` (`crates/research/src/illustrator/actions.rs`) calls `queue_illustrate(…
  RunKind::Place …)` with no `auto` check. With `auto` off, a scan therefore starts a run and a spots call (a paid
  provider call) that the person never asked for.
- **Authority.** Book 08D §5.2: "`auto` … Off: only the card's **Draw** starts a run". The automatic paths beside it
  respect `auto`: DI5.2's trigger, and DI5.6's redraw after a source change.
- **Correction.** Queue the GS.7 `place` run only when `illustrator.auto` is on, as DI5.2 and DI5.6 do. With `auto`
  off, leave the illustration as it is: no run and no snapshot write. Draw or Redraw then composes it with the
  effective lines.
- **Files:** `crates/research/src/illustrator/actions.rs`. Optionally one App-boundary test in
  `crates/testkit/tests/suite/illustrator/ic2_sets.rs` (auto off → no `place` run, zero spots calls).

**B2-1 · route: production · C4(a)'s test cannot fail when the cascade is missing.**
- **What is wrong.** `ic2_c4a_original_removals_cascade_to_set` asserts only that `set_get` lists none of the
  removed entries and that `left_out` is empty. `marked` builds both from the Original's current entries alone, so
  dangling change rows are never visible there. Reviewer probe (test-only, reverted): with the three change rows
  re-inserted after the removals, both assertions still pass.
- **Why it matters.** The Original guide tables have no AUTOINCREMENT and reuse ids. In the same probe, a dimension
  added to the Original after Depth's removal took Depth's id 3 and showed up **Left out** in "Wide". The production
  cascade prevents this: the second probe gives `original`. The test does not prove it.
- **Authority.** Plan row IC2·C4(a): "the set rows on them are gone"; GS.8.
- **Correction.** Assert the stored outcome after the three removals. No `dimension_guide_set_changes` or
  `dimension_guide_set_lines` row of the set targets the removed ids; count them by SQL, as C4(b) does. Alternatively,
  assert the user-visible form: a dimension added to the Original after Depth's removal is marked `original` in the
  set. Production needs no change.
- **Files:** `crates/testkit/tests/suite/illustrator/ic2_sets.rs`.

**B4-1 · route: production · the workspace suite is red: `psm-research --test engine
id2_after::id2_c27c_render_highlight_without_numbers`.**
- **What is wrong.** The test counts "ink" pixels with every channel below 80 to tell the numbered render from the
  plain one. Since IC1 unit 1 (`b53194a6`, LS), numbers are drawn in `TEXT` `#5C5550` (92, 85, 80), so they are no
  longer counted. The failure predates IC2, which touched no render code: only the guide read in
  `illustration_render` changed, and it is identical for a session without sets. The implementer's stamp records it
  as the single remaining failure.
- **Authority.** flow.md §5 B4; master plan illustrator §4.9 LS colours.
- **Correction.** Count pixels near `TEXT` (a tolerance tight enough to exclude the drawing's palette blends, for
  example ±8 per channel) instead of `< 80`. Keep the assertion `numbered > plain`.
- **Files:** `crates/research/tests/engine/id2_after.rs`.

## Notes written to backlog

The notes are in `docs/implementation/backlog_illustrator/IC2_guide_sets.md`, the location the plan's Review mode
names; the illustrator track keeps its notes there. In short:
1. C3(f)'s "a shot Wide leaves out" input is a deleted shot.
2. The publish order (C8(a), and ID4's C8(a)) coincides with creation order.
3. C4(b) has no check that the added views' illustrations are deleted.
4. C2(f) uses `contains`, so "everything else original" is not exhaustive.
5. H4: the snapshot is written before the `place` run is queued, in a separate transaction.
6. A missing drawing file aborts the whole session scan when its lines differ.
7. Process: the closing `cargo test --workspace` ran in the background (§4A).
8. `mutate_set` reads the set's differences and writes them back in two separate store calls.
9. Plan lesson: GS.7's lines comparison does not know why the lines changed (see card 1).

## Lessons for the plans

- **GS.7 does not know why the lines changed.** "Checked on every scan" with a snapshot comparison fires on edits to
  the Original guide as much as on a change of set. Plan prose ("an item type without sets behaves exactly as today")
  and the Review-mode check assumed otherwise. A contract that keys on a derived snapshot should state every cause
  that can change it (card 1).
- **GS.7 is silent on `auto`.** A contract that adds an automatic run should state its `auto` gating explicitly, as
  DI5.2 and DI5.6 do.
- **A cascade row should name its observation point.** C4(a) said "the set rows on them are gone", but the read that
  would show them (`set_get`) is built so that dangling rows are invisible. Name the stored rows, or the reuse
  scenario, as the observation.

## Write perimeter (this session)

- Written:
  - this handoff;
  - `docs/implementation/plans/IC2_guide_sets.md` (Tracker line and one Review log entry);
  - `docs/implementation/backlog_illustrator/IC2_guide_sets.md` (new).
- No narrative, because the phase is not approved.
- No production code touched.
- Test-only probes:
  - two variations were appended to `crates/testkit/tests/suite/illustrator/ic2_sets.rs` and run (the C4(a)
    dangling-row and id-reuse probe, and the Original-edit redraw probe behind card 1);
  - each was reverted with `git checkout`, and `shasum -c` confirmed the file is byte-identical;
  - temp databases were created only inside the tests' own TestApp directories.
- No archgraph or other tool-recorded state.
