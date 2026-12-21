---
plan: SC5_evening_and_set_extension
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---

# SC5 re-review r2: APPROVED_WITH_NOTES (F1 and F2 resolved, 0 blocking, 2 new notes)

Review history: r1 settled the whole phase except two blocking findings. F1 (B1): with Even background on, set
extension brought the floor's fall-off back. F2 (B2): C1(b)'s plate did not register, so its test could not fail. r1
also wrote five notes. This round covers only the fix's delta.

Gate: the Tracker line read `IMPLEMENTED` with a fix-1 note. The fix checkpoint `89619f16` is in `git log` on
`feature/native-development` (HEAD `8ea3df80`).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Perimeter check
- `git show --stat 89619f16` lists 4 files:
  - `crates/infra/src/imaging/studio/pixels.rs` (F1);
  - `crates/testkit/src/fake_develop.rs` (F1/F2);
  - `crates/testkit/tests/suite/native/sc5_evening.rs` (F1/F2);
  - the plan, where the diff touches only the Tracker line and adds a Review log entry.
- All of these are within the files r1 allowed.
- `git diff --stat 89619f16 HEAD` shows only pipeline artifacts: the fix handoff and the re-review prompt. The working
  tree was clean on arrival.
- **Checks on this tree, one cargo command at a time:**
  - `cargo test -p psm-testkit --test suite -- native::sc5_evening::`: 20/20.
  - `cargo test -p psm-infra --lib`: 31/31.
  - `cargo test -p psm-testkit --test suite -- native:: p01_storage_identity::`: 246/246.
  - `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` and `npm run typecheck`:
    all exit 0.
- No full suite was run. The fix touched no shared code (store, migrations, services) (flow.md §4A).

## Findings resolved
- **F1: resolved as its correction said.**
  - `apply_decisions` now passes `(!decisions.evening).then_some(&decisions.surface)`. `extend_set` computes
    `fall_off = surface.map_or(1.0, F(t)/F(s))`.
  - With evening on, the edge sample is ref × S and is continued as `value / ratio × min(ratio, 1.1)`. That gives
    ref × S for S ≤ 1.1, which is the evened level that SRS5 and MC-SR6a's "set's continuation" ask for.
  - With evening off, the factor is the same expression as before (target over source), so C5(a)–(c) behave as
    before.
  - `extend_set` has only one call site.
  - The new test `sc5_c5a_evened_set_continues_without_the_fall_off` reproduces r1's probe: a 0.9 → 0.6 floor, Even
    background on, and the far band 610–640 must be within ±3 % of the adjacent evened set at 447–460. r1 measured
    the old code at 0.73 against 0.93 in this scene, so the test can fail. The test also asserts `evening` and
    `applied`.
- **F2: resolved. The divergence is sound.**
  - C1(b) now asserts three things: `RegistrationOutcome::Registered`, a carried `set_region` whose runs cover
    w × h, and bit-equal S words.
  - **Divergence.** The whole-frame outline comes from `studio_set_outline`, a person's outline (C4(b)'s path), not
    from the automatic finder. That still meets the row's input, "a wide plate that registers". The implementer
    showed that the automatic outline cannot cover a full frame because of the row slant (note 1 below).
  - **Why the test can now fail.** Dividing by the registered plate would cancel the feature squares and the tiles
    in S. S would then not be bit-equal to the fitted-surface S, which keeps those features as deviations.
  - **`fake_develop` refactor.** `set_with_surroundings` still runs `lit_floor` → features → stand → wall → piece in
    the same order, so its pixels are unchanged. Its existing callers are in `sc5_evening.rs` only.

## Triage
No blocking item remains, so nothing needs triage.

| Item | Class | Disposition |
|---|---|---|
| F1 | resolved | — |
| F2 | resolved | — |
| Note 1 (r2): `find_set_region` row slant | not blocking (DROP class: robustness, ~1 analysis row) | backlog → SC6 or the set-outline screen phase |
| Note 2 (r2): evened continuation can sample un-evened ring pixels | not blocking (DROP class: speculative, needs a piece within 2 % of the set's edge) | backlog → M-SR6 studio day |

## Remaining findings
None blocking. The two new notes were appended to `docs/implementation/backlog.md` under "SC5_evening_and_set_extension
re-reviewer r2":
1. **Row slant in `find_set_region`.** It closes the first and last rows on a slant (left points at `y/h`, right
   points at `(y+1)/h`). On a set that fills the frame, half of the top and bottom analysis rows then fall outside
   the carried region. Those pixels drop out of the fit's domain and can be replaced by extension.
2. **Mixed edge sample with evening on.** `extend_set`'s edge sample spans 2 % of the long edge, but evening skips the
   0.5 % ring around the piece. If the piece stands within 2 % of the set's boundary, the continuation's level mixes
   evened and un-evened floor. With the fall-off factor now 1, that mix is carried across the replaced area.

r1's five notes stand as written. The guide's §Studio clean-up is not stale, because it does not describe the
continuation's fall-off.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| r1 note 1 (`shade` caps at 1.1, not 1.0) | SC6 or later polish |
| r1 note 2 (no re-queue of following photos on switch, outline or reference white) | SC6 |
| r1 note 3 (C4(b) does not assert `studio_changed`) | the screen phase that relies on it |
| r1 note 4 (row-wise hole fill keeps an enclosed stand) | M-SR6 studio day |
| r1 note 5 (architecture-graph anchors) | next graph pass |
| r2 note 1 (row slant) | SC6 or the set-outline screen phase |
| r2 note 2 (mixed edge sample) | M-SR6 studio day |

## Lessons for the plans
- **Name a registering fixture.** A row whose input is "X registers" should name a fixture that registers, or ask
  the test to assert registration. C1(b) passed for a whole round without registering.
- **Sparse feature scenes break under small framing changes.** On these scenes registration does not survive a 1 %
  scale or a 1 px shift (fix r2: 13 and 29 inliers against the 40 required). A future row that needs a plate framed
  differently from its photo should name SC2's `textured_floor`.

## Probe declaration
- No mutation probes were run and no file was edited for probing.
- No production file was touched.
- Test runs wrote only to TestApp temp folders, plus `/tmp/sc5_tc.log` (typecheck output).

## Write perimeter
- This handoff.
- `docs/implementation/plans/SC5_evening_and_set_extension.md`: the Tracker line (→ APPROVED) and a Review log entry.
- `docs/implementation/backlog.md`: two appended notes.
- `docs/implementation/narratives/SC5_evening_and_set_extension.md`: new.
- Nothing was committed.
