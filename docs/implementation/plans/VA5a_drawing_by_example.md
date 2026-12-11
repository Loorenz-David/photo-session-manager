---
phase: VA5a_drawing_by_example
title: Drawing new pieces by example, and Try on's backend — a piece's `example` lines are placed by one example call per drawing (the view's example drawing with its lines named, each end's words, the new drawing → the ends on the new drawing), accepted only on the piece's outline, human points first; not found asks for points as today; Try on places a view's lines on recent pieces' drawings without writing anything
difficulty: high
projection: no
depends_on: [VA4b_assistant_on_views]
blocked_on: none (fixtures captured 2026-12-10, 29acecf1; the table pair's Leg gap is at 0.30, see `crates/illustrate/fixtures/README.md`)
---
# VA5a — Drawing by example (book `08E` VA-D13, VA-D15, MC-VA3; §5 step 5, backend)

**Tracker:** APPROVED (2026-12-10, opus, review r1: APPROVED_WITH_NOTES. Perimeter = the declared paths of `b6608131`, `dc1162e9`, `7e4d2fff`. Review-mode checks green: research engine `va5a_ va3a_ va4a_ id2_ cr34_ cr36_` 202 passed, `psm-desktop --lib` 147 passed. The closing suite had stopped at the Vision tests, so the reviewer also ran research (933), testkit suite (2313) and the three Vision tests (pass on this host): all green. All 20 rows have a test at their boundary that fails on a wrong outcome. Instruction and schema are `transfer.py`'s verbatim. Fixtures are unchanged since 29acecf1. No number is read from an answer. Try on writes no piece row or file. The spots question is unchanged. H1–H8 hold. No assumption contradicts 08E. 6 notes in `backlog_settings/VA5a_drawing_by_example.md`. Not yet tried in the real app: the try-out is paid.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there; `blocked_on` is checked by the orchestrator before launch.)

## Goal
`master_plan_settings.md` §5 **XC** (XC.1–XC.6) in a piece's `illustrate` run (U1) and **TO** (TO.1–TO.2) with its
commands (U2).
**Not here:** the Try on screen (VA5b); a change to `spots` lines (they keep working until their view's line is edited,
VA-D13); numbers from the model (never, HD1).

## How to work this plan (flow.md §10, master_plan_settings.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Gate:** before anything, check `crates/illustrate/fixtures/responses/example/` holds, for each pair
  `table_main__table_extended`, `chest_front__sideboard_front`, `chest_front__cabinet_front`, the `.input.png`, `.json`
  and `.png` files of master plan §9. Missing → stop, `STATE: BLOCKED` (do not make them: they are paid, recorded once
  by the orchestrator, never hand-edited).
- **Row ids** are `VA5a·C<n>(<row>)`. Tests are named after their row (`va5a_c1a_<slug>`).
- **Open details:** book `08E` VA-D13, VA-D15, MC-VA3; `08D` §6 (a piece's run), §16–§17 (Place points),
  `master_plan_illustrator.md` §5 DI2, DI4 (the spots call and its tolerance), DI5, GS.7, MC-DI2 (precedence);
  `master_plan_settings.md` §4.5–§4.7, §5 XC, TO, SR, AV, LX.5; the evidence `docs/intention/evidence/
  view_assistant_transfer_test.md` and `tools/spikes/view_assistant/transfer.py` (the instruction and the schema, used
  verbatim); then the smallest option. Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Declared additions: `IllustratorModels` literals gain `example`; exhaustive `Stage`
  matches gain `Example`; VA3a's `va3a_c5a` row (an example line waits for points) is **re-derived**: its guide's
  example has no ready example drawing for the view, so the line stays `needs_points` with no example call (XC.1); the
  `id2_c29c` list gains the §4.6 VA5a commands.
- **Fakes replay the recorded answers**: the fake model returns a fixture's `answer` as `reply.output` (and its
  `usage`); the new drawing is the pair's target fixture drawing (`fixtures/drawings/<target>.png`), the view's example
  is the pair's example drawing (`fixtures/drawings/<example>.png`), with its lines from the view JSON of §9.
- **Test homes:** `crates/research/tests/engine/{va5a_example_call.rs, va5a_try_on.rs}` (with `mod` lines); command rows
  in `apps/desktop/src-tauri/src/lib.rs`'s tests.
- **Reviewer notes** go to `docs/implementation/backlog_settings/VA5a_drawing_by_example.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The example call in a piece's run: which lines, the request, acceptance, precedence, no call when not needed, redraws, the M-VA2 log (XC) | 6 | 13 | yes (research) |
| U2 | Try on: candidates, placing without writing, refusals, cost; commands, bindings (TO) | 3 | 7 | yes (research, desktop commands, bindings, window services, guide) |
| **Total** | | **9** | **20** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §7A, §10); `master_plan_settings.md` §3, §4.5–§4.8, §5 XC, TO, SR, AV, LX, §9.
- Book `08E` VA-D13, VA-D15, MC-VA3; `08D` §6; the evidence and `transfer.py` above.
- Code: `crates/research/src/illustrator/{run.rs (spots ~486 — the step the example call follows), place.rs (line_spec,
  place_lines, placements_from_geometry), actions.rs (redraw_lines ~264, redraw_values), setup.rs (VA3a/VA4a), config.rs,
  images.rs}`; `crates/illustrate/src/{lines.rs (Rule::Example, place), spots.rs (SpotMap, SPOT_TOLERANCE_SHARE)}`.
- Tests to copy from: `crates/research/tests/engine/{id2_runs.rs, cr34_parts.rs (all_calls, logged), va3a_setup_reads.rs,
  va4a_setup_call.rs}`.

## What planning found (verified in code, 2026-12-09)
- **The spots call is one unit `spots` of stage `Spots`** in the run's placing step (`run.rs` ~486–540), skipped with
  "no spots to find" when no line asks; the example call is a sibling unit `example` of stage `Example` right after it.
- **`Rule::Example` already reads its ends from the `SpotMap`** (VA3a: keys `example:<line id>:a|b`): accepted answers
  are written there, so geometry, precedence and redraws follow the spots path (DI4, MC-DI2, GS.7).
- **The live test's instruction and schema are the call's** (`transfer.py`: `instr`, `schema`, user text
  `Example lines: …`, two images at 1024, JPEG q 88); 24/24 lines found at medium effort.

## Unit 1 — The example call for pieces

**Unit id:** `VA5a·U1` · **Rows:** VA5a·C1–C6 · **Changes app files:** yes

### Goal
XC.1–XC.6.

### Files
New: `crates/research/src/illustrator/example.rs`, `crates/research/tests/engine/va5a_example_call.rs`. Edited:
`crates/research/src/{domain.rs (Stage::Example), illustrator/{run.rs, place.rs, actions.rs, config.rs, mod.rs}}`.

### Core mechanisms
- `example::accept` (XC.3: found, both ends within `SPOT_TOLERANCE_SHARE × max(w, h)` of a silhouette pixel) — C3.

### Ordered tasks
1. `Stage::Example`; `IllustratorModels.example` (default `gpt-6.1-terra`, `medium`).
2. `example.rs`: `EXAMPLE_INSTRUCTION` (= `transfer.py`'s `instr`), `example_schema()` (= its `schema`), the request
   (XC.2), `accept` (XC.3), the log (XC.6).
3. `run.rs`: the `example` unit after `spots` when XC.1 selects lines; answers into the `SpotMap`; `place.rs`: an
   unplaced example line's reason `Show where "<name>" goes` (LX.5).
4. `actions.rs` `redraw_lines`: XC.4.
5. Tests (C1–C6).

### Criteria (6 criteria, 13 rows)
Boundary: the research harness; Tables › Front with Width (extent bottom), Height (extent right), Leg gap (example, ends
with words), and Depth (legacy spots); the view's example ready from `drawings/table_main.png`; a piece styled to
`drawings/table_extended.png`; the fake model answers `responses/example/table_main__table_extended.json`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA5a·C1(a) | the setting | a settings file without `models.example` | `{gpt-6.1-terra, medium}` | XC.2, MC-VA3 |
| VA5a·C2(a) | one call after the spots call | the styled piece's run | `research_calls` stages, in order, `style`, `check`, `spots`, `example`; one `example` call, unit `example`, effort `medium` | XC.2, MC-VA3 ("One call per drawing") |
| VA5a·C2(b) | the request | the same | `instructions` = `EXAMPLE_INSTRUCTION`; the user text `Example lines: Leg gap: <a words> to <b words>`; two `drawings` (the example with Leg gap drawn and named, then the new drawing on white), each long edge 1024; `images` empty; the response format `example_schema()` strict | XC.2, IMG.4 |
| VA5a·C3(a) | accepted ends | the fixture answers Leg gap `found: true` | Leg gap drawn at the fixture's `a`, `b` × the drawing's size; its geometry's origin `model` | XC.3, VA-D13 |
| VA5a·C3(b) | not found | the answer's Leg gap with `found: false` (the fixture answer read, that one field changed in the test) | `needs_points`, reason `Show where "Leg gap" goes`; Width and Height drawn | XC.3 |
| VA5a·C3(c) | off the outline | Leg gap's `b` moved 0.2 to the right of the silhouette | `needs_points` | XC.3, DI4 |
| VA5a·C3(d) | the numbers are the piece's | Leg gap drawn | its label is the piece's stored Leg gap value in cm (`cm_label`), not anything from the answer | VA-D13, HD1 |
| VA5a·C4(a) | no call when not needed | (i) a view with no example line; (ii) the view's example not ready; (iii) human points on every example line | (i) no `example` call; (ii) no call, Leg gap `needs_points`; (iii) no call, Leg gap at the human points (origin `human`) | XC.1, MC-DI2 |
| VA5a·C4(b) | a call that cannot run | offline | no answer; Leg gap `needs_points`; the drawing still delivered with Width and Height | XC.3 |
| VA5a·C4(c) | legacy spots lines untouched | the same piece | Depth placed by the spots call as before (the spots question names its spots, not Leg gap) | XC.5, VA-D13 |
| VA5a·C5(a) | an edited example line redraws once | a delivered piece; in Settings, Leg gap's ends move (`line_move`) | one `place` run queued for the piece; after it, one new `example` call | XC.4, GS.7 |
| VA5a·C5(b) | a value change never calls | the piece's Leg gap value changes | redrawn with the new number; no new call | XC.4, DI5.7 |
| VA5a·C6(a) | the M-VA2 log | C3(a); then C3(b) | `illustrator.example lines=1 found=1 illustration=<id>`; then `… lines=1 found=0 …` | XC.6, M-VA2 |

### Unit test commands
`cargo test -p psm-research --test engine -- va5a_ va3a_ id2_ cr36_` · `cargo test -p psm-illustrate --test engine`

## Unit 2 — Try on, the commands

**Unit id:** `VA5a·U2` · **Rows:** VA5a·C7–C9 · **Changes app files:** yes

### Goal
TO.1–TO.2: `try_candidates`, `try_on` (a `setup` run, one example call per drawing that has example lines, nothing
written to the pieces); the commands; the log `view_setup.tried`.

### Files
New: `crates/research/tests/engine/va5a_try_on.rs`. Edited: `crates/research/src/illustrator/{setup.rs, api.rs}`,
`apps/desktop/src-tauri/src/{commands/view_setup.rs, lib.rs}`, `apps/desktop/src/services/{viewSetup.ts, bindings.ts}`,
`apps/desktop/src/lib/query/{readGuard.ts, keys.ts, reads.ts}`; `docs/guide/{02_architecture.md,
03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`.

### Core mechanisms
None beyond U1's.

### Ordered tasks
1. `try_candidates` (TO.1), `try_on` (TO.2; AV first; renders in the render cache).
2. Commands, bindings, services (`viewTryCandidates` READ, `viewTryOn` ACTION), keys and reads.
3. Guide; tests (C7–C9).

### Criteria (3 criteria, 7 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| VA5a·C7(a) | candidates | 14 pieces with a Front drawing, one more Front illustration without a drawing, pieces of Side | 12 entries, newest `changed_at` first, each `{illustration_id, session_id, sku, name, drawing path}`; none without a drawing; no Side piece | TO.1, VA-D15 |
| VA5a·C8(a) | placed, nothing written | `try_on(Front, None, [a, b])` (answers recorded for both pairs) | two results with a render path and Leg gap `found` per answer; one `setup` run (session 0) with two `example` calls; `illustrations`, `illustration_drawings` and the pieces' files unchanged (compared before / after) | TO.2, VA-D15 ("Nothing is written") |
| VA5a·C8(b) | rule lines only | Front without example lines | results with Width and Height placed; no `research_runs` row, no call | TO.2 |
| VA5a·C8(c) | off | no key | refused with `no_key` before any run or call | TO.2, AV, VA-D17 |
| VA5a·C8(d) | the cost counts | C8(a) | the two calls in today's total; no costliest-session entry | SR.2 |
| VA5a·C9(a) | the log | C8(a) | `view_setup.tried view=<Front> drawings=2 calls=2` | §4.7 |
| VA5a·C9(b) | commands | the app without an illustrator; `cr30_read_guard.test.ts` | `view_try_candidates`, `view_try_on` answer `research_unavailable`; the read guard green | HD5, §3 Read guard |

### Unit test commands
`cargo test -p psm-research --test engine -- va5a_` · `cargo test -p psm-desktop --lib` ·
`cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` ·
`cd apps/desktop && npx vitest run src/lib/query` · `npm run typecheck`

## Carried from VA4b review (master plan v8)
1. **A failed turn says so:** an `unplaced` line whose last turn failed shows `draft.reason` in the card (not "I can't
   tell what this line measures"); test.
2. **`thinking` freed on error:** in `commands/view_setup.rs`, when a turn's `finish` returns `Err`, the draft is set
   `unplaced` with the reason (no wait for the next start); test.
3. Also from VA4a (v7): `setup_render` and `example_render` share one published-line loop.

## Closing gate (once, after the last unit; master_plan_settings.md §8)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/02_architecture.md` §Dimension illustrator: a piece's run — the `example` unit after `spots`
  (`illustrator/example.rs`); Try on (`setup.rs` `try_on`).
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: `example` lines are placed by the example call
  (human > model > rule); its points are accepted only on the outline; Try on never writes a piece's drawing.
- `docs/guide/04_change_impact.md` §Research: **the example call ↔ the fixtures** — `EXAMPLE_INSTRUCTION` and
  `example_schema()` are the live test's; a change needs a new recording (master plan §9), never edited fixtures.
- `docs/guide/05_working.md` §Where the logs are: `illustrator.example …` (M-VA2), `view_setup.tried …`.

## Review mode
The reviewer runs, once: `cargo test -p psm-research --test engine -- va5a_ va3a_ va4a_ id2_ cr34_ cr36_` ·
`cargo test -p psm-desktop --lib`. The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading:
the fixtures are byte-identical to the orchestrator's capture (`git log` shows no later edit); no number is read from an
answer (HD1); `try_on` writes no `illustrations` / `illustration_drawings` row and no piece file; the spots call's
question is unchanged for `spots` lines.

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data. **Paid:** about ½¢ per drawing.
1. In Settings, on a view, draw and confirm a line that no outer-edge or gap rule matches (for example between the
   inner edges of two drawer fronts). (The log has `view_setup.confirmed … rule=example …`.)
2. Shoot or reopen a session of that type and let its drawing be made: the line is drawn on the new piece without asking
   you for points. If it was not found, the card says "Show where … goes" and Place points still works.
3. Settings → AI spending: the call is counted (about ½¢).

## Review log

### Implement r1 — 2026-12-10, codex
- Built the `example` stage after spots, the recorded two-drawing request and outline-checked ends, redraw reuse, Try on candidates and render-cache previews, costed setup calls, desktop commands, bindings, read classification and guide. Checkpoints: U1 `b6608131`, U2 `dc1162e9`.
- Carried VA4b fixes: a failed turn's reason appears in its card; `setup_finish` frees a thinking draft on an error before a result; the setup and example render paths use one published-line builder. Behaviour tests cover the first two.
- **Assumptions:** Multiple ready view examples are annotated in guide order into one reference image for a drawing. Try on accepts only IDs from the latest 12 candidates for that view. It checks assistant availability before rule-only previews, as TO.2's AV-first order says. Preview files are content-addressed in the render cache. A failed example answer leaves that line unplaced and the other lines composed.
- **Deviations:** `api_impl.rs`, `fakes.rs`, the OpenAI schema/adapter and `config.rs` were needed beyond U1's declared file list for trait wiring, recorded request validation and stage snapshots. `LineCard.tsx`, its test and `va4a_setup_call.rs` were needed for the plan's carried review items. The `run.rs` result boundary has a local Clippy argument-count allowance because the distinct placement sources remain explicit. Unit 1's `psm-illustrate` command and the one full workspace suite hit the previously documented macOS Vision/ANE model-load error in the same three tests; all other observed checks passed. Unit 2's desktop library test initially found generated bindings missing; after export, the failing `id2_c29c` test passed.

### 2026-12-10 — review r1 (opus): APPROVED_WITH_NOTES
Handoff: `docs/implementation/handoffs/reviewer/handoff_VA5a_drawing_by_example_review_r1.md`.

**Verified correct.**
- **Perimeter:** the paths of `b6608131` (U1), `dc1162e9` (U2) and `7e4d2fff` (closing) are exactly the handoff's
  declared files. The deviations (`config.rs`, OpenAI adapter and schema, `fakes.rs`, `api_impl.rs`, `LineCard.tsx` and
  its test, `va4a_setup_call.rs`) are disclosed. `domain.rs` is unchanged because `Stage::Example` already existed.
- **Checks (Review mode, run once):** `cargo test -p psm-research --test engine -- va5a_ va3a_ va4a_ id2_ cr34_ cr36_`
  202 passed. `cargo test -p psm-desktop --lib` 147 passed. The implementer's `cargo test --workspace` stopped at the
  three `psm-illustrate` Vision tests, so the reviewer ran those (3 passed on this host, master plan v6), plus
  `cargo test -p psm-research` (311 + 621 + 1) and `cargo test -p psm-testkit --test suite` (2313): all green.
  Clippy, fmt, typecheck and `npm test` stand from the implementer's stamp.
- **XC (C1–C6):**
  - The `example` unit runs after `spots` in the same step, only for the photo's views' `example` lines without human
    points and with a ready example (`lines_for`).
  - The request is `EXAMPLE_INSTRUCTION` (compared character for character with `transfer.py`), the text
    `Example lines: <name>: <a> to <b>`, the annotated example then the cleared new drawing (on white, 1024, q 88),
    and the strict `example_schema()`.
  - `accept` uses the spots tolerance on both ends and writes `example:<id>:a|b` into the `SpotMap`, so
    `Rule::Example` places it with origin `model` and human points win first.
  - Redraws reuse the latest answer, drop the ends of a line whose spec changed and queue one `place` run. A value
    change makes no call.
  - The log line is written once per call.
  - The tests discriminate: C3(c) moves only the answer's `b`, which rules out the line's own example ends, and C3(b)
    flips only `found`.
- **TO (C7–C9):**
  - `try_candidates` joins drawings and checks that each file exists: newest 12, view and type only.
  - `try_on` checks AV first and opens one `setup` run only when example lines exist, one call per drawing.
    `compose_view` stays in memory and the WebP goes to the content-addressed render cache. The C8(a) test compares
    `illustrations`, `illustration_drawings` and the piece files before and after.
  - The commands are thin. Both answer `research_unavailable` without an illustrator. Read guard: candidates READ,
    try-on ACTION.
- **Review-mode reads:** the fixtures have had no commit since 29acecf1. No number is read from an answer: labels come
  from `values_snapshot` (C3(d) shows 109 cm). The spots question names its spots, not the example lines (C4(c)).
- **Carried from VA4b:** a failed turn's reason shows in the card, a `thinking` draft is freed on `setup_finish`'s
  `Err`, and one published-line builder. All are tested.
- **H1–H8** hold: no core-module change, commands thin, no live service in tests, no secret.
- **Assumptions:** none contradicts 08E (VA-D13, VA-D15, MC-VA3). All are reported in the narrative.

**Notes:** 6, in `docs/implementation/backlog_settings/VA5a_drawing_by_example.md`.
