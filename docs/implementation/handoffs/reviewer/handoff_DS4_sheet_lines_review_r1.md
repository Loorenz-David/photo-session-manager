---
plan: DS4_sheet_lines
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-25
actor: claude opus 5.5 (pipeline-reviewer)
---
# DS4_sheet_lines — review r1

**Gate.** Tracker read IMPLEMENTED; checkpoint `7d084ed5` is in `git log`. Passed.

**Perimeter.** `git show --stat 7d084ed5`: 12 paths, equal to the handoff's "Files changed" (`sheet/fit.rs` disclosed as a
visibility-only deviation; `layer.rs` and old `lines.rs` untouched). No extra or missing path.

**Checks run (reviewer, clean tree at `e98e7662`, one at a time, foreground):**
| Command | Result |
|---|---|
| `cargo test -p psm-illustrate` | lib 18 passed; engine 191 passed (all `ds4_*`, `cr36_lines`, `cr39_rows`, `cr40_crossings`, `ic1_c3b_stacked_rows`) |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | exit 0 |
The implementer's full-suite stamp (workspace, suite 3 136, npm test, typecheck, build) stands: nothing contradicts it, and
only `psm-illustrate` changed.

## Verified correct
- **C1**: SVG `font-size 68`, `font-weight 500`, `Inter`, every path `stroke-width 4`; the shaped glyphs' face is
  `Inter-Medium` (weight 500) via usvg's font id; the drawn digit heights on the 1020 px and 287 px pieces are equal. Fails if
  the weight is dropped (Regular) or if sizes follow the drawing.
- **C2** (A4 input): right rows 0/3 with own `distance` at +60/+150; top straight at 80; aligned at 170 along the
  away-from-centre normal. `distance` is zeroed in `lay_out` and `sheet_rows` ignores it.
- **C3**: standing bottom 80, top 80, second bottom to top 170 (with the A5 order); from above bottom 80/170, top 80.
- **C4**: "180" at 0°, −90°, 30°: every text/halo pixel inside the box, slack ≤ 2 px per side in the box's axes; box =
  `number_box(...)`. `text.rs` measures usvg's stroke bbox of the shaped text with the halo, and draws with the anchor
  offset so the box is centred on the number.
- **C5(a)/(b)**: k computed by the test from the boxes (+ before −); outward 90 px from the start, `on_line = false`,
  line without gap.
- **C6(a)–(d)**: each with its own silhouette and re-derived centre; "never on the silhouette" asserted each time. Read the
  end choice in `place_number`: nearer end measured along the axis, equal → right/lower; other end when the first place is
  outside the safe area; first kept when both are.
- **C7**: no extension piece enters another line's number box grown by `CROSSING_CLEARANCE × lw` (8 px); the cut follows
  the moved number exactly. `cross::cut` split: old `strokes` passes the old axis-aligned boxes, `cr40_crossings` green
  unchanged.
- **C8(a)/(b)**: one scale in whole hundredths, pixels scanned by the test within 100…1499, next hundredth up fails;
  `too_many = [10]` and the other's scale alone. Search bounds read in `find_scale`: `s0` first, then the largest hundredth
  strictly below `s0` down to the smallest ≥ `s0/4`, one by one; `s0` recomputed without excluded views; undrawn views count
  in `s0` only.
- MC-DI9 order of placing (side bottom/top/left/right, row, guide order, part; then Across), "clear" = grown box vs mask
  alpha > 127 and earlier boxes; gap A6 (box length + 0.75 × 68, ≤ 0.8 × line, none when moved or `number_side`); A1
  snapping (alpha ≤ 127 dropped, nearest house colour, line under a number → halo).
- Core-mechanism unit tests only on `sheet_rows` and `find_scale`. Guide files updated.
- **H1–H8**: engine-only, pure and deterministic; no external call, no file touched, no Tauri, nothing platform-specific in
  core. No secrets, no live service.
- **Assumptions 1–11**: none contradicts the intention. Assumption 7 sits awkwardly beside MC-DI7 (backlog note 1).

## Findings
### F1 — blocking (B1), route: production
**What is wrong.** `crates/illustrate/src/sheet/scale.rs` `prepare` computes `rows: sheet_rows(&view.lines, …)` on the stored
lines. `lay_out` computes its rows on the output of `lines_on_sheet`, where a line whose end the owner's crop removed becomes
unplaced and gives up its row. So when such a line stands in an earlier row, `surely_outside` puts every later line of that
side one row (90 px) further out than it is drawn and refuses scales at which the view fits. `find_scale` then returns a
smaller scale than the hundredth-by-hundredth search.
**Evidence.** Scratch test (added to `tests/engine/`, run, removed): standing view 160 × 71 cm, framing crop `rect = (0, 0,
0.9, 1)`, right lines in guide rows 0 and 1 with ends at x = 0.97/0.98 (removed by the crop), one right line in guide row 2
at x = 0.8. Drawn at `s0` = 6.375 the view's line sits in row 0 (x = 1370) and every pixel is within 100…1499;
`find_scale` answers `Some(5.72)`.
**Authority.** Plan Amendments A14 ("the result must equal the hundredth-by-hundredth search"); book 08D MC-DI10, §32 point
10 ("lowered to the largest value that fits"); MC-DI8 (a point the crop removed leaves its line unplaced).
**Correction.** Take the shortcut's rows from the lines as `lines_on_sheet` leaves them (whether the crop removes an end does
not depend on the scale), e.g. call `sheet_rows` on the mapped lines inside `surely_outside`, or prepare them once from
`lines_on_sheet`. Add the cropped-line case at `find_scale` (scale equals the step-by-step search's).
**Files the fix may touch.** `crates/illustrate/src/sheet/scale.rs`, `crates/illustrate/tests/engine/ds4_scale.rs`,
`docs/implementation/plans/DS4_sheet_lines.md` (Tracker line, Review log).

## Notes written to backlog
`docs/implementation/backlog.md`, "DS4_sheet_lines reviewer r1":
1. Sizeless detail view listed in `too_many` (assumption 7) against MC-DI7 "never refused": DS7 picks the words.
2. A blank (whitespace-only) label gets a number on the sheet; the old composition skips it.
3. The search shortcut duplicates row positions; dropping it would remove the drift risk F1 shows.

## Probe declaration
Touched and restored: `crates/illustrate/tests/engine/main.rs` (one `mod` line appended, restored from a copy, `shasum -c`
OK) and `crates/illustrate/tests/engine/zz_review_probe.rs` (created, deleted). No production file edited. `git status` clean
after the probe. Files written by this review: this handoff, the plan's Tracker line and Review log entry, `backlog.md`.

## Lessons for the plans
- A delegated speed-up (A14) that must "equal" a reference search needs the reference's inputs to be the same ones: the plan
  could have said "the shortcut reads the same rows `lay_out` uses". Worth a sentence wherever a plan delegates a shortcut.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
