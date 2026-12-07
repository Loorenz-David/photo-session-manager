---
plan: ID2_guide_runs_strip
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-07
actor: opus (pipeline-reviewer)
---

# ID2 guide, runs and a simple strip — review r1

**Verdict: CHANGES_REQUESTED.** One blocking finding (R1-1, B1, route production): a run that delivers nothing is
re-queued by the trigger on every runner turn. With a key, each run records a call and charges the fallback cost.
Everything else holds. Five notes went to the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. R1-1 is a production fix inside the intention (08D §6.1, §7.1); no owner answer is needed.

## Gate
- Tracker read `IMPLEMENTED`.
- The checkpoints `f2378ef8`, `815f2e93`, `1318c134`, `3d5dc818`, `fd12899c`, `484ed092` and the close `3f28582a` are
  in `git log`.
- The orchestrator's `cd595064` (the C12(d) amendment) is also there.
- Tree clean at `b004e584`.

## Verified correct
- **Perimeter.**
  - `git diff --stat f2378ef8^ 3f28582a` lists 108 paths, equal to the handoff's Files changed.
  - `cd595064` touched only `crates/research/src/adapters/mod.rs`, the C12(d) test in `id2_calls.rs`, the plan and the
    implementer handoff, as its Review log entry says.
- **Checks (Review mode, run once on `b004e584`):**

  | Check | Result |
  |---|---|
  | `cargo test -p psm-research` | lib 276, engine 405, doc 1: all pass |
  | `cargo test -p psm-testkit --test suite -- illustrator:: p01_storage_identity:: a17_delete_session::` | 52 pass |
  | `npx vitest run src/features/workspace` | 18 files, 114 tests pass |
  | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
  | `cargo fmt --all -- --check` | clean |

  The implementer's full-suite stamp stands, together with the orchestrator's host re-run after C12(d) (testkit
  1696/1696). Nothing contradicts it.
- **Review-mode reading checks:**
  - **The gateway is the only door.** The illustrator uses `providers.image` / `providers.model` only for `id()` in
    `run.rs::gate`. `ImageEditProvider::edit` and `ModelProvider::call` are invoked only in `gateway.rs`. The call record
    is written before the send, with an outbound row for the photo and none for drawings (IMG.4, IMG.5).
  - **The illustrator never writes `attribute_values`.** `place::values_now` reads them. Cleared and invalid rows count
    as "no value" (DI1.3).
  - **Human points (DI2.7, HD3).**
    - Written only by `illustration_points_set` and removed only by `illustration_points_reset`.
    - `run.rs::result` keeps them when the photo is the same and drops them only for a new photo; `mark_out_of_date`
      drops them on a source change (DI5.6).
    - No value redraw, redraw or correction run touches them.
  - **Approval.** Only `illustration_approve` sets `approved`, and only in `to_check` / `needs_check` with a drawing.
    Draw and correct runs clear it. Value redraws and `place` runs keep it (DI3.7, 08D §6.5). See note 1 for the
    use-other-attempt edge.
  - **No image bytes in `research_calls`.** `OpenAiImages` replaces `data[0].b64_json` with `{"image_sha256"}` before
    `reply_record`. The request record names shas only. The gateway stores `exchange.response`, never `png`.
- **Contracts read against code:**
  - **DI3.7 precedence** (`place::view_outcome`): failed → needs_check → needs_points → to_check. A code drawing's
    reason is kept, and "unknown unit" is appended.
  - **DI5.5 gate order:** key → day limit → price → gateway `next_call`.
  - **DI3.4 retry note:** the note is the findings joined by "; ", with a correction note prepended. A failed second
    style call keeps attempt 1 with its findings.
  - **DI3.3 backstop:** IoU below 0.5 makes no check call and no retry.
  - **DI3.5 / DI3.6 reasons.**
  - **DI4:** the spot names come from every view of the photo, minus lines with human points, sorted and deduplicated.
  - **DI5.1:** the one-open-run-per-(item, photo) check and the insert share one transaction.
- **Deletion and retention (KG.3).**
  - `delete_illustration_rows` gathers the shas, deletes the rows, and returns only files no remaining row names.
  - The files are removed after the store transaction commits (`store.rs::delete_session_rows`).
  - Guide rows and `GuideFiles` are untouched.
- **Strip and asset scope.**
  - Each state's actions match 08D §7.1 within the simple strip.
  - Remove asks first.
  - The reload listens only to its own session's event.
  - `illustrations/` and `dimension_guide/` are added to the asset scope at runtime.
- **Tests sampled at their boundary.** These rows observe the row's outcome and would fail on a wrong one: C13(a–d),
  C14(a), C18(d–e), C21(a), C23(a), C26(b–c), C29–C31 and C32–C33.
- **Hard constraints H1–H8.**
  - H1: no external write in ID2.
  - H2: RAW files untouched.
  - H3: the crop is of a research copy, as amended for 08A and 08D.
  - H4: units commit once, and `result` is one transaction.
  - H7 / HD6: no provider, model or platform words in core types or tables. `unit_lengths_dmm` is an opaque map.
  - H8: the commands are thin `spawn_blocking` wrappers.
  - HD7: `psm-illustrate` names no `psm-*` crate.
- **Assumptions.** None contradicts the intention. Each goes to the owner in plain words when the phase is approved.
  The `place`-keeps-approval assumption is literal DI3.7; its one edge is note 1.

## Findings

### R1-1 · B1 · route: production — a run that delivers nothing is queued again on every runner turn
- **What is wrong.**
  - `illustrator/trigger.rs::scan_session` treats a ready source photo with **no drawing** and no open run as a
    candidate. A run that delivered nothing writes no drawing: the cut-out failed and no styled drawing came, or the
    code drawing could not be rendered.
  - Its end emits `ResearchChanged`, which the wiring forwards as an illustrator note. The next scan starts a new
    quiet timer and queues the same photo again about a second later, without end.
  - Observed with a temporary probe test appended to `crates/testkit/tests/suite/illustrator/id2_commands.rs`, then
    reverted (see Probe declaration). Both cases used the wired App:
    - No key and a failing cut-out: 8 runner turns gave 8 `failed` illustrate runs.
    - Key set, failing cut-out and a style call failing with 500: 8 turns gave 8 `failed` runs and 14 recorded style
      calls. Each run was charged 100 000–300 000 µUSD (the fallback cost for a call without usage), so the day limit
      fills within minutes and research stops for the day too.
  - The card meanwhile flips between "Drawing…" and "Not drawn".
- **Authority.**
  - 08D §6.1: a run is queued when a photo fills a view's container and its preview is ready.
  - 08D §7.1: a `failed` card waits for **Redraw**.
  - Master plan §5 DI5.1 / DI5.2.
  - HD4 / M-DI6: one day budget for every call.
  - Plan row C13(b) states the same expectation for a delivered run: "ticks continue … still exactly one run for (item,
    photo)".
- **Correction.**
  - The trigger must not auto-queue a photo that already had an `illustrate` run for (item, photo) that has ended. This
    includes `failed`, and `cancelled`, so a Cancel is not undone a second later.
  - Only Draw, Redraw or Send back queue that photo again. A new photo in the container still triggers as today.
  - Add one test at the trigger boundary: nothing delivered and ticks continue → still exactly one run, and a Redraw
    queues one more.
- **Files the fix may touch.**
  - `crates/research/src/illustrator/trigger.rs`
  - `crates/research/tests/engine/id2_runs.rs`, or `crates/testkit/tests/suite/illustrator/id2_commands.rs` (the
    wired path)

## Notes written to backlog
These are in `docs/implementation/backlog_illustrator/ID2_guide_runs_strip.md` (5):
1. **Use other attempt keeps an earlier approval.** The swapped attempt stays approved, which HD2 forbids in spirit.
   The 08D §7.1 cards cannot reach it. → ID3 / owner.
2. **Renders under `<data>/illustrations/render/` are never cleaned up.** → ID3.
3. **A view's first run cannot be cancelled from the strip** (no illustration id yet). → ID3.
4. **The quiet timer is not restarted** by a second change of the same photo during the wait.
5. **The strip's needs-points words name the dimension, not the spot.** → ID3.

## Lessons for the plans
- **Master plan illustrator §5 DI5.2.** "A ready source photo with **no drawing**" is satisfied again after every run
  that delivers nothing. The contract should read "no earlier `illustrate` run for (item, photo)", or "no illustration
  row for that photo". DI5.1's "at most one queued or running" does not cover ended runs.
- **C13(b)** covered only the delivered path. A trigger row should also enumerate the run's end states (finished,
  failed, cancelled), the same way rule 2 enumerates adjacent pairs.

## Probe declaration
- **File touched:** `crates/testkit/tests/suite/illustrator/id2_commands.rs`. Two test functions were appended
  temporarily (`zz_review_probe_failed_run_requeues`, `zz_review_probe_failed_style_requeues`). The file was restored
  with `git checkout` and is byte-identical by `shasum -c`. `git status --porcelain` was empty afterwards.
- **Production code:** none touched.
- **Databases:** only the probes' own temporary data folders.

## Write perimeter
- `docs/implementation/plans/ID2_guide_runs_strip.md`: the Tracker line and the Review log entry.
- `docs/implementation/backlog_illustrator/ID2_guide_runs_strip.md` (new).
- This handoff.
- No commits. No architecture-graph delta: the project keeps none.
