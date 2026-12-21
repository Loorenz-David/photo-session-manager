---
plan: NE17_perspective_compose
role: fix
round: 2
state: DONE
date: 2026-12-21
actor: opus
---

# NE17 perspective in Compose: fix 1 (round 2)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED` (review r1). The gate passed.

## Finding → what changed → files
- **F1 (blocking, B1 + B2; route: production): the phone feed carried no perspective.**
  - `PhoneComposition` gains `perspective: Option<Perspective>` with `#[serde(skip_serializing_if = "Option::is_none")]`.
  - The photo builder (`image`) fills it from the stored composition (`c.perspective.clone()`).
  - The quick-framing builder (`quick_ref`) sets it to `None`.
  - New C6(b) `TestApp` test `ne17_c6b_phone_view_carries_the_stored_perspective_and_omits_it_without_one`. It shoots one untemplated native session with two Main photos and saves a perspective on one of them (the case file's `aspect.projected` points, aspect 1.25). It then reads `phone_view` and checks:
    - that photo's `PhoneComposition.perspective` equals the stored one, both as a struct and as JSON `{"points", "aspect": 1.25}`;
    - the other photo's composition JSON has a `rect` and no `perspective` key.
  - **`full_frame` gate (backlog note 1): not hit.** Both native photos receive a composition in the test, so the gate does not exclude a natively developed photo's served preview. Nothing was widened.
  - `apps/desktop/src/phone/api.ts` was not changed. Its optional `perspective?: {points, aspect} | null` already matches the wire shape. The type is written by hand, so there are no generated bindings to regenerate.
  - Files: `crates/core/src/services/phone_view.rs`, `crates/testkit/tests/suite/ne17_phone_perspective.rs` (new), `crates/testkit/tests/suite/main.rs` (one `mod` line).

## Divergences
None. The correction was applied as written.

## Files changed
Write perimeter, all in checkpoint `93e1bc5c`:
- `crates/core/src/services/phone_view.rs`
- `crates/testkit/tests/suite/ne17_phone_perspective.rs` (new)
- `crates/testkit/tests/suite/main.rs`
- `docs/implementation/plans/NE17_perspective_compose.md` (the Tracker line and the "Fix r2" Review log entry only)

Not in the checkpoint: this handoff, which the runner commits.

Mutation-probe files: none (flow.md §4; no mutation regime).

## Checkpoint SHA
`93e1bc5c`

## Stamp
The commands ran one after another on the tree before the checkpoint. No shared code changed, so the full suite was not run.
- `cargo test -p psm-testkit --test suite ne17_phone_perspective::`: 1 passed.
- `cargo test -p psm-testkit --test suite -- phone cr16_ lv10_ ne17_`: 212 passed, 0 failed. This covers every phone-wire module, including LV10 composition and CR16 quick framing.
- `cargo clippy -p psm-core -p psm-testkit --all-targets -- -D warnings`: clean.
- `cargo fmt --all --check`: clean.
- `npm run typecheck` (apps/desktop): exit 0.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
