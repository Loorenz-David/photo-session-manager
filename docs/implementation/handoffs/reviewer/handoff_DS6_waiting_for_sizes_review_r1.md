---
plan: DS6_waiting_for_sizes
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: claude-opus (pipeline-reviewer)
---
# Review — DS6_waiting_for_sizes, round 1

**Gate.** Tracker read `IMPLEMENTED`; checkpoint `6e9d99d0` exists. Passed. Code tree = `6e9d99d0` (later commits are pipeline documents only).

## ⚠ OWNER DECISIONS REQUIRED (0)
none

## Verified correct
- **Perimeter.** 44 committed paths = the declared list. Files outside the plan's list are disclosed and serve a row or an amendment.
- **Checks** (reviewer run, one cargo command at a time):

| Command | Result |
|---|---|
| `cargo test -p psm-research --test engine` | 818/818 |
| `cargo test -p psm-core` | 462/462 |
| `cargo test -p psm-testkit --test suite -- sheet:: illustrator:: cr28_kept_views:: tape::` | 410/410 |
| same program, the 14 camera / `ucn_settings_log` modules that failed in the implementer's full run, together | 170/170 |
| `cargo clippy --workspace --all-targets -- -D warnings`; `cargo fmt --all -- --check`; `npm run typecheck` | ok |
| `vitest run src/features/workspace` | 324/324 |

  The full suite was not repeated. The desktop crate's own tests rest on the implementer's stamp. The 105 failures in that stamp are all in the
  camera modules above, which pass here, so they are not counted as B4.
- **Production against MC-DI12.** One size function (`view_size`) behind `SessionSizes`; first match not set up → no photo → values; names in guide order;
  detail views never wait. The scan, start of a queued run, three redraw paths, run result, recompose and six hand actions all ask it.
  `placed_views` is marked only on a queued run. A blocked queued run lets later runs start. `PublishDrawings::waiting` is read by the
  partition that preview and confirm share, and fails closed. Session notes: events, `guide_save`, template `announce`, `note_drawings`; the first turn scans all sessions.

| Row | Judgement |
|---|---|
| C1 | exact states, "Height, Depth" in guide order although Drawn at lists depth first, shot 2, then `to_check`; UI sentences exact |
| C2(a), (b) | three scans, no run, zero image and model calls |
| C3(a), (b) | nothing before the last value, exactly one finished run after; one case per writer named in A11, each via the service or runtime its command uses |
| C4 | starts after two waiting scans, second scan queues nothing; a queued run waits and is the same run later |
| C5(a), (b) | one style call, one file, the other file later with unchanged calls; value cleared at the check stage, drawing stored, no file |
| C6 | five actions: code, `state`, `names`, row unchanged, no run or call, both states; Back to shot and other attempt |
| C7 | row and sha unchanged, approval kept, (1,0) → (0,1) → (1,0), zero calls; one upload when one of two waits |
| C8 | published old layout: same sha, approved, sent; unpublished: not ready; unreadable waits stop preview and confirm |

- **Re-derived older tests** match the book sentences cited and keep the old outcome on a field that is not a size.
- **Assumptions.** None contradicts 08D. No. 1 (removed stays removed) departs from the literal "first match", but a removed drawing is not restarted by a value; told to the owner.
- **H1–H8** hold: fewer drawings can reach the shop, none without confirmation; the wait is derived, so restart is safe; nothing platform-specific in core; commands stay thin. No live service in the suite.

## Findings
None blocking.

## Notes written to backlog
| Note | Destination |
|---|---|
| 1. Publishing a session makes its held-back drawing exempt, so the next publish sends it | DS7 |
| 2. Placing points or framing while waiting drops the delivered file until the value is back | DS7 or DS10 |
| 3. `p42_camera_runtime` is missing from the known-module list | orchestrator |
| 4. Two shop-read session notes have no test of their own | backlog |

**Lesson for the plans.** MC-DI12's exception says "published session, no sheet key"; it does not say what happens to a drawing held back at that publish.

## Write perimeter
This handoff; the plan's Tracker line and Review log; `backlog.md`; `narratives/DS6_waiting_for_sizes.md`. No code changed, no probes, no archgraph delta. Nothing committed.
