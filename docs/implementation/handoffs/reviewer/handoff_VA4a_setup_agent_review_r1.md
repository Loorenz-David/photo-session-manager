---
plan: VA4a_setup_agent
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-10
actor: opus
---
# VA4a — The setup agent's backend — review r1

**Verdict: CHANGES_REQUESTED.** Three blocking findings, all route `production`: the picture sent to the setup agent
marks the drawn line in the wrong place (F1, B1); two existing tests are red, in suite programs the implementer's
closing run never reached (F2, B4); the M-VA1 confirmation row is tested through a helper and never through the confirm
command (F3, B2). The review-mode checks are green, the perimeter matches, and H1–H8 hold. Ten notes are in
`docs/implementation/backlog_settings/VA4a_setup_agent.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every finding is answered by the book (08E MC-VA2) or the plan.

## Gate
The tracker line reads `IMPLEMENTED`. Checkpoints `7cd785a4` (U1) and `4f14c93c` (U2) exist in `git log`, as do the
orchestrator's resolution commits `f58d07d6` (master plan v6) and `c6125803` (the status command answers `no_research`).
Gate passed. Review tree: `c79b34d9`, clean `git status --porcelain`.

## Verified correct
- **Perimeter.** `git show --stat` for `7cd785a4` (6 paths), `4f14c93c` (22 paths) and `c6125803` (2 code paths plus the
  handoff) gives exactly the handoff's Files changed list. The paths outside the units' Files lists are declared
  deviations: `research/config.rs`, `adapters/openai/schema.rs`, `api_impl.rs`, `infra/sqlite/{ensure,guide}.rs`, core
  `domain/dimension_guide.rs` (`last_proposal`), `bridge.ts`, desktop `Cargo.toml`/`Cargo.lock`, and the engine
  `main.rs` mod line. The plan's `research/domain.rs` and `core/events.rs` did not need a change, because `Stage::Setup`
  and `GuideDraftsChanged` already existed (VA3a).
- **Review-mode checks, run once each, in order:**
  `cargo test -p psm-research --test engine -- va4a_ va3a_` passed 57.
  `cargo test -p psm-desktop --lib` passed 146.
  `npx vitest run src/lib/query src/features/settings/dimensions` passed 5 files / 33 tests, with `cr30_read_guard`
  unchanged and green.
  The v6 re-run of the three Vision tests (`cargo test -p psm-illustrate --test engine -- vision`) passed 3, so the
  implementer's ANE failure was environmental.
  The orchestrator changed `view_setup.rs` and `lib.rs` after the implementer's lint stamp, so I re-ran
  `cargo fmt --all -- --check` and `cargo clippy -p psm-desktop --all-targets -- -D warnings`. Both are clean.
- **The full suite.** Recorded before running it: narrower evidence was not enough, because the implementer's workspace
  run stopped at `psm-illustrate` and no later program ran. The draft storage and the core draft type changed in this
  phase, and no stamp covers them. `cargo test --workspace --no-fail-fast` gives 2 red tests (F2); every other program
  is green, including testkit 2,312 of 2,313 and research engine 596 of 597.
- **Review-mode reading checks.**
  - No setup path writes a guide line. `setup_*` only writes drafts, and `setup_answer_begin`'s `Add <name>` calls
    `dimension_add` / `set_dimension_add`, as SC.4 says. C10(a)'s test also shows the confirmed line unchanged.
  - Each answer field is checked before anything is written (SC.3). `accept_answer` builds the whole next draft or
    returns `None`. It checks: `field` among the guide's measurement keys; every `sum` key among them, with ≥ 2 for
    `kind: sum`; `repeat` only on a `DecimalList` field; 2–3 choices and non-empty text for a question; `add_field`
    among the eligible fields not in the guide, and only on a question; finite ends in [0, 1]; `proposed` needs a field
    or a sum. Unknown keys are refused (`deny_unknown_fields`). The add-field choices are replaced by the backend's own.
  - `setup_schema()`: `additionalProperties: false` at every object level, every key required, and nullable fields as
    type unions or `anyOf` null. `schema_for(Stage::Setup)` returns it.
  - The request carries no session photo (`images` empty, one `drawings` sha), so there is no outbound row (SR.4).
  - The test answers are named builders (`answer()`, `question()`, `offered()`, `floor_answer()`), and the variants are
    built from them in the test.
- **AV / SR.** The order is: no engine → `no_research` (command level, v6), then key, day limit, offline. Unavailable
  makes the draft `unplaced` with the reason, and creates no run and no call. Each turn is one `setup` run: session 0,
  item 0, inserted `finished` with the config snapshot, and the call goes through `CallGateway::call`. The setup model
  slot defaults to `gpt-6.1-terra` at `medium` and merges field by field; the stage routes through `ResearchConfig`.
- **SN.** `snap_end` follows SN.2–SN.3: x candidates are the run ends on `round(y)`; y candidates are the first and last
  opaque row, each run's last row, and the floor row; each axis is independent, and ties go to the smaller value. It
  agrees with every `alt: false` case of the shared `snap_cases.json`.
- **DR.6 / SC.4–SC.5.** History kinds are `proposal` (also for can't tell, keeping its sentence), `question`, `answer`,
  `by_hand` and `landed_wrong` ("landed wrong at (x, y) on <sku>"). The revision draft carries the line's id, its ends
  and its kind. An answer to a question must be one of its choices or non-empty free text.
- **Commands (§4.6).** Ask, answer and fix call `begin`, emit the event, then run `finish` on `spawn_blocking` and emit
  again. By hand runs on `spawn_blocking`. Status answers `{available: false, reason: 'no_research'}` with no
  illustrator, and the four others answer `research_unavailable`; `id2_c29c` lists them. Bindings, services, read-guard
  classes, `qk.viewAssistant()` and `reads.viewAssistant()` all match §4.6. The bridge invalidates the status on
  `guide_drafts_changed`.
- **Row → test.** C1(a), C2(a) ((i) through `va4a_c11b`), C3(a)–(c), C4(a)–(d), C5(a)–(c), C6(a)–(b), C7(a)–(b),
  C8(a)–(c), C9(a), C10(a), C11(b)–(d): each has a test at its boundary that fails on a wrong outcome. Smaller gaps in
  C4(a), C10(a) and C11(c) are notes. C11(a) is F3.
- **Assumptions.**
  - The 9 outline-px snap radius for answers fits MC-VA4's "~9 display px", since an answer has no display.
  - The added field available before the next turn is SC.4.
  - The status command's `research_unavailable` was superseded by v6, and production now answers `no_research`.
  - None contradicts the intention.
- **H1–H8.**
  - No external write.
  - No RAW access.
  - The only pixel work is the existing render plus a JPEG of it (H3: derived research copies).
  - H4: see the stuck-`thinking` note.
  - No UI automation.
  - No commerce dependency.
  - No platform concept in core: `last_proposal` is domain.
  - Commands are thin over `IllustratorApi` (H8).
  - No secret is logged, and no test calls OpenAI.
- **Guide (§7A).** The 02 / 03 / 04 / 05 rows were added as the plan's Guide files section names. They will need F1's
  frame stated once it is fixed.

## Findings

### F1 — B1 — route: production — the setup agent's picture marks the drawn line in the wrong place
- **What is wrong.** `setup_finish` loads `example_render(view, set, draft.line_id)` and then paints the draft's line by
  hand. It is 1 px wide, colour (209, 54, 46), and its ends are placed at `draft.a.x × render.width()` and
  `draft.a.y × render.height()`. The render is `compose`'s output, which is the drawing plus a margin of at least 16 %
  of its long edge on each side (`layer.rs` `canvas_margin`), scaled to 1600 px. The draft's ends, however, are
  fractions of the example drawing (DR.2, SN.3).
  - So the highlighted line sits outside the frame it was drawn in. For VA3a's 1024 × 800 fixture, an end at the legs
    (0.151, 0.70) lands about 0.04 of the picture's width to the left of and 0.06 below the place the owner drew it.
  - It is also a 1 px line, resampled down to 1024 (Lanczos3), so it is barely visible.
  - For a new draft `line_id` is `None`, so the engine's highlight render is not used at all.
  - The same mismatch runs the other way. `drawn` is sent in the drawing's frame while the picture has margins, and the
    answer's `ends` are read as fractions of the drawing (`accept_answer` scales them by the outline) although nothing
    tells the model which frame to use.
- **Authority.** 08E MC-VA2: "the example drawing (1024 px) with every confirmed line drawn and the line in question
  highlighted". Plan SC.2: "the draft's line drawn highlighted (the engine's highlight render)". The plan's U1 task 3.
- **Correction.** Draw the draft's line with the engine, as a `DrawnLine` with `highlight: true` in the drawing's
  frame, composed with the confirmed lines, so `compose` applies its margin and scale. Then make the sent picture,
  `drawn` and the answer's `ends` use one frame. Either convert `drawn` into the sent picture's frame and convert the
  answer's `ends` back to the example drawing's frame before SC.3's checks and SN.5's snap, or send a picture without
  the margin. Record the choice in the guide (02 §View setup).
  - C3(a)'s test should then also assert that the highlight colour in the sent drawing lies on the segment between the
    draft's ends as mapped into that drawing.
  - If ends are converted, a C6(b)-style case given in the sent picture's frame should land on the example's edge.
- **Files the fix may touch.** `crates/research/src/illustrator/setup.rs`,
  `crates/research/tests/engine/va4a_setup_call.rs`, `docs/guide/02_architecture.md`.

### F2 — B4 — route: production — two existing tests are red
- **What is wrong.** `cargo test --workspace --no-fail-fast` fails two tests:
  - `psm-research --test engine` `id2_calls::id2_c7a_defaults_field_by_field`: the default `models` now has `setup`,
    which the expected object lacks.
  - `psm-testkit --test suite` `p01_storage_identity::c1a_open_creates_all_domain_columns`: `dimension_line_drafts` now
    has `last_proposal`, which the exact column list lacks.

  Both are this phase's additions. The first was declared by the plan ("`IllustratorModels` literals gain `setup` (and
  tests that build one)"), and the second by the implementer's `last_proposal` deviation. The implementer's closing run
  stopped at `psm-illustrate`'s environmental Vision failure, so neither program ran.
- **Authority.** flow.md §5 B4. Plan Closing gate (`cargo test --workspace`). Master plan settings §3 Perimeter ("tests
  that fail only because of a declared addition are allowed and listed").
- **Correction.** Add `setup: {gpt-6.1-terra, medium}` to `id2_c7a`'s expected defaults, and add `last_proposal`
  (before `created_at`) to `p01`'s `dimension_line_drafts` columns. List both under Deviations. Close with
  `cargo test --workspace --no-fail-fast`, so the stamp covers every program.
- **Files the fix may touch.** `crates/research/tests/engine/id2_calls.rs`,
  `crates/testkit/tests/suite/p01_storage_identity.rs`.

### F3 — B2 — route: production — C11(a) never goes through the confirm command
- **What is wrong.** `va4a_c11a_…` calls `commands::view_setup::emit_confirmation` (a `pub(crate)` helper) with
  `LineDraft`s built from JSON, and with the rule passed as the literal `"gap"`. The row's input is a confirm of C4(a)'s
  draft (unchanged, placement changed, by hand), and the test never calls `view_draft_confirm`, never stores a draft,
  and never reads `last_proposal` back from SQLite. It stays green in all of these cases:
  - `view_draft_confirm` stops logging;
  - storage drops `last_proposal`, so every confirm logs `proposed=false`;
  - `draft_update` loses it;
  - the logged `rule` is not the spec's.

  Each of these is a wrong M-VA1 line. Moving the helper inline would also break the test with no change in behaviour,
  which is the over-engineering test's signal.
- **Authority.** Plan C11(a) ("confirm C4(a)'s draft …" → the logged line). flow.md §4 (the boundary the row names; no
  private helpers) and §5 B2.
- **Correction.** Drive the three cases through `view_draft_confirm` over IPC, as `va3a_command_tests` do:
  - (i) a stored draft whose stored `last_proposal` equals its fields;
  - (ii) the same draft after `view_draft_update` sets the placement to `outside`;
  - (iii) a stored draft that never had a proposal.

  Use a fake illustrator whose `rule_for` returns a gap spec, and assert the three captured `view_setup.confirmed`
  lines.
- **Files the fix may touch.** `apps/desktop/src-tauri/src/lib.rs` (tests only), and
  `apps/desktop/src-tauri/src/commands/view_setup.rs` only if the command needs a change to be testable this way.

## Notes written to backlog
`docs/implementation/backlog_settings/VA4a_setup_agent.md` (new, the plan's reviewer-notes file), 10 notes:
1. A draft left `thinking` by a quit, or by a failed spawned `finish`, stays stuck (H4).
2. `setup_by_hand` races a turn in flight.
3. `accept_answer` accepts a mixed sum + field answer.
4. The turn number counts answers only.
5. `view_setup.asked calls=1` is logged when no call was made.
6. C4(a)'s test checks the log through `asked_line` and does not compare the dimension id.
7. C10(a)'s test does not read the call's history.
8. C11(c)'s event-count race.
9. The double `GuideDraftsChanged`.
10. Lesson: the closing gate's workspace run should be `--no-fail-fast`.

## Lessons for the plans
- **Closing gate.** `cargo test --workspace` stops at the first red program. An environmental failure early in the
  order (the Vision tests) hid two real reds. Recommend `--no-fail-fast` in master plan settings §8 and in the plans'
  Closing gate sections.
- **Frames.** SC.2 named "the engine's highlight render" and SN gives normalised coordinates, but no row stated which
  frame the model reads and answers in, or tested where the highlighted line lands in the sent picture. A row of the
  form "the highlight's pixels lie between the draft's ends in the sent drawing" would have caught F1 at
  implementation.

## Write perimeter (this session)
- Written: this handoff; `docs/implementation/backlog_settings/VA4a_setup_agent.md` (new); in
  `docs/implementation/plans/VA4a_setup_agent.md`, the Tracker line and one Review log entry.
- Not touched: production code, tests, the narrative draft (written at approval only), and the master plan.
- Side effects: build artefacts in the shared target folder, and logs in `/tmp/va4a_review_ws.log`, `/tmp/va4a_fmt.log`
  and `/tmp/va4a_clippy.log`. No mutation probes (flow §4). Nothing was committed (the runner commits).
