---
plan: NE16_perspective_core
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---

# NE16 · Perspective core: re-review r2 (after fix 1)

**Gate.** The tracker read `IMPLEMENTED` with a fix-1 note. The fix checkpoint `83aa3465` is in `git log`. Passed.

**Review history.** Review r1 settled C1–C8(a), the perimeter of `f1d9073c`, H1–H8 and the guide. It raised one
blocking finding: F1 (B1). A photo that left native kept its perspective and could no longer be framed. This round
checks only the fix's delta and the seam it changed.

## Perimeter check

`git show --stat 83aa3465` lists four files:
- `crates/core/src/services/composition.rs`
- `crates/core/src/services/develop.rs`
- `crates/testkit/tests/suite/native/ne16_perspective.rs`
- `docs/implementation/plans/NE16_perspective_core.md` (the Tracker line and the Fix 1 log entry)

All three code files are in F1's allowed list. No store or port file changed. `git diff 83aa3465 HEAD -- crates apps`
is empty, so the tree under review is the fix tree. Clean.

**Checks.** Run by the reviewer one at a time on that tree:

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite native::ne16_perspective::` | 7/7 (includes `ne16_fix1_…`) |
| `cargo test -p psm-core` | 367/367 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 |
| `cargo fmt --all -- --check` | 0 |
| `npm run typecheck` (apps/desktop) | 0 |

The fix's stamp ran on the same tree, so it stands without a re-run:
- the native, composition and undo suite modules: 246;
- `psm-desktop ne16`: 5.

## Findings resolved

**F1: resolved, through a sound declared divergence.**

- **Leaving native, in the same transaction.** `switch_source_in`'s Capture One branch calls `drop_perspective_in`
  inside `set_session_source`'s transaction. It is the only path by which a photo leaves native:
  - `set_photo_develop_source` has a single caller;
  - `develop_natively` only goes *to* native.

  A photo with a perspective then gets:
  - `compositions.perspective` NULL;
  - the native fingerprint's perspective null;
  - a saved change through `save_perspective_composition`: revision + 1, and the session counted as changed.

  A photo without a perspective is untouched.
- **Framing never fails on a non-native photo.** `perspective_frame_of` returns `None` for a photo that is not native.
  So `set`, `apply` and `reset` (through `region_for`) cannot hit the old `invalid_value` because of a stale column.
  `set_perspective`/`clear_perspective` still refuse a Capture One photo through `native_source`, as assumption 7
  intends.
- **Declared divergence: the frame goes back to the source frame.** The fix also resets the frame to the source frame
  and applies MC-ND13 §7's row "Perspective set, changed or removed":
  - `origin = default`: the default framing is made again;
  - `origin = user`: the photo goes to `needs_review` (`geometry`) with the mapped proposal.

  This is sound. §7 has no row for native → Capture One. "Removed" is the row that names this change. A native
  fingerprint whose perspective is null must name the source frame (§7). NE12's native → Capture One row then compares
  the true native size.
- **The refactor moves code without changing it.** The row-1 arithmetic moved from `change_perspective` into
  `perspective_change` unchanged. I compared it line by line in the diff.
- **Preconditions hold.** `raw_info` and `fingerprint.native` are always present when a perspective exists, because
  setting one requires both. Every photo has a composition row: one is inserted with the photo and missing ones are
  backfilled. So the new `tx.composition` read cannot make a session switch fail.
- **The test can fail.** `ne16_fix1_…` asserts at `CompositionService`, after `set_session_source`:
  - perspective `None`, the fingerprint's perspective `None`, and the source frame;
  - then `set` keeps the given rect and `reset` succeeds.

  Without the drop, the first assertion fails. The previous code also fails the `set` and `reset` steps (my r1 probe).

## Triage

No blocking items remain, so nothing is triaged MUST.

| Item | Class | Disposition |
|---|---|---|
| N1. Undo of an earlier perspective clear can write a perspective back onto a photo that has since left native (the fix handoff's note; `history.rs` was outside F1's files) | DROP (speculative; framing ignores it; needs set → clear → switch → undo) | backlog |
| N2. `docs/guide/04_change_impact.md` lacks "leaving native drops the perspective" | DROP (guide note, flow §7A) | backlog |

## Remaining findings

None blocking. Two notes, N1 and N2 above, were written to `docs/implementation/backlog.md`. Notes 1–4 from r1 stay in
the backlog as they were.

**N1 detail.** After the undo, the Capture One photo holds a perspective column. Framing ignores it, so nothing goes
wrong while the photo stays on Capture One. If the session is later switched back to native, that old perspective
would apply again. I reasoned this from the code and did not run it. A guard in history's composition restore (no
perspective onto a non-native photo) would close it. Destination: NE17, which builds the perspective editor and its
undo.

## Carry-forward dispositions

| Note | Destination |
|---|---|
| r1 note 1: paste/apply fitted to the box, not the region | NE17 |
| r1 note 2: three default-remaking paths use plain `default_rect` | NE17 / backlog |
| r1 note 3: bilinear vs "bicubic" | backlog (owner, if sharpness matters) |
| r1 note 4: horizon-crossing frame | book MC-ND13 §4 fold |
| r2 N1: undo restoring a perspective onto a non-native photo | NE17 |
| r2 N2: guide row | the next guide-touching phase |

## Lessons for the plans

- When a fix adds a state transition (here, leaving native), its allowed-files list should include the history
  restore. Undo can bring back any column that the transition clears.

## Probe declaration

No probes. No production or test file was touched. No database or state side effects.

## Write perimeter

- `docs/implementation/plans/NE16_perspective_core.md`: the Tracker line, and the Review r2 entry appended to the Review
  log
- `docs/implementation/backlog.md`: one appended line
- `docs/implementation/narratives/NE16_perspective_core.md`: new
- this handoff

Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
