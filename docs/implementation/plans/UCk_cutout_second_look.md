---
phase: UCk_cutout_second_look
title: Usage corrections 2026-12-17, the cut-out's second look — when nothing is found inside the framing (a person at the side of the shot), look again at the framed area alone and place the piece back on the whole photo
difficulty: normal
projection: no
depends_on: UCn_settings_and_export
blocked_on: none
---
# UCk — The cut-out's second look on the framed area (book `08D` §30.1, §28.4; changelog E44; correction UC21)

**Tracker:** APPROVED — 2026-12-17, opus: review r1 APPROVED_WITH_NOTES: perimeter = the 14 declared paths (`5862105a`); unit test commands, clippy, fmt green (reviewer run, code tree `5862105a`); all 14 rows have a boundary test that fails on a wrong outcome; SL.1–SL.5 read against 08D §30.1; no assumption contradicts the book; H1–H8 hold; 5 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on`:
`plans/UCn_settings_and_export.md`'s Tracker line reads APPROVED.)

## Goal
When the cut-out finds no object inside the photo's framing, it looks again at the photo cropped to its framing box,
chooses by the same rule, and puts the mask back on the whole photo; only then does the run fail with "Could not find
the piece in the photo". The run's step says which look found the piece. No paid call is added (SL).
**Not here:** which views get drawn (UCl); choosing another shot (UCm); the `psm-illustrate cutout` command-line tool
(unchanged); Apple Vision itself (unchanged; never called by a new test).

## How to work this plan (flow.md §10; master_plan_uc_1217.md §3)
One runner phase of 1 unit. Run its **Unit test commands**, then a `CHECKPOINT (not approved):` commit.
- **Row ids** `UCk·C<n>(<row>)`; tests named after their row (`uck_c3a_<slug>`).
- **Open details:** book `08D` §30.1, §28.4; `master_plan_uc_1217.md` §4.2 (names), §6 SL, §7 D5–D6;
  `master_plan_uc_illustrator.md` §6 CS; `master_plan_illustrator.md` §5 PC4–PC6, TP3; then the smallest option.
- **Declared re-derivations** (`master_plan_uc_1217.md` §8, UCk). Every other existing test stays green unchanged.
- **Never in the suite:** Apple Vision (only `FakeCutout`), OpenAI (`psm_research::fakes`).
- **Reviewer notes** go to `docs/implementation/backlog_uc_1217/UCk_cutout_second_look.md`.

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | `framed_box`, `Mask::placed`, `FakeCutout::by_size`, `cut_with_second_look`, the run's cut-out unit, step words, log line | 5 | yes (research crate, testkit, guide) |
| **Total** | | **5** | |

## Read first
- Book `08D` §30.1, §28.4, §6 (steps 1–2); evidence `usage_2026-12-17.md` §1.
- `master_plan_uc_1217.md` §4.2, §4.5, §5 (UC21), §6 SL, §7 D5–D6, §8 (UCk), §11 (external shape).
- Code: `crates/illustrate/src/{choose.rs (NormBox, CutHint, choose), cutout.rs, vision.rs (~70–140), mask.rs (PxBox,
  bbox, cropped ~85, resized ~94), error.rs, lib.rs}`; `crates/research/src/illustrator/run.rs` (`PIECE_RULE` ~57,
  `NoCut` ~159, `Runner::cutout` ~211–300, `draw` ~796), `crates/research/src/images.rs` (`crop_of` ~85, `render_whole`
  ~246), `crates/research/src/files.rs` (`temp_path`); tests `crates/illustrate/tests/engine/{main.rs, ic4_piece.rs}`,
  `crates/testkit/tests/suite/illustrator/ic4_piece.rs` (fixture `sideboards`, `front_delivered`, `cutout_of`,
  `cutout_steps`, the `ON_TABLE` framing).

## Unit 1 — Second look

**Unit id:** `UCk·U1` · **Rows:** UCk·C1–C5 · **Changes app files:** yes

### Files
New: `crates/illustrate/src/framed.rs`, `crates/illustrate/tests/engine/uck_second_look.rs`,
`crates/testkit/tests/suite/illustrator/uck_second_look.rs`. Edited: `crates/illustrate/src/{cutout.rs, vision.rs
(the `NO_FOREGROUND` constant only), mask.rs, lib.rs}`, `crates/illustrate/tests/engine/main.rs`,
`crates/research/src/illustrator/run.rs`, `crates/testkit/tests/suite/illustrator/mod.rs` (and `ic4_piece.rs`: the
re-derivation of §8, and its fixture helpers made `pub(crate)` if `uck_second_look.rs` reuses them),
`docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.

### Core mechanisms (the only place unit tests are allowed)
- `framed::framed_box` — C2(a) (inline test in `framed.rs`).
- `Mask::placed` — C2(b) (inline test in `mask.rs`).

### Ordered tasks
1. `NO_FOREGROUND`; `FakeCutout::by_size` and `received` (§4.2).
2. `framed_box`, `Mask::placed`, `cut_with_second_look` (SL.1–SL.4).
3. `Runner::cutout` calls it (SL.5): scratch from `svc.files.temp_path()`, removed after; outputs `look` /
   `framed_seen`; step words; `illustrator.second_look`; `PIECE_RULE = 2`.
4. Guide: `02` (the cut-out's two looks), `04` (append: "the cut-out ↔ the framing box: a changed framing changes the
   second look"), `05` (`illustrator.second_look`, the step words beside the existing `illustrator.listed` row's
   cut-out sentence).

### Criteria (5 criteria)
Fixture (engine rows; values exact in binary so the pixel rule has no rounding case): a photo file of 320 × 200 px
written by the test; framing `NormBox { x0: 0.25, y0: 0.0, x1: 0.75, y1: 1.0 }` → `framed_box` (80, 0, 160 × 200);
`person` = a 320 × 200 mask set at x 290–319, y 20–199 (outside the framing); `piece` = a 160 × 200 mask set at
x 40–119, y 60–179 (the crop's own coordinates).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCk·C1(a) | `cut_with_second_look` with `FakeCutout::by_size([((320,200), [person]), ((160,200), [piece])])` | hint = the framing, no tap | `Ok(Looked { look: Framed, cut })`; `cut.mask` is 320 × 200 with bbox (120, 60)–(199, 179); `cut.by == Framing`; `cut.seen == 1`; the fake received `[(320,200), (160,200)]` | 08D §30.1; SL.2–SL.4 |
| UCk·C1(b) | same fake answering `((320,200), [])` (no foreground) and `((160,200), [piece, other])`, `other` at crop x 130–159 | hint = framing + tap (0.45, 0.5) (inside; crop (0.4, 0.5)) | `Looked { look: Framed }`, `by == Tap`, the mask is `piece` placed (the tap's nearest); tap (0.1, 0.5) (outside the framing) → `by == Framing` (the tap dropped, D6) | SL.2–SL.3; 08D §30.1 "a valid tap wins" |
| UCk·C1(c) | same | the first answer finds an object inside the framing (`((320,200), [inside])`, `inside` x 100–200) | `look: Whole`, `cut.mask == inside`; the fake received exactly `[(320,200)]` | 08D §30.1 "only when the first finds nothing"; SL.1 |
| UCk·C1(d) | same kind of fake answering `((320,200), [])` and `((160,200), [piece])` | hint `frame: None`; then hint framing (0,0)–(1,1) | both `Err(NotFound { error: Cutout(NO_FOREGROUND), framed_seen: None })`; one input received each time (no second look without a framing smaller than the photo) | SL.2; D5 |
| UCk·C1(e) | same | the crop's answer is `[]`; then a crop answer whose mask is 320 × 200 (wrong size) | both `Err(NotFound { error: NothingInFrame { seen: 1 }, framed_seen: Some(0) })` | SL.4 |
| UCk·C1(f) | `FakeCutout::failing("perform: busy")` | hint = framing | `Err(NotFound { error: Cutout("perform: busy"), framed_seen: None })`; one input received | SL.2 |
| UCk·C2(a) | `framed_box` (unit) | (0.25,0,0.75,1) on 320 × 200; (0.125,0,0.875,1) on 2560 × 1707; (0.999,0.999,1,1) on 10 × 10 | (80,0,160,200); (320,0,1920,1707); (9,9,1,1) (the ≥ 1 and ≤ w − x0 clamps) | SL.3; `images.rs` `crop_of` rule |
| UCk·C2(b) | `Mask::placed` (unit) | a 3 × 2 mask with pixel (2,1) set, placed at (4,5) in 10 × 10 | 10 × 10 mask with only (6,6) set | SL.4 |
| UCk·C3(a) | app run (`TestApp` illustrator, `uck_second_look.rs`) | a sideboard session as `ic4_piece.rs` with framing (0.25, 0.00, 0.50, 1.00) (x, y, w, h); the cut-out `FakeCutout::by_size`: the whole render's size → `[person]` (right edge, outside), the framed box's size (computed with `framed_box` on the render's size and the NormBox the run derives, `source_box` as `Runner::cutout` does) → `[piece]`; a styled drawing answered by `FakeImageEdit` | the run delivers a drawing; the cut-out unit output has `"look": "framed"`, `"by": "framing"`, `"seen": 1`; its step is "Cut out the piece: kept the object inside the framing, found on the framed area (1 seen)"; exactly one style call and one check call (as a first-look run) | 08D §30.1 "no paid call is added"; SL.5 |
| UCk·C3(b) | same | C3(a)'s stored cut-out mask | its size is the whole render's; its bbox is `piece`'s bbox moved by the framed box's (x0, y0) | SL.4–SL.5 |
| UCk·C3(c) | same | the framed box's answer `[]` | no style call; run `failed`, the view `failed` with `place::NO_PIECE_REASON`; output `"framed_seen": 0`; step "Cut out the piece: no object inside the framing (1 seen), nor on the framed area (0 seen)" | 08D §30.1 "only when the second look also finds nothing"; §28.4; SL.4 |
| UCk·C3(d) | same | the whole render's answer finds the piece inside the framing | output `"look": "whole"`; step "Cut out the piece: kept the object inside the framing (1 seen)" (today's words); the fake received one input | SL.1, SL.5 |
| UCk·C4 | log (captured as `id2_after::logged` / `cr32` do) | C3(a); C3(c); C3(d) | C3(a): one line `illustrator.second_look run=<id> photo=<id> outcome=found seen=1`; C3(c): one with `outcome=nothing seen=0`; C3(d): none | SL.5 |
| UCk·C5 | `IllustratorApi::redraw` on the owner's case | C3(c)'s failed view, then the cut-out fake switched to C3(a)'s answers; Redraw; run the runner | one `draw` run; the view ends with a drawing (state `to_check` or `needs_points`), reason no longer `NO_PIECE_REASON` | 08D §30 ("I try tapping draw but still says drawing fails"); SL |

**Unit test commands:** `cargo test -p psm-illustrate --test engine uck_second_look::` · `cargo test -p psm-illustrate
--test engine ic4_` · `cargo test -p psm-illustrate --lib framed:: mask::` · `cargo test -p psm-testkit --test suite
illustrator::uck_second_look::` · `cargo test -p psm-testkit --test suite illustrator::ic4_piece::` · `cargo test -p
psm-research --test engine id2_runs::`.

## Files expected to change
As U1 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- The scratch file's format (PNG, lossless) and that it is removed when the unit ends, found or not.
- How `Runner::cutout` reads the render's size for `framed_box` (it already reads it with `image::image_dimensions`).
- Whether the step's "(n seen)" on a second-look success counts the second look's instances (it does, §4.2) — keep it.

## Manual try-out (owner; this Mac, dev data, master plan §11; an OpenAI key is needed for steps 2–3)
1. Start the app on the dev data. Open a session where a drawing failed with "Could not find the piece in the photo"
   and you stood at the side of the shot (for example a bookshelf or sideboard from 17 December).
2. Press **Redraw** on that drawing. After a moment a drawing appears; you do not need to re-shoot.
3. Open the research record of the run (Settings › Research › Export research for today, or the run's steps): the
   cut-out step says "…found on the framed area".
4. A shot where you were not in the picture draws exactly as before.

## Guide files
`docs/guide/02_architecture.md` (the cut-out's two looks), `04_change_impact.md` (append, task 4), `05_working.md`
(`illustrator.second_look`, step words).

## Review log

### 2026-12-17 — implement r1 (Claude Opus 5.5, runner fallback; Codex was out of usage)
**Built (U1, checkpoint `5862105a`).** `cutout::NO_FOREGROUND` (also used by `vision.rs`); `FakeCutout::by_size` /
`received` (every constructor records input sizes; type alias `SizedAnswers` for clippy's type-complexity lint);
`framed.rs` (`Look`, `Looked`, `NotFound`, `framed_box`, `cut_with_second_look`, SL.1–SL.4); `Mask::placed`;
`Runner::cutout` calls the second look with a scratch file from `ResearchFiles::temp_path`, removed after; outputs
`look` / `framed_seen`; step words of §4.2; `illustrator.second_look` log line; `PIECE_RULE = 2`. Guide `02`, `04`
(appended), `05`.
**Found in the tree at start.** The first runner attempt (Codex Sol) stopped at capacity after about two minutes and
left uncommitted partial edits in `cutout.rs`, `mask.rs`, `vision.rs`, `lib.rs`, `framed.rs` and `run.rs`. I read
each, kept what matched §4.2 / SL, rewrote `framed.rs` and the `run.rs` block, and formatted all of it. Because that
code was already present, no red baseline was captured before production edits.
**Assumptions.**
- A1 Scratch file: PNG (lossless), path `temp_path()` with the extension changed to `.png` (the `image` crate and
  Vision pick the format from the extension; `temp_path` ends in `.jpg`); removed when the unit ends, found or not.
- A2 The render size for `framed_box` is read from the render (`image::image_dimensions`, as today); the crop is cut
  from the decoded render.
- A3 Step words when the first look found no object at all (`cut-out: no foreground found`) and the second also found
  nothing: the first error's text followed by ", nor on the framed area (m seen)" (the same suffix as §4.2's
  NothingInFrame case; §4.2 names no words for this case).
- A4 A tap inside the framing is mapped into the box in pixels ((x·w − x0) / box width), which equals the normalised
  mapping on the plan's fixture.
- A5 `framed_box` also clamps x0/y0 to the last pixel (a degenerate framing starting at the photo's edge would
  otherwise give a zero-width box); this differs from `crop_of` only where `crop_of` would make an empty crop.
- A6 Any error of the second look other than `NothingInFrame` (a Vision failure, an unreadable crop) counts as
  `framed_seen: Some(0)`; an error before the second call (the render cannot be opened or the crop cannot be written)
  gives `framed_seen: None` (no second look ran, no log line).
- A7 (tests) The app rows save the framing (0.25, 0, 0.5, 1) with shape `free`: the fixture photo is square, so the
  `original` shape the `ic4_piece.rs` helper uses refuses a half-width framing (`off_shape`). The styled drawing the
  fake answers is drawn from the piece's own style crop, so the backstop passes and the run makes one style call and
  one check call (the `sideboard_front` drawing's square canvas never matches a wide framed-area piece on position
  and fill).
**Deviations.** None from the plan's names or rows. `ic4_piece.rs` helpers made `pub(super)` (not `pub(crate)`):
`fixture`, `logged`, the `S` fields `shots` / `front`, and `db`, `illustration`, `runs`, `cutout_of`, `mask_bytes`,
`cutout_steps`.
**Re-derivations (§8).** `ic4_c5c_framing_around_nothing_finds_no_piece`: output gains `"framed_seen": 0`, step gains
", nor on the framed area (0 seen)". Tests comparing a whole successful cut-out output: none found (grep of
`research_stage_outputs` / `"seen"` across the research engine, the app suite and the desktop tests).
**Stamp.** Window build ok; `cargo test --workspace --no-fail-fast` 4878 passed, 3 failed (`ucn_settings_log::ucn_c4a/b/c`:
"start the isolated test process: Bad file descriptor", the run had been moved to the background), re-run of that
file 3/3 green; clippy `-D warnings` clean; `cargo fmt --check` clean; typecheck clean; `npm test` 345 files / 2428
tests passed.


### 2026-12-17 — review r1 (Claude Opus 5.5) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoint `5862105a` in `git log`; `git show --stat` = the 14 declared paths exactly.
**Checks (reviewer run, code tree `5862105a`, clean).** `cargo test -p psm-illustrate --test engine -- uck_second_look::
ic4_` 10/10; `--lib -- framed:: mask::` 3/3; `cargo test -p psm-testkit --test suite -- illustrator::uck_second_look::
illustrator::ic4_piece::` 20/20; `cargo test -p psm-research --test engine -- id2_runs::` 27/27; clippy `-D warnings`
(illustrate, research, testkit, all targets) clean; `cargo fmt --check` clean. Implementer's full-suite stamp stands
(the 3 `ucn_settings_log` failures are the background-spawn artefact, re-run green; no UI file changed).
**Verified correct.** `cut_with_second_look` = SL.1–SL.4: second look only on `NothingInFrame` / `Cutout(NO_FOREGROUND)`
with a framing not the whole photo (1e-9); crop by `framed_box` written as PNG, hint (0,0)–(1,1) with the tap mapped
when inside the framing (D6), wrong-size mask → `Some(0)`, placed with `Mask::placed`; first error kept. `framed_box`
= `crop_of`'s rule plus the A5 start clamp. `FakeCutout` records every constructor's inputs; `by_size` answers
`NO_FOREGROUND` for an unregistered size. `Runner::cutout`: scratch from `temp_path` (`.png`), removed found or not;
output gains `look` on success, `framed_seen` on failure; step words exactly §4.2; one `illustrator.second_look` line
per second look (`LOG` target); `PIECE_RULE = 2`; a first-look success is today's unit plus `look`. Every row C1(a)–C5
asserts the row's exact outcome at its boundary and fails on a wrong one (read: dropping the second look fails
C1(a)/C3(a–c)/C5; skipping the placement fails C1(a)/C3(b); a second call on a first-look success fails C1(c)/C3(d);
a second look without a framing fails C1(d); wrong step words fail C3; a missing/extra log line fails C4).
`ic4_c5c` re-derivation exactly §8. Guide 02/04/05 current. H3: the crop is of the research copy, as 08D §30.1 asks.
**Assumptions.** A1–A7 within the book and Delegated choices (A5 differs from `crop_of` only where `crop_of` would make
an empty crop; A6 noted as N2). None is B1.
**Notes** (`backlog_uc_1217/UCk_cutout_second_look.md`): N1 C1(b)'s inside tap does not discriminate the tap mapping;
N2 a second-look error logs as `nothing seen=0`; N3 A3's step reads "cut-out:" twice; N4 no red baseline (fallback
after a partial Codex attempt); N5 (pre-existing) research temp files are never swept.
