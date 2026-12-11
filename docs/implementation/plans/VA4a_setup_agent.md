---
phase: VA4a_setup_agent
title: The setup agent's backend — one call per line turn (points model at medium effort) in a Settings run, a strict answer (proposal, one question with choices, or can't tell, or the offer to add a shop field), checked before use and its ends snapped; answers, set by hand, add the field, fix a line that landed wrong; the assistant's availability; the commands and the M-VA1 log
difficulty: high
projection: no
depends_on: [VA3b_views_by_hand]
blocked_on: none
---
# VA4a — The setup agent (book `08E` VA-D11, VA-D12, VA-D17, MC-VA2, MC-VA4; §5 step 4, backend)

**Tracker:** APPROVED (2026-12-10, opus, re-review r2: APPROVED_WITH_NOTES. F1–F3 resolved. The picture, `drawn` and answer ends share the composed frame, the highlight is drawn by the engine, both stale expectations are updated, and C11(a) runs over IPC. Named tests, research crate 597+311, desktop lib 146, clippy, fmt and typecheck are green. The fix sandbox's red cr18 tests pass here (environmental). One dropped B2 item (C6(b) no longer starts off the edge) and 3 notes are in `backlog_settings/VA4a_setup_agent.md`.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
`master_plan_settings.md` §5 **SC** (SC.1–SC.6), **AV**, **SN.4–SN.5** (`setup::snap_end` on the shared table),
**SR** for setup turns, DR.6 (history), the §4.6 VA4a commands and §4.7's `view_setup.asked` / `view_setup.confirmed`
lines. Nothing new on screen (VA4b).
**Not here:** the screens (VA4b); the example call (VA5a); the Measurements assistant (VA-D6).

## How to work this plan (flow.md §10, master_plan_settings.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `VA4a·C<n>(<row>)`. Tests are named after their row (`va4a_c1a_<slug>`).
- **Open details:** book `08E` VA-D11, VA-D12, VA-D17, MC-VA2, MC-VA4; `08A` §9 (calls); `master_plan_settings.md`
  §4.5–§4.7, §5 SC, AV, SN, SR, DR, RC; `master_plan_illustrator.md` §5 IMG; then the smallest option. Record each
  under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Declared additions: `IllustratorModels` literals gain `setup` (and tests that build
  one); `Stage` matches gain `Setup` (`Stage::number` and any exhaustive match: compiler-required); the `id2_c29c`
  command list gains the §4.6 VA4a commands.
- **No live recording of the setup call exists** (master plan §9): every answer in these rows is built in the test to
  `setup_schema()` and named there; the fake model returns it as `reply.output` (as `id2_runs.rs` returns check
  answers). No test calls OpenAI.
- **Test homes:** `crates/research/tests/engine/va4a_setup_call.rs` (with its `mod` line); command rows in
  `apps/desktop/src-tauri/src/lib.rs`'s tests; `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts` unchanged
  and green.
- **Reviewer notes** go to `docs/implementation/backlog_settings/VA4a_setup_agent.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The model setting, availability, one turn: the request, the answer's checks, the snapped ends, the draft written (SC.1–SC.3, AV, SN.4–SN.5) | 6 | 14 | yes (research, core events) |
| U2 | Later turns: answers, by hand, add the field, landed wrong; the commands, bindings, logs (SC.4–SC.6, DR.6, §4.7) | 5 | 11 | yes (research, core, desktop commands, bindings, window services, guide) |
| **Total** | | **11** | **25** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §7A, §10); `master_plan_settings.md` §3, §4.5–§4.9, §5 (SC, AV, SN, SR, DR, RC), §9.
- Book `08E` VA-D11, VA-D12, VA-D17, MC-VA2, MC-VA4.
- Code: VA3a's `crates/research/src/illustrator/setup.rs` (setup runs, example, outline, `rule_for`, `sample_values`),
  `crates/core/src/services/dimension_guide.rs` (drafts); `crates/research/src/illustrator/{config.rs
  (IllustratorModels, from_slot), run.rs (check: a `ModelRequest` with `drawings`), images.rs (DrawingImage::on_white)}`;
  `crates/research/src/{ports.rs (ModelRequest), gateway.rs, domain.rs (Stage)}`; VA3b's `apps/desktop/src/features/
  settings/dimensions/snap.ts` and `crates/illustrate/fixtures/snap_cases.json`.
- Tests to copy from: `crates/research/tests/engine/{id2_runs.rs, va3a_example.rs, va3a_setup_reads.rs, browse.rs}`.

## What planning found (verified in code, 2026-12-09)
- **Model requests already carry derived images** (`ModelRequest.drawings`: shas of `ResearchFiles` images, used by the
  check call); the setup call sends the highlighted example there and no session photo (`images` empty), so no
  eligibility check and no outbound row (SR.4).
- **Models are per stage** (`IllustratorModels {style, check, spots}`, merged per field by `from_slot`); `setup` is a
  new field with its default, so a settings file without it reads unchanged.
- **The highlight render exists** for kept references (`reference_render(view, highlight)`); VA3a's `example_render(view,
  set, highlight)` gives the example with the lines in ink and one highlighted.
- **Snapping in TypeScript is VA3b's**; the Rust twin must agree on the same table (SN.4).

## Unit 1 — One turn

**Unit id:** `VA4a·U1` · **Rows:** VA4a·C1–C6 · **Changes app files:** yes

### Goal
SC.1–SC.3 and AV: `illustrator.models.setup`; `assistant_status`; `setup_begin` (refusals, `thinking`) and
`setup_finish` (one `setup` run, one call, the strict answer checked, ends snapped by `snap_end`, the draft written, the
event); `Stage::Setup`.

### Files
New: `crates/research/tests/engine/va4a_setup_call.rs`. Edited: `crates/research/src/{domain.rs (Stage::Setup),
illustrator/{setup.rs, api.rs, config.rs}}`, `crates/core/src/services/dimension_guide.rs` (a draft's answer write),
`crates/core/src/events.rs` (emit `GuideDraftsChanged`).

### Core mechanisms
- `setup::accept_answer` (SC.3: each check, in order; the draft written or `unplaced`) — C4, C5.
- `setup::snap_end` (SN.2–SN.5) — C6, on `snap_cases.json`.

### Ordered tasks
1. `Stage::Setup` (stored `setup`); `IllustratorModels.setup` (default `gpt-6.1-terra`, `medium`).
2. `assistant_status` (AV).
3. `setup_begin(draft)`, `setup_finish(draft)`; `setup_schema()`; the request of SC.2 (the drawing: `example_render(view,
   set, Some(draft))`'s image on white, long edge 1024).
4. `accept_answer` (SC.3), `snap_end` (SN), the write, history `proposal` / `question`, the log `view_setup.asked`,
   `GuideDraftsChanged`.
5. Tests (C1–C6).

### Criteria (6 criteria, 14 rows)
Boundary: the research harness with VA3a's fixture (Tables › Front, a ready example made from a recorded drawing,
measurements Width, Height, Leg gap (single), Extensions (list); eligible fields also Floor clearance); a draft drawn
across the legs; the fake model answers the named test answer.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA4a·C1(a) | the setting | a settings file without `models.setup`; then one with `{"setup": {"effort": "high"}}` | `models.setup` = `{gpt-6.1-terra, medium}`; then `{gpt-6.1-terra, high}` (merged per field) | SC.2, MC-VA2 ("medium") |
| VA4a·C2(a) | availability, in order | (i) no research engine; (ii) no key; (iii) day limit reached; (iv) offline; (v) none of these; (ii)+(iv) together | (i) `no_research`, (ii) `no_key`, (iii) `day_limit`, (iv) `offline`, (v) `available: true`; together → `no_key` | AV, VA-D17 |
| VA4a·C3(a) | one call, the request | `setup_begin` + `setup_finish` on the draft (answer `PROPOSAL_LEG_GAP`) | one `research_runs` row `trigger='setup'`, session 0, finished; one `research_calls` row stage `setup`, unit `setup:<draft>:1`, model `gpt-6.1-terra`, effort `medium`; the request's `images` empty and one `drawings` sha whose image's long edge is 1024; its `input` has exactly the keys `type`, `measurements` (each `key`, `name`, `hint`, `list`, `sample`), `lines`, `drawn`, `history`, `shop_fields`; the response format is `setup_schema()` strict | SC.2, SR.1, MC-VA2 |
| VA4a·C3(b) | the inputs' content | the same | `type` `Tables`; Extensions `list: true`, Width `sample: "126.8"` (VA3a's sample); `lines` names Width and Height with their ends' words; `drawn` the draft's ends; `shop_fields` `[{key: 'floor_clearance', name: 'Floor clearance'}]`; `history` `[]` | SC.2 |
| VA4a·C3(c) | thinking while asked | after `setup_begin`, before `finish` | the draft's state `thinking`; a second `setup_begin` → `this line is not waiting for the assistant` and no call | SC.1, SC.6 |
| VA4a·C4(a) | a proposal is written | `PROPOSAL_LEG_GAP` = `{state: proposed, field: leg_gap, sum: [], kind: single, mode: across, ends: {a: {x: 0.151, y: 0.70, words: "front left leg, inner edge"}, b: {x: 0.853, y: 0.70, words: "front right leg, inner edge"}}, sentence: "Leg gap, between the front left leg and the front right leg, drawn across the opening at mid-height.", question: null, add_field: null, part: null}` | the draft: `proposed`, Leg gap's id, kind `single`, placement `across`, ends = `snap_end` of the answer's points, the two words, the sentence; history `[{kind: proposal, text: <sentence>}]`; log `view_setup.asked draft=<id> state=proposed calls=1`; `GuideDraftsChanged {view_id}` emitted; the guide's lines unchanged | SC.3, SC.6, MC-VA2, VA-D11 |
| VA4a·C4(b) | a question | `{state: question, …, question: {text: "Between the front legs or the back legs?", choices: ["Front legs", "Back legs"]}}` | `question` with that text and choices; history `question` | SC.3, VA-D11 |
| VA4a·C4(c) | can't tell | `{state: unplaced, field: null, …}` | `unplaced`; no dimension; `reason` null; history `[{kind: proposal, text: <the answer's sentence>}]` (the "can't tell" words kept for the next turn) | SC.3, VA-D11 |
| VA4a·C4(d) | the add-field offer | `{state: question, add_field: floor_clearance, question: {text: "No Floor clearance in this type's measurements. Add the shop field Floor clearance?", choices: [...]}}` | `question` with `add_field` `floor_clearance` and the choices `Add Floor clearance`, `Pick another measurement` (the backend's, whatever the model gave) | SC.3, VA-D11 |
| VA4a·C5(a) | answers that cannot be used | each alone: `field` `depth_cm` (not a measurement); `kind: sum` with `sum: [width]`; `kind: repeat` on `width`; a question with 1 choice; `add_field: colour`; `ends.a.x` 1.4; `proposed` with `field: null` and `sum: []` | each → the draft `unplaced`, `reason` `The assistant's answer could not be used`; nothing else written | SC.3 |
| VA4a·C5(b) | a call that fails | the fake model fails `timeout` | `unplaced` with the gateway's text in `reason`; one `research_calls` row (failed) | SC.3, SR |
| VA4a·C5(c) | unavailable: no call | no key | `setup_begin` → the draft `unplaced`, `reason` `no_key`; no `research_runs` and no `research_calls` row | SC.1, AV, VA-D17 |
| VA4a·C6(a) | snapping agrees with the page | every case of `crates/illustrate/fixtures/snap_cases.json` through `setup::snap_end` (`alt: false` cases) | each result equals the case's expected point (the same file VA3b's `snap.test.ts` asserts) | SN.4, SN.5, MC-VA4 |
| VA4a·C6(b) | the answer's ends snap | `PROPOSAL_LEG_GAP` with `a` 4 outline px off the left leg's inner edge | the stored `a.x` is that edge's x / width | SN.5 |

### Unit test commands
`cargo test -p psm-research --test engine -- va4a_ va3a_` · `cargo test -p psm-research --lib illustrator`

## Unit 2 — Later turns, commands, logs

**Unit id:** `VA4a·U2` · **Rows:** VA4a·C7–C11 · **Changes app files:** yes

### Goal
SC.4–SC.6: `setup_answer` (a choice or free text: a new turn with the history), `Add <name>` (adds the dimension in the
Original or the set, sets the draft's field, then asks again), `setup_by_hand`, `setup_fix` (a revision draft with
`landed_wrong`); the §4.6 VA4a commands; the `view_setup.confirmed … proposed= changed=` line at confirm (M-VA1).

### Files
Edited: `crates/research/src/illustrator/{setup.rs, api.rs}`, `crates/core/src/services/dimension_guide.rs`,
`apps/desktop/src-tauri/src/{commands/view_setup.rs, lib.rs}`, `apps/desktop/src/services/{viewSetup.ts, bindings.ts
(generated)}`, `apps/desktop/src/lib/query/{readGuard.ts, keys.ts, reads.ts}`, `crates/research/tests/engine/
va4a_setup_call.rs`; `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`.

### Core mechanisms
- The turn state machine over a draft (`unplaced | proposed | question` → `thinking` → `proposed | question |
  unplaced`; `by_hand`; history) — C7–C10.

### Ordered tasks
1. `setup_answer`, `setup_by_hand`, `setup_fix` (SC.4, SC.5); history DR.6.
2. `view_draft_confirm` (VA3a's command) logs `view_setup.confirmed …` with `proposed` (the draft had a proposal) and
   `changed` (the confirmed draft's measurement, sum, kind, placement or ends differ from the last proposal's).
3. Commands (§4.6 VA4a): `view_setup_ask` = `setup_begin`, then `setup_finish` on `spawn_blocking`, then the event;
   `view_setup_answer` likewise; `view_setup_by_hand`; `view_setup_fix`; `view_assistant_status`. Bindings; services;
   read-guard classes; `qk.viewAssistant()`; `reads.viewAssistant()`.
4. Guide; tests (C7–C11).

### Criteria (5 criteria, 11 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA4a·C7(a) | answering a question | C4(b)'s draft; `setup_answer({choice: "Front legs"})` (answer `PROPOSAL_LEG_GAP`) | a second call, unit `setup:<draft>:2`; its `input.history` is `[question, answer "Front legs"]`; the draft `proposed` | SC.4, MC-VA2 ("the line's history") |
| VA4a·C7(b) | a free answer | `setup_answer({text: "under the apron"})` | the call's history ends with `{kind: answer, text: "under the apron"}` | SC.4, VA-D11 |
| VA4a·C8(a) | add the shop field | C4(d)'s draft; `setup_answer({choice: "Add Floor clearance"})` | the Original's guide gains Floor clearance (`dimension_add`); the draft's dimension is it; then one more call | SC.4, VA-D11 |
| VA4a·C8(b) | in a set | the same with the draft in set 7 | `set_dimension_add(7, 'floor_clearance')`; the Original unchanged | SC.4, GS.3 |
| VA4a·C8(c) | pick another | `setup_answer({choice: "Pick another measurement"})` | no dimension added; a call with that answer in history | SC.4 |
| VA4a·C9(a) | by hand | a `question` draft; `setup_by_hand` | `unplaced`; history ends `{kind: by_hand}`; no call | SC.4, VA-D11 ("Set it by hand instead") |
| VA4a·C10(a) | landed wrong | Leg gap confirmed (an `example` line); `setup_fix(Front, None, leg_gap, <illustration 41 of TB-104>, {x: 0.42, y: 0.61})` | a draft with `line_id` = Leg gap's line, its ends and kind; history `[{kind: landed_wrong, text: "landed wrong at (0.42, 0.61) on TB-104"}]`; one call whose history holds it; Leg gap's guide line unchanged | SC.5, VA-D15 ("tells the setup agent where it landed wrong") |
| VA4a·C11(a) | the M-VA1 line | (i) confirm C4(a)'s draft unchanged; (ii) change its placement to `outside`, then confirm; (iii) confirm a by-hand draft | logs `view_setup.confirmed view=<id> line=<id> rule=gap proposed=true changed=false`; `… proposed=true changed=true`; `… proposed=false changed=false` | §4.7, M-VA1 |
| VA4a·C11(b) | commands | the app without an illustrator | the §4.6 VA4a commands answer `research_unavailable`, except `assistant_status`, which answers `{available: false, reason: 'no_research'}` (C2(a)(i), master plan v6) | HD5, §4.6 |
| VA4a·C11(c) | the ask command returns at once | `view_setup_ask` with a fake whose `finish` blocks | returns the draft `thinking`; `GuideDraftsChanged` emitted after `finish` | SC.1, §4.6 |
| VA4a·C11(d) | the window's classes | `cr30_read_guard.test.ts` | green with `viewAssistantStatus` (READ) and the four actions (ACTION) | §3 Read guard |

### Unit test commands
`cargo test -p psm-research --test engine -- va4a_` · `cargo test -p psm-desktop --lib` ·
`cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` ·
`cd apps/desktop && npx vitest run src/lib/query` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_settings.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Dimension illustrator › View setup: the setup call (`setup_begin` / `setup_finish`,
  `accept_answer`, `snap_end`), the turn state machine, `assistant_status`.
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: the setup agent only proposes; only Accept (a
  confirm) changes the guide; an answer that fails a check becomes "pick a measurement", never a guess.
- `docs/guide/04_change_impact.md` §Research: **`setup_schema()` ↔ `accept_answer` ↔ the Views card** — a schema key
  added must be checked and shown; `snap_cases.json` binds `snap.ts` and `snap_end`.
- `docs/guide/05_working.md` §Where the logs are: `view_setup.asked …`, `view_setup.confirmed … proposed= changed=`
  (how M-VA1 and M-VA3 are read).

## Review mode
The reviewer runs, once: `cargo test -p psm-research --test engine -- va4a_ va3a_` · `cargo test -p psm-desktop --lib`
· `cd apps/desktop && npx vitest run src/lib/query src/features/settings/dimensions`. The implementer's full-suite stamp
stands. Only B1–B4 block. Also check, by reading: no setup path writes a guide line (only `draft_confirm`, SC.6);
every answer field is checked before it is written (SC.3); `setup_schema()` has `additionalProperties: false` and every
key required; the request carries no session photo (SR.4); the test answers are named constants in the test file.

## Manual try-out (the narrative is built from this)
Nothing new on screen (VA4b shows it). On the work Mac: Settings → AI spending shows no new cost; the Views page works by
hand as after VA3b.

## Review log

- 2026-12-10 implement r1 (`codex`): U1 checkpoint `7cd785a4`, U2 checkpoint `4f14c93c`. Built the setup model slot, strict schema and checked one-turn answers, shared outline snapping, later answers/field addition/by-hand/landed-wrong turns, commands and bindings, confirmation provenance and logs, query wiring and guide. Assumptions: answer snapping uses a 9-outline-pixel radius because the backend has no canvas scale; an added field is available to the next model turn, whose checked answer can then choose a field; `view_assistant_status` follows §4.6's `research_unavailable` error when the illustrator is absent. Deviations needed for working seams: `crates/research/src/config.rs` and `adapters/openai/schema.rs` route the new stage; `api_impl.rs` implements the API; SQLite `ensure.rs`/`guide.rs` persist `last_proposal` for the confirmation log; `Cargo.toml`/`Cargo.lock` add a log-capture test dependency; `lib/query/bridge.ts` invalidates availability on draft events. 21 VA4a research tests, 146 desktop library tests, 25 query tests, build, clippy, fmt, typecheck and 2,048 UI tests passed. The full Rust suite stopped in the untouched illustration engine tests because macOS Vision could not load its subject-lifting ANE model (three existing tests; details in the handoff). **Blocked for plan resolution:** C2(a)(i) requires a `no_research` availability result with no research engine, while C11(b) and §4.6 require every VA4a command, including `view_assistant_status`, to answer `research_unavailable` when `illustrator` is absent; the app's research and illustrator handles are absent together. Tracker remains NOT_STARTED pending that resolution and a healthy Rust closing stamp.

- 2026-12-10 review r1 (`opus`): **CHANGES_REQUESTED.** The perimeter matches the handoff, with deviations declared.
  Review-mode checks are green: engine `va4a_`/`va3a_` 57, desktop lib 146, vitest query + dimensions 33. The v6
  Vision re-run passed 3 (environmental). fmt and clippy are clean after the orchestrator's edit. Verified correct:
  - SC.3's checks run before any write; `setup_schema()` is strict with all keys required; no session photo is sent.
  - AV order and the v6 status; SR runs; `snap_end` agrees with `snap_cases.json`.
  - DR.6 history kinds; the commands, bindings, read-guard and keys of §4.6.
  - No setup path writes a guide line. H1–H8 hold, and the assumptions agree with 08E.

  Findings (route production):
  - **F1 (B1):** `setup_finish` paints the draft's line 1 px wide at the drawing's fractions × the *composed render's*
    size. The render carries `compose`'s margin, at least 16 % per side, so the highlighted line is off the place drawn.
    `drawn` and the answer's `ends` share no frame with the sent picture (MC-VA2, SC.2). Draw the line with the engine
    as a highlighted `DrawnLine` and use one frame for picture, `drawn` and `ends`.
  - **F2 (B4):** `id2_calls::id2_c7a_defaults_field_by_field` (no `setup`) and
    `p01_storage_identity::c1a_open_creates_all_domain_columns` (no `last_proposal`) are red. The implementer's
    workspace run stopped before them. Update both, and stamp with `--no-fail-fast`.
  - **F3 (B2):** C11(a)'s test calls `emit_confirmation` on hand-built drafts. Drive it through `view_draft_confirm`
    over IPC on stored drafts.

  Notes: 10 in `backlog_settings/VA4a_setup_agent.md`, among them the stuck `thinking` draft after a quit and the
  closing gate `--no-fail-fast` lesson. Handoff: `handoffs/reviewer/handoff_VA4a_setup_agent_review_r1.md`.

- 2026-12-10 fix r2 (`codex`): **F1–F3 corrected.** F1: the draft is a highlighted engine `DrawnLine` composed with confirmed lines; `drawn` and answer `ends` use the composed picture frame, and answer ends convert to example coordinates before checks/snapping. The guide now records this frame. C3(a) checks the sent highlight lies along the mapped segment, and C6(b) supplies a sent-frame end that snaps to the example edge. F2: added the `setup` model default and `last_proposal` storage column to the two exact expected lists. F3: C11(a) now creates stored drafts, updates one through IPC, and confirms all three through `view_draft_confirm`; the fake `rule_for` returns a gap rule. The log-capture test runs in an isolated process because the testkit installs a process-wide tracing subscriber. Stamp: VA4a engine 21/21; `id2_c7a` 1/1; p01 20/20; desktop lib 146/146; desktop build, typecheck and UI 2,048/2,048; clippy and fmt green. `cargo test --workspace --no-fail-fast` ran every program but remained red: 3 `psm-illustrate` Vision ANE model loads and 5 psm-testkit process tests (`/bin/ps` operation not permitted / fixture process termination). Its desktop lib run also caught the test's global-subscriber conflict; isolating C11(a) resolved it and the full desktop lib target then passed. No other deviations. Handoff: `handoffs/implementer/handoff_VA4a_setup_agent_fix_r2.md`.

- 2026-12-10 re-review r2 (`opus`): **APPROVED_WITH_NOTES.** Perimeter: `git show --stat f7a809ea` changed only the
  files F1–F3 allowed, plus the fix's own handoff and this plan's tracker and log.
  - Runs, one at a time:
    - engine `va4a_` + `id2_c7a` 22 passed; p01 20 passed; desktop lib 146 passed (C11(a) included);
    - `cargo test -p psm-research --no-fail-fast`: unit tests 311 and engine 597, all passed (was 596/597);
    - clippy `--workspace --all-targets -D warnings`, fmt `--check` and `npm run typecheck` are clean;
    - the 5 `cr18_smooth_updates` tests that were red in the fix's sandbox (`/bin/ps` not permitted) passed 19/19
      here, so they are environmental. The Vision 3 were shown environmental in r1.
  - Resolved:
    - **F1.** `setup_render` composes the confirmed lines and the draft as an engine `DrawnLine` (`highlight: true`, in
      drawing px). `compose` defaults to `Frame::AsDrawn`, a canvas of drawing + 2 × margin with uniform scale, and
      `canvas_margin` is computed from the same lines. So `drawn` = (margin + x·w)/(w + 2·margin) is the sent
      picture's fraction (`on_white` only resizes). Answer ends are inverted before `accept_answer` / `snap_end`.
      `lines` input carries words only, no coordinates. C3(a) samples the highlight colour (178,107,57) along `drawn`
      in the sent JPEG. With C3(b) pinning `drawn`'s frame, the pair fails if the highlight is misplaced. C4(a)
      checks the round trip. The guide row is updated.
    - **F2.** Both expectations are updated, and the research engine is 597/597 here.
    - **F3.** C11(a) stores three drafts, runs `view_draft_update` (placement `outside`) and `view_draft_confirm` over
      IPC, and reads the global log in its own process. It fails if logging, `last_proposal` storage,
      `draft_update`'s carry or the `rule_for` rule went wrong.
  - Triage: one blocking-class item, **DROP**. C6(b)'s new input (264/1352) converts to exactly 100/1024, the edge
    itself. No test now fails if answer ends stop snapping (C4(a)'s point is 54 px from any edge). Production snaps
    (`accept_answer` → `snap_end`), so no user sees a wrong outcome.
  - Notes (3) and the dropped item are in `backlog_settings/VA4a_setup_agent.md`. Handoff:
    `handoffs/reviewer/handoff_VA4a_setup_agent_review_r2.md`.
