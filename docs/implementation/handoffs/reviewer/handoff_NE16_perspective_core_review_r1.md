---
plan: NE16_perspective_core
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-21
actor: opus
---

# NE16 · Perspective core: review r1

**Gate:** the tracker read `IMPLEMENTED` and checkpoint `f1d9073c` is in `git log`. Passed.

## Verified correct

- **Perimeter.** `git show --stat f1d9073c` lists 36 paths. They equal the handoff's "Files changed" (the plan's list
  plus the disclosed deviations, each needed by a listed change). Nothing is extra or missing.
- **Checks (reviewer run, tree = `f1d9073c` + runner's prompt/handoff commits, no code change):**

  | Command | Result |
  |---|---|
  | `cargo test -p psm-core perspective` | 13/13 |
  | `cargo test -p psm-core` | 367/367 |
  | `cargo test -p psm-testkit --test suite native::ne16_perspective::` | 6/6 |
  | `cargo test -p psm-desktop ne16` | 5/5 |
  | `cargo clippy --workspace --all-targets -- -D warnings` | 0 |
  | `cargo fmt --all -- --check` | 0 |
  | `npm run typecheck` | 0 |

  The implementer's full-suite stamp and class-B stamp stand (`PSM_APPLE_TESTS=1`, 30 passed): nothing contradicts them.
- **Rows.**
  - **C1:** `validate_points` checks convexity by the sign of every turn in source pixels. The 20°/160°/5 % limits are
    inclusive and the shared case file drives all rows; a wrong outcome on any row fails the test.
  - **C2:** Zhang–He uses `f = f35·hypot(W,H)/hypot(36,24)` with the principal point at the centre. It falls back to
    the side ratio when `f35` is missing, when a side pair is parallel within 0.5°, or when `f² ≤ 0`. The fallback is
    asserted by exact equality, and C2(c) checks `a0 × t`.
  - **C3:** the 8 × 8 direct solve maps the four points onto an axis-aligned, area-preserving rectangle of aspect `a`.
    The frame is the ceiled box clipped to 3× the rectangle. The valid region is the inverse half-plane clip, with
    the sign taken at the rectangle.
  - **C4(a):** the service refuses a corner 0.5 % outside a slanted edge and a rect beyond the region. The stored
    composition is equal afterwards, revision included.
  - **C4(b):** the bisection default fails when grown by 1e-3. It is checked both in the unit test and through
    `reset`.
  - **C5(a)–(e)** at the Tauri IPC:
    - revision + 1, with the default re-made in the new frame;
    - one undo restores the composition exactly (all but revision and time);
    - `needs_review`/`geometry` with `refit_rect_in` of the boxed mapped corners;
    - change and clear follow the same rows;
    - `perspective_invalid`, and `invalid_value` for a Capture One photo, leave the composition unchanged;
    - a published session turns dirty.
  - **C6(a):** `CompositionValues` holds no perspective, so paste and apply carry rect, turns and straighten only.
    The plain save leaves `compositions.perspective` untouched, so a target's own perspective stays.
  - **C7(a)–(c):**
    - `NativeOutputs::warp_of` gives `H` and the frame size; the engine warps before its tonal stack.
    - The fake samples the mask at the same source position. C7(b) compares adjusted against plain, so it fails if
      the mask ignores `H`.
    - The analysis key and the mask bytes are unchanged.
  - **C8(a):** the Core Image corners are given in bottom-left coordinates. The test's rectangle is off-centre, so a
    wrong flip fails it.
- **Seams probed.** Native frame re-adoption (`DevelopService::adopt_native_frame`, `adopt_frame_tx`'s SQL) skips
  photos already native, so a re-render cannot overwrite the perspective frame. A copied photo carries the column.
  The output cache key moves with the composition revision.
- **Assumptions.** None contradicts the book. Each is reported to the owner below or in the backlog.
- **H1–H8 hold.** The Core Image filter lives only in `apple-engine` (H3/H7), the commands are thin calls into
  `instant`/the service (H8), and there are no live services.
- **Guide.** `02_architecture.md` and `04_change_impact.md` are updated.

## Findings

### F1: B1 · route: production · a photo that leaves native keeps its perspective and can no longer be framed

- **What is wrong.** Switching a session to Capture One goes through `DevelopService::set_session_source` →
  `switch_source_in`, which is reachable from NE15's per-session switch. It changes the photo's develop source but
  leaves `compositions.perspective` and the perspective frame in place. Every framing command then resolves the
  region (`CompositionService::region_for` → `perspective_frame_of` → `native_source`) and fails with
  `invalid_value` "only a natively developed photo takes a perspective". `perspective_clear` fails the same way. The
  photo cannot be framed, reset or cleared any more.
- **Evidence.** A temporary suite test was appended to `ne16_perspective.rs`, run, then restored with
  `git checkout`. The file's SHA-1 is `23881db3…` before and after. The test: a native photo, `set_perspective`,
  `set_session_source(CaptureOne)`, 20 ticks. Result: perspective `Some(..)`, frame 710 × 481,
  `set` → `Err(InvalidValue)`, `reset` → `Err(InvalidValue)`, `clear_perspective` → `Err(InvalidValue)`.
- **Authority.** MC-ND13 §2 and the plan's Notes (a perspective is only for native photos); 10D MC-27 (framing set and
  reset); MC-ND14 §2 (switching a session).
- **Correction.** When a photo leaves native, its perspective goes with it, in the same transaction as the source
  switch: `compositions.perspective` becomes NULL and the native fingerprint's perspective null. From there its
  frame follows NE12's existing source-switch rows. No framing command may fail on a non-native photo because of a
  stored perspective. Add one suite test at `CompositionService`: switch, then `set` and `reset` succeed and
  `perspective` is `None`.
- **Files the fix may touch.** `crates/core/src/services/develop.rs`; `crates/infra/src/sqlite/{store.rs,
  develop.rs}`; `crates/core/src/ports/store.rs` (only if a store method is needed);
  `crates/core/src/services/composition.rs`; `crates/testkit/tests/suite/native/ne16_perspective.rs`.

No other blocking findings. Every row's test observes its outcome at the row's boundary and fails on a wrong one.

## Notes written to backlog

Four notes under "NE16_perspective_core reviewer r1":
1. Paste/apply across frames is fitted to the box and not the valid region, so it may be refused where it could be
   fitted.
2. Three paths still remake a default with plain `default_rect`: Back to template, template re-placement, and
   Re-develop with a new decoder.
3. Task 6 says "bicubic", but the delegated Core Image sampling is bilinear.
4. When the horizon crosses the photo, the frame is the box of the valid region (assumption 4); the book could
   absorb this.

## Lessons for the plans

- The plan named copy/paste/apply (§8) but not the source switch back to Capture One, which NE12/NE15 already
  allowed. A plan that adds per-photo state only for one source should list the transitions out of that source.

## Probe declaration

One temporary test was appended to `crates/testkit/tests/suite/native/ne16_perspective.rs` and then restored with
`git checkout`. The SHA-1 `23881db3d79f5217cd83662f79a52aaff1ff2462` was the same before and after. The probe used
only `TestApp` temp directories. No production file was touched.

## Write perimeter

- `docs/implementation/plans/NE16_perspective_core.md` (the Tracker line and the Review log entry)
- `docs/implementation/backlog.md` (one appended line)
- this handoff

Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
