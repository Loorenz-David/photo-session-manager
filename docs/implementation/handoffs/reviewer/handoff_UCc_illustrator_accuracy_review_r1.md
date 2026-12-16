---
plan: UCc_illustrator_accuracy
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-16
actor: opus
---
# Review — UCc_illustrator_accuracy, round 1

**Verdict: APPROVED_WITH_NOTES.** All 14 criterion rows (28 sub-rows) are met by the production code and proven by a
behaviour test at the row's boundary. There are no B1–B4 findings and six notes.

## Gate
- The plan's Tracker line read `IMPLEMENTED` (the plan file's line is authoritative, master plan §11).
- Checkpoints `1b18c422` (U1), `551db2d6` (U2, partial, earlier session) and `69a1ca40` (U2) are all in `git log`.
- `git diff --stat 69a1ca40 HEAD` touches only the handoff, the plan file and the review prompt, so the reviewed code
  is `69a1ca40`.

## Verified correct
**Perimeter.** The union of the three checkpoints equals the handoff's "Files changed". U1 also adds `count: m` to
`crates/research/src/illustrator/place.rs` so the workspace compiles; this is declared. `crates/research/src/fakes.rs`
(`drawing_of_crop`) is outside the plan's list and is declared as a deviation. Nothing is undeclared.

**Checks (reviewer run, once each, foreground):**
| Command | Result |
|---|---|
| `cargo test -p psm-illustrate` | 12 + 153 passed |
| `cargo test -p psm-research --test engine` | 744 passed |
| `cargo test -p psm-research-tool --test tool` | 36 passed |
| `cargo test -p psm-testkit --test suite illustrator::` | 147 passed |
| `cargo test -p psm-testkit --test suite cr28_kept_views::` | 15 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
The implementer's full-suite stamp stands. Its one red row, `cr18_c7c` (installer timing), is pre-existing and was
recorded at UCb. This phase touches nothing it runs. No TypeScript changed, so the stamp's typecheck and `npm test`
stand.

**Production code against the contracts (master plan uc §6 PM, MV, CS; 08D §28):**
- **PM.1–3.** `accept_parts` keys answers by `(name.trim().to_lowercase(), side_word(side))`, and `model_parts_of`
  looks lines up with the same normalisation. `parts_questions` carries `count = part_count`, and the input line ends
  `— <n> expected`. `place_lines_measured` splits only when exactly one span is accepted and `m ≥ 2`, using
  `lengths::entries_cm`. Bad lengths return the span, so the existing `Count` rule decides.
- **MV.1.** `view_scale` takes only straight `extent`/`gap` lines placed as `Placement::Placed` with a cm value
  (`scale_of` also requires `Origin::Rule`), the first one per axis. With no scale, `measure_lines` returns unchanged.
- **MV.2.** `correct` acts only on `Origin::Model` spots/example pairs. It keeps a floor end, else the farther end
  (a tie keeps `a`), and moves the other end along the pair's direction. The origin stays `Model`.
- **MV.3.** `complete` acts only on straight named/named spots lines with exactly one end in the spot map, along the
  side's axis toward the bbox centre.
- **MV.4.** Lines with human points are skipped, and `correct` rejects non-model origins anyway. Runs log
  `illustrator.measured run= line= kind= model_px= measured_px=`.
- **MV.5.** `SETUP_INSTRUCTION` ends with the three sentences verbatim. `spec_advice` follows MV.5's three rules.
  `guide-advice` reads through `DimensionGuideService::get`, which only reads (checked), and prints the exact layout
  or `NO_ADVICE`. USAGE and dispatch are updated.
- **CS.1.** `draw` returns a `Delivery` with `failure: NO_PIECE_REASON` before any style unit when `cutout()` gives no
  mask. `result` stores the run as `failed` with that error and fails the views.
- **CS.2.** In the check unit, `placement_differs(raw silhouette, mask.cropped(style_box(mask)))` runs before the IoU.
  It commits outcome `backstop` with `PLACEMENT_REASON` and no check call, logs `stage=backstop
  outcome=position|fill`, and there is no retry because the outcome is not `Findings`.
- **CS.3.** `row` crops every delivered PNG (`drawing_sha`, `other_sha`, the code drawing) with
  `crop_to_silhouette(…, 0.04)` through `put_png`, which is content-addressed, so a resume gives the same sha (H4).
  The spots and example calls read `drawing.drawing_sha`, the cropped PNG, so model points share the delivered frame.
  Check and backstop read the raw answer. Settled recompositions never re-crop (D13).

**Tests per row (does it observe the outcome at the row's boundary, and would it fail on a wrong one?):**
- **C1–C3.** Exact keys, order and ends. Without `side_word`, the key would be "top, left to right" and C1(a) fails.
  C2 compares the full text both ways. C3 checks split points to 1e-4 and 1e-9.
- **C4–C5.** Exact ends for the tie, the floor and completion, and `None` for 5 %, no scale and aligned.
- **C6.** The test asserts 332 × 432, which is right; the plan's "424" is arithmetic slip, see notes. It also checks
  centring to ±0.5 px, white padding, and that an all-white image comes back as the same image.
- **C7.** Exact `Some(Position)`, `Some(Fill)` and `None` on the row's masks.
- **C8.**
  - (a): two model segments and not `needs_points`. Without the side normalisation, the parts are dropped and the view
    needs points.
  - (b): the exact suffix of the spots input.
  - (c): the split at 42/92 to ±1 px.
- **C9.**
  - (a): end a kept to 0.5 px, length = 20 cm × the stored scale to ±1 px, and exactly one `kind=corrected` line.
  - (b): the line is completed and placed, with one `kind=completed` line.
  - (c): human points and geometry are unchanged after a place run, and no `measured` line is logged.
- **C10.**
  - (a): the stored PNG size equals the silhouette bbox plus 2 × border, the offset is within ±0.005, and the
    `points_get` size is equal.
  - (b): the same row, sha and bytes after a value recompose.
- **C11.** Zero `research_calls`, run and view `failed` with the exact text, and no drawing row.
- **C12.**
  - (a): calls = [style:1] only, the check is `Backstop`, and the reason is `PLACEMENT_REASON`, which is distinct from
    the IoU backstop's reason, so the test tells the two apart.
  - (b): the check call is made and the outcome is `Passed`.
- **C13.** The three sentences appear verbatim in `instructions`.
- **C14.** The exact three lines, then the exact no-advice sentence, and `guide-show` is unchanged.
No test asserts internals. The engine unit tests cover only the plan's Core mechanisms.

**Re-derivations.** Each old → new pair in the handoff follows from CS.1 (`id2_c17b`, `id2_c18d`, `ic4_c5c`), CS.3
(sizes, shas, the corner-pixel tweaks, the styled helpers through `drawing_of_crop`), PM.2/PM.3 (`cr34_c14a`,
`cr34_c16c`) or MV.5 (`cr39` setup text), and each keeps its row's meaning. `id2_c17a` now uses a rotated chair
silhouette with the same box, fill and centre, so the IoU backstop still decides. This is sound.

**Assumptions (handoff 1–7).** None contradicts 08D §28 or the plan. 1 (MV in recompositions) is the plan's delegated
choice. 3 (the tie keeps `a`) is pinned by C4(a). 5 (the code drawing is cropped too) is CS.3's text. 7 (fakes answer
the crop) matches the real call's input. 2 (unit-typed values give no cm) and 6 (Original guides only) go to the
owner in the narrative.

**Hard constraints.**
- **H1:** no publish path is touched.
- **H2:** no RAW is touched.
- **H3:** pixel work stays in the illustrator's established engine (`clear.rs`), as in 08D.
- **H4:** the crop is deterministic and content-addressed, and the cut-out failure commits no call.
- **H5, H6:** not affected.
- **H7, HD7:** `measured.rs` uses only the engine crate, and there is no `psm-*` dependency.
- **H8:** no Tauri code.
- No secrets and no live services in the tests: all fakes.

**Guide.** `02_architecture.md`, `04_change_impact.md` and `05_working.md` carry `measured.rs`, the crop, the spots
text, the position/fill backstop, `guide-advice` and `illustrator.measured`.

## Findings
None blocking.

## Notes written to backlog
These are in `docs/implementation/backlog_uc_illustrator/UCc_illustrator_accuracy.md`, with a pointer line in
`docs/implementation/backlog.md`:
1. **The fill backstop compares two canvases that may not share a shape.** It compares the style crop (not square)
   with the answer canvas (the provider's fixed sizes), so real drawings could be held by padding alone. Watch
   `stage=backstop outcome=fill`.
2. **`guide-advice` skips guide-set lines.**
3. **A value recompose can move an older drawing's model points.** This is per the plan, but no log line records it.
4. **Plan lesson.** Row C6(a) says "424 × 432"; 300 + 32 = 332.
5. **C12(a)'s run-level test reaches the `fill` branch, not `position`.** `position` is proven at the engine
   boundary (C7(a)).
6. **U1 touched `place.rs` to compile.** This was declared.

**Carry-forward.** Notes 1 and 3 go to the next illustrator usage review. Note 2 goes to the Settings/guide-sets
track. Note 4 goes to the planner. Notes 5 and 6 are closed as information.

**Lessons for the plans.** Recompute pixel arithmetic in exact-outcome rows (C6(a)). A backstop that compares two
images should state that both have the same canvas shape, or say how shapes are reconciled (CS.2).

## Probe declaration
There were no probes: no production or test file was edited, applied or reverted (flow §4).

## Write perimeter
- `docs/implementation/plans/UCc_illustrator_accuracy.md` (the Tracker line and the Review log entry)
- `docs/implementation/narratives/UCc_illustrator_accuracy.md` (rewritten in the narrative shape; it was the planner's
  draft)
- `docs/implementation/backlog_uc_illustrator/UCc_illustrator_accuracy.md` (new)
- `docs/implementation/backlog.md` (one pointer line appended)
- This handoff.

Nothing is committed. The runner commits these files.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
