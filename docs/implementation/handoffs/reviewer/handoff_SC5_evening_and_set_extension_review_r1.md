---
plan: SC5_evening_and_set_extension
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-21
actor: opus
---

# SC5 review r1: CHANGES_REQUESTED (2 blocking, 5 notes)

Gate: the Tracker line read `IMPLEMENTED`; checkpoints `f5ef787b`, `25c66062`, `4d041ec8` are in `git log`
(branch `feature/native-development`, HEAD `af908a03`). The plan has no units.

## Verified correct

**Perimeter.** `git diff --stat f5ef787b^ 4d041ec8` shows 26 paths. They equal the handoff's declared list (Codex set
plus the continuation's three). Outside the plan's original list, and declared as deviations: `apple-engine/src/lib.rs`
(PC-5 version bump 3 → 4), `sqlite/ensure.rs` (the `even_override` column), `p01_storage_identity.rs` (the schema
list) and `sc4_decisions.rs` (L5). The plan named `audit.rs`, `develop/jobs.rs` and `develop/render.rs`, but none of
them needed to change: the audit takes the background zone through `FramePlan::exempt`. Nothing undeclared.

**Checks (reviewer, this tree).**
- `cargo test -p psm-testkit --test suite -- native::sc5_evening::`: 19/19.
- `cargo test -p psm-infra --lib -- sc5`: 2/2 (C1(a), C4(a)).
- `cargo test -p psm-testkit --test suite -- native:: p01_storage_identity::`: 245/245. This covers SC4 with its L5
  fixture, NE16·C7(b) after the fake's offset was restored, and the P01 schema list.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0. `cargo fmt --all -- --check`: exit 0.
  `npm run typecheck`: exit 0.
- The implementer's full-suite stamp stands, because the tree is unchanged since `25c66062` apart from the plan doc.
  Its 65 camera and timing failures are the known load flake.

**Production, read against the rows and amendments.**
- `effective_evening` is `override.or(pinned).unwrap_or(switch)`, which matches MC-SR11 §5 and L28.
  `cleanup_get().evening` uses it with the photo's stamped set. `cleanup_set_evening` writes the override, queues one
  `studio_cleanup` job unless one is already queued, and returns `NotFound` when the row is missing (L19).
- The set switch does not move `rev`, while the outline (manual and automatic) and the reference white do (L4). An
  identical automatic outline does not bump `rev` again. Effective evening enters `DecisionKeyInputs.evening`.
  Validation follows L12 and L27: at least 3 finite points in [0, 1], a current wide plate required, and RGB in (0, 1].
- `shadow_ratio`: linear Rec. 709 Y (L6), a quadratic fit outside the Subject mask and inside the carried region (L15),
  one robust refit at ratio < 0.9 (L7), σ = 4 blur on the ratio, a clamp to 0…1.2, and 16-bit words
  `S/1.2·65535` stored as `cleanup-<key12>-shadow.png` with SHA-256 in the decisions (L10). It is computed for every
  decided photo (L11). `cleanup_render` refuses a missing or changed shadow file.
- `background_zone` covers pixels with no Subject pixel within ⌈0.5 % of the long edge⌉, and only when evening is on
  or a set region was carried (L2, L3). `FramePlan::exempt` = zone ∪ background_zone ∪ the shift areas. The audit is
  otherwise SC4's.
- Evening: frame × (ref Y ÷ F) on `background_zone ∪ (zone ∧ ¬piece_now)`. It skips the ring near the piece except the
  roller regions and the vacated strip (L8, L30). The piece is never written. Order: rebuild → shift → contact shadow →
  evening → extension (MC-SR10 §2).
- `extend_set` writes only `background_zone ∧ ¬piece_now ∧ ¬set`. The grain is seeded by the render-key seed.
- `set_region_unknown` is recorded exactly when the preset has extension on, the set has a wide plate and no region
  was carried. That covers both "not registered" and "registered but no outline" (L14). There is no reason without a
  plate (C6(b)).
- F7 and `writes_pixels` count evening and extension (L25).
- H7 grep is clean. Tauri commands are one-line service calls (H8). Bindings, `studio.ts` and `readGuard.ts`
  (ACTION) are appended at the end. The guide's §Studio clean-up is updated.

**Tests judged as able to fail on a wrong outcome:** C1(a), C2(a) including +1 EV, C2(a)-L30, C2(b), C2(c),
C3(a)–(e), C3(f), C4(a), C4(b) (both), C5(a), C5(b), C5(c), C6(a), C6(b), C7(a).

**Assumptions** (handoff §Assumptions): none contradicts the intention.
- The fake sharpening offset and the L30 scene are test-fixture choices, explained adequately.
- The "S applied only where S < 1" claim is not quite what the code does (note 1).

## Findings

### F1: B1, route: production. With Even background on, set extension puts the floor's fall-off back into the replaced area
- **What is wrong.** `extend_set` (`crates/infra/src/imaging/studio/pixels.rs`) continues each off-set row from the
  adjacent in-set pixels and multiplies by `F(target)/F(source)`, where F is the fitted pre-evening floor surface.
  When evening has run first (MC-SR10 §2 order), those in-set pixels are already flat at reference white × S. The
  continuation then multiplies them by the original fall-off again, so the replaced area is not even while the set
  around it is.
- **Evidence.** A reviewer probe ran a temporary test, appended to `sc5_evening.rs` and removed afterwards. It used
  C5(a)'s registering set-with-surroundings scene on a floor falling from 0.9 to 0.6 linear, with Even background on.
  Mean linear Y over rows 300–360:
  - evened set at the right edge of the set: 0.93;
  - replaced wall area: 0.89 at x 462–480, 0.81 at x 540–560, 0.73 at x 610–640.
  - Control, same scene on a flat 0.9 floor: 0.89, 0.88, 0.86.
  The extra ~15 % drop is the predicted F(640)/F(460) = 0.6/0.684. With evening off, the continuation follows the
  floor correctly: 0.64 → 0.52.
- **Authority.**
  - 10M MC-SR10 §2: set extension runs after evening.
  - 10L SRS5: background = reference white × S.
  - 10L MC-SR6a: the replaced area is "the set's continuation".
  - Plan C5(a): "the replaced area continues the set's brightness (mean within 3 % of the adjacent set)", which the
    probe breaks by 20 % at the far edge.
  - Plan C2(a): an evened background is uniform within 2 % of the reference white.
- **Correction.** When `decisions.evening` is on, continue the evened set. Do not apply the fitted surface's
  `target_f/source_f` factor, since the evened floor's surface is flat. The level then stays reference white × the
  carried S. Add a C5(a) case: Even background on, on a falling floor (for example 0.9 → 0.6), where the replaced
  area's mean stays within 3 % of the adjacent evened set.
- **Files the fix may touch:** `crates/infra/src/imaging/studio/pixels.rs`,
  `crates/testkit/tests/suite/native/sc5_evening.rs`, and `crates/testkit/src/fake_develop.rs` if a builder takes the
  gradient.

### F2: B2, route: production (test). C1(b)'s "with wide plate" arm does not register, so the test cannot fail
- **What is wrong.** Row C1(b)'s input is "a set whose wide plate **registers** to the photo". In
  `sc5_c1b_shadow_words_do_not_depend_on_wide_plate`, the plate is the textured `lit_floor(0.9, 0.7)` without features.
  The probe found its registration to the photo is `Unregistrable`, the photo's status is `check`
  (`set_region_unknown`), and no set region was carried. With no registered plate, nothing about the plate can reach
  the photo's S. A build that divided by the registered plate (the branch N14 removed) would still pass the test, so
  the test cannot tell a wrong outcome from a right one.
- **Authority.** Plan row SC5·C1(b), MC-SR10 §7 (N14), flow.md §5 B2.
- **Correction.** Give the C1(b) scene features that register. For example, add `set_with_surroundings`' coloured
  feature squares to the shadowed lit floor, but no stand or wall, so the carried outline covers the whole floor and
  L15's fit domain equals the no-plate one. Assert `Registered` and that `decisions.set_region` is present, then
  compare the decoded words.
- **Files the fix may touch:** `crates/testkit/tests/suite/native/sc5_evening.rs`,
  `crates/testkit/src/fake_develop.rs`.

## Lessons for the plans
- **C1(b) vs L15.** Once the fit domain is "inside the carried set region" (L15), S does depend on the wide plate
  through its outline. C1(b)'s "bit-equal" holds only when the outline covers the photo's whole sampled floor.
  Future rows of this kind should name a fixture where the region covers the floor, or say "the plate's pixels are
  not S's denominator" instead.
- **Untested combination.** No row combined evening with set extension, and F1 lies in exactly that combination.
  When two operations run in sequence on the same pixels, a row should cover them together.

## Probe declaration
- One file touched: `crates/testkit/tests/suite/native/sc5_evening.rs`. The probe tests were appended, run and then
  removed by restoring a copy. SHA-1 before and after is `09a6e82574e90c6037a1491439ca6ce96f36b27d`; `git status` is
  clean.
- No production file was touched. Database and derived-file effects stayed in TestApp temp folders.

## Notes written to backlog
Five notes, appended to `docs/implementation/backlog.md` under "SC5_evening_and_set_extension reviewer r1".

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Write perimeter
- This handoff.
- `docs/implementation/plans/SC5_evening_and_set_extension.md`: the Tracker line and a Review log entry.
- `docs/implementation/backlog.md`: appended notes.
