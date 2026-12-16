---
plan: UCf_measuring_opens_and_drawings
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-16
actor: opus (pipeline-reviewer)
---
# Review — UCf_measuring_opens_and_drawings, round 1

**Gate.** The tracker read `IMPLEMENTED` and both checkpoints exist (`3d1ac13d` U1, `5d1f35d1` U2). Passed.

**Perimeter.** `git show --stat` of the two checkpoints matches the handoff's declared files exactly: 10 paths in U1
and 27 in U2. `PhoneDimensions.tsx` is not in the plan's file list, but the handoff declares it, and it is the one
line that passes `drawings_rev` to `PhoneDrawing`. There are no extra or missing paths.

**Checks.** These are the plan's Review mode commands, each run once:
- `cargo test -p psm-core mechanisms::measuring`: 8 of 8 passed.
- `cargo test -p psm-testkit --test suite -- tape::`: 157 of 157 passed.
- `npx vitest run src/features/measuring src/phone`: 65 files, 578 tests passed.
- `npm run typecheck`: ok.

The implementer's closing stamp stands. Clippy, fmt, the build and `npm test` were green. The full suite had 3
timing flakes outside this milestone, recorded as note N6.

## Verified correct
- **PF (C1).** `property_filled` follows §5 PF exactly. A value counts only when it is live and valid. `null`, a
  blank string and `[]` count as empty. `0`, `false` and an object count as values. Provenance is ignored. A row
  whose JSON does not parse counts as empty.
- **NP (C2).** `properties::needs_properties` reads `session_actions::fields`, which gives the set fields and not the
  count keys, as Review mode asked. A blank item type gives true. No set fields gives false. Otherwise the first
  set field whose form value is not filled gives true. `attach` reads it only when it arms a run, so a join keeps the
  page.
- **ID (C3, C4).** `measuring_drawings` calls `list` once. For each view it takes the card that has an
  `illustration_id` and a state other than `removed` or `failed`. If `points_get` returns an error, or there is no
  such card, it falls through to the example branch, which is byte-for-byte the code at `bbd5adc9`, as Review mode
  asked. The sha is the render file's stem. A parts line is listed once, using part 1's `a` and the last part's
  `b`, and only when every part is placed. Views stay in guide order. The phone's `view_drawing` serves the view's
  current file from `measuring_drawings` only when the sha matches, so one code path covers both sources, and any
  other sha gets a 404.
- **DR (C5).** The Observer queues `IllustrationsChanged`, `GuideExampleChanged` and `GuideSaved`.
  - `drawings_changed` bumps only the open run. For `IllustrationsChanged` it bumps only when the session matches.
  - With no run open, `drawings_changed` makes no snapshot, because `with_ctx` emits only when `rev` moves.
  - `illustrator_guide_saved` emits `GuideSaved` on the research service's events, and the Tauri event match has an
    arm that sends nothing.
  - `MeasuringRunDto` is built by serde from `RunView` (`dto()`), so `drawings_rev` reaches the window and the
    phone's run messages.
- **Run ids (C6).** `new(seed)` starts the first run id and `rev` at `max(1, seed) × 1000`, and the run id goes up by
  1 per run. The runtime seeds it with `clock.now_ms()`.
- **Screens (C7, C8).** The window key and the phone key both carry `drawings_rev`, and both reads use
  `keepPreviousData`.
- **Tests.** Every row except C2(e) has a test that watches the row's outcome at the row's boundary and would fail on
  a wrong outcome. I checked this by reading each test against the code it runs. Points worth noting:
  - C2(a) uses an `ai`/`low` suggestion together with a count field. A rule that ignores AI values, or one that counts
    count fields, would fail it.
  - C3(a) asserts the exact placed fractions on a drawing with an outline, so the line positions are real values,
    not `None == None`.
  - C3(c) asserts the example's own path and sha.
  - C4(a) asserts that the sha is not the example's.
  - C5(c) asserts the order 1 then 2.
  - C6(b) uses seeds 5 and 6, giving ids 5000 and 6000.
  - C7(b) and C8(b) hold the second read and check that the first image stays.
- **Re-derivations.** The declared re-derivations (`mt1_c5a/b/f`, `mt1_c19d`, `mt1_c18a`, the fixtures) appear in
  the handoff with their old and new outcomes. One was not declared: `mt1_c6f`, a literal run id of the same kind as
  `mt1_c5f`. Its point is unchanged, so I accepted it (plan lesson N5).
- **Assumptions 1–5.** None contradicts the book. They are reported to the owner in plain words.
- **H1–H8.** All hold. Nothing is written to an external platform and no RAW file is touched. The new event carries
  only a generic `item_type`. The Tauri arm is thin, and the logic lives in the core service and the integrations
  runtime.

## Findings

### UCf-R1-B1 — B2 · route: production (one test file)
- **What is wrong.** `ucf_c2e_filling_while_open_waits_for_continue` fills `material` with `put`, which calls the
  attributes service directly. The row says the value goes through `field_set` while the run is on Properties, but
  the test never uses the runtime's `field_set` and never pumps the runtime's queue. Its next check,
  `t.runtime.snapshot()`, only returns the snapshot the runtime already holds. So "the run stays on Properties"
  cannot fail. The check would still pass if a field write re-ran the arming decision and moved the run to
  Dimensions, which is exactly what the row rules out.
- **Authority.** Plan row UCf·C2(e) ("`material` set to `"oak"` through `field_set` while the run is on Properties"),
  `10I` §11 "only arming reads it", master plan §5 NP.
- **Correction.** Set the value with `t.runtime.field_set(run.run_id, "material", Some(json!("oak")))`, which writes
  and then runs `session_changed` inside the runtime. Then assert that the run is still on `Properties` (in
  `t.runtime.snapshot()` and in any `MeasuringChanged` snapshot that call emitted). Keep the final step: Continue →
  `Dimensions`. The production code is right as it is (`session_changed` never changes the page), so only the test
  changes.
- **Files the fix may touch.** `crates/testkit/tests/suite/tape/ucf_opens.rs`.

No other blocking findings. No production code is wrong.

## Notes written to backlog
`docs/implementation/backlog_uc_review/UCf_measuring_opens_and_drawings.md` (new; the lane's folder, master plan
§3), and one line in `docs/implementation/backlog.md`:
- **N1.** `keepPreviousData` also applies to a change of `run_id`. If the frame stays mounted, a new run can briefly
  show the previous run's drawing.
- **N2.** The phone image route redoes the whole drawings read (`list` plus a `points_get` render per view) for every
  image. Also, an error from `list` fails the whole read, with no fallback to the examples.
- **N3.** Assumption 1: when the item cannot be read, the run now opens on Properties. The old code opened on
  Dimensions.
- **N4.** A guide or example change for any item type bumps the open run. This is as DR says, and costs one extra
  read.
- **N5.** Plan lesson: a plan that changes the run-id seed should search the suite for literal run ids.
- **N6.** Three full-suite flakes appeared outside the milestone: `mg7_c6a`, `p29 c8b` and `p50 c6b`.

## Lessons for the plans
- **Name the runtime's write in rows about a running run.** A row about what happens "while a run is open" should name
  the runtime call (`MeasuringRuntime::field_set`), not only "`field_set`". The attributes service has a `set_value`
  that skips the runtime, and the test used that one.
- **Search for literal ids when reseeding.** See N5.

## Mutation-probe declaration
None. flow.md §4 forbids probes. No production or test file was edited, and no database or state was changed. The
only writes are the review artifacts:
- this handoff;
- the plan's Tracker line and Review log entry;
- `docs/implementation/backlog_uc_review/UCf_measuring_opens_and_drawings.md` (new);
- one line appended to `docs/implementation/backlog.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
