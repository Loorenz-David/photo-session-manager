---
plan: SC11_beyond_the_edge
role: implement
round: 1
state: BLOCKED
date: 2026-12-21
actor: codex
---

# SC11 implement r1 — response DTO perimeter gap

## What was built
A photo may now be framed beyond a named side of its source frame when its shot allows studio clean-up. The current allowance uses the shot margin, registered wide-plate coverage and a 15% continuation floor. The saved composition view in core carries the current four-sided allowance. The shared Rust/Mac geometry cases accept and refuse outside rectangles at the specified edges.

The native output stage enlarges the linear frame and fills outside pixels from the registered wide plate, developed with the photo's own controls, or from set continuation. It preserves in-frame pixels. A classification, clean-up switch, margin, plate or perspective change that removes required allowance marks the unchanged rectangle `needs_review` (`frame`) in the change's transaction. Export and publish refuse it until the photographer reframes.

**SC11 is incomplete:** the Mac Tauri command and phone response do not yet carry `allowance`, so C6(a) is unimplemented.

## Tests → criterion rows
| Row | Evidence | Result |
|---|---|---|
| C1 | Seven `sc11_c1*` mechanism cases | Pass |
| C2(a), C2(b) | Existing zero-allowance and new allowance rows in `composition_cases.json`; Rust `c1c_validate` / `sc11_c2b_allowance_rows` | Pass |
| C3(a), C3(c) | `sc11_c3a_registered_plate_fills_the_outside_and_preserves_the_original`: registered plate, output dimensions, pre-resize 16-bit equality over the entire original frame, outside floor JPEG comparison | Pass |
| C3(b) | `sc11_c3b_without_a_plate_continuation_reaches_fifteen_percent_only`: output fill at −0.15, refusal at −0.16 | Pass |
| C3(d) | `sc11_c3d_wide_plate_develop_uses_the_photos_exposure_and_white_balance`: fake engine requests for plate and photo | Pass |
| C4, C4(f) | Five change-boundary tests plus safe margin reduction | Pass |
| C5(a) | `sc11_c5_export_and_publish_refuse_until_the_condition_photo_is_reframed_inside`: both refusal names, success after reframe, in-frame native output equality | Pass |
| C6(a) | Tauri and phone response tests cannot be written in the declared perimeter | Blocked |
| C7(a) | Existing `geometry.test.ts` reads all shared rows with zero default | 57 pass |

## Assumptions
- `Allowance` is four fractions on the turned frame. Missing margin or registration extents give zero coverage; without a plate, the allowance can still reach 15% through continuation.
- The developed linear frame is enlarged with an origin offset. The mask's outside values are zero (background).
- Coverage is measured from the registered plate's projected analysis-image corners over the full photo edge. The current wide plate is used for following photos and the pinned plate for pinned photos.
- For uncovered outside pixels, the nearest frame-edge sample is continued with the existing set falloff, shadow ratio and seeded grain arithmetic.

## Deviations
- The original C7 instruction said to leave `geometry.test.ts` unchanged, but the orchestrator note explicitly permits its minimal change. Its hard-coded counts and missing allowance argument were updated.
- Compiler-required signature changes touched `cr20_split_reframe.rs`, `cr25_frame_change.rs` and `p58_fast_compose_on_camera_preview.rs`; they only pass the current or zero allowance.
- The plan names `crates/integrations/src/phone/wire.rs` for the phone composition DTO. That file defines the incoming `CompositionBody`. The actual response is `PhoneComposition` in `crates/core/src/services/phone_view.rs:162`. The Mac response is `CompositionDto` in `apps/desktop/src-tauri/src/commands/compositions.rs:177`. Neither response file is in the Files expected list or the orchestrator's additions. `bindings.ts` is listed but its source DTO is not. Project doctrine requires the declared file perimeter, so the two response types were not changed. The plan needs those files and the phone/Tauri behavior-test seam added for C6(a).
- The SC11 tracker remains NOT_STARTED. The full closing gate was not run because C6(a) remains impossible as written. No sandbox command was refused.

## Files changed
`apps/desktop/src/features/compose/__tests__/geometry.test.ts`; `crates/core/src/domain/{composition,studio}.rs`; `crates/core/src/mechanisms/{composition.rs,composition_cases.json,studio_cleanup.rs}`; `crates/core/src/ports/store.rs`; `crates/core/src/services/{composition,develop,review,template_placement,templates}.rs`; `crates/infra/src/imaging/{render.rs,studio/pixels.rs}`; `crates/infra/src/sqlite/{ensure,store,studio}.rs`; `crates/integrations/src/{develop/mod.rs,develop/render.rs,studio/mod.rs}`; `crates/testkit/tests/suite/{cr20_split_reframe.rs,cr25_frame_change.rs,p58_fast_compose_on_camera_preview.rs,native/mod.rs,native/sc11_beyond_edge.rs}`; `docs/guide/{02_architecture,04_change_impact}.md`; SC11 plan Review log; this handoff. The prior checkpoint `f03033f0` already changed other SC11 files.

## Checkpoint SHA
This handoff is in the single `CHECKPOINT (not approved):` commit for this continuation; see the runner's commit record or `git log -1` for the SHA.

## Stamp
| Command | Result |
|---|---|
| `cargo test -p psm-core sc11_ --lib` | 9 passed |
| `cargo test -p psm-core composition::tests --lib` | 6 passed (old and new shared rows) |
| `cargo test -p psm-testkit --test suite native::sc11_beyond_edge::` | 10 passed |
| `cargo test -p psm-testkit --test suite native::sc4_decisions::` | 8 passed earlier in this run |
| `cd apps/desktop && npx vitest run src/features/compose/__tests__/geometry.test.ts` | 57 passed |
| `cargo check -p psm-testkit` | passed |
| `cargo check -p psm-desktop` | passed |
| Full closing gate | not run; C6(a) is blocked by the plan perimeter |

## Manual try-out
Run `cargo test -p psm-testkit --test suite native::sc11_beyond_edge::` and `cargo test -p psm-core sc11_ --lib`. The first test creates fake native shots and a wide plate, saves a beyond-edge framing, verifies its output, then checks the review and export/publish behavior. The editors' outside-region UI belongs to SC12; the C6 response field is still missing.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The orchestrator can amend the plan's file perimeter to include the actual two response DTO files and their boundary tests.
