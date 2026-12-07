# STATUS — dimension illustrator (book 08D)

Running log of the illustrator track on branch `feature/illustrator`, worktree
`~/Desktop/Developer/Photo-Session-Manager-illustrator`. The main tracker `STATUS.md` and other tracks' files are not
edited by this track. Wake prompt: `docs/process/prompts/wake_orchestrator_illustrator.md`.

## Where things stand
- **2026-12-06:** 08D RATIFIED (E8). The shaper session acts as orchestrator overnight (owner asleep).
  - Owner for the build: Codex implements; **if Codex runs out, continue on Claude Opus** (runner does it by itself);
    **Fable implements ID3** (the screens); answer blocked sessions from the intention and its direction.
  - Prepared for unattended sessions: fixtures and recorded answers in `crates/illustrate/fixtures/`, Inter font (OFL)
    in `crates/illustrate/assets/fonts/`, needed crates in the local cargo cache, spike code in
    `tools/spikes/dimension_illustrator/`, screens in `docs/intention/evidence/design/08D_dimension_illustrator.html`.
  - Test metafields in the owner's store (remove after the feature is proven): `custom.test_illustration_drawings`,
    `custom.test_illustration_leg_clearance`, `custom.test_illustration_seat_height`, `custom.test_illustration_seat_depth`.
  - Planning prompt: `docs/implementation/prompts/reviewer/illustrator_plan_r1.md` (no inventory session; contracts in
    the master plan; four sequential milestones ID1 engine, ID2 guide + runs + simple strip, ID3 screens (Fable),
    ID4 publish).

  - **Plan written** (planner handoff `handoffs/reviewer/handoff_illustrator_plan_r1.md`, DONE, 0 cards): ID1 engine,
    ID2 guide/runs/strip, ID3 screens (Fable), ID4 publish; 15 units, 87 criteria; estimate 11–13 h. Planner choices:
    lines on the drawing's edge-connected outline (all-white clearing opened the legs: 14/15 gap misses), delivered file
    transparent wherever pure white; cost ≈ $0.08 per drawing (style + check). ID4 starts with a live WebP probe (SV-8)
    on test fields only.
  - **Orchestrator amendment (2026-12-07):** ID4 SV-8 reads the existing `custom.test_illustration_drawings` definition and
    never creates or deletes a definition (the planner's cleanup would have deleted the owner's test field).

  - **ID1 engine APPROVED by the orchestrator** (01:35): implement 00:36–00:53, review r1 CHANGES_REQUESTED (3: colour
    reduction erased lines, Vision fallback guessed, offsets from the wrong box), fix r2 BLOCKED only by the Codex sandbox
    (git index lock, Apple Vision ANE) → orchestrator committed and ran the crate on the host (54/54); re-review r2 MUST
    R2-1 (copper highlight in every drawing) → FIX2_AUTHORISED → fix r3 (host 55/55) → re-review r3 MUST R3-1 (lines
    pale on 5/15 after reduction) with a card; **card answered: defer to ID2** (two-fix limit kept); R3-1 is ID2·U0.
    Plans ID2–ID4 now say sandbox-only failures are not blocks. Branch pushed.

  - **ID2 implemented** (01:29–03:30; Codex ran out at 02:04 → Claude Opus for the rest of the run, as the owner allowed).
    All units U0–U5 checkpointed. Implementer BLOCKED on plan defect C12(d) (building the image adapter read the
    Keychain at app open, breaking P50 C5(e) and hanging a desktop test). Orchestrator accepted the proposed wording,
    applied the one-line fix and test (host: testkit 1696/1696, research `id2_` 65/65), handoff DONE (cd595064).

  - **ID2 APPROVED** (03:56, APPROVED_WITH_NOTES): review r1 found that a run delivering nothing was queued again on
    every runner turn (costly with a key) → fix r2 (Claude Opus; Codex out) → approved. Lessons folded: master plan
    DI5.2 now reads "no earlier illustrate run for (item, photo)". Notes 1, 3, 5 carried into ID3 (cancel first
    drawing, spot name in needs-points text, Use other attempt clears approval); 2, 4, 6, 7 left in
    `backlog_illustrator/ID2_guide_runs_strip.md`.

  - **ID3 APPROVED** (04:48, APPROVED_WITH_NOTES; Fable implemented 03:57–04:37, 86 rows; host: cargo workspace 2955
    passed, vitest 1333): r1 found the needs-points words named the dimension, not the spot → fix r2 → approved. Six
    backlog notes in `backlog_illustrator/ID3_screens.md` (strip actions fail silently on an engine refusal; Place
    points lists only unplaced lines; line editor has no drag; needs-check band outline; broken thumbnail on a missing
    example copy; large view not modal). ID4 got two notes: probe environment = not a block; DTO-field fixture lesson.

  - **ID4 APPROVED** (05:40, APPROVED_WITH_NOTES; Codex out at 04:48 → Opus implemented 04:49–05:34; 32 of 33 rows at
    first review). Card 1 (SV-8 live WebP check: app credentials name the test store
    `test-item-position-scanner`, the test field lives in Beyo Vintage) **answered "a" by the orchestrator**: ran SV-8
    through the owner's Shopify connector on Beyo Vintage (webp READY, file-list accepted and read back, transparency
    kept on CDN; draft product and file deleted; definition untouched) → C5(a) closed. Seven backlog notes in
    `backlog_illustrator/ID4_publish.md` (notably: the confirmation counts drawings as sent when the field is missing).
  - **All four milestones approved.** Next: closing gate on the host, then pull request to main.

## Corrections after first use (2026-12-07, branch `feature/illustrator-corrections`)
- Owner tried PR #35 (merged to main 9f27a4a1 with the corrections track) on sideboards: drawings nearly invisible on
  white, swapped/doubled lines, large view traps the stage, shot picker ignores template sets. Owner chose the house look
  from a sample (no ground shadow), "one guide, rule changes" for sets, low quality default. Book: 08D §16, E9 (4dc75d6d).
- Local drawings + training parked by the owner (study on `research/local-illustrator`, page
  https://claude.ai/artifact/7MQfaJhZxvQW9DRsqAhShL).
- Planner r2 → IC1_look_and_defects APPROVED_WITH_NOTES (orchestrator added the C8(d) tool-boundary test; fix 1 cut the
  label gap only where drawn and kept arrow keys in Place points); IC2_guide_sets APPROVED after FIX2_AUTHORISED (R2-1:
  with auto off a held-back view froze on value changes). Review r1 card 1 answered by the orchestrator: (a) Original
  guide edits redraw existing drawings at no cost, as built; the owner may ask for (b) "only unpublished follow".
- PR #36 merged to main (e4bfb3d6); signed zip built (01aa087408ae).
- Owner tried it: handles "very intense … cheap", wants simpler colours, also for the local model. Tested two prompts
  (one colour; two colours), owner chose two (E10, 08D §16 item 1 amended). Milestone IC3_simple_colours on branch
  `feature/illustrator-colours` (plan written by the orchestrator, no planner session). Then PR, merge, zip.
- Owner's sideboard guide still has the pre-IC1 swapped lines (76 cm on the width line); told them to fix it in
  Settings → Dimensions, since line edits now save. Backlog: `docs/implementation/backlog_illustrator/IC*.md`.

## Run in flight
- none

## Needs the owner
- nothing blocking. Optional: remove the test metafields `custom.test_illustration_*` from Beyo Vintage once the
  feature is proven; decide on the backlog notes (ID2, ID3, ID4) in `docs/implementation/backlog_illustrator/`.

## Next command
- Pull request #35 open (2026-12-07 ~06:05; host gate: cargo 2983 passed, vitest 1341 passed, clippy/fmt/types clean). After the owner reviews: merge it; corrections go on a new branch.
