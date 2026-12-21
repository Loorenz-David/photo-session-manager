---
plan: SC5_evening_and_set_extension
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-21
actor: claude-opus-5.5 (pipeline-projectionist)
---
# Projection of SC5_evening_and_set_extension (round 0)

The plan for evening the background and replacing what lies outside the white set can't go to an implementer yet. It leaves several
load-bearing choices open: where the evening may write without weakening the audit, which colour space the shadow ratio is measured in,
and how the set's outline is stored and what replaces it. Several of its test scenes also can't be built with today's fake engine. It
also misses the two files where the clean-up decisions and the cleaned render actually live, and one approved SC4 test will turn red by design.
One question needs the owner: with the literal rule, evening leaves the floor where rollers were removed un-evened, so faint smudges
would show at the feet (card 1). Everything else is a plan amendment the orchestrator can apply from the book, and after that the phase can run.

## ⚠ OWNER DECISIONS REQUIRED (1)

**Card 1: Evening under the feet**
- **Question:** When "Even background" is on, should the floor where the rollers were removed be evened too?
- **Story:** You turn Even background on and shoot a sofa on four rollers. The open floor becomes one even bright white. But the four
  patches where the rollers were painted out, and the strip the sofa was lowered from, keep the floor's old, darker brightness. The
  result is four faint grey smudges at the feet, on every evened photo. A thin ring (about half a percent of the photo's width) around the sofa also stays as it was. That
  ring is what guarantees the sofa itself is never touched.
- **Branches:** *Yes*: the patches and the strip are evened too. The sofa keeps exactly today's protection and only the thin ring
  remains. *No*: it's built as written, and smudges show wherever the floor near the feet is darker than the reference white.
- **Recommendation:** Yes. Those patches are floor the app already rebuilt, so evening them takes nothing from the sofa's protection.
- **On silence:** The gate holds and the ratified rule is not changed. Evening is off by default, so no photo shows this until you turn it on.
- **Trace:** 10M MC-SR10 §2–§3; 10L SR14, SRS5; SC5 Tasks 2, 6; ledger L30.

## Gate check
- Intention map `docs/intention/intention.md`: **RATIFIED**; 10L RATIFIED (N10, amended N14), 10M RATIFIED (N13, amended N14).
- Dependency: `plans/SC4_decisions_and_audit.md` Tracker reads **APPROVED** (2026-12-21). No upstream handoff for SC5 is pending.
- Flow §2: `projection: yes` in the plan's frontmatter. Master plan §3 marks MC-SR10/SR11 as silent-failure contracts.

## Decision ledger

| # | Decision point (artifact, line) | Class | Proposed routing |
|---|---|---|---|
| L1 | **Files list misses the decision and render sites.** `decide_photo` hard-codes `evening: false` and builds the decisions, F7 status and `cleanup_render` in `crates/integrations/src/studio/mod.rs` (≈ l. 277–735, `evening: false` in `DecisionKeyInputs` there). The cleaned render runs in `crates/integrations/src/develop/mod.rs` `render_with_cleanup` (l. 667–735). `develop/render.rs` holds only the output job's branch. New `StudioStore` methods need `crates/core/src/ports/studio.rs`. L5 needs `crates/testkit/tests/suite/native/sc4_decisions.rs`. If L10 picks a PNG field, `crates/infra/src/media_store.rs` (`DerivedFiles`) changes too. `crates/integrations/src/lib.rs` changes if L13 hooks the plate arrival there. | plan gap | Amend **Files expected to change** with these paths. None of them is a "compiler-required construction edit" under the perimeter rule. |
| L2 | **One zone or two.** `Decisions` has one `zone` (domain/studio.rs l. 812). `shift_piece` copies near-shadow pixels wherever `plan.zone(x, dest)` (pixels.rs l. 187), and `contact_shadow` writes wherever `plan.zone && !piece_now` (pixels.rs l. 391). If that zone grows to "the background outside the dilated Subject mask", SC4's shift and contact shadow silently change their reach. The contact shadow would darken background up to 4r from each foot outside SC4's band. That is MC-SR10 §3's "for evening and set extension only" broken. | plan gap | Amend Task 6: `Decisions` gains a separate `background_zone` (analysis size) used only by evening and `extend_set`. Rebuild, shift and contact shadow keep `zone`. `FramePlan::exempt` = `zone` ∪ `background_zone` ∪ (shifting: piece old/shifted area). C5(b)'s "roller zone" names `zone`. |
| L3 | **When the background part joins.** Is `background_zone` present on every decision, or only when evening is effective or set extension runs for the photo? If always, a roller-only photo's audit stops protecting its whole background (M-SR3 weakened with every row still green). | plan gap | Amend Task 6: non-empty only when effective evening is on or set extension runs for the photo. Otherwise empty, and the audit is exactly SC4's. |
| L4 | **The evening switch is not a set revision.** Task 7 says "each set-level change is a set revision". But MC-SR11 §5 says turning the switch changes the key "of every following photo without an override, and only theirs", and SC6·C4(a) asserts that. Bumping `studio_sets.rev` on the switch changes every photo's key through `set_rev`, including overridden ones. | plan gap (plan ↔ contract) | Amend Task 7: `studio_set_outline`, `studio_set_reference_white` and the automatic outline (L13) bump `rev`. `studio_set_even_background` does **not**: it reaches keys only through `effective_evening`. |
| L5 | **SC4·C7(a) turns red by design.** `with_plate()` (sc4_decisions.rs l. 600) takes a plain grey wide plate, which is unregistrable. The photo is unplaced, so `CleanupPreset::default()` has `set_extension: true`. Task 4 then records `set_region_unknown`, giving `status = check`, while l. 626 asserts `Applied`. | plan gap | Amend: declare the change. Either `sc4_c7a` asserts `check` + `[set_region_unknown]`, or its fixture places the photo in a shot whose preset has `set_extension: false` (`TemplatesService::container_cleanup_set`, services/templates.rs l. 223). Recommend the second: it keeps SC4's row meaning. |
| L6 | **Colour space of `S`.** `AnalysisRendition` is sRGB RGBA8 (domain/develop.rs l. 317). A ratio of encoded values is not a light ratio: linear 0.6 is ≈ 0.79 encoded. If `S` is computed on encoded values and applied in linear light, shadows are wrong while a test written in the same space agrees with the code. | plan gap (silent) | Amend Task 1: luminance = Rec. 709 Y of the rendition **decoded to linear**. C1(a)/C2(a) state gradient levels and shadow factors in linear light. |
| L7 | **Fit robustness against the stated tolerances.** "A surface fitted to the floor outside the masks": the cast shadow is floor outside the masks, so a plain least-squares fit sags under it. Whether C1(a) (±0.05) and C2(a) (≤ 2 % uniformity) hold depends on the shadow's size, which no row states. Also open: does the σ = 4 px blur apply to Y before dividing, or to the ratio? | plan gap + free choice | Amend Task 1: one deterministic robust step. Recommend: fit, drop pixels whose ratio < 0.9, refit once. Name the shadow's area in C1(a)/C2(a) (for example ≤ 5 % of the floor). Delegate the σ order explicitly. |
| L8 | **What evening writes.** Task 2's literal "background = reference white × S" with `S` at analysis size and blurred, upsampled to full resolution, is a replacement. It removes the floor's grain and ignores the photo's exposure and white balance. SRS5 says "a flat-field division, **not a replacement**". R-N6 says pixels are made "with the photo's own current values". C2(a)–(c) pass under both readings on the fake's noise-free scenes, so no row tells them apart. | intention ambiguity (book answers) | Route to the orchestrator. Recommend the SRS5 reading: evened pixel = frame pixel × (reference-white Y ÷ F), F the fitted surface evaluated at the frame's size. Add a discriminating assertion to C2(a), for example "after exposure +1 EV the evened background's linear luminance doubles (± 3 %)". Record it as a narrative "choice made for you". |
| L9 | **What the render may read.** The render must get the reference white and the effective evening from the decision file, never from the set at render time. Otherwise a reference-white change alters a pinned photo's output while its key stays put, breaking SC6·C5(a) and M-SR12. MC-SR10 §1's file list names "shadow ratio field" and "set outline in this photo" but not these two. | plan gap (silent) | Amend Task 2: the decision file holds `evening: bool` and `reference_white: [f64; 3]` as decided. `cleanup_render` reads nothing else from the set. |
| L10 | **How S is stored.** "Stored in the decision file": at 2560 × 1600 that is ≈ 4.1 M floats of JSON. The file is read and SHA-256'd on every render (`cleanup_render`, studio/mod.rs l. 684 ff.), against M-SR7's ≤ 3 s. Master plan §4.5 already allows `cleanup-<key12>-*.png` fields. | plan gap / free choice | Amend: `S` is a 16-bit PNG `cleanup-<key12>-shadow.png` (fixed scale, for example `S / 1.2 · 65535`). The JSON records its SHA-256, so `result_hash` still covers it. C1(b) compares the two PNGs' decoded words. |
| L11 | **When S is computed.** Always, for an enabled native photo, or only when evening or set extension runs? C1(b)'s fixture depends on it (its input turns neither on). | plan gap | Amend Task 1: always, at decision time, for every decided photo (smallest rule that makes C1(b) as written decidable). |
| L12 | **The outline's form.** Coordinate space (wide-plate analysis pixels or fractions), stored JSON form, `studio_set_outline(points)` validation (minimum points, range, self-crossing) and its error, and whether it needs a current wide plate. | plan gap / free choice | Amend Task 3: points are fractions 0…1 of the wide plate's frame (as `MarkBox`), at least 3, finite, within [0, 1], else `InvalidData`. Refused without a current wide plate (the coordinates would mean nothing). Self-crossing is delegated. |
| L13 | **When `find_set_region` runs, and what it replaces.** "When the wide plate arrives": in the `plate_copy` job (studio/mod.rs l. 735 ff.) or at first registration? Does it bump `rev`? Does a retaken wide plate overwrite an outline the person drew? | plan gap | Amend Task 3: run it in `plate_copy` after the copy, on the plate's analysis rendition (made and stored there, as `register_photo` stores it). Write `set_region` and bump `rev`. A new wide plate replaces any earlier outline, because the old coordinates belong to the old plate. This becomes a "choice made for you" in the narrative. |
| L14 | **Wide plate registered, but no outline.** `find_set_region` found nothing, or the plate is still being copied. Does set extension run? Is a reason recorded? | plan gap | Amend Task 4: treat it as unknown. No extension, and `set_region_unknown` under the same preset-and-plate condition. |
| L15 | **"With the shot's shadow ratio where it reaches"** (Task 5, MC-SR6a) is not defined. A replaced pixel's own `S` measures the stand (dark ÷ F), not a shadow, so multiplying by it repaints a stand-shaped grey blob. The surface F is also fitted over stands and walls unless its domain is limited to the set. | plan gap (silent) | Amend Tasks 1 and 5: the fit's domain is the floor outside the masks **and inside the carried set region** when there is one. In the replaced area `S` is never the pixel's own; it is carried from the set region's boundary (for example the nearest set-region pixel's `S` along the continuation). That carried `S` is only applied where it is < 1. Delegate the exact rule. |
| L16 | **Scenes the fake can't build (C1(b), C2(a), C5(a)).** `SyntheticScene` paints solid fields and coloured random tiles (40…167 per channel, fake_develop.rs l. 390–407); it has no gradient and no multiplicative soft shadow. `FakeAnalysis::subject_mask` (l. 876 ff.) makes every pixel that differs from the background colour Subject in untextured scenes, so a gradient floor is all Subject. In textured scenes only `[250,20,20]` is Subject, but those tiles are not neutral, so "white, neutral" finds no set. `LooseFeatures` needs corner contrast of ≈ 17 levels per channel (`score ≥ 100`, features.rs l. 82), so a registering set must have neutral near-white tiles with at least that contrast. | plan gap (producibility) | Amend Files and Tasks: name the builders, for example `SyntheticScene::lit_floor(gradient, shadow)` (linear-light gradient × shadow factor, optional neutral texture) and `set_with_surroundings`. Give their texture (for example neutral tiles alternating 225/250, 28 px). For these scenes the fake mask is the piece colour only (what Vision would return, master plan §4.9). C1(b)'s scene = C1(a)'s gradient and shadow over that neutral texture. |
| L17 | **Where C2(a) measures.** Output `Finished` pixels are sRGB-encoded 16-bit (the fake's `finish` applies `to_srgb`). The 2 % / 3 % thresholds are linear-light statements. | plan gap | Amend C2(a): luminance = linear Y after decoding the 16-bit output, as SC4's `output()` helper reads it. The thresholds are relative to the reference white's Y (0.9). |
| L18 | **C2(b)'s first half can't be tested**: "byte-identical to the render before this phase's stage existed" names a tree that no test can build. | decidability | Amend C2(b): no roller → byte-identical to clean-up off (PC-3). With rollers → every pixel outside `zone` and the piece's areas is bit-equal to clean-up off (evening wrote nothing). |
| L19 | **C3 has no observable at the command boundary.** `CleanupView` carries no evening field. It is unsaid whether `cleanup_set_evening` queues a re-decision, what it does for a photo with no `photo_cleanup` row (rows come only from the interim `cleanup_enable` until SC6), and whether a non-native photo is refused. C3's five cases also have no row letters (manifest property 1). | plan gap | Amend: `CleanupView` gains `even_override: Option<bool>` and `evening: bool` (effective). `cleanup_set_evening` writes the override and queues the photo's `studio_cleanup` job. A missing row gives `NotFound`. Rows become C3(a)–(e), each asserting `effective_evening` and `cleanup_get().evening`. |
| L20 | **C1(a)'s "never above 1.2" can't fail** without a region whose ratio exceeds 1.2. | decidability | Amend C1(a): add a bright patch outside the masks (ratio ≥ 1.4) and assert `S = 1.2` there. |
| L21 | **C4(a)'s fixture is open.** A stand that is an island inside the white area can't be excluded by "one polygon" without holes. The grey wall's level is unstated while the "white" threshold is delegated, so the test would be tuned to the implementation. | decidability | Amend C4(a): the stand touches the frame's left edge; the grey wall is linear ≤ 0.35; the polygon has no holes. |
| L22 | **C5(a)'s wording.** "No stand or wall colour outside the Subject mask" contradicts the protected 0.5 % band, so the fixture must keep them ≥ 1 % from the piece and the assertion must read "outside the dilated Subject mask". "Mean within 3 % of the adjacent set" doesn't say which pixels are adjacent. | decidability | Amend C5(a): define adjacency (for example set-region pixels within 2 % of the long edge of the replaced area). |
| L23 | **C5(c) asserts an internal.** "The noise seed differs" is internal (flow §4). | decidability | Amend C5(c): assert only render key ≠ and decision key =. "Rendered twice" = two `render_now` calls, as in SC4's `output()`. |
| L24 | **C7(a) mixes boundaries.** The row is at the `audit` unit boundary, but its outcome ("`check`, clean-up dropped") is job-level. `extend_set` has no injection seam like `set_studio_methods`, so the job-level drop can't be planted. | decidability | Amend C7(a): outcome = `audit` returns `Err(OutsideZone{x,y})` at the planted pixel, which lies in the 0.5 % band and outside `zone`. The drop path is already SC4·C5(a)'s. |
| L25 | **Status and the "no pixels" path.** MC-SR12 §1 makes "background evened or set extended" count as `applied`. Today's F7 (studio/mod.rs l. 416) and `Decisions::writes_pixels` (domain/studio.rs l. 820) count only regions and the shift. Unchanged, they would send an evened photo down the uncleaned path while C2(a) expects `applied`. No task says it. | plan gap | Amend: a task extends F7 and `writes_pixels` with evening and extension. SC6 keeps `status_of`'s unit table. |
| L26 | **Interim enabling.** Clean-up is still switched on per photo through the store (SC4 interim rule, projection L4; the header of sc4_decisions.rs). SC5's rows rely on it, but the plan doesn't say so. | plan gap (minor) | Amend Notes: one line restating the interim rule for SC5. |
| L27 | **Reference white input and coverage.** `studio_set_reference_white(value)`: range and validation unstated, and no criterion row covers it (a set-level change that must move the key). | free choice + coverage | Delegate: linear RGB, each value finite and in (0, 1], else `InvalidData`; `rev + 1`; `studio_changed`. Optionally add it as a C4(b) case. |
| L28 | **`effective_evening`'s pinned argument.** Its type, and SC5 always passing "not pinned". | free choice | Delegate explicitly: `Option<bool>`, `None` in SC5. SC6 fills it. |
| L29 | **Where the command rows' tests live.** Suite through `StudioService`, as SC4 did, or `ne_tests.rs`? | free choice | Delegate: the suite through `service_of_app`. `ne_tests.rs` only if a command adds logic. |
| L30 | **Evening's reach under the feet** (MC-SR10 §3 literal: background outside the Subject mask dilated by 0.5 %). The rebuilt roller regions, the vacated strip and the contact-shadow area lie inside the Subject mask, so they stay un-evened. | intention gap | **Owner card 1.** If yes: evening also writes `zone ∧ ¬piece_now` (the protection the contact shadow already has). |

## Reality checks
- Every path in the plan's Files list exists, except `crates/infra/src/imaging/studio/set_region.rs` (correctly marked new) and
  `crates/testkit/tests/suite/native/sc5_evening.rs` (new by name). `effective_evening`, `shadow_ratio`, `even_background`,
  `extend_set`, `find_set_region` and `carry` don't exist yet (grep: none). The four commands don't exist (grep in `apps/desktop`: none).
- Storage is already in place from SC1/SC4: `studio_sets.set_region`, `reference_white`, `even_background DEFAULT 0`
  (ensure.rs l. 879–882), and `photo_cleanup.even_override` (§4.4). `StudioSet` and `SET_COLUMNS` (sqlite/studio.rs l. 25) don't
  read them yet. The plan's domain and sqlite entries cover that.
- `DecisionKeyInputs.evening` already exists (mechanisms/studio_cleanup.rs l. 43) and is in SC4's key-member table (l. 520). Good.
- Registration's homography maps **plate analysis pixels → photo analysis pixels**: `register(a = plate, b = photo)` (studio/mod.rs
  l. 165), and inliers are measured as `project(h, a) ≈ b` (register.rs l. 108). Both renditions are 2560 on the long edge. So the
  carry's direction is fixed by the code, not a gap.
- `seed_of(render_key)` already seeds render-time pixels (develop/mod.rs l. 713), and the job's own audit run uses the decision key
  (F5). C5(c)'s determinism has its seam.
- `container_cleanup_set` exists (services/templates.rs l. 223) and the `cleanup` columns exist (ensure.rs l. 977–985), so C5(b)'s
  "preset's set_extension off" can be produced.
- `TestApp::restart_with_startup` exists (test_app.rs l. 904), so C3(f) can be produced.
- The plan's citations resolve: 10M MC-SR8 §5, MC-SR10 §1–§3, §6, §7, MC-SR11 §5, MC-SR12 §2, MC-ND11 §3; 10L SR6, SR13–SR15, SR17,
  SRS5, MC-SR6(a) (cited as "MC-SR6a"), §Domain model; master plan PC-3, PC-5, §4.3–§4.8.
- The guide file `docs/guide/02_architecture.md` exists with §"Studio clean-up" (l. 353).

## Criteria decidability (per row: can the test be written now? can the fixture be produced?)
| Row | Test writable now | Fixture producible | Finding |
|---|---|---|---|
| C1(a) | no: space (L6), robustness (L7), clamp (L20) | yes (unit inputs built directly) | L6, L7, L20 |
| C1(b) | yes once L10/L11 are settled | **no**: a smooth gradient has no features, so it can't register (L16) | L10, L11, L16 |
| C2(a) | no: measurement space (L17), formula (L8) | **no**: no gradient or shadow scene; fake mask is all Subject (L16) | L8, L16, L17 |
| C2(b) | first half no (L18); second half yes | yes | L18 |
| C2(c) | yes (16-bit `Finished`, as SC4) | as C2(a) | L16 |
| C3(a)–(e) | no: no command-level observable (L19) | yes | L19 |
| C3(f) | yes once `StudioSet` carries the switch | yes | — |
| C4(a) | conditional on L21 | needs a neutral white scene (L16) | L16, L21 |
| C4(b) | yes once L12 is settled | yes | L12 |
| C5(a) | no: adjacency and band (L22), `S` rule (L15) | **no**: a neutral, registering, set-findable scene isn't buildable today (L16) | L15, L16, L22 |
| C5(b) | yes, once the "roller zone" is named (L2) | yes | L2 |
| C5(c) | yes, after L23 | as C5(a) | L23 |
| C6(a) | yes | yes (white-field pair, as SC4's `with_plate`) | — |
| C6(b) | yes | yes | — |
| C7(a) | no as worded (L24) | yes (unit) | L24 |

## Trace verification
- Every row's trace cell resolves to a ratified section that says what the row asserts. C2(b)'s PC-3 and C5(c)'s MC-ND11 §3 are fine.
- Ledger entries the phase claims: M-SR6 (synthetic part) is served by C5(a). M-SR11 is served by C2(a), C5(a) and C7(a) (with and without a
  wide plate through C1(b) and C6). M-SR3 is served by C7(a). No claimed entry is unserved.
- Uncovered: `studio_set_reference_white` (L27).

## Write perimeter of this session
One file: this handoff. Nothing else was created, edited or committed. No code, plan, prompt, intention or tracker change, and no
tool-recorded state (the repository has no architecture graph, master plan §11).

## Appendix (non-authoritative, discard after routing)
Skeleton notes this projection reasoned from. These are not guidance for the implementer:
`effective_evening(over: Option<bool>, pinned: Option<bool>, switch: bool) -> bool`;
`shadow_ratio(&AnalysisRendition, &Mask, set: Option<&Region>) -> ShadowField`;
`even_background(&mut LinearFrame, &FramePlan, &ShadowField, white)`;
`find_set_region(&AnalysisRendition, &Mask) -> Option<Vec<[f64;2]>>`;
`carry(points, h, size) -> Region`;
`extend_set(&mut LinearFrame, &FramePlan, &Region, &ShadowField, seed)`.
