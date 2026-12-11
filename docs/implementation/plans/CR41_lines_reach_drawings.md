---
phase: CR41_lines_reach_drawings
title: Saved lines reach drawings without a restart — every Settings save of a Dimensions guide tells the illustrator the guide's item type, and the runner's next turn scans that type's sessions exactly as the start-up scan does (an unpublished drawing whose view's lines changed is recomposed with no call, approval kept; a published session gets what the start-up scan gives it today); saves between two turns are one scan; nothing else changes
difficulty: medium
projection: no
depends_on: [CR40_cut_at_crossings]
blocked_on: none
---
# CR41 — Saved lines reach drawings without a restart (a defect; no book change)

**Tracker:** APPROVED (2026-12-11, opus: review r1 APPROVED_WITH_NOTES; perimeter = the handoff's 12 declared paths across `4d5521d6`, `614f2ab7`, no extra or missing path; Review-mode commands green (testkit cr41_ + cr32_query_plans 28, desktop va3a_command_tests 9), fmt clean; all 10 rows have a boundary test that fails on a wrong outcome; Review-mode reading checks hold (23 saves on `guide_save`, 5 reads on `guide`, notice only after `Ok`, scan/redraw/PD1 untouched, nothing added to `ALLOWED`); implementer's full-suite stamp stands; H1–H8 hold; 3 notes in `backlog_corrections/CR41_lines_reach_drawings.md`.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/CR40_cut_at_crossings.md`: APPROVED on branch `feature/settings-kit`.)

## Goal
`master_plan_corrections.md` §5 **LN** (LN1–LN5): the Settings saves of a Dimensions guide (the 23 saving commands of
`commands/dimension_guide.rs`, `view_draft_confirm`, `view_line_move`) call `IllustratorApi::guide_saved(item_type)`
(LN1); research keeps the saved item types in memory and the next runner turn adds every session of those types to its
scan, logged once per type (LN2); saves between two turns coalesce (LN3); one index for the lookup (LN4); the scan
itself is unchanged, so each noted session ends as the start-up scan would leave it (LN5).
**Not here:** any change to `scan_session`, `redraw_lines`, `redraw_values`, `redraw_shape` or PD1 (published sessions
keep exactly today's start-up treatment); a set's conditions changed in Shooting templates (RU's path, §8 v27); the
guide import (`guide-set`, another process); the window (no new text, command or binding); the calls and their prices.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 1 unit. After the unit, run its **Unit test commands**, then make a `CHECKPOINT (not approved):`
commit of the unit's paths.
- **Row ids** are `CR41·C<n>(<row>)`. Tests are named after their row (`cr41_c1a_<slug>`).
- **Open details:** `master_plan_corrections.md` §5 **LN**, §4.36, §6 v27, §8 v27; `master_plan_illustrator.md` §5
  DI5.2, GS.7 (as amended by the v27 notes); §5 **PD** (CR33); then the smallest option. Record each under
  **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions** (each listed
  in the handoff): `BlockingFinish` (`apps/desktop/src-tauri/src/lib.rs`, `mod va3a_command_tests`) gains
  `guide_saved` (recording the item types in a `Mutex<Vec<String>>` field) and a canned answer for `line_move` (a
  `Confirmed` whose guide's `item_type` is the test's type); every `BlockingFinish { … }` literal gains the new fields.
- **CR32's plan check judges the new statement** (`cr32_query_plans`): `SELECT s.id FROM sessions s JOIN items i ON
  i.id=s.item_id WHERE i.item_type=?1 ORDER BY s.id` must plan on `items_item_type` (LN4) and `sessions`' `item_id`
  index; nothing is added to `ALLOWED`.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR41_lines_reach_drawings.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key: the
  unit is Rust (one research method, one helper in the commands, one index) with no window change.
  **`difficulty: medium`:** the failure is silent (a drawing keeps old lines; a command that forgets the call), but the
  mechanism reuses the start-up scan unchanged; C2 enumerates every saving command so a forgotten one is red.
- **Never in the suite:** the network, Capture One, the shop, a real model. The testkit's research fakes
  (`TestApp::with_research`, `research_fakes()`), as `illustrator/ic2_sets.rs` uses them.
- **The fixtures:**
  - **`S`, `sets(width)`, `logged`** = `crates/testkit/tests/suite/illustrator/ic2_sets.rs`'s (copied into the new test
    file with the `S` methods the rows use: `deliver`, `row`, `calls`, `runs`, `put`, `change`, `effective`, `line`,
    `illustration`, `api`). `TYPE` = `Sideboards`. `sets("120")`: the Original guide applies; `sets("190")`: the set
    "Wide" applies (its Front has an Extension line).
  - **`settled(width)`** = `s = sets(width)`; `s.deliver(s.shots[0], "sideboard_front", "sideboard_front")`;
    `s.api().approve(<Front's illustration>)`; then one turn `s.a.app.research_tick(now + 1_100)` whose log has no
    `illustrator.redrawn` line (the scan is past its first turn; without this the first-turn scan would recompose
    anyway and the rows could not fail).
  - **`top(s)`** = `DimensionGuideService::new(s.a.store()).line_set(s.front, <Width>, spec)` with `spec` = Front's
    Width line spec with `side` `Top` (row 0 is free on top).
  - **`turn(s)`** = `s.a.clock.advance(1_100)`; `s.a.app.research_tick(s.a.clock.now_ms())`.
  - **"no call"** = `s.calls("style")`, `s.calls("check")` and `SELECT COUNT(*) FROM research_calls` unchanged and
    `s.runs()` unchanged.
  - **The command world (C2)** = `va3a_command_tests`' pattern (`TestApp::new()`, services on `a.app.store` before
    `AppState::new(app)`, `mock_builder` with the commands under test, `call(&w, …)`): a template `Sideboards` with two
    shots, a guide with dimensions Width and Height, a view `Front` on shot 1 (its two starting lines), a set (`rule_add`)
    with a set view `Wide front` on shot 2; `app.illustrator = Some(fake)` with `fake` a `BlockingFinish` whose `saved`
    starts empty.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The saved item types and their sessions at the next turn (LN2–LN5), the call from every Settings save (LN1), the index; the guide | 2 | 10 | yes (research trigger and API, desktop commands, infra ensure step, guide) |
| **Total** | | **2** | **10** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **LN**, §4.36, §6 v27, §8 v27, the v27 notes; §5 **PD** (PD1).
- `master_plan_illustrator.md` §5 DI5.2, DI5.6, DI5.7, GS.7; book `08D` §6 step 5, §20 rule 4, §24 rule 4; `08E`
  (the Views page saves every change at once).
- Code: `crates/research/src/illustrator/trigger.rs` (`IllustratorLive` ~27, `illustrator_noted` ~56,
  `illustrator_scan` ~164, `scan_session` ~253); `crates/research/src/illustrator/api.rs` (`IllustratorApi`, `noted`
  ~231); `crates/research/src/api_impl.rs` (`noted` ~572); `crates/research/src/illustrator/actions.rs`
  (`redraw_lines` ~365, unchanged); `apps/desktop/src-tauri/src/commands/dimension_guide.rs` (`guide` ~272 and the 28
  commands); `apps/desktop/src-tauri/src/commands/view_setup.rs` (`view_draft_confirm` ~767, `view_line_move` ~795);
  `crates/infra/src/sqlite/ensure.rs` (`ensure_illustrator_tables` ~102); `apps/desktop/src-tauri/src/lib.rs`
  (`va3a_command_tests`, `BlockingFinish` ~6649).
- Tests to copy from: `crates/testkit/tests/suite/illustrator/ic2_sets.rs` (`sets`, `logged`, `ic2_c7b`),
  `crates/testkit/tests/suite/illustrator/id4_publish.rs` (`kill_and_restart` use), `apps/desktop/src-tauri/src/lib.rs`
  `va3a_command_tests` (the IPC `call` and the draft-confirm test ~7100).

## What planning found (verified in code on this branch, 2026-12-11, HEAD f519d706)
- **Why the drawings wait.** `illustrator_scan` (`trigger.rs` ~164) scans the noted sessions, the sessions with a
  quiet timer, and every session only on the first turn or when the export shape changes. Sessions are noted only by
  `ResearchObserver::emit` (`crates/integrations/src/lib.rs` ~2093: PhotoAdded, PhotoChanged, SessionChanged,
  HistoryChanged, ResearchChanged) and `illustrator_noted` (`api_impl.rs` ~572, `runs.rs` ~288). No guide save emits
  any of these, so `redraw_lines` (GS.7) runs for a changed guide only after a restart or a session change.
- **Every Settings save goes through two files.** `commands/dimension_guide.rs` has 28 commands, all through the
  `guide()` helper: 5 reads (`dimension_guide_get`, `_fields`, `_dimension_usage`, `_set_get`, `_shots`) and 23 saves,
  each returning the whole guide (`DimensionGuide.item_type`) or a set's view (`GuideSetView.guide.item_type`).
  `commands/view_setup.rs` saves lines in `view_draft_confirm` (core `draft_confirm`, returns `Confirmed`) and
  `view_line_move` (research `line_move`, returns `Confirmed`). Research's own setup paths write drafts, never the
  guide (`setup_finish`, `setup_answer`, `setup_fix`).
- **The scan is already the right outcome.** `scan_session` reads the session's effective guide (`for_session`), so a
  set's line reaches exactly the sessions that set applies to; `redraw_lines` skips views whose lines did not change
  (`lines_differ`), so noting a whole item type recomposes nothing it should not.
- **The lookup needs an index.** `items` has no index on `item_type` (`023_query_indexes.sql`: `folder_key`,
  `lower(sku)` only); `cr32_query_plans` reads `crates/research/src` too.

## Unit 1 — Saved lines reach drawings at the next turn

**Unit id:** `CR41·U1` · **Rows:** CR41·C1–C2 · **Changes app files:** yes

### Goal
LN1–LN5: `IllustratorApi::guide_saved`, `ResearchService::illustrator_guide_saved`, `IllustratorLive.guide_saved`, the
turn's lookup and log line, the `items_item_type` index, the `guide_save` helper and the two view-setup calls.

### Files
New: `crates/testkit/tests/suite/illustrator/cr41_lines_reach_drawings.rs` (and `mod cr41_lines_reach_drawings;` in
`crates/testkit/tests/suite/illustrator/mod.rs`). Edited: `crates/research/src/illustrator/{trigger.rs, api.rs}`,
`crates/research/src/api_impl.rs`, `crates/infra/src/sqlite/ensure.rs`,
`apps/desktop/src-tauri/src/commands/{dimension_guide.rs, view_setup.rs}`, `apps/desktop/src-tauri/src/lib.rs` (the
declared `BlockingFinish` additions and the C2 tests in `mod va3a_command_tests`), the guide files below.

### Core mechanisms
None (every row is at a boundary: the wired app's research turn, or a command through the mock IPC).

### Ordered tasks
1. Infra (LN4): `CREATE INDEX IF NOT EXISTS items_item_type ON items(item_type)` in `ensure_illustrator_tables`.
2. Research (LN2, LN3): `IllustratorLive.guide_saved: BTreeSet<String>`; `illustrator_guide_saved(item_type)`; in
   `illustrator_scan`, take it with `noted` under the same lock, add each type's sessions (the LN2 query) to the turn's
   set, log `illustrator.guide_saved …` once per type (§6 v27). `scan_session` unchanged.
3. API (LN1): `IllustratorApi::guide_saved(&self, item_type: &str)`; `api_impl.rs` forwards; `BlockingFinish`
   records it.
4. Desktop (LN1): `guide_save` in `commands/dimension_guide.rs` (as `guide`, then `illustrator.guide_saved` with the
   result's item type before the DTO is made); the 23 saving commands use it, the 5 reads keep `guide`;
   `view_draft_confirm` and `view_line_move` call `guide_saved(&confirmed.guide.item_type)` after the save.
5. Tests (C1–C2); the guide.

### Criteria (2 criteria, 10 rows)
Boundary for C1: the wired `TestApp` with research (the real `IllustratorApi` at `s.api()`, the runner turn
`s.a.app.research_tick`), the fixtures of "How to work this plan". Boundary for C2: the Tauri commands invoked through
the mock IPC over a `TestApp` store (`va3a_command_tests`' `call`), observed at the calls the fake illustrator received
(`BlockingFinish.saved`).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR41·C1(a) | an unpublished drawing gets the saved lines | `settled("120")`; `top(s)`; `s.api().guide_saved("Sideboards")`; captured: `turn(s)` | Front's WebP differs from before; state `to_check`; `approved` true; its `lines_snapshot` = `place::lines_snapshot(&place::view_lines(&s.effective(), s.front))`; no call; the log has `illustrator.redrawn illustration=<id> reason=lines calls=0` and `illustrator.guide_saved item_type="Sideboards" sessions=1` | LN2, LN5, GS.7 (b), 08D §6 step 5; the defect report (CR40's narrative step 6) |
| CR41·C1(b) | the sessions of the saved type only | `settled("120")`; a second item of `Sideboards` (`create_local`, no photo) and an item of `Benches` (no guide); `top(s)`; `guide_saved("Sideboards")`; captured: `turn(s)` | the log has exactly one `illustrator.guide_saved` line, `item_type="Sideboards" sessions=2`; Front recomposed as C1(a) | LN2 (by item type), LN4 |
| CR41·C1(c) | a published session: as at start-up | two worlds built alike: `settled("120")`, then a confirmed and drained publish (`confirm_as_shown`, then `tick` + `complete_all_renders` until `done`, as `id4_publish.rs` `Pub::publish` does; the session's `published_at` is set), then `top(s)`. World A: `guide_saved("Sideboards")`, `turn(s)`. World B: `s.a.kill_and_restart()`, `turn(s)` | in both: Front's (`state`, `approved`, `webp_sha`, `lines_snapshot`) equal between A and B; `research_calls` count, `illustrate` runs count and `session_changes` rows of the session equal between A and B | LN5 (published: exactly the start-up scan), PD1 |
| CR41·C1(d) | a set's line reaches its set's sessions | `settled("190")` ("Wide" applies; Front has the set's Extension line); `set_line_set(s.set, s.front, <Extension>, <its spec with side Top>)`; `guide_saved("Sideboards")`; captured: `turn(s)` | Front's WebP differs; `approved` true; `lines_snapshot` = the set's effective Front lines (`s.effective()`); no call; `illustrator.redrawn illustration=<id> reason=lines calls=0` | LN1 (b), LN5, GS.6, GS.7 |
| CR41·C1(e) | saves between two turns are one scan | `settled("120")`; `top(s)`, `guide_saved`; Width back to `Bottom`, `guide_saved`; `top(s)` again, `guide_saved` (no turn between); captured: `turn(s)` | the turn's log has exactly one `illustrator.redrawn illustration=<Front's id> reason=lines` line and one `illustrator.guide_saved` line; Front's `lines_snapshot` = the last save's lines | LN3 |
| CR41·C1(f) | nothing saved, nothing scanned | `settled("120")`; `top(s)` without `guide_saved`; captured: `turn(s)`; then `guide_saved("Sideboards")`; `turn(s)` | after the first turn Front's WebP is unchanged and the log has no `illustrator.guide_saved` line; after the second it differs (as C1(a)) | LN1 (the call is what reaches the drawing), Invariant LN |
| CR41·C2(a) | every save of the Original | the command world; each of the 14 Original saves with valid arguments, one after the other: `dimension_guide_dimension_add`, `_dimension_update`, `_dimension_field`, `_dimension_remove` (a third dimension added for it), `_dimensions_reorder`, `_view_add`, `_view_update`, `_view_remove` (a view added for it), `_views_reorder`, `_line_add`, `_line_sum_add`, `_line_set`, `_line_remove`, `_reference_remove` | each call is `Ok`; after each, `fake.saved` grew by exactly `["Sideboards"]` (14 entries in all) | LN1 (a) |
| CR41·C2(b) | every save of a set | the command world; each of the 9 set saves: `dimension_guide_set_dimension_field`, `_set_leave_out`, `_set_restore`, `_set_dimension_add`, `_set_view_add`, `_set_view_update`, `_set_line_add`, `_set_line_sum_add`, `_set_line_set` | each `Ok`; after each, `fake.saved` grew by exactly `["Sideboards"]` | LN1 (a) (a set's save: `GuideSetView.guide.item_type`) |
| CR41·C2(c) | the assistant's saves | the command world; a draft on `Front` put with `guide_draft_put` (as the draft-confirm test ~7100 does), `view_draft_confirm`; `view_line_move` on Front's Width with the fake's canned `Confirmed` | both `Ok`; `fake.saved` = `["Sideboards", "Sideboards"]` | LN1 (a) |
| CR41·C2(d) | reads and refused saves note nothing | the command world; the 5 reads (`dimension_guide_get`, `_fields`, `_dimension_usage`, `_set_get`, `_shots`); `dimension_guide_line_set` moving Width onto Height's side and row (refused `line_place_taken`); `dimension_guide_line_remove` of an unknown id | the reads `Ok`, the two saves `Err` with their codes; `fake.saved` empty | LN1 (a) ("once the save returned Ok") |

### Unit test commands
`cargo test -p psm-testkit --test suite -- illustrator::cr41_ illustrator::ic2_sets:: cr32_query_plans::` ·
`cd apps/desktop && npm run build` (once, the crate needs `dist/`), then `cargo test -p psm-desktop --lib
va3a_command_tests` · `cargo test -p psm-research --test engine -- id2_ ic2_` · `cargo check --workspace`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` (per crate when one command exceeds 10 minutes, each run listed in the handoff;
`master_plan_settings.md` §10 v8, v10) · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. Known: three Vision cut-out tests
(`ic4_c4c`, `ic4_c4d`, `id1_c2b`) fail on a Mac whose Apple model file does not load (CR35 Review log); the sandbox may
refuse `/bin/ps` for `cr18_smooth_updates` (CR38 Review log); list them, do not fix them.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Dimension illustrator, the **Runs** / **The set in use changes** bullets: the scan
  also takes the item types saved in Settings since the last turn (`IllustratorApi::guide_saved`, `IllustratorLive.
  guide_saved`) and scans every session of those types, as the start-up scan does (CR41).
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: one line — **A Settings save of a guide tells
  the illustrator** (CR41): every saving command of `commands/dimension_guide.rs` goes through `guide_save`, and a new
  command that writes a guide (or its lines) calls `guide_saved` with the guide's item type; reads never do.
- `docs/guide/04_change_impact.md` §Dimension illustrator: a new row — **A command that saves a Dimensions guide
  (`commands/dimension_guide.rs` `guide_save`, `view_draft_confirm`, `view_line_move`) ↔ the illustrator's scan
  (`illustrator_guide_saved`, the `items_item_type` index)**: what breaks: unpublished drawings keep the old lines
  until a restart; test `cargo test -p psm-testkit --test suite illustrator::cr41_` and `cargo test -p psm-desktop --lib
  va3a_command_tests`.

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite -- illustrator::cr41_ cr32_query_plans::` ·
`cargo test -p psm-desktop --lib va3a_command_tests` (after `npm run build` if `dist/` is missing). The implementer's
full-suite stamp stands. Only B1–B4 block. Also check, by reading: every command of `commands/dimension_guide.rs` that
is not one of the 5 reads uses `guide_save`; `guide_saved` is called only after `Ok`; `scan_session`, `redraw_lines`,
`redraw_values`, `redraw_shape` and the PD1 checks are unchanged in the diff; the new statement is not in `ALLOWED`.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data.
1. Open an unpublished coffee table session whose "front side" drawing is ready; note where Width is.
2. Settings → Dimensions → Coffee Tables → "front side": set Width's Side to Top.
3. Within a few seconds, without restarting, the session's drawing shows Width on top; its approval is as it was;
   Settings → AI spending shows no new illustrator cost.
4. Set Width back to the bottom: the drawing follows within seconds.
5. A published coffee table session: open it after the change. It shows what it would show after a restart today.
6. The app's log has `illustrator.guide_saved item_type="Coffee Tables" sessions=<n>` once per change.

## Review log

### 2026-12-11 — implement r1 (codex)
Saved Dimensions guides now notify the illustrator with their item type after each successful command save. The next research turn coalesces saved types, looks up their sessions through `items_item_type`, and sends them through the unchanged scan. The fake illustrator records command notifications, and ten boundary tests cover unpublished and published drawings, set lines, coalescing, all 25 save commands, and reads or refused saves. The guide now describes the coupling.

**Assumptions.** A typed `guide_save` closure extracts `DimensionGuide.item_type` or `GuideSetView.guide.item_type` before DTO conversion; this keeps the command thin and preserves the existing response. Saved types use the turn's current timestamp when merged with existing noted sessions, as LN2 specifies. The Wide fixture gets an Extension value so moving its line changes the actual WebP.

**Deviations / observations.** No product behavior deviates. The full suite's three Apple Vision tests fail because the system model file cannot load; five `cr18_smooth_updates` process tests fail under sandbox process restrictions (including `/bin/ps: operation not permitted`). These are the plan's documented baseline groups. Clippy initially flagged one complex test return type; a type alias fixed it, and targeted clippy passed. The architecture graph MCP service reported this repo's changed paths as missing, so no graph delta was written to that mismatched workspace.

### 2026-12-11 — review r1 (opus): APPROVED_WITH_NOTES
**Verified correct.**
- Perimeter: `git diff --stat 4d5521d6^ 614f2ab7` = the handoff's 12 declared paths; no extra or missing path. The
  second checkpoint touches the new test file only (type alias for clippy).
- Checks (Review mode, once, on HEAD `803fc160`, clean tree): `cargo test -p psm-testkit --test suite --
  illustrator::cr41_ cr32_query_plans::` 28 passed; `cargo test -p psm-desktop --lib va3a_command_tests` 9 passed;
  `cargo fmt --all -- --check` clean. Implementer's full-suite stamp stands (only the documented Vision and
  `cr18_smooth_updates` sandbox failures; clippy re-run on the only crate the follow-up commit touched).
- LN1: all 28 commands of `commands/dimension_guide.rs` read: the 5 reads (`_get`, `_fields`, `_dimension_usage`,
  `_set_get`, `_shots`) keep `guide`; the 23 saves use `guide_save`, which calls `guide_saved` only after `op` returned
  `Ok` (the `?` returns first), with `DimensionGuide.item_type` (14 Original) or `GuideSetView.guide.item_type` (9 set).
  `guide_save` keeps `guide`'s `research_unavailable` refusal without the illustrator. `view_draft_confirm` and
  `view_line_move` call `guide_saved(&confirmed.guide.item_type)` after the save's `?`.
- LN2/LN3: `guide_saved` is taken with `noted` under the same lock (`mem::take`), each type's sessions joined into the
  turn's `BTreeSet` (a session noted by type, event and timer is scanned once), `noted_at` = `now` for them, one log
  line per type with the Debug-quoted type. Item types match exactly on both sides (`for_session` reads the guide by
  `items.item_type`), so the lookup selects the sessions whose guide was saved.
- LN4/LN5: index `items_item_type` added in `ensure_illustrator_tables`; `cr32_query_plans` passes with no `ALLOWED`
  change. `scan_session`, `redraw_lines`, `redraw_values`, `redraw_shape` (`actions.rs` not in the diff) and the PD1
  checks are unchanged.
- Rows: C1(a) observes the WebP, state, approval, snapshot, both log lines and the call/run counts at the wired turn;
  C1(b) the `sessions=2` count excludes the Benches item; C1(c) compares (state, approved, webp, snapshot) and the
  call/run/`session_changes` counts against a restarted world; C1(d) the set's effective lines; C1(e) one type line and
  one redraw line with the last save's snapshot; C1(f) unchanged without the notice, redrawn with it. C2(a)/(b) assert
  per command that exactly `["Sideboards"]` was appended (a command left on `guide` fails); C2(c) both assistant saves;
  C2(d) reads and two refused saves (`line_place_taken`, `not_found`) leave `saved` empty. Each fails on a wrong
  outcome; none is coupled to internals (the over-engineering test holds).
- Hard constraints: H1 no external write; H4 the notice is in memory and a crash falls back to the start-up full scan;
  H7/H8 the commands only pass the item type, research decides what to scan. Guide files (02, 03, 04) updated.
- Assumptions: none contradicts the book (item type read before the DTO; `noted_at` = now as LN2 says; the Wide
  fixture's Extension value is a test detail).

**Findings.** None blocking.

**Notes** (`backlog_corrections/CR41_lines_reach_drawings.md`): a failed per-type lookup drops the turn's taken
notices (same pattern as the existing first-turn lookup); `IllustratorApi::guide_saved` lacks a doc comment; the
archgraph delta was not written (MCP workspace mismatch).
