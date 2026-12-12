---
plan: MT3_phone_api
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# MT3_phone_api — re-review r2 (after fix 1)

**Verdict: APPROVED_WITH_NOTES.** The single blocking finding of r1 (B1-1) is resolved as its correction said. The fix
stayed inside its two allowed code files. The named tests, the touched crate's tests, clippy, fmt and typecheck are
green. Nothing blocking remains, so there is no triage. One new note (N9) is added to the backlog file.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
- **r1 settled:** 24 of 25 rows, assumptions, H1–H8, guide, and the full suite stamp. r1 raised one B1 (B1-1) and eight
  notes (N1–N8).
- **This round:** the B1-1 seam only, the fix's perimeter, and the checks the prompt names. Settled areas were not
  re-verified.

## Gate
- **Tracker line.** It reads `CHANGES_REQUESTED`, not `IMPLEMENTED` with a fix note.
  - Cause: the fix session's in-sandbox gate was red. The handoff names the cause: `/bin/ps` denied, the Vision model
    could not load, and one LV2 timeout. So the session left the tracker unchanged and recorded its fix note in the
    Review log.
  - The orchestrator then ran the gate outside the sandbox at the fix checkpoint: `cargo test --workspace` 4 547 passed,
    0 failed; `npm test` 2 255 passed. It set the fix handoff to `state: DONE` (commit `36da7850`) and resumed the
    runner at the re-review.
  - What this gate check needs is all present: a completed fix round, a checkpoint and a green stamp. I take the gate as
    met. The tracker deviation is bookkeeping and has no effect on the code.
- **Fix checkpoint.** `1891da32` "CHECKPOINT (not approved): fix MT3 failed drawing fallback" exists. The prompt's lookup
  (`git log -1 -- <fix handoff>`) resolves to `36da7850`, the orchestrator's later append to that handoff. The code
  checkpoint is `1891da32`.

## Perimeter check
`git show --stat 1891da32` shows 4 paths:
| Path | Allowed by |
|---|---|
| `crates/integrations/src/phone/measuring.rs` | B1-1 "Files the fix may touch" |
| `crates/testkit/tests/suite/tape/mt3_phone.rs` | B1-1 "Files the fix may touch" |
| `docs/implementation/plans/MT3_phone_api.md` (Review log only, +9 lines) | fix protocol |
| `docs/implementation/handoffs/implementer/handoff_MT3_phone_api_fix_r2.md` (new) | fix protocol |

- `1891da32..HEAD` (`295872d3`) adds only orchestrator and runner files:
  - the fix handoff's orchestrator section;
  - the r2 prompt;
  - `state/MT3_phone_api.json`;
  - `tools/pipeline/wrappers/codex_implementer.md`.
- None of these is production code or tests, and none is in the fix's lane.
- **No file outside the perimeter.** The fix handoff's Files changed list matches the commit exactly.

## Findings resolved
### B1-1 · Drawing route answered 500 for a view whose session drawing has no picture: RESOLVED
**The change.** In `phone/measuring.rs` `drawing`, `api.render(id, …)` is now matched:
- `Ok(path)` is served.
- `Err(Error::IllustrationActionRefused)` falls back to `api.reference_render(view_id, Some(line_id))?`.
- Any other error is returned unchanged.

**Why this is the right trigger.**
- `illustration_render` (`research/src/illustrator/actions.rs:1747`) refuses with `refused()` exactly when the row has
  no drawing (`drawing_row(&row)?.ok_or_else(refused)`). That is the failed, pending or never-drawn case of B1-1.
- `reference_render` answers `NotFound` both for a view with no guide owner and for a view without a kept reference.
  `wire::error_code` maps that to 404 `not_found`.
- A view with neither a drawing nor a reference therefore gets 404. A view with a reference gets the reference bytes:
  this is the same call as the already-tested `else` branch.

**The test is discriminating.**
- The new `artwork_with_image_failure(true)` fixture faults the fake image call and sets no cutout. Its
  `.and_then(|c| c.illustration_id).unwrap()` proves that the card carries an illustration id. The card is not
  `removed`, so the route takes the `render` branch.
- No reference is kept in that fixture. Under the r1 code the same input gave 500 `internal`; my r1 probe used this
  exact shape. The new assertion `(404, Some("not_found"))` therefore fails on the old behaviour and passes on the new.
- `artwork()` is still `artwork_with_image_failure(false)`, so every other row's fixture is unchanged.

**Optional half not taken.** The fix did not add a "failed illustration plus kept reference → reference bytes" test. The
r1 correction marked that test "if the fixture allows". The production path for it is the same `reference_render` call
that C8(c)'s removed-illustration case already proves byte-equal. Declared in the fix handoff. Sound.

**N2 (optional) not taken.** `lines` was not given the same card choice. N2 stays in the backlog for MT4.

## Checks (reviewer, HEAD `295872d3`, clean `git status --porcelain`, one cargo command at a time)
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- tape::mt3_phone::` | 25 passed, 0 failed (incl. `mt3_c8c_…`) |
| `cargo test -p psm-integrations --lib` | 173 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | green |
| `cargo fmt --all -- --check` | green |
| `cd apps/desktop && npm run typecheck` | green |

No full suite run, per flow §4A. The orchestrator's stamp at `1891da32` (4 547 / 0) stands, because `1891da32..HEAD`
touches no code.

## Triage (flow.md §5)
No blocking item remains, so there is nothing to classify.
| Item | Class | Why |
|---|---|---|
| — | — | B1-1 resolved; no new B1–B4 |

## Remaining findings
**Blocking:** none.

**Notes (non-blocking).** Appended to `docs/implementation/backlog_tape/MT3_phone_api.md`. The plan routes MT3 reviewer
notes to that file, not to `backlog.md`.

**N9 · The phone falls back only on "no picture"; the Mac falls back on any failure.**
- The cause is the fix's narrow `match`. When `illustration_render` fails for another reason, the phone answers 500
  `internal` where the Mac popup shows the reference. Examples: the drawing's PNG is missing or unreadable on disk
  (`InvalidData` from `cleared_drawing`), or a render write fails.
- It is reachable only with damaged app data. Speculative robustness, so it does not block.
- Destination: the N1 correction (one shared drawing-choice function). It makes this asymmetry disappear.

r1 notes N1–N8 stand unchanged; the fix touched none of them.

## Lessons for the plans
- **Name the code checkpoint in the fix handoff.** A gate that says "the fix checkpoint SHA exists" should resolve to the
  code checkpoint. When the orchestrator appends to the fix handoff, `git log -1 -- <handoff>` points at the
  orchestrator's commit instead. Fix handoffs should name the code checkpoint's SHA.
- **Let the runner write the fix's tracker line after its own green stamp.** A fix session whose gate is red only
  because of the sandbox leaves the tracker at `CHANGES_REQUESTED`. The re-review gate expects `IMPLEMENTED`. When the
  orchestrator re-runs the gate outside the sandbox, the runner (or the orchestrator) should also move the tracker
  line, so the next gate reads true.

## Probe declaration
- None. No file was edited for probing.
- The only side effects are test build artefacts in `target/`.

## Write perimeter of this session
- `docs/implementation/handoffs/reviewer/handoff_MT3_phone_api_review_r2.md` (new)
- `docs/implementation/plans/MT3_phone_api.md` (Tracker line and Review log entry only)
- `docs/implementation/backlog_tape/MT3_phone_api.md` (N9 appended)
- `docs/implementation/narratives/MT3_phone_api.md` (planning draft rewritten from the built result)
