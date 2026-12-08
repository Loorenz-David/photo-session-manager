---
plan: corrections_e14
role: plan
round: 2
state: DONE
date: 2026-12-08
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan "screens open with what was last seen" (changelog E14) as two milestones after CR27

**Summary.** The gate passed: `intention.md` reads **RATIFIED** (2026-10-24), and E14 with its amendment is in the book
(11 "Instant actions, one standard" rule 7; changelog E14). The prompt allowed a split, and I used it. There are two
milestones, strictly after `CR27_page_view` on `feature/corrections-e13`:
- `CR28_screens_open_at_once`: the Mac side (measured, never waiting, kept ready). `difficulty: high`,
  `depends_on: [CR27_page_view]`. 3 units, 11 criteria, 46 rows (3/4/4).
- `CR29_screens_kept_in_the_window`: the window's memory. `difficulty: medium`,
  `depends_on: [CR28_screens_open_at_once]`. 2 units, 7 criteria, 18 rows (4/3).

Both use the runner's default implementer: no `implementer:` key, no `fable`, projection off. Every unit has at most 8
criteria. I changed no code, committed nothing and did not edit the book.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. What E14 leaves open is settled as a delegated choice or a "Points recorded by planning" line
(`master_plan_corrections.md` §8 v16). One of them belongs in the narrative: the Sessions page still opens on its
starting question (Open, no search, page 1) and shows that question's kept answer. It does not reopen on the last
filter used.

## Write perimeter (complete)
| File | Change |
|---|---|
| `docs/implementation/plans/CR28_screens_open_at_once.md` | new (Tracker `NOT_STARTED`, empty Review log) |
| `docs/implementation/plans/CR29_screens_kept_in_the_window.md` | new (same) |
| `docs/implementation/master_plan_corrections.md` | amended v16 (dated 2026-12-08, citing E14): header v16 paragraph; §1 v16; §2 the E14 sources row, the contracts list, the plan list; §3 CR28/CR29 bullet; new §4.25; §5 new **ML** (ML1–ML4), **OW** (OW1–OW5), **KV** (KV1–KV6), **KS** (KS1–KS5) and "v16 notes on other contracts" (IA8, SA2, DS2, DF2); §6 v16 texts; §7 tracker line; §8 v16 points; §10 two rows, totals, gates, runner text |
| `docs/implementation/phases_corrections.txt` | appended one comment line (E14, branch, order, units), then `CR28_screens_open_at_once`, `CR29_screens_kept_in_the_window` |
| `docs/implementation/handoffs/reviewer/handoff_corrections_e14_plan_r2.md` | this file |

**Not touched:**
- code, the book, `docs/guide/` (each plan names its guide edits for the implementer);
- `master_plan_illustrator.md`: its DS2 needs folding, see F7;
- `STATUS_corrections.md`, other roles' prompts and handoffs, other phases' tracker lines;
- the files the running E13 sessions are editing.

There is no archgraph in this repo. No scratch files, no build, no commit.

## The milestones in five plain lines each
- **CR28 — screens open at once (the Mac side).**
  1. The log says, for every screen opened on the Mac and the phone, how long its data took and whether it came from
     memory. For every slow use of the app's data it says who waited, who held it, where and on which thread.
  2. A session's view is read in one go instead of about a hundred small waits. The window never waits for the open
     action, and an open that a newer one overtook no longer waits for Capture One.
  3. A detector catches any code holding the app's data while it waits on Capture One, the camera or the network. The
     suite's main flows must report none, and each one found is fixed.
  4. From start-up, every unpublished session's photos, template, drawings and phone view are kept ready. The existing
     change messages keep them current. A session leaves when it is published.
  5. The Mac's open and the phone's Sessions screen and open answer from that memory, even while something else holds
     the app's data. The session's tile pictures and the stage's next pictures load ahead.
- **CR29 — screens kept in the window.**
  1. One place in the window keeps each screen's last answer for the life of the app, up to 100 per kind.
  2. Going back to the Sessions page shows its rows, pills, badges, labels and covers at once, per filter, search and
     page, then refreshes in the background. Only what changed moves.
  3. While the page is away, changes from the Mac, the phone or research update its last page, so it is current on
     return.
  4. D opens Details at once with the last form, values, AI suggestions, AI review count, research and writer state. A
     first open shows "Loading the form…" in place.
  5. Session views and drawings are no longer limited to the last eight sessions. Nothing kept is ever used to write.

## Estimated size
From the CR and IC precedents per row, with this project's implementer, including review and at most one fix.

| Milestone | New code | Time |
|---|---|---|
| CR28 | ~2,600 lines of Rust and TS: the guard and the 95 lock sites; three line families; one-transaction view builds; `Claim`; the detector at 11 funnels (`GatedScripting` and 10 trait impls); the kept set with its thread, observer and serve points; the 28 template commands' call; preload; tests | ~5–6 h |
| CR29 | ~900 lines of TS: `kept.ts` and its followers; the Sessions page and its four side hooks; four form hooks; the placeholder; tests | ~2–2.5 h |

Track totals after this round, derived with `grep` over `plans/CR*.md`: 29 milestones, 94 units, 370 criteria, 1,093
rows.

Coverage:
- rule 7 "Measured" → CR28·C1–C3;
- bullet 2 ("a session opens without waiting") → CR28·C4–C6, C9;
- bullet 3 ("open sessions are kept ready", Mac and phone, pictures ahead) → CR28·C7–C11;
- bullet 1 ("one place keeps the last answer") → CR29·C1–C4, C7;
- bullet 4 ("Details opens at once") → CR29·C5–C6;
- "never used to write": KV6 and KS5, checked by reading in each Review mode and by CR29·C6(b).

Every new contract (ML, OW, KV, KS) is cited by at least one row's trace cell.

## Findings for the orchestrator (technical; none needs the owner)
- **F1 — The ~0.9 s before `arrival.target` is waiting, not work.**
  - The open path makes seven store calls before the target line, and no slow step:
    `session_list_record`, `is_remote`, then in `claim_target` `is_remote`, `session`, `item`, `active_session_id`,
    `set_active_session_id`.
  - The hub's observers of `ActiveSessionChanged` are cheap.
  - `SessionsService::view` acquires the connection about 3 × photos + 6 times. I could not identify from code what
    holds the connection across a slow step on the work Mac: `activate` reads between its Capture One steps, and
    `collection_switched` only notes a time.
  - That is why CR28·U1 measures and U2 adds a detector (OW4) plus suite flows that must report nothing, instead of
    naming a culprit.
- **F2 — An overtaken claim waits for Capture One** (`SwitchOrder::claim` :882, `session_switch::switch`).
  - `claim` answers `false` both for a tethered camera and for "a newer request exists". In the second case the switch
    runs synchronously and waits on `SwitchOrder.lock` behind the switch in progress, only to be skipped.
  - OW3 splits the answer into `Claim::{Claimed, NotClaimed, Overtaken}`.
- **F3 — Activation raises the opened session's revision** (IA4).
  - A kept view keyed only by revision would be stale at every open.
  - KV3 advances the revision of the newly active session's fresh parts. Their content does not change: CS7 forgets the
    current shot on every switch.
  - KV3 also marks the previously active session's template and phone parts stale.
- **F4 — Template edits announce no session change.**
  - None of the 38 `commands/templates.rs` commands emits, except placement's session actions. CR22's window cache can
    already show an old template view after an edit until the session's revision moves. This is pre-existing and not
    widened here.
  - KV5 makes the 28 write commands call `kept.templates_changed()`. The window's CR22 cache keeps its rule. A backlog
    note is advisable if the owner ever sees an old template layout in a session after editing a set.
- **F5 — Time-bound parts are never served.**
  - A template view with `incoming` (a shutter on its way) and a phone view with `holds_until` change by time, not by an
    event, so KV4 builds them as today.
- **F6 — The kept set starts only with `run_startup`.** That is production and the rebuild after a settings save.
  `TestApp` keeps today's behaviour unless a test calls `kept::start`, and CR28·C8(c) proves the shipped path through
  `restart_with_startup()` (standing rule 10).
- **F7 — Fold for another track:** `master_plan_illustrator.md` §5 **DS2** ("up to 8 sessions") becomes KS1's bound of 100
  when CR29 lands (v16 note on DS2). I did not edit that file.
- **F8 — `form_get`'s body uses the desktop crate's `with_service` helper.** `views::form` moves it into integrations;
  the implementer may need to bring the integration name along. That is a construction detail and already the plan's
  "moved unchanged".
- **F9 — Cross-track order unchanged:** CR26 → IC4 → CR27 → CR28 → CR29. CR29 needs IC4's `illustrationsCache.ts`,
  which exists only once IC4 is approved; IC4 was mid-build when I read the tree.

## Environment
Unchanged from `master_plan_corrections.md` §9. Log rows on other threads run in `in_own_process` (p53 precedent). The
desktop crate's inline tests need `cd apps/desktop && npm run build` once.
