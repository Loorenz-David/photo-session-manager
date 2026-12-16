---
plan: UCc_illustrator_accuracy
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: opus
---
# Handoff — UCc_illustrator_accuracy, implement r1

This session resumed from the first implement session, which hit a usage limit before writing a handoff. U1 was
already committed (`1b18c422`) and part of U2 was in `551db2d6`. I compared both with the plan's units and tasks and
kept all of it. I fixed one missing test import and built the rest of U2.

## What was built
- **Leaves and other repeated parts are placed by themselves more often.** The AI is now told how many parts to find
  ("Parts: extension — along the top, left to right — 2 expected"). Its answer matches when it names the side in its
  own words ("top, left to right" or "Top"), because only the first word of the side counts. When it sees one block
  where two or more parts are expected, the block is split by the owner's measured part lengths (42 and 50 cm give
  42:50 segments).
- **Measured values correct the AI's points.** A line in a view placed by rule (for example Width by Extent) with a
  value in cm gives the drawing's scale. With that scale, a line the AI placed (spots or example) that is more than 8 %
  off its measured value is corrected. A floor end is kept, otherwise the end farther from the piece's centre, and the
  other end moves to the measured length. A straight spots line with only one named end found gets the other end at
  the measured length. Points the owner placed by hand are never changed. Each change is logged
  `illustrator.measured`.
- **A centred drawing.** Every delivered drawing is cropped to its silhouette plus a 4 % border, so it sits centred in
  its frame. Drawings delivered earlier keep their canvas.
- **No drawing of the whole room.** When the piece cannot be cut out of the photo, nothing is sent to the AI. The run
  fails and the card says "Could not find the piece in the photo".
- **A backstop on position and size.** Before the AI check, the drawing's silhouette is compared with the photo's
  cut-out on the crop the drawing was made from. If the centre is off by more than 10 % or the fill differs by more
  than 25 %, the view needs a check ("The drawing's position or size differs from the photo"). No check call is made
  and the drawing is not retried.
- **Clearer setup words and an advice list.** The Views assistant's instruction gains three sentences: Extent for a
  chair's width, both named ends for a seat depth, and parts named as parts. A new tool command,
  `psm-research guide-advice --data-dir <dir>`, lists the owner's guide lines that differ from that advice. It
  writes nothing.
- Engine code (no app dependency): `spots::side_word`, `split_span`, `PartsQuestion.count`, `spots_input_text`;
  `measured.rs` (`scale_of`, `correct`, `complete`); `clear::crop_to_silhouette`; `backstop::placement_differs`.
  App code: `place::place_lines_measured` / `measure_lines`, `NO_PIECE_REASON`, `PLACEMENT_REASON`;
  `run::style_box`, `draw` (CS.1, CS.3) and the check unit (CS.2); `illustrator/advice.rs`; `guide::advice`.

## Tests → criterion rows
Each row has one behaviour test at the boundary the row names. Every assertion pins the row's exact outcome.

| Row | Test | Shape |
|---|---|---|
| C1(a) | `ucc_parts.rs` `ucc_c1a_name_and_side_first_word_match` | key `("extension","top")`, 2 parts by x: exact |
| C1(b) | `ucc_c1b_side_words_and_left_sorted_by_y` | keys top/top/left; left sorted by y: exact |
| C2 | `ucc_c2_spots_input_tells_the_count` | the full text, and with no question the old text byte for byte |
| C3(a) | `ucc_c3a_one_span_split_by_two_lengths` | 2 parts, split at x 0.4667 (4 decimals) |
| C3(b) | `ucc_c3b_one_length_and_a_vertical_span_of_three` | 1 part = span; 3 parts touching at 0.34 and 0.58 |
| C4(a–d) | `ucc_measured.rs` `ucc_c4a…`, `ucc_c4b…`, `ucc_c4c…`, `ucc_c4d…` | exact ends / `None` / floor kept / empty `Scale` and `None` |
| C5(a–b) | `ucc_c5a_one_end_found_completes_toward_the_centre`, `ucc_c5b_aligned_or_no_scale_is_not_completed` | b = (650, 560); `None` |
| C6(a–c) | `ucc_centre.rs` `ucc_c6a…`, `ucc_c6b…`, `ucc_c6c…` | 424 × 432 centred; 332 wide with white padding; unchanged |
| C7(a–c) | `ucc_c7a…`, `ucc_c7b…`, `ucc_c7c…` | `Some(Position)` / `Some(Fill)` / `None` |
| C8(a) | `ucc_accuracy.rs` `ucc_c8a_parts_answered_by_the_sides_first_word_are_placed` | 2 segments, origin model, not `needs_points` |
| C8(b) | `ucc_c8b_the_spots_question_tells_how_many` | input ends with "… — 2 expected" |
| C8(c) | `ucc_c8c_one_span_is_split_by_the_entries_lengths` | split at (0.20 + 0.60 × 42/92) × width ± 1 px, origin model |
| C9(a) | `ucc_c9a_a_seat_depth_20_percent_long_is_corrected` | end a kept, length = 20 cm × stored scale ± 1 px, origin model; one `kind=corrected` line |
| C9(b) | `ucc_c9b_a_seat_depth_with_one_end_found_is_completed` | b at 20 cm × scale along x, not `needs_points`; one `kind=completed` line |
| C9(c) | `ucc_c9c_human_points_win_over_the_measured_value` | a place run after Place points: human points and geometry unchanged, no `illustrator.measured` |
| C10(a) | `ucc_c10a_the_drawing_is_cropped_and_centred` | PNG = silhouette box + 2 × border; offset within ±0.005; `points_get` size equal |
| C10(b) | `ucc_c10b_a_drawing_delivered_before_keeps_its_canvas` | after a value recompose: same row, same `drawing_sha`, same bytes |
| C11 | `ucc_c11_a_failed_cutout_stops_the_run_before_any_call` | 0 calls; run `failed` with the error; view `failed` with that reason; no drawing row |
| C12(a) | `ucc_c12a_a_shifted_drawing_is_stopped_by_the_backstop` | calls = [style:1]; check `Backstop`, reason `PLACEMENT_REASON`; view `needs_check` |
| C12(b) | `ucc_c12b_the_unshifted_drawing_is_checked` | calls = [style:1, check:1]; check `Passed` |
| C13 | `ucc_c13_the_setup_call_gets_the_three_sentences` | the three sentences verbatim in the request's `instructions` |
| C14(a) | `ucc_advice.rs` `ucc_c14a_guide_advice_lists_the_lines_that_differ` | exactly the three lines; `guide-show` unchanged |
| C14(b) | `ucc_c14b_a_guide_that_follows_the_advice_has_none` | exactly the no-advice sentence |

No test in these files discharges no row. There are no unit tests outside the plan's Core mechanisms (U1's engine files test
only `side_word`/`split_span`, `measured::*`, `crop_to_silhouette`, `placement_differs` and the C2 text).

## Assumptions
1. **MV runs wherever model points are placed.** It runs inside `place::place_lines` and `settled_placements` (as
   `measure_lines`), so runs, value recompositions and Place-points recompositions all get it. Only runs log
   `illustrator.measured`.
2. **Which values count as cm.** A line's value counts in cm the way `lengths::entries_cm` reads it: a decimal field
   or a decimal list, summed over a sum line's fields. A legacy `dimension`-typed value (`{value, unit}`) gives no cm,
   so it gives no scale and no correction (the owner's lengths are decimal cm since E17). The split's entry lengths
   come from the same function.
3. **Ties and level ends.** MV.2's tie on "farther from the centre" keeps end `a`, as row C4(a) requires. In MV.3,
   when the centre is level with the found end, the missing end goes toward larger coordinates.
4. **The style crop's pixel box.** CS.2 crops the cut-out mask to `run::style_box`: the start of `style_rect`
   rounded down, the end rounded up, clamped to the mask.
5. **CS.3 covers every delivered PNG.** Both delivered attempts (`drawing_sha` and `other_sha`) and the code drawing
   (with the local drawing on) are cropped.
6. **How `guide-advice` reads guides.** Item types come from the shooting templates (`template_list`, in their
   order), and only the base guides are read (not guide-set overrides). A line's label is the dimension's label, else
   the field's, else the key. The width rule needs "width" in the label or key and neither may contain "seat" or
   "backrest". The seat-depth rule needs one of them to contain both "seat" and "depth". A data dir without a database
   is an error, and nothing is created.
7. **The test fakes answer the style call with the crop it was sent.** A recorded whole-photo drawing would now fail
   the fill backstop against the cropped mask, so the fake answers with the recorded drawing cut to its own style crop
   (`fakes::drawing_of_crop`). This is what the real call returns. It was the earlier session's choice and I kept it.

## Deviations
- **One file outside the plan's list:** `crates/research/src/fakes.rs` gains the public test helper
  `drawing_of_crop` (assumption 7).
- **The tracker actor is `opus`**, not the prompt's `codex`, because this session ran on Claude Opus 5.5.
- **Re-derived tests (old → new).** §8 declared the first three (`id2_c17b`, `id2_c18d`, `cr34_c14a`). The rest are
  forced by CS.1, CS.3, PM.3 and MV.5 and are listed here:
  - `id2_runs.rs` `id2_c17b_no_cutout_the_check_decides` (declared): old = style and check run, `to_check` → new = no call,
    run `failed`, view `failed` with `NO_PIECE_REASON`.
  - `id2_c18d_nothing_delivered_the_run_fails` (declared): reason `NO_CUTOUT_REASON` → `NO_PIECE_REASON`.
  - `cr34_parts.rs` `cr34_c14a` (declared): input ends "… left to right" → "… left to right — 2 expected".
  - `cr34_c16c_a_part_off_the_drawing_is_dropped`: old = 2 entries, 1 part dropped → "Found 1 extension, the field
    has 2". PM.3 now splits a single accepted part, so new = 3 entries, 1 dropped → "Found 2 extensions, the field
    has 3". The row keeps its meaning.
  - `cr34_c17b_a_parts_points_win`: pixel size old = the recorded canvas → new = the delivered size from `points_get`.
  - `id2_c15b_webp_values_and_geometry`: extent pixels old = recorded canvas → new = minus the crop origin
    (`crop_origin`).
  - `id2_c16a`, `id2_c16b` and `id2_after.rs` `id2_c25a`: sha old = `sha(answer)` → new = `delivered_sha(answer)` (the
    cropped PNG).
  - `id2_c17a_backstop_skips_the_check`: old cut-out = `table_main` (IoU < 0.5). That now trips the position/fill
    backstop first. New cut-out = the chair's silhouette turned 180° in its own box: same box, fill and centre,
    different shape, so the IoU backstop still decides.
  - `tweaked()` (id2_runs helper): the changed pixel moved from the corner (now cropped away) to the piece's centre.
  - `cr35_shape.rs` `cr35_c9b`: old = the second drawing differed by a white corner pixel → new = `tweaked(wide())`.
    The corner pixel is cropped away, which would give both views one PNG.
  - `cr39_beside_the_part.rs`: `SETUP_TEXT` gains MV.5's three sentences. Rows c4a, c4c, c6a, c6b and c9d: bench
    x 40 → 13, 359 → 332, width 400 → 346 (the crop's 13 px border).
  - `va5a_example_call.rs` `va5a_c3a`: the answer's fractions × the recorded size → × the delivered size
    (`points_get`).
  - `crates/testkit/tests/suite/illustrator/ic4_piece.rs` `ic4_c5c` was renamed from
    `…_draws_the_whole_photo` to `…_finds_no_piece`: old = the whole photo sent to style and the check runs → new = no
    style call, run and view `failed` with `NO_PIECE_REASON`.
  - Testkit styled helpers (`cr28_kept_views.rs` `full`, `cr41_lines_reach_drawings.rs`, `ic2_sets.rs`,
    `id2_commands.rs`, `id4_publish.rs`): the fake style answer goes from the recorded drawing to `drawing_of_crop` of
    it (assumption 7). These tests' outcomes are unchanged.
- **C12(a) fires on fill, not position.** The shifted recorded `sideboard_front` spans the whole canvas width, so the
  shift clips it and the centre moves only about 9 %. The row pins only the backstop outcome and its reason, and both
  hold.

## Files changed
U1 (`1b18c422`): `crates/illustrate/src/{backstop.rs, clear.rs, lib.rs, measured.rs (new), ports.rs, spots.rs}`,
`crates/illustrate/tests/engine/{main.rs, ucc_centre.rs (new), ucc_measured.rs (new), ucc_parts.rs (new)}`,
`crates/research/src/illustrator/place.rs` (the `count` field, to compile).

U2 (`551db2d6` + `69a1ca40`): `crates/research/src/fakes.rs`, `crates/research/src/illustrator/{advice.rs (new), mod.rs,
place.rs, run.rs, setup.rs}`, `crates/research-tool/src/{lib.rs, guide.rs}`, `crates/research-tool/tests/tool/{main.rs,
ucc_advice.rs (new)}`, `crates/research/tests/engine/{main.rs, ucc_accuracy.rs (new), cr34_parts.rs, cr35_shape.rs,
cr39_beside_the_part.rs, id2_after.rs, id2_runs.rs, va5a_example_call.rs}`, `crates/testkit/tests/suite/cr28_kept_views.rs`,
`crates/testkit/tests/suite/illustrator/{cr41_lines_reach_drawings.rs, ic2_sets.rs, ic4_piece.rs, id2_commands.rs,
id4_publish.rs}`, `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.

Closing commit: `docs/implementation/plans/UCc_illustrator_accuracy.md` (tracker line and Review log) and this
handoff.

No probe files: no mutation regime (flow §4), and nothing was applied and reverted.

## Checkpoint SHA
In order: U1 `1b18c422` · U2 partial (earlier session) `551db2d6` · U2 `69a1ca40` · closing docs: the commit that adds
this handoff (`CHECKPOINT (not approved): UCc_illustrator_accuracy tracker, review log, handoff`).

## Stamp
Run once on the tree of `69a1ca40`, one cargo command at a time, in the foreground. The workspace suite was run as
three package groups because the whole suite is close to the 10-minute command limit.
| Command | Result |
|---|---|
| `cargo test --workspace --exclude psm-testkit --exclude psm-research --no-fail-fast` | green (core 326, desktop 165, illustrate 12 + engine 153, infra 20, integrations 191 + 2, tool 36) |
| `cargo test -p psm-research --no-fail-fast` | green (lib 323, engine 744, 1) |
| `cargo test -p psm-testkit --no-fail-fast` | 2742 passed, **1 failed: `cr18_smooth_updates::cr18_c7c_an_app_that_does_not_quit_is_ended`**. This failure is pre-existing: an installer timing bound (7.7 s) on this Mac, already recorded red at UCb's approval. No file of this phase is near it. Re-run alone: still red, same reason. |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | 334 files, 2370 tests passed |

## Manual try-out
This uses the dev data `PSM_DATA_DIR=$HOME/psm-tape-dev`:
`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`. An OpenAI key is needed for steps 1–3.
1. Open an extending-table session whose Extended shot is taken and press **Redraw** on the Extended view. The leaves
   are placed by themselves more often. When the AI sees one block, it is split by your measured leaf lengths.
2. On dining chairs, set Width and Seat depth as decimal cm values, then press **Redraw**. Seat depth lands where your
   tape says. This needs a view whose Width line uses the Extent rule; the advice list in step 4 shows which views do
   not.
3. A new drawing sits centred in its square. A photo where the piece cannot be found says **Could not find the piece
   in the photo** (Failed, Redraw) instead of drawing the whole room.
4. In Terminal, run
   `cargo run -p psm-research-tool -- guide-advice --data-dir $HOME/psm-tape-dev`. It lists lines such as
   `Dining Chairs · Front · Width: use Extent (…)`. Change those lines in Settings › Views. The command itself changes
   nothing.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
