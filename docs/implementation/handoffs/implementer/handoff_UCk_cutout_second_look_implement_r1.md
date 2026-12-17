---
plan: UCk_cutout_second_look
role: implement
round: 1
state: DONE
date: 2026-12-17
actor: opus (Claude Opus 5.5; runner fallback, Codex out of usage)
---
# Handoff — UCk_cutout_second_look, implement r1

## What was built
**For the owner:** when a drawing's cut-out finds nothing inside the photo's framing (typically because you stood at
the side of the shot and were the only object found), it now looks again at the framed area alone, finds the piece
there, and puts it back on the whole photo. The drawing then goes ahead as usual, with no extra paid call. Only when
this second look also finds nothing does the drawing fail with "Could not find the piece in the photo". The run's
step says which look found the piece ("…found on the framed area"). A log line `illustrator.second_look` records
each second look. Shots where you were not in the picture draw exactly as before.

**Technically (U1, one unit):**
- `crates/illustrate/src/cutout.rs`: `NO_FOREGROUND`; `FakeCutout::by_size` (answers by the input image's size) and
  `received()` (input sizes in call order); every constructor records; `Cut` derives `Debug`.
- `crates/illustrate/src/framed.rs` (new): `Look`, `Looked`, `NotFound`, `framed_box` (the research crop's pixel
  rule), `cut_with_second_look` (SL.1–SL.4).
- `crates/illustrate/src/mask.rs`: `Mask::placed`.
- `crates/illustrate/src/vision.rs`: the literal replaced by `NO_FOREGROUND` (only change).
- `crates/research/src/illustrator/run.rs`: `Runner::cutout` runs the second look (scratch PNG from `temp_path`,
  removed after), outputs `look` / `framed_seen`, step words of master plan §4.2, the `illustrator.second_look` line,
  `PIECE_RULE = 2`.
- Guide: `02_architecture.md` (the cut-out's two looks), `04_change_impact.md` (appended), `05_working.md` (log line,
  step words).

## Tests → criterion rows
| Row | Test | Shape as the row specifies? |
|---|---|---|
| UCk·C1(a) | `crates/illustrate/tests/engine/uck_second_look.rs` `uck_c1a_person_outside_framing_finds_piece_on_framed_area` | yes: `Framed`, 320 × 200 mask, bbox (120,60)–(199,179), `Framing`, seen 1, received `[(320,200),(160,200)]` |
| UCk·C1(b) | `uck_c1b_tap_inside_framing_wins_on_the_framed_area_and_a_tap_outside_is_dropped` | yes: tap (0.45,0.5) → `Tap`, mask = piece placed; tap (0.1,0.5) → `Framing` |
| UCk·C1(c) | `uck_c1c_first_look_inside_framing_needs_no_second_look` | yes: `Whole`, mask == inside, received `[(320,200)]` |
| UCk·C1(d) | `uck_c1d_no_framing_or_whole_photo_framing_has_no_second_look` | yes: both cases `Cutout(NO_FOREGROUND)`, `framed_seen None`, one input |
| UCk·C1(e) | `uck_c1e_nothing_or_a_wrong_size_mask_on_the_framed_area_finds_no_piece` | yes: both `NothingInFrame{seen:1}`, `Some(0)` |
| UCk·C1(f) | `uck_c1f_another_cutout_error_has_no_second_look` | yes: `Cutout("perform: busy")`, `None`, one input |
| UCk·C2(a) | `crates/illustrate/src/framed.rs` `tests::uck_c2a_framed_box_uses_the_crop_pixel_rule` | yes: the three exact boxes |
| UCk·C2(b) | `crates/illustrate/src/mask.rs` `uck_tests::uck_c2b_placed_copies_only_set_pixel` | yes: 10 × 10 with only (6,6) |
| UCk·C3(a) | `crates/testkit/tests/suite/illustrator/uck_second_look.rs` `uck_c3a_person_at_the_side_the_framed_area_finds_the_piece` | yes: run finished with a drawing (card `to_check`/`needs_points`), `look framed`, `by framing`, `seen 1`, exact step, 1 style call, 1 check call |
| UCk·C3(b) | `uck_c3b_the_stored_mask_is_the_piece_on_the_whole_render` | yes: whole render size, bbox = piece bbox + (x0, y0), bytes = placed piece |
| UCk·C3(c) | `uck_c3c_nothing_on_the_framed_area_either_fails_as_before` | yes: no style call, run `failed`, card `failed` with `NO_PIECE_REASON`, `framed_seen 0`, exact step |
| UCk·C3(d) | `uck_c3d_a_first_look_inside_the_framing_is_today_s_cut` | yes: `look whole`, today's step, received one input |
| UCk·C4 | `uck_c4_one_log_line_per_second_look` | yes: exact line for found / nothing, none for a first-look success |
| UCk·C5 | `uck_c5_redraw_of_a_failed_view_now_draws` | yes: failed view → fake switched → Redraw → second run `draw` finished, card `to_check`/`needs_points`, reason not `NO_PIECE_REASON` |

Every test in the three new test files is in this table. Re-derived (master plan §8):
`crates/testkit/tests/suite/illustrator/ic4_piece.rs` `ic4_c5c_framing_around_nothing_finds_no_piece` (output gains
`"framed_seen": 0`; step gains ", nor on the framed area (0 seen)"). Tests comparing a whole successful cut-out output
(would gain `"look":"whole"`): none found.

Red baseline: **not captured**. The first runner attempt (Codex Sol, stopped at capacity) had already left
uncommitted production edits in the tree before this session started, so there was no clean "before" to run against.

## Assumptions
- A1 The scratch copy is a PNG at `temp_path()` with its extension changed to `.png` (the image library and Vision
  read the format from the extension; `temp_path` ends in `.jpg`). It is removed when the unit ends, found or not.
- A2 The render's size for `framed_box` is read from the render (as today). The crop is cut from the decoded render.
- A3 If the first look found no object at all and the second also found nothing, the step is the first error's text
  plus ", nor on the framed area (m seen)", the same suffix §4.2 uses for the "no object inside the framing" case.
- A4 A tap inside the framing is mapped into the box in pixel terms. On the plan's fixture this equals the normalised
  mapping (0.45 → 0.4).
- A5 `framed_box` also clamps the box start to the last pixel, so a degenerate framing at the photo's edge gives a
  1-pixel box, not an empty one. It matches `crop_of` everywhere `crop_of` makes a non-empty crop.
- A6 Any second-look error other than "no object inside the framing" (a Vision failure, a wrong-size mask) counts as
  `framed_seen: 0`. If the crop can't be written or the render can't be opened, `framed_seen` is `null`: no second
  look ran and no log line is written.
- A7 (tests only) The app rows save the framing as shape `free`. The square fixture photo refuses a half-width
  framing with shape `original`. The fake styled drawing is drawn from the piece's own crop, so the backstop passes
  with one style call and one check call. The `sideboard_front` fixture drawing's square canvas never matches a wide
  framed-area piece on position and fill.

## Deviations
None from the plan's names, rows or perimeter. `ic4_piece.rs` helpers are `pub(super)` rather than `pub(crate)`
(both siblings sit in `illustrator/`): `fixture`, `logged`, `S.shots`, `S.front`, `db`, `illustration`, `runs`,
`cutout_of`, `mask_bytes`, `cutout_steps`. One added type alias `cutout::SizedAnswers` (clippy `type_complexity`).

## Files changed (write perimeter)
Unit checkpoint `5862105a`:
- `crates/illustrate/src/cutout.rs`, `crates/illustrate/src/framed.rs` (new), `crates/illustrate/src/lib.rs`,
  `crates/illustrate/src/mask.rs`, `crates/illustrate/src/vision.rs` (the constant only)
- `crates/illustrate/tests/engine/main.rs`, `crates/illustrate/tests/engine/uck_second_look.rs` (new)
- `crates/research/src/illustrator/run.rs`
- `crates/testkit/tests/suite/illustrator/ic4_piece.rs`, `crates/testkit/tests/suite/illustrator/mod.rs`,
  `crates/testkit/tests/suite/illustrator/uck_second_look.rs` (new)
- `docs/guide/02_architecture.md`, `docs/guide/04_change_impact.md`, `docs/guide/05_working.md`

Closing commit: `docs/implementation/plans/UCk_cutout_second_look.md` (Tracker line, Review log) and this handoff.
Mutation-probe files: none (no mutation regime, flow.md §4). No tool-recorded state (no archgraph in this project).

## Checkpoint SHA
- U1: `5862105a`
- Closing (tracker, review log, handoff): the commit after it, `CHECKPOINT (not approved): UCk close …`.

## Stamp
Tree = `5862105a` plus docs only. Commands run once, one after the other:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace --no-fail-fast` | 4878 passed, 3 failed: `ucn_settings_log::ucn_c4a/b/c`, all "start the isolated test process: Bad file descriptor" (the harness moved the command to the background at the 10-minute mark, which broke the child-process spawn). Re-run of only that file: `cargo test -p psm-testkit --test suite ucn_settings_log::` → 3/3 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 345 files, 2428 tests passed |
Unit test commands (all green): `cargo test -p psm-illustrate --test engine uck_second_look::` (6), `… ic4_` (4),
`cargo test -p psm-illustrate --lib -- framed:: mask::` (3), `cargo test -p psm-testkit --test suite
illustrator::uck_second_look::` (6), `… illustrator::ic4_piece::` (14), `cargo test -p psm-research --test engine
id2_runs::` (27).

## Manual try-out
(This Mac, dev data; an OpenAI key is needed for steps 2–3.)
1. Start the app on the dev data (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`). Open
   a session where a drawing failed with "Could not find the piece in the photo" and you stood at the side of the shot
   (for example a bookshelf or sideboard from 17 December).
2. Press **Redraw** on that drawing. After a moment a drawing appears; you don't need to re-shoot.
3. Open the run's research record (Settings › Research › Export research for today, or the run's steps). The cut-out
   step says "…found on the framed area".
4. A shot where you were not in the picture draws exactly as before.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
