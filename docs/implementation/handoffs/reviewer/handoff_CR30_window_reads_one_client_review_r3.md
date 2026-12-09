---
plan: CR30_window_reads_one_client
role: review
round: 3
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus
---

# CR30 — The window reads one client · re-review r3 (after fix 2)

APPROVED_WITH_NOTES. Fix 2 resolved CR30-R2-B4, the only remaining MUST, exactly as its correction said. The change is
test-only: two assertions became two `waitFor`s. No blocking item remains. The open notes from r1 (4) and r2 (3) stay
in the phase backlog, and this round added none. Tracker → APPROVED. The narrative is written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
- **r1** settled C1–C14, the read guard, the bridge, KS5 and H1–H8. It found CR30-R1-B1: a template answer was keyed by
  the type picked when it arrived.
- **r2** confirmed R1-B1 resolved. It found CR30-R2-B4: `cr15_quick_readers` c2b had raced since U3 (0/5 before CR30,
  5/9 after).
- **r3** (this round) checks only that test's seam.

## Perimeter check
- **Gate.** The Tracker read IMPLEMENTED (fix 2), and the plan carries `FIX2_AUTHORISED` (orchestrator, 2026-12-09).
  Checkpoint `31b58bf0` exists.
- `git show --stat 31b58bf0` lists:
  - `apps/desktop/src/components/photo/__tests__/cr15_quick_readers.test.tsx` (+2/−4): the finding's one allowed file;
  - `docs/implementation/plans/CR30_window_reads_one_client.md`: the Tracker line and the Review log "fix 2", which
    every session may touch.

  Nothing is extra. No production file was touched.
- `git diff --stat 31b58bf0 HEAD` shows only the fix handoff and the r3 prompt (runner commits).
- The tree is `3f75349a`, and `git status --porcelain` was empty at entry.

## Checks run (one at a time, tree `3f75349a` clean)
- `npx vitest run src/components/photo/__tests__/cr15_quick_readers.test.tsx`: 2/2.
- `npm run typecheck`: clean.
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- **The full UI suite was not re-run.** Its evidence was consumed instead, because the app code at HEAD is identical to
  `31b58bf0` (the later commits are docs only). I read the fix's four logs, `/tmp/cr30_fix3_full_{1..4}.log`:
  - runs 1, 2 and 4: 264 files / 1916 tests green;
  - run 3: the only failure was `p33_split_grid` C4(d), the flake known since 2026-11-05 (backlog, r2 note 3).

  c2b was green in all four runs. The finding's done-when asked for at least 3.
- `cargo test --workspace` was not run: no Rust changed.

## Findings resolved
**CR30-R2-B4: resolved as its correction said.**
- **What changed.** In both renders of
  `cr15_c2b_the_pinned_photo_shows_the_quick_picture_then_the_adjusted_preview`, the wait for the bare `pinned-photo`
  container followed by an immediate assertion became one `waitFor` on
  `within(getByTestId('pinned-photo')).getByRole('img')` having `src` `asset:/q/51.jpg`, then `asset:/a.jpg`.
- **Why the race is gone by construction.** `SearchWindow.tsx:605` renders the container empty until the view arrives.
  The assertion is now retried until the image is there, instead of being checked once at the container's first
  appearance. The length of U3's `freshRead` → `fetchQuery` chain no longer matters.
- **The row can still fail on a wrong outcome.** The exact `src` is asserted. If the pinned photo showed the original
  preview, or the quick picture where the adjusted preview is expected, the `waitFor` would stay red until its timeout.
  `asset:/a.jpg` can come only from the second mock's view.
- **Meaning unchanged.** The row asks which picture the pinned photo shows: the quick picture without an adjusted
  preview, the adjusted preview with one. It does not ask when the picture appears. The over-engineering test passes,
  because the test changes only if that behaviour changes.

## Triage (flow §5)
| Item | Class | Why |
|---|---|---|
| none | — | No blocking item remains after fix 2. |

Nothing was DROPped, and nothing new went to the backlog.

## Remaining findings
None.

## Carry-forward dispositions (open notes)
All are in `docs/implementation/backlog_corrections/CR30_window_reads_one_client.md`. The destination is the
corrections backlog, for the orchestrator to schedule.

| Note | From | Destination |
|---|---|---|
| The one-session research pill listens for itself and goes stale while away | r1 | corrections backlog (a bridge entry for kept `researchOverview(s)`) |
| The read guard does not see re-exports | r1 | corrections backlog (QC8 hardening) |
| CR29's covers note is still open | r1 | corrections backlog (carried from CR29) |
| Two row interpretations (C1(c), C9(b)) | r1 | plan lesson, already recorded |
| Switching away and back during a pending template write | r2 | corrections backlog |
| Third spellings of a type are not refreshed | r2 | corrections backlog (key `qk.template` by `type_key`) |
| The `p33_split_grid` C4(d) flake | r2 | corrections backlog (pre-CR30) |

## Lessons for the plans
- None new. r2's two lessons still apply: name the tests that mount a moved screen through its old read, and compare a
  suspected flake once against the pre-phase tree.

## Mutation-probe declaration
- No file was touched by a probe. No production or test file was edited.
- No scratch files were created, and no database, app state or archgraph was involved.

## Write perimeter
- `docs/implementation/plans/CR30_window_reads_one_client.md`: the Tracker line (→ APPROVED), and the Review log entry
  "re-review r3".
- `docs/implementation/narratives/CR30_window_reads_one_client.md`: new.
- This handoff.

No commits were made; the runner commits these.
