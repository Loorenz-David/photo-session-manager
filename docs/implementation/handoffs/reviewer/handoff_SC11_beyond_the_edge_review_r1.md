---
plan: SC11_beyond_the_edge
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-22
actor: opus (pipeline-reviewer)
---

# Review r1: SC11 beyond the edge (CHANGES_REQUESTED)

Gate: the tracker read IMPLEMENTED, and the checkpoints `f03033f0`, `b09a0932` and `acf72174` are in `git log`. Passed.

## Verified correct
- **Perimeter** (`git diff --stat f03033f0^ acf72174`, 40 paths): the plan's files plus the orchestrator notes'
  additions (studio stage, `StoreTx` operations, registration extents, response DTOs, `p01`). `phone/wire.rs` was left
  unchanged, as the handoff disclosed. Four undeclared paths changed only their signatures: `mechanisms/template.rs`
  (test), `services/history.rs`, `services/quick_framing.rs` and `research/illustrator/place.rs`. They are a note, but
  `history.rs` is F2.
- **Checks** (reviewer run on tree `acf72174`): `cargo test -p psm-core --lib` 448/0. Suite `native::sc11_beyond_edge::
  native::sc2_registration:: native::sc4_decisions:: p01 cr32 cr20 cr25`: all of the phase's and neighbouring tests green.
  `cargo test -p psm-desktop --lib sc11_` 1/0. `cargo clippy --workspace --all-targets -D warnings` and
  `cargo fmt --check` clean. `npm run typecheck` clean, `geometry.test.ts` 57/57. The implementer's full-suite stamp
  stands.
- **C1:** `studio_cleanup::allowance` computes `min(margin, max(coverage, 0.15))` per side and returns 0 when clean-up is
  off, when there is a perspective or when the side has no margin. There is one unit test per input row, with the exact
  values.
- **C2(a)/(b):** `validate_in` lets each edge go out by its side's allowance. The straighten check uses the extended
  rectangle. With zero allowance the rule is the old one: the old JSON rows are byte-identical (the diff has no `-`
  lines) and pass in both Rust and TypeScript. The new rows cover −0.2 accepted, −0.21 refused, right 1.05 refused, the
  turned left side, and straighten inside and outside.
- **C3(a)–(d):** the output is 780×400 with the original 600×400 bit-for-bit at offset 180 on the 16-bit frame. The
  outside comes from the plate floor, and the decoded JPEG is within 3 %. Without a plate, a framing at −0.15 is
  continued and one at −0.16 is refused. Both develop requests carry exposure 50 and temperature 4000.
- **C4/C4(f):** `check_allowance` runs inside the transaction of each of the five causes: `review.rs` and
  `template_placement.rs` for reclassifying, `develop.rs` for clean-up on/off, `templates.rs` for margins, the store's
  registration write, and the perspective path in `composition.rs`. It marks `needs_review(frame)` through
  `mark_frame_review` and leaves the rect alone. A margin cut to 0.25 keeps the framing `ok`.
- **C5(a):** export and publish refuse with `NeedsReview ["Condition 01"]`. After re-framing inside the photo, both
  succeed and the output equals the in-frame render (600×400, identical pixels).
- **C6(a):** the phone feed JSON carries `{left: 0.3, right: 0, top: 0, bottom: 0}` from real store reads. The Mac DTO
  serialises the same object (built from the core view, which note 2 allows). Leaving the allowance out when every side
  is zero matches the case file's rule that a missing allowance reads as zero.
- **C7(a):** `geometry.ts` reads a row's `allowance` and falls back to zero when it is missing. The test counts are read
  from the file.
- `turned_allowance` and `source_allowance` are exact inverses for every turn and flip. `registration_coverage` is
  conservative, as note 1 asked: it is 0 without extents.
- **H1–H8 hold:** no RAW write, no external call, nothing Tauri-specific in core, and the command is a thin DTO mapping.
  **Assumptions:** none contradicts the book (they are listed in plain words for the narrative at approval).

## Findings

### F1: the app start silently clamps a framing that reaches past the edge (B1, route: production)
- **What is wrong:** `SqliteStore::repair_compositions` (`crates/infra/src/sqlite/store.rs` ~4225) runs at every app
  start (`crates/integrations/src/lib.rs` ~914). It validates every `ok` framing with `Default::default()` (zero
  allowance) and refits the ones that fail. A framing saved at x = −0.2 on a photo whose allowance is 0.3 is rewritten
  to x = 0.0. **Reviewer probe:** `app(0.3)`, `wide_plate`, `outside(-0.2)`, then `restart_with_startup()` gives
  `rect = Some(Rect { x: 0.0, y: 0.2, w: 0.5, h: 0.5 })`. `services::composition::fitted`, reached through `fit_made_on`
  when an editor sends `made_on`, also validates with zero allowance and would refit such a rect the same way.
- **Authority:** book `10M` MC-SR13 §4 ("It is never clamped silently"); 14 M-SR14 (failure mode "framings silently
  clamped"); plan Task 2 ("Every existing caller passes the photo's allowance").
- **Correction:** judge a stored framing against the photo's current allowance (`allowance_in` / `allowance_for`) in
  `repair_compositions` and in `fitted`. A framing valid with its allowance is left alone. A framing that lies past
  0…1 and exceeds its allowance becomes `needs_review(frame)` with its rect untouched, not refit. Add one suite test in
  `native/sc11_beyond_edge.rs`: a framing at −0.2 survives `restart_with_startup()` unchanged and `ok`.
- **Files the fix may touch:** `crates/infra/src/sqlite/store.rs`, `crates/core/src/services/composition.rs`,
  `crates/testkit/tests/suite/native/sc11_beyond_edge.rs`.

### F2: undo and redo refuse a framing that reaches past the edge (B1, route: production)
- **What is wrong:** `History::apply` (`crates/core/src/services/history.rs` ~1153) validates the composition it
  restores with zero allowance. **Reviewer probe:** frame at −0.2, re-frame at 0.1, then `history().undo(session)`
  gives `Err(StepCannotApply { label: "Compose 01", reason: "the framing no longer fits this photo" })`.
- **Authority:** plan Task 2 ("Every existing caller passes the photo's allowance"); MC-SR13 §2.
- **Correction:** validate with `allowance_in(tx, change.photo_id)` in `apply`. Add one suite test: undo back to a
  beyond-edge framing restores x = −0.2.
- **Files the fix may touch:** `crates/core/src/services/history.rs`,
  `crates/testkit/tests/suite/native/sc11_beyond_edge.rs`.

`quick_framing.rs` (a framing held for a photo that does not exist yet) and `perspective_change` (a perspective means
zero allowance) pass zero correctly.

## Probe declaration
Two temporary tests were appended to `crates/testkit/tests/suite/native/sc11_beyond_edge.rs`, run once, and reverted
with `git checkout`. The file's shasum was verified identical to the checkpoint. No production code was touched. No
database outside the tests' temporary apps was used.

## Notes written to backlog
1. Every composition read now runs an allowance transaction (about 6 queries), once per photo in the phone feed.
2. The C2(b) rows are looser than the row text: the straighten-out row is not 0.5 % beyond the rectangle, and the turned
   row has no refused counterpart.
3. C3(a) compares the outside floor with the render's own pixel, not with an independently computed plate mean.
4. Plan lesson: undeclared signature-only callers, and the wrong phone DTO file named in the plan. A planner who
   changes `validate`'s signature should list every caller and decide each caller's allowance. That is where F1 and F2
   slipped.

## Lessons for the plans
- A plan that changes a shared validation signature should list **every** caller with the allowance it must pass,
  including start-up repairs and undo/redo. Task 2's "every existing caller" sentence was right but unenumerated.

## Write perimeter
`docs/implementation/plans/SC11_beyond_the_edge.md` (Tracker line and Review log), `docs/implementation/backlog.md`
(append), and this handoff. No narrative is written (not approved).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
