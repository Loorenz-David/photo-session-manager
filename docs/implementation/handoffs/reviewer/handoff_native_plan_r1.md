---
plan: native
role: plan
round: 1
state: OWNER_DECISIONS_PENDING
owner_cards: 1
date: 2026-12-19
actor: pipeline-planner (Claude Fable 5.2)
---
# Plan of the native development and studio clean-up track (books 10K, 10L, 10M) — handoff, round 1

**Summary.** Gate passed: `docs/process/flow.md` read; the map, 10K, 10L and 10M read **RATIFIED 2026-12-19** (N10,
N13; R49–R52), no owner card open in the book. Read the charter, the planner doctrine, the guide, the three chapters in
full, ledger rows M-ND1…17 and M-SR1…14, H1–H8, the evidence (R0, R1, work-Mac timing, IP1–IP11), the inventory handoff,
the four design boards as text, and the code seams (ports, composition, templates, arrival, previews, publish, the
renderer, jobs, `Lanes`, the testkit, the phone server, Settings kit, the editor's Tools panel). Ran the environment
commands (§ Environment below). Wrote a thin master plan with the naming registry, 32 phase plans (20 `NE`, 12 `SC`;
226 criteria, 460 criterion rows, every phase ≤ 8 criteria), the run order and the tracker. One owner card (OD-1); no
phase waits for it. **Nothing committed; no branch switch; no push.**

## ⚠ OWNER DECISIONS REQUIRED (1)

**Card OD-1 — Should a template shot be markable as "hand-held"?**
*Question.* Do you want a switch on a template shot that says "hand-held", so the app never offers or asks for a clean
plate on it?
*Story.* Your design shows shot 4, "Detail (hand-held)", reading "No plate needed: surrounding floor", with no button.
Today nothing tells the app that a shot is hand-held; the name is only a name.
*Branches.* (a) Yes: one switch per shot in the template editor; such shots show that sentence and never a plate
button. (b) No switch: every shot offers Take clean plate; a shot without a plate reads "No plate yet · the surrounding
floor is used" and works the same way.
*Recommendation.* (a): it matches the design you accepted and costs one switch.
*On silence.* (b) is built. It closes nothing: (a) can be added later as one switch.
*Trace.* 10L §Design (shooting view); `evidence/design/10L_plates.dc.html`; plans SC8, SC9, SC10; master plan §6.

If the owner answers (a): the orchestrator amends 10L's `CleanupPreset` (a `hand_held: bool`), then SC3 (storage),
SC8 (the switch), SC9 and SC10 (the row's text) each gain one row; no other plan changes.

## Files written (the full write perimeter)
Documents (all new, untracked; nothing else in the repository was created, edited or deleted):
- `docs/implementation/master_plan_native.md`
- `docs/implementation/phases_native.txt`
- `docs/implementation/STATUS_native.md`
- `docs/implementation/handoffs/reviewer/handoff_native_plan_r1.md` (this file)
- `docs/implementation/plans/NE1_recipes.md`, `NE2_engine_ports_and_lane.md`, `NE3_apple_engine.md`,
  `NE4_shadow_previews.md`, `NE5_source_tag.md`, `NE6_following_and_pinning.md`, `NE7_adjustment_stack.md`,
  `NE8_adjust_actions.md`, `NE9_look_section.md`, `NE10_looks_and_match.md`, `NE11_looks_settings.md`,
  `NE12_native_source.md`, `NE13_native_outputs.md`, `NE14_readiness_and_redevelop.md`, `NE15_source_screens.md`,
  `NE16_perspective_core.md`, `NE17_perspective_compose.md`, `NE18_chart_calibration.md`, `NE19_chart_card.md`,
  `NE20_retirement.md`
- `docs/implementation/plans/SC1_sets_and_plates.md`, `SC2_registration.md`, `SC3_finders_and_methods.md`,
  `SC4_decisions_and_audit.md`, `SC5_evening_and_set_extension.md`, `SC6_cleaning_rules_and_check.md`,
  `SC7_studio_calibration.md`, `SC8_studio_set_page.md`, `SC9_cleanup_in_editor_and_shooting.md`,
  `SC10_plates_on_phone.md`, `SC11_beyond_the_edge.md`, `SC12_beyond_the_edge_editors.md`

Code: none. Git: no commit, no stash, no branch change. Tool-recorded state: none (no architecture graph in this
repository). Build output: `apps/desktop/src-tauri/target/` (git-ignored; it did not exist before, my verification runs
created it — the next session starts warm). Scratch logs outside the repository only.

## Environment (verified by running the commands on the dev Mac, 2026-12-19; master plan §7)
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- p01_storage_identity::` (cold) | 20 passed; 79 s including the build |
| `cargo test -p psm-testkit --test suite -- p29_master_and_output_render::` (warm) | 26 passed; 9.6 s |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0; 97 s |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo test --workspace --no-fail-fast` | 4 962 passed, **3 failed** (see below); 660 s |
| `cd apps/desktop && npm run typecheck` | clean; 7 s |
| `cd apps/desktop && npm test` | 351 files, 2 457 tests passed; 85 s |
| `xcrun -f metal`, `xcrun -f metallib` | **not found** (Command Line Tools only) |

**The three failures are mine, not the code's.** `ucn_settings_log::ucn_c4a`, `c4b`, `c4c` failed with "start the
isolated test process: Bad file descriptor" because I ran that one full-suite command detached from a terminal; run in
the foreground (`cargo test -p psm-testkit --test suite -- ucn_settings_log::`) the same three pass (3 passed, 0.4 s).
The baseline is green when cargo is run as flow §4A says. Recorded in master plan §7.7 and `STATUS_native.md`.

## Phase map (run order; what it builds → what the owner can try after it)
Sizes: **S** ≈ one short session, **M** ≈ one normal session, **L** ≈ a long session (many files or heavy arithmetic),
**XL** ≈ the largest of the track (expect the fix round to be used). Rows = criterion rows in the plan.

**Step 1 — engine and shadow previews (the owner's workflow unchanged)**
- `NE1_recipes` (M, 24 rows, high) — controls, layers, the resolved recipe and its hash, looks / baselines / session
  layer as revisions. → Nothing on screen.
- `NE2_engine_ports_and_lane` (L, 19 rows, high, projection) — the engine ports, engine identity, render and analysis
  keys, the one engine lane, the fake engine the whole suite runs on. → Nothing on screen.
- `NE3_apple_engine` (XL, 16 rows, high, projection) — the Apple adapter crate: RAW stage with the decoder pinned,
  baseline matrix, preview and full-size geometry, analysis rendition, Subject mask. → Develop one real RAW from the
  terminal and open the preview and the mask.
- `NE4_shadow_previews` (L, 13 rows, high, projection) — a develop row for every photo; a native preview made in the
  background beside Capture One's on every arrival. → Files only (shown by NE5).
- `NE5_source_tag` (S, 11 rows, UI) — the source tag on the Original / Adjusted pill. → **Compare Native and Capture
  One on every photo, in the workspace and the editor.**

**Step 2 — adjustments, looks, templates, Match to reference**
- `NE6_following_and_pinning` (L, 21 rows + a 12-cell table, high, projection) — the look stamped at placement, the pin
  states, what a new look reaches, per-photo counters, undo. → Nothing new on screen.
- `NE7_adjustment_stack` (XL, 18 rows, high, projection) — every control in the Apple adapter, Subject / Background
  through the stored mask, the matched transform. → The terminal check with a small look file.
- `NE8_adjust_actions` (L, 17 rows, high) — adjust, Back to look, look picker, Copy to selected, Save as look; live
  images over `psm-img://`; a drag is one undo step. → Nothing on screen (NE9).
- `NE9_look_section` (M, 16 rows, UI) — the Look section in the editor. → **Adjust a photo natively: Global, Subject,
  Background, Back to look, Copy to selected.**
- `NE10_looks_and_match` (M, 15 rows) — looks commands, where each is used, looks on template shots and rules, Match
  to reference. → Nothing on screen (NE11).
- `NE11_looks_settings` (L, 15 rows, UI) — Settings › Looks and the look field of a template shot. → **Make and tune
  looks; match one to an approved photo; give a template shot its look.**

**Step 3 — native as a source (off until the owner switches)**
- `NE12_native_source` (L, 14 rows, high, projection) — the setting, sessions and photos stamped, native arrival
  without Capture One, switching a session, Develop natively. → A native test session by a settings line (screen in NE15).
- `NE13_native_outputs` (XL, 15 rows, high, projection) — outputs from the RAW, no master, export and publish, per-photo
  replacement, the no-Capture-One behaviour test. → Export and publish a native session.
- `NE14_readiness_and_redevelop` (M, 15 rows) — timings, the readiness report, Re-develop. → Nothing on screen (NE15).
- `NE15_source_screens` (M, 10 rows, UI) — the source switch and readiness card, per-session switch, Develop natively,
  Re-develop. → **The first full native run: shoot, adjust, export, publish with Capture One closed.**

**Step 4 — perspective; then the chart**
- `NE16_perspective_core` (L, 20 rows, high) — four-point perspective: arithmetic, storage, framing rules, the warp in
  outputs. → Nothing on screen (NE17).
- `NE17_perspective_compose` (L, 14 rows, high, UI) — the "4 points" row, handles, Aspect, K; every picture drawn
  warped on Mac and phone. → **Square up a top-down surface.**
- `NE18_chart_calibration` (M, 12 rows, high, projection; needs the reference table in the evidence first) — sampling,
  fit, ΔE, baseline revisions. → Nothing on screen (NE19).
- `NE19_chart_card` (S, 9 rows, UI) — the Camera baseline card and chart dialog. → **Calibrate the camera from a chart
  shot** (the real measurement is the chart day).

**10L — studio clean-up**
- `SC1_sets_and_plates` (L, 15 rows, high, projection) — sets, arming, the plate exposure that never becomes a photo,
  phone routes. → Nothing on screen.
- `SC2_registration` (L, 12 rows, high) — aligning a plate to a photo; registered / camera moved / cannot tell; plate
  state. → Nothing on screen.
- `SC3_finders_and_methods` (L, 13 rows, high) — roller kinds, colour and shape finders, acceptance, Mark roller, plate
  and surrounding-floor methods, clean-up options per shot. → Nothing on screen.
- `SC4_decisions_and_audit` (XL, 14 rows, high, projection) — cached decisions, the zone, the shift, the contact shadow,
  the audit, the clean-up stage in every render. → Nothing on screen.
- `SC5_evening_and_set_extension` (L, 15 rows, high, projection) — shadow ratio, Even background, the set outline, set
  extension. → Nothing on screen.
- `SC6_cleaning_rules_and_check` (L, 18 rows + a 32-row table, high, projection) — which photos are cleaned, jobs,
  pinning, Check clean-up, the publish warning. → Cleaned previews can arrive (controls in SC8–SC9).
- `SC7_studio_calibration` (M, 9 rows) — roller, contact shadow and reference white calibration. → Nothing on screen.
- `SC8_studio_set_page` (L, 14 rows, UI) — Settings › Studio set and the clean-up options of a template shot. → **Set
  up rollers, methods, evening.**
- `SC9_cleanup_in_editor_and_shooting` (L, 14 rows, UI) — the editor's clean-up controls, Show clean-up, Mark roller,
  Check clean-up mark, plate rows on the Mac. → **Take plates, shoot on rollers, see and correct the clean-up.**
- `SC10_plates_on_phone` (S, 8 rows, UI) — plate state and Take clean plate on the phone. → **Take plates from the phone.**
- `SC11_beyond_the_edge` (M, 11 rows, high) — the allowance, the fill, needs-review when it is lost. → Nothing on screen.
- `SC12_beyond_the_edge_editors` (M, 11 rows, UI) — both editors draw and allow the outside region. → **Frame past the
  photo's edge on shots that allow it.**

**Step 5 — retirement (last; only after the owner has made native their default)**
- `NE20_retirement` (L, 12 rows, high, projection) — capture roots as a list, an app-owned capture folder, Capture One
  out of start-up, session routing, tags. → **Two working weeks without Capture One.**

## What the reviewer of this plan should look at first
1. **Planner contracts PC-1…PC-9** (master plan §5): they are how I joined the book's contracts to the code. The ones
   with the most consequence: PC-1 (a develop row for every photo), PC-2 (a shadow recipe never dirties a session),
   PC-4 (one reader for generations), PC-5 (clean-up pixels are neutral Rust between two engine calls, so 10L is
   testable without Apple's frameworks), PC-9 (what "the app reports when M-ND1…M-ND4 pass" computes).
2. **The engine lives beside the App** (`DevelopRuntime` in `Lanes`), so a settings save never loses the warm engine.
3. **Sequencing deviations from the book's step list**, both deliberate: Calibrate from chart (book step 2) is NE18–NE19,
   after the perspective, because its dialog re-uses the four-point handles; the session-layer command exists (NE8)
   without a screen (the boards show none).
4. **NE16's note**: an output's engine request depends on the render key *and* the composition (the perspective),
   which MC-ND10 §1 allows; NE2's "request is a pure function of the render key" rows hold for requests without a warp.

## Notes for the orchestrator
- **Owed before NE18 (rule 17; 10M MC-ND16 §A.3):** add to `docs/intention/evidence/native_develop_r0_r1.md` a section
  "ColorChecker reference" (24 patches, L\*a\*b\* D50, the formulation sold since November 2014, with the source's name
  and date) and a table "ΔE2000 check pairs" (the published test pairs with expected values, with its source). I could
  not fetch the chart maker's page (HTTP 403) and did not type either table from memory. NE18's gate stops without them.
- **Adapter tests outside the sandbox:** NE3 and NE7 have rows proven only with Apple's frameworks
  (`PSM_APPLE_TESTS=1`) and a few with a real RAW (`PSM_TEST_RAW=<file outside the repo>`). If the implementer's sandbox
  refuses the frameworks (it has before, MT3), run `PSM_APPLE_TESTS=1 cargo test -p psm-apple-engine` yourself before
  the review and paste the result into the plan's Review log.
- **Kernel route unprobed:** the dev Mac has no Metal compiler; whether a kernel compiles from a Metal source string at
  run time is NE7's first task and its projection (a look-up-table fallback is planned; the criteria hold for either).
- **Portrait RAWs unprobed (IP6):** NE3's try-out asks the owner for one.
- **Implementer for screens:** the plans say `implementer: fable` as the prompt asked. Flow log v1.9 records the owner's
  earlier wish for Opus on screens (Fable allowance); changing the one frontmatter line is enough.
- **Parallel option:** after NE13, NE14–NE19 and SC1–SC7 touch different modules (master plan §9); SC8 joins them.
- **Before day 1 (about 2026-12-26):** everything through SC12 can be approved without the studio; NE20 should wait.
- **NE20 and tethering:** with Capture One out of the path, photos arrive through the direct camera connection (10E) or
  import. NE20's projection must confirm the owner's camera path no longer depends on Capture One's capture folder.
- **`CLAUDE.md`:** NE20 does not edit it; the session proposes the new Capture One sentence for the owner.
- **Book wording worth a fold-back (no semantic change; 10M already wins):** 10L §Constraints says clean-up outputs
  are "only for `Classification::Main`", while 10M MC-SR11 §1 includes `unreviewed` (changelog 44); 10K's domain table
  writes `looks(id, name, rev, …)` where the plan splits a name row from revision rows (so a rename re-renders nothing,
  MC-ND8 §4); 10K §What the photographer gets 7 still says "a third view, Original · Capture One · Native" where §Design
  3 replaced it with the source tag.
- **White set:** registration may return "cannot tell" on a plain white floor as the usual case (the inventory's note).
  Then the surrounding-floor method does the work and set extension needs the wide plate to register; SC2 and SC5 say
  so, and the day-1 try-outs show how often.

## Ledger coverage
Every entry M-ND1…M-ND17 and M-SR1…M-SR14 is served by rows or declared operational / the owner's judgement in master
plan §10, with the structurally-held clauses (set marks, a second feature source, AI finders and methods, a baseline
LUT, portrait RAWs) and their triggers.

## Amended by N14 (2026-12-20)
The owner answered card OD-1's ground differently from both branches: **no clean plate per template shot** in the first
build (changelog N14, R53; 10L SR17). One wide plate per set, re-taken from a session's three-dot menu (Retake wide
plate) or Settings › Studio set; rollers removed from the surrounding floor on every shot, tripod or hand-held. OD-1 is
closed: no hand-held switch, `CleanupPreset` unchanged. The per-shot plate is anticipated, not built (trigger: a
textured floor the surround method cannot fill). Plans SC1–SC11 and the master plan (v1.1) were re-scoped; SC10 keeps
its id as the wide plate on the phone. Criteria 226 (unchanged), criterion rows 463. State: no owner card open.
