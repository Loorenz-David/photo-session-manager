---
plan: UCk_cutout_second_look
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-17
actor: opus (Claude Opus 5.5, pipeline-reviewer)
---
# Review — UCk_cutout_second_look, r1

**Verdict: APPROVED_WITH_NOTES.** No blocking finding (B1–B4). 5 notes are in the backlog.

## Gate
- The tracker read `IMPLEMENTED` and checkpoint `5862105a` is in `git log` (closing commit `8915f40e`).
- `git show --stat 5862105a` lists exactly the 14 paths the handoff declares: 5 in the illustrate crate source, 2 engine
  test files, `run.rs`, 3 app-suite files and 3 guide files. Nothing is extra and nothing is missing. The working tree
  was clean when the review started.

## Verified correct
- **Checks** (reviewer run, code tree `5862105a`), one cargo command at a time:
  - `cargo test -p psm-illustrate --test engine -- uck_second_look:: ic4_`: 10/10.
  - `cargo test -p psm-illustrate --lib -- framed:: mask::`: 3/3.
  - `cargo test -p psm-testkit --test suite -- illustrator::uck_second_look:: illustrator::ic4_piece::`: 20/20.
  - `cargo test -p psm-research --test engine -- id2_runs::`: 27/27.
  - `cargo clippy -p psm-illustrate -p psm-research -p psm-testkit --all-targets -- -D warnings`: clean.
  - `cargo fmt --all -- --check`: clean.
  - The implementer's full-suite stamp stands. Its 3 `ucn_settings_log` failures were caused by the background-spawn
    artefact and passed on re-run. No UI file changed, so typecheck and `npm test` were not re-run.
- **SL.1–SL.2** (`framed.rs`):
  - A first-look `Ok` returns `Look::Whole` unchanged.
  - A second look runs only for `NothingInFrame` or `Cutout(NO_FOREGROUND)`, and only when the framing is not the whole
    photo (1e-9 on each edge). Any other case keeps the first error with `framed_seen: None` and makes no second call.
- **SL.3:**
  - `framed_box` follows `crop_of`'s floor/ceil rule, clamped to ≥ 1 and ≤ w − x0. It also clamps the start (A5).
  - The crop is written to the scratch file as PNG, with no resize.
  - The second hint is the frame (0,0)–(1,1). A tap is mapped into the box only when it lies inside the framing (D6).
- **SL.4:**
  - A crop-sized mask is put back with `Mask::placed` and keeps the second look's `by` and `seen`.
  - A wrong-size mask or any other error gives `Some(0)`. `NothingInFrame{m}` gives `Some(m)`. The first error is
    always the one reported.
- **SL.5** (`run.rs`):
  - The scratch path is `temp_path()` with a `.png` extension. It is removed whether the piece was found or not.
  - On success the output gains `look`. On failure it gains `framed_seen`.
  - The step words match §4.2 exactly, including the tap variant.
  - Exactly one `illustrator.second_look` line is written per second look, on the `psm::illustrator` target.
  - `PIECE_RULE = 2`.
  - A first-look success produces today's unit plus `look`. No paid call is added.
- **`FakeCutout`:**
  - Every constructor records the input sizes, with `(0,0)` for an unreadable input.
  - `by_size` answers `NO_FOREGROUND` for a size it was not given.
  - `vision.rs` changes only the constant.
- **Rows.** Every row C1(a)–C5 asserts its exact outcome at the boundary the row names. Reading the code shows each test
  fails on the wrong outcomes the plan rules out:
  - Removing the second look fails C1(a), C3(a)–(c) and C5.
  - Not placing the mask back fails C1(a) and C3(b).
  - A second call after a first-look success fails C1(c) and C3(d).
  - A second look without a framing, or with a whole-photo framing, fails C1(d).
  - A wrong-size crop mask that is accepted fails C1(e).
  - A second look after another error fails C1(f).
  - Changed step words or output keys fail C3.
  - A missing or extra log line fails C4.
  - A Redraw that does not reach the second look fails C5.
- **Re-derivation:** `ic4_c5c` matches master plan §8 exactly. No other test compared a whole successful cut-out output;
  I spot-checked this, and `ic4_piece` and `id2_runs` are green.
- **Assumptions A1–A7** stay within book 08D §30.1, the plan's Delegated choices and §7 D5–D6. None contradicts the
  intention. A6 is noted as N2.
- **Hard constraints H1–H8 hold:**
  - H3: the crop is taken from the research copy, which 08D §30.1 asks for.
  - H7 and HD7: `psm-illustrate` still has no `psm-*` dependency.
  - H4: the cut-out unit's identity changes with `PIECE_RULE`, and the scratch file never enters the store.
  - The suite never calls Vision or OpenAI.
- **Guide:** 02, 04 (append only) and 05 are current for the changed area.

## Findings
None blocking.

## Notes written to backlog
`docs/implementation/backlog_uc_1217/UCk_cutout_second_look.md` (the plan names this location):
- N1: C1(b)'s inside tap picks the piece whether or not it is mapped into the box, so that row does not test the tap
  mapping. A tap at whole x 0.70 would test it.
- N2: when the second look itself fails (for example Vision busy), it is recorded as `framed_seen 0` and
  `outcome=nothing`, the same as an empty framed area.
- N3: A3's step reads "cut-out:" twice ("Cut out the piece: cut-out: no foreground found, nor on …").
- N4: there is no red baseline for this milestone, because the Opus fallback started after a partial Codex attempt.
  This is a lesson for the runner.
- N5 (pre-existing): research temp files are never swept after a crash.

## Lessons for the plans
- C1(b)'s fixture tap lands on the same object whether or not it is mapped. When a row is there to prove a coordinate
  mapping, the planner should choose an input where the mapped and unmapped values give different outcomes.

## Write perimeter (this session)
- `docs/implementation/plans/UCk_cutout_second_look.md`: the Tracker line and the Review log entry.
- `docs/implementation/narratives/UCk_cutout_second_look.md`: the planning draft, completed.
- `docs/implementation/backlog_uc_1217/UCk_cutout_second_look.md` (new).
- This handoff.

No production or test file was touched. There were no probes and no state side effects. The only build output written
was under `target/`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
