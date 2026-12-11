---
plan: VA4a_setup_agent
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---
# VA4a — The setup agent's backend — re-review r2

**Verdict: APPROVED_WITH_NOTES.** The fix resolved all three blocking findings from r1 as their corrections asked. One
blocking-class item is new: the fix weakened C6(b). It is triaged **DROP**, because production still snaps and no user
sees a wrong outcome. That item and three notes are in `docs/implementation/backlog_settings/VA4a_setup_agent.md`, the
plan's reviewer-notes file. Tracker → `APPROVED`. The Review log has an entry and the narrative is written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
- **r1 settled:** the perimeter; SC.3's checks; `setup_schema()`; SR.4; AV order and the v6 status; SN; DR.6; the
  §4.6 commands and bindings; H1–H8; the assumptions.
- **r1 raised:** F1 (B1, the frame), F2 (B4, two stale expectations) and F3 (B2, C11(a) through a helper).

This round covers only the fix's seam.

## Gate
- The Tracker read `IMPLEMENTED` with the fix-1 note.
- Fix checkpoint `f7a809ea` exists.
- The review tree is `c2aeebc6` (fix plus the runner's prompt commit), and `git status --porcelain` was clean.

## Perimeter check
`git show --stat f7a809ea` lists 8 paths:

| Path | Allowed by |
|---|---|
| `crates/research/src/illustrator/setup.rs` | F1 |
| `crates/research/tests/engine/va4a_setup_call.rs` | F1 |
| `docs/guide/02_architecture.md` | F1 |
| `crates/research/tests/engine/id2_calls.rs` | F2 |
| `crates/testkit/tests/suite/p01_storage_identity.rs` | F2 |
| `apps/desktop/src-tauri/src/lib.rs` | F3 (the diff is in `va3a_command_tests` only) |
| `docs/implementation/plans/VA4a_setup_agent.md` | the fix role's Tracker line and Review log |
| `docs/implementation/handoffs/implementer/handoff_VA4a_setup_agent_fix_r2.md` | the fix role's handoff |

`view_setup.rs` was not touched. **Nothing is outside the perimeter.**

## Runs (one cargo command at a time, foreground)

| Command | Result |
|---|---|
| `cargo test -p psm-research --test engine -- va4a_ id2_c7a` | 22 passed |
| `cargo test -p psm-testkit --test suite p01_storage_identity::` | 20 passed |
| `cargo test -p psm-desktop --lib` | 146 passed (C11(a) in its own process) |
| `cargo test -p psm-research --no-fail-fast` (the crate the fix's production change touched) | unit 311, engine 597 (was 596/597 in r1), doc 1: all passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `cargo test -p psm-testkit --test suite cr18_smooth_updates::` | 19 passed |

The last run is a variation, not a re-run. The fix's workspace run failed five `cr18` process tests with `/bin/ps`
"operation not permitted" in its sandbox. Here they pass, so the cause is the environment, not the fix. The three
Vision failures were shown to be environmental in r1. **No red program remains that this phase could have caused.**

## Findings resolved

### F1 — resolved as corrected
- **The picture.** `setup_render` builds the confirmed lines exactly as `example_render` does and adds the draft as an
  engine `DrawnLine` with `highlight: true`. The draft's ends are in drawing pixels, origin Human, and its label is a
  blank.
  - `compose(…, ComposeOptions::default())` is `Frame::AsDrawn`. Its canvas is (w + 2m) × (h + 2m), with m =
    `canvas_margin(w, h, lines)` over the same lines, and it is resized per axis to 1600 on the long edge.
  - `DrawingImage::on_white` only flattens and resizes, with no padding.
  - So the highlight sits where the owner drew it, inside the frame the model sees.
- **One frame.**
  - `drawn` = (m + x·w)/(w + 2m), and likewise for y. That is the sent picture's fraction.
  - The answer's `ends` are inverted with the same scale before `accept_answer`, so SC.3's [0, 1] check and SN.5's
    `snap_end` run in the example's frame.
  - The `lines` input carries names and words only, with no coordinates to disagree. History `landed_wrong` points
    are on another piece, not this picture.
- **Tests.**
  - C3(b) pins `drawn` in the composed frame (318.624/1352).
  - C3(a) samples nine points along `drawn` in the sent JPEG. All must match the engine's highlight colour (178,107,57).
    The ink (200,193,185), tick (59,52,48) and white all fail that threshold.
  - Together they fail if the highlight is misplaced or not drawn.
  - C4(a) checks the inverse conversion: sent-frame answer → `snap_end` of (0.151, 0.70).
- **Guide.** The 02 §View setup row states the frame.

### F2 — resolved as corrected
`id2_c7a` expects `setup: {gpt-6.1-terra, medium}`, and p01 lists `last_proposal` before `created_at`. Both pass, and
the research engine program is green in full (597/597).

### F3 — resolved as corrected
- **The test.** C11(a) now:
  - stores three drafts through `DimensionGuideService::draft_add` + `guide_draft_put`: two proposed with
    `last_proposal` set, one unplaced;
  - calls `view_draft_update` (`placement: outside`) and `view_draft_confirm` over the mock IPC;
  - asserts the three `view_setup.confirmed` lines with the real view and line ids.
- **The fake.** `BlockingFinish::rule_for` now returns a gap spec. It used to be `unimplemented!()`, and no other test
  calls it.
- **Isolation.** A global subscriber in a child process via `psm_testkit::isolation::in_own_process`. The parent asserts
  the child's success and "1 passed", so it is not vacuous.
- **What it now catches.** It fails if any of these goes wrong: the command's logging, `last_proposal` storage,
  `draft_update` carrying `last_proposal`, or the rule taken from `rule_for`. These are the four gaps F3 named.

## Triage (flow.md §5)

| Item | Class | Why |
|---|---|---|
| **R2-1 (B2): C6(b) no longer starts off the edge.** Fix r2 changed the input from 0.105 (7.5 outline px off the block's left edge at 100) to 264/1352. With margin 164 that converts to exactly 100/1024, the edge itself. C4(a)'s point (154.6, 560) is 54 px from any x edge and 39 px from any y edge, so it is not moved either. If `accept_answer` stopped calling `snap_end`, no test would fail. | **DROP** | Test-only ("more tests"). Production still snaps answer ends: `accept_answer` calls `snap_end` after the [0, 1] check, verified by reading. So no user-visible outcome is wrong, no hard constraint is touched, and the suite is green. Smallest fix in backlog: input (164 + 104)/1352, still expecting 100/1024. |

No MUST item, so the verdict is `APPROVED_WITH_NOTES`.

## Remaining findings
None blocking. These are in the backlog file:
1. **R2-1** (above, dropped).
2. **Note:** an answer end the model puts in the picture's margin converts to < 0 or > 1, and the whole answer is
   refused (`unplaced`) instead of being clamped and snapped to the edge. This only bites when an object touches its
   own drawing's edge. Route: orchestrator (one sentence in SN.5 / SC.3).
3. **Note:** `setup_render` duplicates `example_render`'s published-line loop (about 30 lines). Route: refactor at
   VA5a.
4. **Note:** C3(b) and `answer()` hard-code the engine's margin (164), which is mild over-engineering-test coupling.
   C3(a) is the frame-independent proof.

## Lessons for the plans
- **Name the offset in a correction.** F1's correction said a C6(b)-style case "should land on the example's edge",
  and the fix met it with a point already on the edge. Corrections that re-express a snapping case in a new frame
  should keep the row's offset ("4 outline px off the edge, given in the sent frame").
- **Fix stamps in sandboxes.** The Codex fix sandbox cannot run `/bin/ps`, so the `cr18` process tests are always red
  there. The orchestrator should treat them, like the Vision 3, as known environmental reds in fix stamps, or the
  runner could skip them by name for sandboxed sessions.

## Write perimeter (this session)
- **Written:**
  - this handoff;
  - in `docs/implementation/plans/VA4a_setup_agent.md`, the Tracker line (→ APPROVED) and one Review log entry;
  - `docs/implementation/backlog_settings/VA4a_setup_agent.md` (4 entries appended);
  - `docs/implementation/narratives/VA4a_setup_agent.md` (the planning draft replaced with what was built).
- **Not touched:** production code, tests, the guide, the master plan.
- **Probes:** none (flow §4: no mutation probes, no test-input edits).
- **Side effects:** build artefacts in the shared target folder, and logs `/tmp/va4a_r2_*.log`.
- **Commits:** none. The runner commits.
