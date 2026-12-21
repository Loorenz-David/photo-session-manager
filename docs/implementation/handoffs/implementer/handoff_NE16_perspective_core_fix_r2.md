---
plan: NE16_perspective_core
role: fix
round: 2
state: DONE
date: 2026-12-21
actor: opus
---

# NE16 · Perspective core: fix r2 (fix cycle 1)

**Gate:** the tracker line of `plans/NE16_perspective_core.md` read `CHANGES_REQUESTED` (review r1). Passed.
The task list is the review's one blocking finding, F1 (route: production).

## Finding → what changed → files

**F1 (B1): a photo that leaves native keeps its perspective and can then no longer be framed.**

- **What changed.**
  - `DevelopService`'s `switch_source_in` is reached by `set_session_source`. Its Capture One branch now calls a new
    `drop_perspective_in(tx, photo_id, at)` inside the switch's own transaction. When the photo's composition has a
    perspective, the drop applies MC-ND13 §7's "perspective removed" row:
    - `compositions.perspective` becomes NULL and the native fingerprint's `perspective` becomes null;
    - the frame goes back to the source frame (the native size from the develop row's `raw_info`);
    - `origin = default`: the default framing is made again. `origin = user`: the state becomes `needs_review`
      (`geometry`), with the old rect's corners mapped, boxed and refitted as the proposal;
    - the result is saved with the existing `StoreTx::save_perspective_composition` (revision + 1, the session's
      change counted as for any perspective change, MC-ND13 §8 / 10D MC-29).

    A photo without a perspective is untouched. From there, NE12's existing native → Capture One row
    (`adopt_switched_frame`) takes over when Capture One's first frame arrives.
  - `services/composition.rs`:
    - The row-1 arithmetic of `change_perspective` moved, unchanged, into
      `pub(crate) fn perspective_change(current, next, source, f35)`. `change_perspective` and the drop both call it.
    - `pub(crate) fn native_source_of(row)` reads the source frame and `f35` from a develop row.
    - `perspective_frame_of` (used by `set`, `apply` and `reset` through `region_for`) now returns `None` for a photo
      that is not native. A perspective stored on such a photo is ignored, so no framing command fails because of it
      (the correction's last sentence).
  - Suite test `ne16_fix1_a_photo_leaving_native_drops_its_perspective_and_can_be_framed`, at `CompositionService`
    after `DevelopService::set_session_source(session, CaptureOne)`:
    - right after the switch: `perspective == None`, the native fingerprint's perspective is `None`, and the frame is
      the source frame (600 × 400);
    - after 20 ticks: `set` saves the given rect with no perspective, and `reset` succeeds with no perspective.

    Red without the drop (checked by turning the call off for one run, then restoring `develop.rs` byte-identical
    from a copy): `left: Some(Perspective { … }) right: None` at the first assertion.
- **Files.** `crates/core/src/services/develop.rs`, `crates/core/src/services/composition.rs`,
  `crates/testkit/tests/suite/native/ne16_perspective.rs`. These are all within F1's allowed list. No store or port
  change was needed.

## Divergences

- **The frame returns to the source frame. It does not stay at the perspective frame.** F1's clause says the
  perspective is nulled "and from there its frame follows NE12's existing source-switch rows". I read this as the full
  §7 "perspective removed" row rather than only nulling the two fields. Leaving the frame at the perspective frame's
  size (e.g. 710 × 481) would cause three problems:
  1. **It contradicts the fingerprint.** The native fingerprint would read "perspective null" next to a frame that is
     not the source frame.
  2. **NE12's switch-back row would compare the wrong size.** That row compares the stored native frame with Capture
     One's. With the source frame restored, an equal-size Capture One frame at default geometry is carried, as
     `ne12_c4c` expects.
  3. **A quick round trip would leave the frame wrong for good.** Native → Capture One → native before Capture One
     reports a frame would keep the wrong frame permanently, because `adopt_native_frame` skips frames that are already
     native.

  The outcome F1 asked for holds: perspective NULL, fingerprint perspective null, the same transaction, and set and
  reset succeed.
- **No undo step for the drop.** The session switch is not an undo step. An older "Perspective NN" step is then
  refused by the history's existing check ("that photo already changed"), because the perspective and rect no longer
  match its after-state.

## Files changed (this cycle)

- `crates/core/src/services/composition.rs`
- `crates/core/src/services/develop.rs`
- `crates/testkit/tests/suite/native/ne16_perspective.rs`
- `docs/implementation/plans/NE16_perspective_core.md` (the Tracker line and the Fix 1 Review log entry only)
- this handoff (committed by the runner)

**Files touched by the temporary red check (applied, then reverted):** `crates/core/src/services/develop.rs`. The call
was replaced for one test run, and the file was restored from `/tmp/ne16_develop_backup.rs` before `cargo fmt`. The
committed diff contains only the fix.

## Checkpoint SHA

`83aa3465`: CHECKPOINT (not approved): NE16 fix 1 — a photo leaving native drops its perspective. The tree was clean
after the commit.

## Stamp

Tree = `83aa3465`. The commands ran one after the other:

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite native::ne16_perspective::` | 7 passed (6 + the fix test) |
| `cargo test -p psm-core` | 367 passed |
| `cargo test -p psm-testkit --test suite -- native:: p28_composition_foundation:: p34_composition_apply:: p39_undo_history_core:: p40_undo_history_values:: cr25_frame_change:: cr20_split_reframe::` | 246 passed |
| `cargo test -p psm-desktop ne16` | 5 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 warnings |
| `cargo fmt --all -- --check` | clean |
| `npm run typecheck` (apps/desktop) | 0 errors |

The full suite was not run. There was no store, migration or shared-port change. The composition refactor moves the
same arithmetic, and the new develop path acts only on photos that have a perspective. The native modules (NE12's
source-switch rows included) and the composition and undo modules all ran.

## Notes for the coordinator (not fixed: outside F1)

- **Undo can still put a perspective back on a Capture One photo.** Sequence: set a perspective, clear it, switch the
  session to Capture One, then undo the clear. History restores the full before-state (`history.rs`, which was not in
  F1's file list). The composition side now ignores such a perspective, so framing keeps working, but the column holds
  a stale value. A one-line guard in history's full-state restore would close it.
- **The guide does not mention the new rule.** `docs/guide/04_change_impact.md` could gain "leaving native drops the
  perspective". F1 did not allow guide files.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
