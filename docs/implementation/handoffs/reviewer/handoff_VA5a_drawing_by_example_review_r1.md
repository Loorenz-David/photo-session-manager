---
plan: VA5a_drawing_by_example
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---

# VA5a_drawing_by_example — review r1

**Gate:** the plan's Tracker line read `IMPLEMENTED`. Checkpoints `b6608131` (U1), `dc1162e9` (U2) and `7e4d2fff`
(closing) are in `git log`. Passed.

## Verified correct
- **Perimeter.** `git show --stat` of each checkpoint, and `git diff --stat b6608131^ 7e4d2fff` (32 files), equal the
  handoff's declared files per unit and closing. The deviations beyond the plan's lists are disclosed:
  - `config.rs`, `adapters/openai/{adapter,schema}.rs`, `fakes.rs`, `api_impl.rs`: stage and trait wiring.
  - `LineCard.tsx` and its test, `va4a_setup_call.rs`: carried items.

  `domain.rs` needed no edit (`Stage::Example` already existed).
- **Checks, run once.**

  | Command | Result |
  |---|---|
  | `cargo test -p psm-research --test engine -- va5a_ va3a_ va4a_ id2_ cr34_ cr36_` | 202 passed |
  | `cargo test -p psm-desktop --lib` | 147 passed |

  The implementer's `cargo test --workspace` stopped at three `psm-illustrate` Vision tests (ANE model load), so later
  test programs never ran. The reviewer ran these:

  | Command | Result |
  |---|---|
  | `cargo test -p psm-illustrate --test engine -- vision` (master plan v6: re-run once) | 3 passed on this host; the failure was environmental |
  | `cargo test -p psm-research` | 311 + 621 + 1 passed |
  | `cargo test -p psm-testkit --test suite` | 2313 passed |

  Clippy, fmt, typecheck, `npm run build` and `npm test` (287 files / 2068 tests) stand from the stamp.
- **C1(a):** `IllustratorModels::default().example` is `{gpt-6.1-terra, medium}`. The settings validation now covers
  `setup` and `example`.
- **C2(a), C2(b):** `run.rs` `example` is unit `example`, stage `Example`, called after `spots` in `go`. It goes
  through `CallGateway::call` with the configured model and effort.
  - `EXAMPLE_INSTRUCTION` was compared character for character with `transfer.py`'s `instr` (equal).
    `example_schema()` equals `transfer.py`'s `schema`.
  - The input text is `Example lines: <name>: <a words> to <b words>`.
  - `drawings` = [annotated example, cleared new drawing], both on white at 1024 / q 88. `images` is empty.
  - `schema_for` returns `example_schema()` for `Stage::Example`. The OpenAI adapter sends the text as-is for
    `Example`, as for `Spots`.
- **C3(a)–(d):** `example::accept` runs the spots tolerance (`accept_spots`) on both ends. It writes
  `example:<id>:a|b` only when both pass.
  - `Rule::Example` reads those keys. The ends are placed with origin `model`, after human points (MC-DI2).
  - Not found, or off the outline: the line is `SpotNotFound`, and `compose_view` sets the reason
    `Show where "<label>" goes`. `run.rs` fills a missing dimension label from the field's label, so the reason says
    "Leg gap".
  - Labels come from `values_snapshot` and `cm_label`. Nothing numeric is read from the answer (HD1).
  - The tests discriminate. C3(c) changes only the answer's `b.x`, which rules out the line's own example ends
    (identical to the answer's). C3(b) changes only `found`.
- **C4(a)–(c):** `lines_for` skips views without a ready example and lines with human points. An empty list returns
  without a call. Offline: the gate puts `not_run` and an empty answer, and the drawing is delivered with Width and
  Height (the test checks `webp_sha`). The spots question is built from `needed_spots` only; C4(c) checks it names
  "top edge" and not "Leg gap".
- **C5(a), C5(b):**
  - `redraw_lines` reuses `latest_example`, drops the accepted ends of an example line whose stored snapshot spec
    differs, and queues one `place` run. That run makes one new call (unit identity includes the spec).
  - The value path (`recompose`) reuses the latest answer with no call.
  - Both are observed at the run/call boundary.
- **C6(a):** one `illustrator.example lines=<n> found=<k> illustration=<id>` per call. `found` counts accepted lines.
  The id is the session's illustration for the view (`UNIQUE(session_id, view_id)`).
- **C7(a):**
  - `try_candidates` joins `illustration_drawings` (no drawing → excluded), filters by view and item type, orders by
    `changed_at DESC`, keeps existing files and takes 12.
  - The test builds 14 + 1 without a drawing + 1 Side and asserts the exact 12 SKUs in order.
- **C8(a)–(d), C9(a):**
  - `try_on` checks `assistant_status` first. It opens one `setup` run (session 0) lazily, only when example lines
    exist, and makes one call per drawing with unit `example:<illustration id>`.
  - It places lines with no human points, composes in memory, and writes the WebP to the content-addressed render
    cache only.
  - The C8(a) test compares `illustrations`, `illustration_drawings` and the drawing files before and after.
  - The C8(d) test shows the example costs equal today's total, and session 0 is absent from the costliest sessions.
  - The `view_setup.tried` log line is written.
- **C9(b):** both commands answer `research_unavailable` without an illustrator (desktop test). `viewTryCandidates`
  is READ and `viewTryOn` is ACTION in the read guard. Bindings were exported.
- **Review-mode reads:** `git log` shows no commit touching `fixtures/responses/example/` after `29acecf1`. No number
  comes from an answer. Try on writes no `illustrations` / `illustration_drawings` row and no piece file. The spots
  question is unchanged for `spots` lines.
- **Carried from VA4b:**
  - `LineCard` shows `draft.reason` on an unplaced line (test `va5a_carried_failed_turn_shows_its_reason`).
  - `setup_finish` frees a `thinking` draft with the error's reason (test
    `va5a_carried_finish_error_frees_thinking_with_reason`).
  - `published_drawn` is the one published-line loop for `example_render` and `setup_render`.
- **Hard constraints H1–H8:** hold.
  - The annotation and composition are the illustrator's existing drawing path (H3 as amended for 08D).
  - No core module or table changed (H7). Commands only map DTOs and errors (H8).
  - Tests use fakes replaying recorded answers, with no live service and no secret.
- **Assumptions (flow §6):** none contradicts 08E VA-D13, VA-D15 or MC-VA3. All four are reported in the narrative's
  "Choices made for you".
  - Several examples stacked in one picture.
  - Try on IDs limited to the 12 candidates.
  - AV checked even for rule-only previews.
  - A failed answer leaves only that line unplaced.

## Findings
None blocking (B1–B4).

## Notes written to backlog
All six are in `docs/implementation/backlog_settings/VA5a_drawing_by_example.md`, with a pointer line in
`docs/implementation/backlog.md`.
1. `LineCard` can show a raw AV code (`no_key`, `day_limit`) as its sentence if the status changed after the page
   read it.
2. A not-found example line is asked again (paid) for each unpublished piece at every edit of its view's lines (same
   as the legacy spots lines, GS.7).
3. `TryLine.name` falls back to the attribute key instead of the field's label (VA5b).
4. The C2(b) test does not tell the two drawings apart (plan lesson).
5. "Guide order" of several stacked examples is file order.
6. Process: the closing `cargo test --workspace` should use `--no-fail-fast`. The reviewer ran the skipped programs
   green.

## Files written by this session (write perimeter)
- `docs/implementation/handoffs/reviewer/handoff_VA5a_drawing_by_example_review_r1.md` (this file)
- `docs/implementation/plans/VA5a_drawing_by_example.md`: Tracker line → APPROVED, Review log entry appended
- `docs/implementation/narratives/VA5a_drawing_by_example.md`: replaced the planning draft
- `docs/implementation/backlog_settings/VA5a_drawing_by_example.md` (new)
- `docs/implementation/backlog.md`: one pointer line appended

No production or test code was touched. Nothing was committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
