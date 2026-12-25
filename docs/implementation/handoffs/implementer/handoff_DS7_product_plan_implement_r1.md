---
plan: DS7_product_plan
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: opus
---

# DS7 implementer handoff

This replaces the handoff of an earlier run that stopped before building anything. The prompt names the actor `codex`; this
session was Claude Opus.

## What was built

- **One plan per product.** The drawings of a session share one scale and stand on the drawing sheet: a 1600 × 1600 PNG,
  feet on one line, top views centred. The extended table has its own scale.
- **A drawing changes exactly when something it shows or is sized by changes.** A new depth changes the side and the top and
  leaves the front as it was. Approval stays and nothing is paid.
- **All together or not at all.** The drawings of a session are written in one transaction. A value typed while they are
  being composed is the one delivered.
- **Existing sessions.** At the first start, unpublished sessions move onto the sheet by themselves, with no call. Published
  sessions stay as they are, also after a guide change. When a value, a point, a framing or a drawing of one changes, all its
  drawings go onto the sheet together and it says "changed after publishing". While a publish is under way nothing moves; it
  happens when the publish ends.
- **Too many lines.** A drawing whose lines fit at no scale gets the card state `too_many_lines`, is not ready to publish,
  and does not make the others smaller.

Code: `illustrator/sheet_plan.rs` (plan, key, compose, store). The scan, the hand actions and a run's result all go through
its `recompose`. `ResearchObserver` asks a session again when its publish ends.

## Tests → criterion rows

| Row | Test |
|---|---|
| C1 | `ds7_plan::ds7_c1a_…`, `ds7_c1b_…` (file pixels) |
| C2 | `ds7_c2a_depth_moves_side_and_top_and_leaves_the_front` |
| C3 | `ds7_c3a_…` (database trigger; includes a straightened view and a second scan), `ds7_c3b_…` (placed end on a known mark, A15), `ds7_c3c_…` (hand action under an open run, A7) |
| C4 | `sheet_plan.rs` unit tests `ds7_c4a_…` to `ds7_c4e_…` |
| C5 | `ds7_c5a_a_value_written_while_composing_is_the_one_delivered` |
| C6 | `ds7_c6a_…`, `ds7_c6b_…` |
| C7 | `ds7_c7a_…`, `ds7_c7b_…` |
| C8 | `ds7_c8a_…`, `ds7_c8b_…`, `ds7_c8d_…`; (c) testkit `sheet/ds7_after_publish.rs`, two tests: publish done, publish cancelled |
| A18 | `sheet/fit.rs` `ds7_a18_a_straightened_piece_has_no_dark_rim` (seen red before the fix: 8 488 wrong pixels) |

No red baseline was captured for C1–C8: the code was written before the tests. Only the A18 test was seen failing first.
C8(c) proves the behaviour through the app's events; it does not show which of the events at a publish's end caused it.

## Older tests changed (declared re-derivations)

| Test | Old outcome → new outcome | Book |
|---|---|---|
| `cr35_shape` C4a–d, C8a | file in the setting's shape → always the 1600 × 1600 sheet | MC-DI13 |
| `cr35_shape` C5a | same outcome; its size helper reads the PNG | MC-DI13 |
| `cr35_shape` C7a, C7b (renamed), C8a (renamed) | a shape change recomposes once → recomposes nothing | MC-DI11 (the shape is not in the key) |
| `cr35_shape` C9a, C9b | a shape change is what waits / is skipped → a width change is | MC-DI11 |
| `cr35_shape` C7c, C8b | checked, unchanged | |
| `cr36_lines` C20a–c, C21a, C21b | same outcomes; the old-drawing stand-in now has no sheet key and is a WebP | MC-DI11 "NULL" |
| `cr37_nothing_to_draw` C7a–c | same outcomes; the stand-in has no sheet key (C7c: comment only) | MC-DI11 |
| `cr39_beside_the_part` C7c (renamed) | a published session is recomposed by a guide change that also moves the distance → untouched | MC-DI11 "Published sessions" |
| `cr40_cut_at_crossings` C5a–c | layout version 3 → 4; stand-in without a key | MC-DI11 |
| `id2_runs` C15a, C15b, `id2_after` C21a, C22a, C23c | delivered `.webp`, long edge 1600 → `.png`, 1600 × 1600 (shared `webp_path` helper) | MC-DI13 |
| `uce_framing` C4d, C5a–c | the file's shape shows the turn → the framed drawing's shape and the sheet's bytes do | MC-DI13 |
| `va5a_example_call` `va5b_carried_2` | new picture → new key (a lone line takes row 0 whatever its row) | MC-DI9 "without holes" |
| testkit `sheet/ds5_files` C1a, C2a, C3a, C4a, C7a | same outcomes; the WebP is made as an older build left it (`old_webp`); helpers opened to DS7's file | MC-DI13 |
| testkit `sheet/ds5_files` C6a, C6b | redraw gives WebP → PNG | MC-DI13 |
| testkit `id4_publish` C8a, C9a, C9b, C9c, C12d; `cr42` C2c, C3a, C3b, C4a, C4c; `ic2_sets` C8a | `webp` names and types → `png` | MC-DI13 |
| testkit `id4_publish` C12a, C12b | a width change redraws and re-sends Front alone → all three views | MC-DI11 (the width sizes them) |
| testkit `cr42` C8c | redrawn while the publish runs → when it ends | MC-DI11 "under way" |
| testkit `ds6_ready` C7 (publishing) | same outcome, counts PNGs | MC-DI13 |
| testkit `ds6_ready` C8 (published, old layout) | same outcome, with an old-layout stand-in | MC-DI12 exception |
| testkit `ic2_sets` `cr33_c2b` | a guide change recomposes a published session without the spot → does nothing; the next value change does it, still with no paid run | MC-DI11 |
| testkit `ic2_sets` `ic2_c7d` (renamed) | an old drawing without a line snapshot is left alone → goes onto the sheet at the next scan, no call | MC-DI11 |
| testkit `uce_frame` C2a, C6 | as `uce_framing` | MC-DI13 |

`cr41` C1c, `ucf_drawings` and `cr28_kept_views`, named as likely by the plan, pass unchanged.

## Measurements

- **A9, one product of three drawings.** Release build: 184 ms when all three are composed, 1 ms when nothing changed.
  Start-up: 187 ms for a session that moves onto the sheet, 1 ms for one with nothing to do, so roughly 0.2 s per old
  unpublished session at the first start only. Unoptimised development build: 4 s and 2 ms. A start-up with many sessions was
  not measured; in a development build it takes about 4 s for each old session, once.
- A crowded view (12 rows) made the search slow because the uncrowded view was drawn first at every scale. Asking the view
  with the most lines first took the DS7 tests from 166 s to 25 s. The answer is the same.
- **PNG size:** 17 to 23 KB on three recorded drawings. None is near 2 MB.
- **A18, the dark rim.** Not there on three level drawings, but there on the same drawings straightened by 2° (about 1 400
  dark grey pixels on the sideboard front). Fixed in `sheet/fit.rs`: colours are weighted by alpha in the resize. No dark
  pixel is left on any of the six sheets, and outlines keep their own colour more evenly. `backlog.md`'s DS3 note (2) and
  DS4 note (1) can be closed.

## Assumptions

1. The same scale by formula and by search gives different keys, because PC-5 writes them differently. Harmless: a search
   only answers below `s0`.
2. An action or a run result that cannot be composed at that moment is stored with `''`, keeps the old file, and is composed
   when the open run or the publish ends.
3. A view whose drawing file cannot be read stays as it is, with a warning, and the others go on (as CR35 C9b).
4. The backend sends "Too many lines to fit the sheet" as the card's `reason`. The window has no words of its own for
   `too_many_lines` until DS10.

## Deviations

- `place::layout_outdated` had no caller left and is removed.
- The closing gate ran in three parts (all crates but two, `psm-research`, `psm-testkit`) because of the 10-minute limit on a
  command. Together they are the whole workspace.
- After the gate, one type alias was added in `ds7_plan.rs` for clippy; clippy, fmt and the DS7 engine tests were run again.
- **A refused command.** One Bash call that edited this file, ran `git add` and `git commit`, and ended with
  `rm -rf /tmp/ds7_sheets /tmp/ds7_*.py /tmp/ds7_plan.keep.rs /tmp/keepcheck.rs` was refused as a whole ("Permission to use
  Bash with command … has been denied"), with no reason. The `rm` was not asked for and was dropped: those scratch files stay
  in `/tmp`. The commit was then submitted once on its own, in the form the prompt gives.

## For the reviewer and later phases

- Until DS9, a drawing that was asked for and is not composed yet (`''`) can still be published with its old file.
- `shape_seen`, the `export_shape` column and the setting still exist and change no delivered drawing (DS8).
- On the recorded sideboard front the body is transparent, not filled: its fill is so light that the older `clear_white`
  rule takes it for background. This is not from DS7 and shows only on a coloured page.
- `crates/infra/src/sqlite/ensure.rs:498` still names `redraw_shape` in a comment; the file is outside the perimeter.

## Files changed

- `crates/research/src/illustrator/`: `sheet_plan.rs`, `place.rs`, `actions.rs`, `run.rs`, `trigger.rs`, `api.rs`, `sizes.rs`
- `crates/integrations/src/lib.rs`, `crates/illustrate/src/sheet/fit.rs`
- `crates/research/tests/engine/`: `ds7_plan.rs` (new), `main.rs`, `cr35_shape.rs`, `cr36_lines.rs`,
  `cr37_nothing_to_draw.rs`, `cr39_beside_the_part.rs`, `cr40_cut_at_crossings.rs`, `id2_runs.rs`, `uce_framing.rs`,
  `va5a_example_call.rs`
- `crates/testkit/tests/suite/sheet/`: `ds7_after_publish.rs` (new), `mod.rs`, `ds5_files.rs`
- `crates/testkit/tests/suite/illustrator/`: `cr42_publish_approves.rs`, `ds6_ready.rs`, `ic2_sets.rs`, `id4_publish.rs`,
  `uce_frame.rs`
- `docs/guide/02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md`
- `docs/implementation/plans/DS7_product_plan.md` (Tracker, Review log), this handoff

`store.rs` was in the plan's perimeter and is not changed. No mutation probes were made.

## Checkpoint SHA

The commit that contains this file (`git log -1 -- <this file>`); a commit cannot name its own SHA.

## Stamp

| Command | Result |
|---|---|
| `npm run build` | passed |
| `cargo test --workspace` in three parts, `--no-fail-fast` | all crates green except `psm-testkit`'s suite: 3 054 passed, 106 failed |
| the 15 failed modules, each run alone | all pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed (second run, after the alias) |
| `cargo fmt --all -- --check` | passed |
| `npm run typecheck`, `npm test` | passed, 2 678 tests |

The 106 failures are in `p42`, `p43`, `p45`, `p46`, `p48`, `p49`, `p50`, `p51b`, `p53`, `p54`, `p55`, `p57`, `p60`, `p63` and
`ucn_settings_log`. `p42` (`c3a_restarts_at_bounded_offsets`) and `p43` (`c7b_port_reopens_in_place`) are outside master
plan §7's list; DS3's stamp also saw `p43`. Both are waits that did not settle in time with the full suite running.

## Manual try-out

The app was not started in this session. To try it, in the development app:

1. Open an unpublished session with two or three drawings. After the start they are on the sheet: the same scale, feet on one
   line, still approved.
2. Change the depth. The side and top change within seconds; the front does not.
3. Open a published session. Its drawings are as before. Change its width: all its drawings change together and it says
   "changed after publishing".

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
