---
phase: SC11_beyond_the_edge
title: Framing beyond the edge, the core — the allowance per side, validation with it, the outside filled from the wide plate or by continuation, and needs-review when the allowance is lost
difficulty: high
projection: no
implementer: default
depends_on: [SC6_cleaning_rules_and_check]
---
# SC11 — Beyond the edge (book `10M` MC-SR13; R-N10, R-N11; `10L` MC-SR6b; M-SR14)

**Tracker:** APPROVED (2026-12-22, opus (pipeline-reviewer) — re-review r2 APPROVED_WITH_NOTES: F1 and F2 resolved; one residual (undo across a turn of a beyond-edge framing) DROP to backlog for SC12, unreachable until the editors draw past the edge)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC6_cleaning_rules_and_check.md` reads APPROVED.)

## Goal
Where a shot allows it, a framing may reach past the photo's edge: `validate` takes an allowance per side, the renderer
cuts from the source frame extended by it, the outside is filled inside the zone, and a framing that loses its
allowance needs review instead of being clamped.
**Not here:** drawing the outside region in the editors (SC12); the margins' fields in the template editor (SC8 built
them).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3, §5 PC-3, PC-5 · book `10M` **MC-SR13**, MC-SR10
§2–§3, MC-SR11 §1, MC-ND13 §4 · book `10L` MC-SR6b · book `10D` MC-27 (validation, the pixel rule, `needs_review`),
MC-28, MC-29 · `crates/core/src/mechanisms/composition.rs` (`validate`, `pixel_rect`, `inside_after_straighten`,
`refit_rect`, `review_reason`) and `composition_cases.json`, `apps/desktop/src/features/compose/geometry.ts` + its
test (they read the same file), `crates/core/src/services/{composition.rs, export.rs, publish.rs (`needs_review`)}`,
`crates/infra/src/imaging/{render.rs (`render_frame`), studio/pixels.rs}`.

## Files expected to change
`crates/core/src/mechanisms/composition.rs` (`validate(values, frame, allowance)`, `pixel_rect`), 
`crates/core/src/mechanisms/composition_cases.json` (extended rows), `crates/core/src/mechanisms/studio_cleanup.rs`
(`allowance`), `crates/core/src/domain/composition.rs` (`Allowance`; the composition view carries it),
`crates/core/src/services/{composition.rs, studio.rs, review.rs, template_placement.rs}`,
`crates/infra/src/imaging/{render.rs, studio/pixels.rs (`fill_outside`)}`, `crates/integrations/src/develop/render.rs`,
`apps/desktop/src/features/compose/geometry.ts` (reads the new rows with a zero-allowance default so its existing test
stays green), `apps/desktop/src/services/bindings.ts`, `crates/integrations/src/phone/wire.rs` (the composition DTO's
`allowance`), `crates/testkit/tests/suite/native/{mod.rs, sc11_beyond_edge.rs}`, `docs/guide/02_architecture.md`,
`docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::studio_cleanup::allowance(applies, margins, has_perspective, coverage) -> Allowance` (MC-SR13 §1);
`mechanisms::composition::validate` with an allowance (§2); `pixel_rect` with negative origin (§3); in infra
`imaging::studio::pixels::fill_outside`.

## Tasks (in order)
1. `allowance` (§1): 0 per side unless clean-up applies to the photo, the shot's margins name the side, and the photo
   has no perspective; then `min(margin, max(coverage, 0.15))`, with `coverage` = how far the registered wide plate
   reaches past the frame on that side (0 when not registered).
2. `validate(values, frame, allowance)` (§2): each edge may lie up to its side's allowance outside 0…1 (sides in the
   turned frame); the straighten check uses the extended rectangle; with zero allowance exactly today's rule. Every
   existing caller passes the photo's allowance (zero wherever clean-up does not apply). `composition_cases.json` keeps
   its rows and gains rows with an `allowance` member.
3. Pixels (§3): `pixel_rect` may return a negative `left` or `top`; `render_frame` cuts from the source frame extended
   by the allowance (mapped back through turns, flip and straighten); the studio stage enlarges the linear frame by the
   allowance and `fill_outside` fills it — from the registered wide plate (developed with the photo's own white
   balance, exposure and develop controls, MC-SR10 §2) where it covers, else by the set's
   continuation (SC5's `extend_set` arithmetic) — as the last step of MC-SR10 §2; the outside of the frame is part of
   the zone; the original frame's pixels are unchanged.
4. Losing the allowance (§4): whenever a saved rect needs more than the current allowance (reclassified to Condition,
   clean-up switched off, margins reduced, the wide plate no longer registered, a perspective added) the composition
   becomes `needs_review` (reason `frame`); export and publish refuse it as they refuse any `needs_review`; it is never
   clamped silently. The check runs in the transaction of the change that reduces the allowance.
5. The composition view (Mac and phone DTO) carries the photo's current `allowance` for the editors.
6. Guide; change-impact row "anything that changes whether clean-up applies can invalidate a framing".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC11·C1 | `allowance` (unit), one test per row | applies, margin left 0.3, coverage 0.4; coverage 0.05; coverage 0 (not registered); margin 0.1, coverage 0.4; clean-up does not apply; a perspective set; no margin on that side | 0.3; 0.15; 0.15; 0.1; 0; 0; 0 | MC-SR13 §1, M-SR14 |
| SC11·C2(a) | `validate` (unit, `composition_cases.json`) | every existing row with zero allowance | the same answers as before this phase (the rows are unchanged) | MC-SR13 §2, 10D MC-27 |
| SC11·C2(b) | same, the new rows | left allowance 0.2: rect left edge at −0.2; at −0.21; right edge at 1.05 with right allowance 0; a rect turned 90° whose turned-frame left side has the allowance; a straightened rect whose corner needs the extended rectangle | accepted; refused; refused; accepted on the turned side only; accepted inside the extended rectangle and refused 0.5 % beyond it | MC-SR13 §2, M-SR14 |
| SC11·C3(a) | `TestApp` output render | a scene with a registered wide plate reaching 30 % past the left edge; the shot's left margin 0.3; a rect starting at −0.2 | output size = the format's; the part inside the original frame equals the same crop of the in-frame render bit for bit (before resize: compared on the 16-bit frame); the outside part shows the wide plate's floor (mean within 3 %) | MC-SR13 §3, M-SR14, 10L MC-SR6b |
| SC11·C3(b) | same | no wide plate; margin 0.3; a rect at −0.15 | accepted and filled by continuation; a rect at −0.16 is refused | MC-SR13 §1, 10L MC-SR6b "at most 15 %" |
| SC11·C3(c) | the audit on C3(a)'s output | — | passes: every pixel inside the original frame and outside the zone equals the clean-up-off render | MC-SR10 §6, M-SR3 |
| SC11·C3(d) | the fill inside C3(a)'s render | the photo's recipe has exposure +50 and temperature 4000 | the fake engine's develop request for the wide plate carries the same exposure, white balance and develop controls as the photo's (moved from SC4·C7(a) by N14) | MC-SR10 §2, R-N6, 10L MC-SR1 |
| SC11·C4 | the service that makes each change, one test per row | a photo framed at −0.2, then: reclassified to Condition; `cleanup_set_enabled(false)`; the shot's left margin reduced to 0.1; the wide plate superseded by one that does not register (coverage 0 → allowance 0.15); a perspective set | each: the composition is `needs_review` (`frame`) with its rect untouched | MC-SR13 §4, M-SR14 |
| SC11·C4(f) | same | the margin reduced to 0.25 (the rect needs 0.2) | the composition stays `ok` | MC-SR13 §4 |
| SC11·C5(a) | `ExportService`, `PublishService::confirm` | a session holding C4's Condition photo | both refuse with the existing needs-review error naming the photo; after re-framing inside the photo both succeed and the Condition output contains no pixel from outside the original frame (its size and content equal the in-frame render) | MC-SR13 §4, M-SR14, 10L SR7 |
| SC11·C6(a) | the composition view (Tauri command and phone DTO) | a photo with allowance left 0.3 | both carry `allowance: {left: 0.3, right: 0, top: 0, bottom: 0}` | MC-SR13 §1 |
| SC11·C7(a) | `geometry.ts`'s existing case-file test (unchanged test file) | the extended case file | passes (rows with an allowance are read with it; rows without default to zero) | MC-SR13 §2 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The member name and form of the allowance in `composition_cases.json`.
- How the extended frame is represented between the studio stage and `finish` (an enlarged frame with an origin
  offset), and the mask's values outside the frame (0: background).
- Where coverage is measured (on the analysis renditions, through the wide plate's registration).

## Manual try-out (owner; about 2 minutes; the editors come with SC12)
1. `cargo test -p psm-core composition` and `cargo test -p psm-testkit --test suite -- native::sc11_beyond_edge::` — every line `ok`.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: the allowance, the extended frame),
`docs/guide/04_change_impact.md` (row: what can make a framing need review).

## Notes
- `composition_cases.json` is shared with both editors; SC12 implements the allowance in `geometry.ts` and the phone's
  `geometry.ts` against the same rows.
- C4 enumerates MC-SR13 §4's five causes; no sampling.
- N14 (2026-12-20): the wide plate is the only plate whose pixels are used in the first build; C3(d) (the plate
  developed with the photo's values) came from SC4. The criteria count is unchanged.

## Orchestrator note (2026-12-21; binds this plan; continue from checkpoint f03033f0)
The r1 report is accepted: the gaps are in the plan's Files list, not the design. Keep what r1 built and finish C3–C7.
1. **Studio stage:** `crates/integrations/src/develop/mod.rs` joins the perimeter (the studio stage that enlarges the linear
   frame by the allowance and calls `fill_outside`, and the wide plate's develop request with the photo's own controls for C3(d)).
   `crates/integrations/src/studio/mod.rs` joins too (the registration writer, item 3).
2. **`needs_review` in the change's transaction (§4):** add one `StoreTx` operation in `crates/core/src/ports/store.rs`, for example
   `mark_frame_review(photo_id) -> Result<Option<(i64, i64)>>`, which sets `needs_review` with reason `frame` and leaves the rect
   untouched. Implement it in `crates/infra/src/sqlite/store.rs` and any fake store the compiler requires. Each of the five causes
   calls one shared helper in `services/composition.rs`, `check_allowance(tx, photo_id)`, inside its own transaction: the reclassify
   seam (SC6 L2, `template_placement`), `cleanup_set_enabled`, the template's margins edit, the wide plate's registration change,
   and a perspective edit. The services those causes live in join the perimeter only for that one call
   (`services/{develop.rs, templates.rs, studio.rs, cleanup*.rs}` as they exist).
3. **Coverage needs extents:** `PlateRegistration` (`crates/core/src/domain/studio.rs`) gains
   `extents: Option<RegistrationExtents { plate_w, plate_h, photo_w, photo_h }>` (analysis pixels), with `#[serde(default)]`.
   `plate_registrations` gains four nullable INTEGER columns, added with `has_column` in `crates/infra/src/sqlite/ensure.rs`;
   read and write them in `crates/infra/src/sqlite/studio.rs`. A row without extents reads coverage 0, so the floor is 0.15.
   Coverage per side (photo frame, then mapped to the turned frame like the margins): project the plate's four corners through
   `h`. The side's coverage is the smallest distance the projected quad reaches past that edge along the edge's whole length,
   as a fraction of the photo's dimension on that axis, with 0 when it does not reach. It is conservative on purpose, so the
   fill never runs out of plate. Rows `p01_storage_identity` / `cr32_query_plans` may need their expected column lists
   updated; that is allowed.
4. **C7(a):** `apps/desktop/src/features/compose/__tests__/geometry.test.ts` may now change, minimally: replace its hard-coded case
   counts with counts read from the file, and pass a row's `allowance` (missing = zero) to `validate` / `pixel_rect`. Fold the
   `allowance_validate` / `allowance_pixel_rect` rows back into the plain `validate` / `pixel_rect` operations with an `allowance`
   member, so both editors read one shape (SC12 relies on it). Old rows stay byte-identical.
5. **Closing gate (full):** `cargo test -p psm-core --lib`; `cargo test -p psm-testkit --test suite -- native::sc11_beyond_edge::`
   plus `native::sc2_registration::`, `native::sc4_decisions::`, `p01`, `cr32`, `c1c`/composition suites touched; clippy
   `--workspace --all-targets -D warnings`; `cargo fmt --check`; `npm run typecheck` and `npm test` in `apps/desktop`. The
   Apple-engine tests run when `PSM_APPLE_TESTS=1` is set. If the sandbox cannot create a CIContext, say so in the stamp and the
   orchestrator runs them.

## Orchestrator note 2 (2026-12-21; binds this plan; continue from checkpoint b09a0932)
C6(a) only: the response types join the perimeter. `crates/core/src/services/phone_view.rs` (`PhoneComposition` gains
`allowance`), `apps/desktop/src-tauri/src/commands/compositions.rs` (`CompositionDto` gains `allowance`), the regenerated
`apps/desktop/src/services/bindings.ts`, and `apps/desktop/src/phone/api.ts` (the phone type, optional, read nowhere yet: SC12
uses it). The prediction fixture may be regenerated if its views change. Test seam: the Rust row goes in `native/sc11_beyond_edge.rs`
and reads the phone feed's JSON and the command's DTO (call the command function directly, as the existing command-level suites do,
or build `CompositionDto::from` the core view if that is how the command maps it). Both must carry
`{left: 0.3, right: 0, top: 0, bottom: 0}`. Then run the note-1 closing gate in full and mark IMPLEMENTED.

## Review log

- 2026-12-21 implement r1 (codex), BLOCKED before service/render integration. Built the per-side
  allowance mechanism, allowance-aware validation and shared case rows, and retained the old
  zero-allowance answers. Three plan-perimeter omissions prevent SC11·C3–C6: the studio pixel
  stage runs in `crates/integrations/src/develop/mod.rs` (absent from Files expected to change);
  transactional `needs_review` requires a new `StoreTx` operation in
  `crates/core/src/ports/store.rs` and its `crates/infra/src/sqlite/store.rs` implementation
  (neither is listed as an implementation file); and registration currently records a homography
  but not the plate/photo analysis dimensions needed to calculate coverage, so its record and
  SQLite persistence need a permitted change. These are semantic implementation edits, not
  compiler-required construction edits. SC11·C7(a) is also incompatible with an unchanged
  `apps/desktop/src/features/compose/__tests__/geometry.test.ts`: that test asserts exactly 13
  `validate` rows and calls `validate(values, frame)` without a passed allowance. Adding a new
  `validate` row made that test fail (expected 5 pixel cases, observed 6 on the first new pixel
  row); the new rows are currently separate operations until the plan permits a test change.
  Assumptions: allowance is four fractions on the turned frame; a missing margin has zero;
  registration coverage is zero until a registered plate's extent can be measured. No full
  closing gate was run because the phase is blocked and is not marked IMPLEMENTED.

- 2026-12-21 implement r1 continuation (codex), BLOCKED at SC11·C6(a). Built and tested the
  transactional allowance, conservative registration coverage, extended output frame with
  registered-plate or SC5-style continuation fill, needs-review transitions, and shared Mac/Rust
  geometry rows. The Mac command response is defined in
  `apps/desktop/src-tauri/src/commands/compositions.rs`, and the phone response is defined in
  `crates/core/src/services/phone_view.rs`; neither file is in this plan's perimeter. The listed
  `crates/integrations/src/phone/wire.rs` contains only the incoming composition body. C6(a)
  cannot be implemented or tested at its named boundary without adding those two response files
  (and the phone test seam) to the perimeter. The tracker stays NOT_STARTED and the full closing
  gate was not run. Assumptions: missing registration extents give zero coverage; outside-mask
  pixels are background; the extended linear frame carries an origin offset to the output crop.

- 2026-12-22 implement r1 continuation 2 (Claude Opus 5.5 under the codex actor), IMPLEMENTED per orchestrator note 2.
  C6(a): `PhoneComposition.allowance` (phone feed, read in the feed's transaction through `allowance_in`) and
  `CompositionDto.allowance` (`AllowanceDto`, bindings regenerated; phone `api.ts` type optional). Both are omitted from
  the JSON when every side is zero (read as zero, the case file's default), so existing exact-JSON phone suites (`lv10`,
  the `cr13` case file) are unchanged; the fixture did not need regenerating. Tests: `sc11_c6a_phone_feed_carries_current_allowance`
  (suite) and `sc11_c6a_mac_composition_response_carries_current_allowance` (in `commands/compositions.rs`: the testkit
  cannot depend on the desktop crate, which dev-depends on it; built through `CompositionDto::from` the core view as note
  2 allows). Closing-gate repairs to r1 code: an output render of a photo with no stored composition reads zero allowance
  instead of failing (`ne2_lane`); index `photo_places_shot_container` for the margin edit's bound-photo query (`cr32`);
  `p01` expects the four registration-extent columns; a `type_complexity` alias in `sqlite/store.rs` (clippy).

- 2026-12-22 review r1 (opus), **CHANGES_REQUESTED**. Perimeter: `git diff --stat f03033f0^ acf72174` = 40 paths, the
  declared files plus the orchestrator notes' additions; undeclared but signature-only: `mechanisms/template.rs` (test),
  `services/history.rs`, `services/quick_framing.rs`, `crates/research/src/illustrator/place.rs` (note). Checks (reviewer
  run, tree `acf72174`): `psm-core --lib` 448/0; suite `native::sc11_beyond_edge:: native::sc2_registration::
  native::sc4_decisions:: p01 cr32 cr20 cr25` all green; `psm-desktop --lib sc11_` 1/0; clippy `-D warnings`, fmt,
  typecheck, `geometry.test.ts` 57/57 green; implementer's full-suite stamp stands. Verified correct: `allowance` (C1, the
  seven rows), `validate`/`validate_in` with per-side allowance and the extended straighten rectangle (C2(a) old rows
  byte-identical, C2(b) new rows), negative `pixel_rect` origin, `turned_allowance`/`source_allowance` inverse pair,
  conservative `registration_coverage`, the extended render + plate/continuation fill with the original frame bit-for-bit
  (C3(a)–(d)), `check_allowance` in the transaction of all five causes with the rect untouched (C4, C4(f)), export/publish
  refusal and in-frame output after re-framing (C5(a)), both views carry the allowance (C6(a)), `geometry.ts` reads the
  shared rows with zero default (C7(a)). H1–H8 hold. Assumptions do not contradict the book.
  **F1 (B1, route production):** `SqliteStore::repair_compositions` (run at every app start, `integrations/src/lib.rs`)
  validates with `Default::default()` and refits any failing `ok` framing, so a framing saved at x = −0.2 under a 0.3
  allowance comes back at x = 0.0 after a restart (reviewer probe, `restart_with_startup`: `Some(Rect { x: 0.0, … })`).
  MC-SR13 §4 / M-SR14: "never clamped silently". Same zero-allowance refit in `services::composition::fitted` (via
  `fit_made_on`). **F2 (B1, route production):** `History::apply` validates a composition undo/redo with zero allowance:
  frame at −0.2, re-frame at 0.1, undo → `StepCannotApply "the framing no longer fits this photo"` (reviewer probe).
  Plan Task 2: "Every existing caller passes the photo's allowance". Probes were appended to `native/sc11_beyond_edge.rs`
  and reverted (`git checkout`, shasum verified). Notes → backlog (4).

- 2026-12-22 fix r2 (opus, pipeline-implementer), **IMPLEMENTED (fix 1)**. **F1:** `SqliteStore::repair_compositions`
  now reads the photo's allowance (`allowance_in`, through a `SqliteTx` on the repair's own transaction) only for an
  `ok` framing that fails the zero-allowance rule: valid with the allowance → left alone; reaching past 0…1 beyond it →
  `mark_frame_review` (state `needs_review`, reason `frame`, rect untouched, not counted as repaired); otherwise refit as
  before (CR20·C5 unchanged). `services::composition::fit_made_on` (the editor's `made_on` path into `fitted`) keeps the
  values as sent when they validate with the photo's allowance or reach past the frame, so the save's own validation
  accepts or refuses them; never a silent clamp. New shared predicate `services::composition::reaches_past_frame`
  (validate's 1e-9 tolerance). `fitted` itself keeps its zero-allowance behaviour for its other callers (frame adoption
  of Capture One frames, the quick framing held before a photo exists), which the reviewer judged correct.
  **F2:** `History::apply` validates the restored framing with `allowance_in(tx, change.photo_id)`. Tests:
  `sc11_f1_a_framing_past_the_edge_survives_the_app_start_unchanged`, `sc11_f2_undo_restores_a_framing_past_the_edge`
  (both the reviewer's probe set-ups, asserting the exact rect and state). Judgment: for `fitted` the correction's
  "becomes needs_review" cannot apply (the values are an incoming edit, nothing is stored yet); leaving them unrefit makes
  the save refuse them visibly instead. Observation for SC12: a beyond-edge framing made on a preview of another aspect
  is no longer ratio-fitted, so one off its locked ratio by more than a pixel is refused rather than fitted.

- 2026-12-22 re-review r2 (opus, pipeline-reviewer), **APPROVED_WITH_NOTES**. Perimeter: `git show --stat d854e780` =
  `services/composition.rs`, `services/history.rs`, `infra/src/sqlite/store.rs`, `native/sc11_beyond_edge.rs`, the plan
  and the fix handoff, all inside the findings' allowed files. Checks (reviewer run, tree `d854e780`): suite
  `native::sc11_beyond_edge:: cr20_ cr25_ p39_ p40_ cr16_` 119/0; `psm-core --lib` 448/0; `psm-infra --lib` 34/0; clippy
  `--workspace --all-targets -D warnings`, `fmt --check`, `npm run typecheck` clean. **F1 resolved:** `repair_compositions`
  keeps the zero-allowance fast path, then reads `allowance_in` in its own transaction: valid with it → untouched; past
  0…1 beyond it → `mark_frame_review` (no after-commit closure; rect untouched); else refit as before (CR20 suites green).
  The `fit_made_on` divergence (an incoming edit past the frame is left unrefit so the save refuses it visibly) is sound:
  MC-SR13 §4 forbids the silent clamp, and in-frame off-ratio edits are still fitted (CR25 green). **F2 resolved:**
  `History::apply` validates with `allowance_in`; undo to x = −0.2 restores it. Both new tests assert the exact rect and
  state. **Residual R1 (DROP):** `allowance_in` derives the turned allowance from the *stored* composition's
  `quarter_turns`/`flip`, not from the values being validated. Reviewer probe (temporary test, reverted, shasum
  verified): frame at −0.2 (turns 0), save turns 1 with an in-frame rect, undo → `StepCannotApply "the framing no longer
  fits this photo"`. The `set` path has the same shape (a turn and a beyond-edge rect in one save are judged with the old
  turns). Unreachable today (no editor draws past the edge before SC12) → backlog, carry to SC12. **R2 (DROP):** the
  repair's `needs_review` branch has no test (correct by reading). Notes → backlog (2).
