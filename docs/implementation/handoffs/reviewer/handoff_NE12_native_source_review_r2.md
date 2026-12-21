---
plan: NE12_native_source
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---
# Re-review: NE12 Native as a source, round 2

**Verdict: APPROVED_WITH_NOTES.** R1-F1 is resolved. No blocking item remains. One new note is in the backlog.

**Review history.** Round 1 checked every row, H1–H8 and assumptions 1–9 and found them correct. That ground is
settled and was not re-verified. Its one blocking finding, R1-F1 (B2), was in the proof only: C2(a)'s "the provider
receives nothing" clause could not fail under `fail_all`. Fix 1 changed only the test file.

## Gate
- The Tracker line read `IMPLEMENTED` with a fix note.
- Checkpoint `2b78f60f` exists.

## Perimeter check
- `git show --stat 2b78f60f` lists two files:
  - `crates/testkit/tests/suite/native/ne12_source.rs`, which the finding allowed;
  - `docs/implementation/plans/NE12_native_source.md`, only the Tracker line and the Review log entry.
- `crates/testkit/src/fake_capture_one.rs` did not change, so `fail_all` and C6(a) are exactly as reviewed in r1.
- After the checkpoint, HEAD `6ecb6b61` adds only the runner's fix handoff and this round's prompt.
- No production file changed. The perimeter is clean.

## Checks
Run on HEAD `6ecb6b61`, one at a time:

| Check | Result |
|---|---|
| `cargo test -p psm-testkit --test suite native::ne12_source::` | 15/15 (C6(a) included) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` (apps/desktop) | clean |

No full suite was run: one test file changed, so the implementer's stamp stands (flow.md §4A).

## Findings resolved
**R1-F1 is resolved, by the correction's second route, as written.**
- `provider_work_of_an_arrival` does these steps in order:
  1. selects the session;
  2. clears the op list (session selection is tethering, as the plan's Notes say);
  3. imports `B` with the fake running normally;
  4. classifies `B` Main;
  5. ticks 5 × 15 s;
  6. returns `capture_one_work`.
- `capture_one_work` is L5's scope: any op naming the RAW, its file name or its variant, plus every `process:`,
  `process_started:`, `apply_style:`, `set_color_tag:`, `sync_folder:` and `set_current_collection:` op.
- The fake answers normally, so a stray call would be recorded.
- The `fail_all` arrival keeps the outcomes that need it:
  - the native preview as the Adjusted preview and thumbnail;
  - `arrival_develop` on every `develop_native` row;
  - `capture_one_preview = None`.
- The vacuous clause is removed.
- **Reviewer check by changed input** (flow.md §4: running the test with a changed input):
  - I appended a temporary test that calls the same helper on a Capture One-sourced session `N1`, ran it, then
    restored the file with `git checkout`. `shasum -c` reports it identical.
  - The helper returned `sync_folder:…/N1`, 3 × `find_image:…/B.ARW`, `find_image_in_folder:…/B.ARW`,
    `process_started:B:PSM Preview`, `process:B:PSM Preview`, and then `find_image`, `find_image_in_folder`,
    `process_started` and `process` a second time.
  - On a native session the same helper returns `[]`. The clause therefore fails on the wrong outcome, which matches
    the fix handoff's one-off check.

**Changed seam, read adversarially.**
- The new arrival `B` and the later `fail_all` arrival `A` are independent. `A`'s assertions do not depend on `B`.
- The helper's `activate` comes before `clear_ops`, as the plan's Notes require.
- I found nothing wrong.

## Triage
No blocking item remains, so there is nothing to classify as MUST or DROP.

| Item | Class | Disposition |
|---|---|---|
| (none blocking) | — | — |
| r2 note: the colour-tag part of C2(a)'s clause is not separately discriminated | note | backlog, carry to NE13 |

## Remaining findings
**None blocking.**

**Note (backlog, "NE12_native_source reviewer r2").** In this fixture a Capture One-sourced Main import records no
`set_color_tag`.
- So the clause bites through the follow and preview ops, but does not show the `enqueue_mirror_tag` guard on its own.
- The production guard was confirmed by the r1 probe.
- Carry to NE13: if a later row touches mirror tags, give it a fixture in which a Capture One photo does record a tag.

**Carry-forward dispositions.** The r1 notes stand as routed in r1:
- `UNASSIGNED_SESSION` → NE15;
- Files-list accuracy → planner;
- NE6 note 5 → NE14;
- the switch's `retouch_gen` bump → NE13.

The new r2 note goes to NE13.

## Probe declaration
- **Files touched:** one, `crates/testkit/tests/suite/native/ne12_source.rs`. I appended a temporary test, ran it, and
  restored the file with `git checkout`. `shasum -c` OK.
- **Production files:** none touched.
- **Database or state:** none outside the tests' temporary directories.

## Write perimeter
- `docs/implementation/plans/NE12_native_source.md`: Tracker line → APPROVED, and the Review log entry "re-review r2".
- `docs/implementation/backlog.md`: one appended note.
- `docs/implementation/narratives/NE12_native_source.md`: the owner narrative.
- This handoff.

Nothing is committed. There is no archgraph or other tool-recorded state.

## ⚠ OWNER DECISIONS REQUIRED (0)
None new. Projection card 1 is still open with the owner. It asks whether "equal frame size" in MC-ND13 §7 means the
same proportions or exactly the same pixel size. The build uses the literal "exact size" reading in one function,
`switch_frames_equal`. The card is repeated verbatim under "Needs you" in the narrative.
