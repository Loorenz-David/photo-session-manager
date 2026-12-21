---
plan: SC11_beyond_the_edge
role: implement
round: 1
state: DONE
date: 2026-12-22
actor: codex (this continuation ran on Claude Opus 5.5, pipeline-implementer; earlier r1 sessions ran on codex)
---

# SC11 implement r1: beyond the edge (complete)

## What was built
On a shot where studio clean-up applies, a framing may now reach past the photo's edge. Each side's room (the
**allowance**) comes from the shot's margin, how far the registered wide plate reaches past that side, and a 15 % floor
from continuation. A photo with perspective, or one clean-up does not apply to, gets no room. Saving a framing checks
it against that room per side, in the turned frame. A straightened framing is checked against the enlarged rectangle.
With no room the rule is exactly the old one.

The output render enlarges the developed frame by the room. It fills the outside from the wide plate, developed with
the photo's own exposure, white balance and develop controls, wherever the plate covers. Elsewhere it continues the
set. The photo's own pixels stay bit-for-bit the same. Reclassifying the photo to Condition, switching clean-up off,
cutting the shot's margin, replacing the wide plate with one that does not register, or adding a perspective can each
remove room a saved framing uses. When that happens, the change's own transaction marks the composition
`needs_review` (`frame`) and leaves the rectangle as it was. Export and publish refuse that photo until it is
re-framed.

**This continuation (orchestrator note 2) finished C6(a).** The Mac composition response (`CompositionDto.allowance`)
and the phone session feed (`PhoneComposition.allowance`) now both carry the photo's current four-sided room, ready for
the SC12 editors. The closing gate found four defects in earlier r1 code, all now fixed: an output render of a photo
with no stored framing failed instead of reading zero room; the margin edit's query scanned `photo_places`; `p01` did
not expect the new registration columns; and clippy rejected one type as too complex.

## Tests → criterion rows
| Row | Test (boundary) | Result |
|---|---|---|
| C1 | `sc11_c1*` unit tests on `studio_cleanup::allowance`, one per input row (psm-core lib) | pass |
| C2(a) | shared `composition_cases.json` rows, unchanged, through Rust `validate` / `pixel_rect` (psm-core lib) | pass |
| C2(b) | new case rows with an `allowance` member (psm-core lib; the same rows read by `geometry.test.ts`) | pass |
| C3(a), C3(c) | `native::sc11_beyond_edge::sc11_c3a_registered_plate_fills_the_outside_and_preserves_the_original` | pass |
| C3(b) | `…::sc11_c3b_without_a_plate_continuation_reaches_fifteen_percent_only` | pass |
| C3(d) | `…::sc11_c3d_wide_plate_develop_uses_the_photos_exposure_and_white_balance` | pass |
| C4 (five causes) | `…::sc11_c4_reclassifying_…`, `…_cleanup_switch_…`, `…_shot_margin_cut_…`, `…_new_wide_plate_without_registration_…`, `…_perspective_…` | pass |
| C4(f) | `…::sc11_c4f_reducing_margin_without_crossing_the_rect_keeps_it_ok` | pass |
| C5(a) | `…::sc11_c5_export_and_publish_refuse_until_the_condition_photo_is_reframed_inside` | pass |
| C6(a) phone | `…::sc11_c6a_phone_feed_carries_current_allowance`: real photo with left margin 0.3 and a registered wide plate; the feed JSON carries `{left: 0.3, right: 0, top: 0, bottom: 0}` | pass |
| C6(a) Mac | `commands::compositions::sc11_tests::sc11_c6a_mac_composition_response_carries_current_allowance` (psm-desktop lib): `CompositionDto::from` a core view with left 0.3 serialises the same object | pass |
| C7(a) | `apps/desktop/src/features/compose/__tests__/geometry.test.ts` (counts read from the file, allowance passed, missing = zero) | pass |

## Assumptions
- `Allowance` is four fractions on the turned frame. A missing margin gives 0 on that side. A registration without
  extents has coverage 0, so the floor of 0.15 applies.
- Coverage is the conservative reach of the registered plate's projected quad along the side's whole length, over the
  analysis renditions (note 1 item 3).
- The extended frame is the developed linear frame enlarged with an origin offset. Mask values outside the original
  frame are 0 (background).
- Uncovered outside pixels continue the nearest frame-edge sample with the set's falloff, shadow ratio and seeded
  grain (SC5's `extend_set` arithmetic).
- **(this continuation)** On both wires, the allowance is left out when it is zero on every side, and a reader treats a
  missing allowance as zero. This is the case file's rule ("missing = zero") and matches the phone type note 2 asked
  for (optional). As a result, the composition JSON of every photo without room is byte-identical to before. Existing
  exact-JSON phone suites (`lv10`) and the `cr13` prediction case file stay valid, and the fixture was not regenerated.
- **(this continuation)** An output render for a photo id with no stored composition reads zero allowance. Such a photo
  has no framing beyond its edge. The NE2 lane tests render such ids.

## Deviations
- C6(a)'s Mac test is in `apps/desktop/src-tauri/src/commands/compositions.rs` (in note 2's perimeter), not in
  `native/sc11_beyond_edge.rs`. The testkit cannot depend on the desktop crate, because the desktop crate dev-depends
  on the testkit. Note 2 allows building `CompositionDto::from` the core view. That core view's allowance comes from
  real store reads, which C3(a) asserts (`a.composition(photo).allowance.left == 0.3`).
- Closing-gate repairs to earlier r1 code, all inside note 1's perimeter:
  `crates/integrations/src/develop/mod.rs` (the zero-allowance rule above);
  `crates/infra/src/sqlite/ensure.rs` (partial index `photo_places_shot_container ON photo_places(shot_container_id)
  WHERE shot_bound=1`, for the margin edit's `photos_bound_to_container` query, which `cr32` flagged as a scan);
  `crates/infra/src/sqlite/store.rs` (a `RegistrationRow` type alias for clippy `type_complexity`);
  `crates/testkit/tests/suite/p01_storage_identity.rs` (expects `plate_w, plate_h, photo_w, photo_h`, as note 1 allows).
- The plan names `crates/integrations/src/phone/wire.rs` for the phone DTO. That file holds only the incoming body, so
  it is unchanged. The response type is `PhoneComposition` in `services/phone_view.rs` (note 2).
- Earlier r1 sessions also touched `cr20_split_reframe.rs`, `cr25_frame_change.rs` and
  `p58_fast_compose_on_camera_preview.rs`, but only for compiler-required signature changes (the current or zero
  allowance passed).

## Files changed
This continuation: `apps/desktop/src-tauri/src/commands/compositions.rs`, `apps/desktop/src/phone/api.ts`,
`apps/desktop/src/services/bindings.ts` (regenerated by `export_bindings`), `crates/core/src/services/phone_view.rs`,
`crates/infra/src/sqlite/{ensure.rs, store.rs}`, `crates/integrations/src/develop/mod.rs`,
`crates/testkit/tests/suite/native/sc11_beyond_edge.rs`, `crates/testkit/tests/suite/p01_storage_identity.rs`,
`docs/guide/02_architecture.md`, `docs/implementation/plans/SC11_beyond_the_edge.md` (Tracker line and Review log),
and this handoff.
Earlier r1 checkpoints: see `f03033f0` and `b09a0932` (the core, store, render, studio, develop, case-file,
geometry-test and guide files listed in their Review log entries).

## Checkpoint SHA
r1 checkpoints in order: `f03033f0` (allowance mechanics), `b09a0932` (outside-frame core), then this continuation's
`CHECKPOINT (not approved): SC11 C6(a) allowance on the Mac and phone composition views` (the commit containing this
handoff; `git log -1 -- docs/implementation/handoffs/implementer/handoff_SC11_beyond_the_edge_implement_r1.md`).

## Stamp
| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (after the `RegistrationRow` alias; re-run after the last code change) |
| `cargo test --workspace --exclude psm-testkit` | exit 0, 6 min 28 s: psm-core 448, psm-desktop 204, psm-integrations 202, psm-infra 34, research 360 + 803, illustrate 16 + 169, apple-engine 30, others green |
| `cargo test -p psm-testkit` (the suite; with the line above = `cargo test --workspace`, split to fit the 10-minute command limit) | 3015 passed, 100 failed, 8 min 51 s |
| failures re-run alone: `cr32_query_plans`, `native::ne2_lane`, `p01_storage_identity` (after the fixes) | green (with `native::sc11_beyond_edge` 11/11: 52 + 66 passed) |
| failures re-run alone, unchanged code: `p45`, `p46`, `p48`, `p49`, `p50`, `p51b`, `p53`, `p54`, `p55`, `p57`, `p60`, `p63`, `ucn_settings_log` | green (112 + the 66 above). Under full parallel load they failed with "Bad file descriptor" / "did not settle" on fake-sidecar spawns, so they are load-related and not caused by SC11 |
| `cargo test -p psm-testkit --test suite -- cr13_prediction_cases:: lv10 native::sc11_beyond_edge::` | 21 passed |
| `cargo test -p psm-infra -p psm-integrations --lib` (after the last edits) | 34 + 202 passed |
| `cd apps/desktop && npm run typecheck` | exit 0 |
| `cd apps/desktop && npm test` | 383 files, 2607 tests passed |
| Apple-engine pixel tests with `PSM_APPLE_TESTS=1` | not run in this session (not set); the orchestrator may run them |

## Manual try-out
1. `cargo test -p psm-core composition` and `cargo test -p psm-core sc11_ --lib`: the shared framing cases, old and
   new, and the allowance rows. Every line should read `ok`.
2. `cargo test -p psm-testkit --test suite -- native::sc11_beyond_edge::`: 11 tests, every line `ok`. They make a fake
   native shot on a shot with a left margin, register a wide plate, frame past the left edge, check the output (photo
   pixels unchanged, outside filled from the plate), then make each of the five changes that remove the room and check
   that the framing is held for review, not clamped. They also check that export and publish refuse it, and that the
   Mac and phone views carry the room.
3. `cargo test -p psm-desktop --lib sc11_`: the Mac response carries `allowance`.
The editors that draw the outside region come with SC12.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
