---
plan: corrections
role: plan
round: 8
state: DONE
date: 2026-11-30
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 8: milestones CR12, CR13, CR14 (changelog D27, book 10J LV-D23, 10G §12 rule 6 amendment)

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24); 10J is ratified (2026-11-26, D18) and records the
  owner's decisions of 2026-11-30 as **LV-D23** (changelog **D27**); 10G §12 rule 6 carries its dated amendment. CR11's
  Tracker line reads APPROVED (2026-11-30). Worktree clean at `27e3e634` before this session.
- **Milestones.** Three, ordered by risk and split where the contract is stable: CR12 removes trips and waits and changes no
  rule the phone shows; CR13 adds prediction on top of CR12's revision and answers; CR14 adds the quick picture, whose
  phone advance is a CR13 pending action. Counted with `grep` on `^| CR<n>·C<k>(<row>)`:

  | Milestone | Unit | What | Criteria | Rows |
  |---|---|---|---|---|
  | `CR12_fewer_trips_and_fixes` | U1 | sync on the Mac: revision, answers with the session, cache headers, pairing writes, one file call per picture, request time (SY1, SY2, SY4–SY6) | 6 | 20 |
  | | U2 | sync on the phone: apply only newer, one read for several messages, answers used, example version (SY3, SY4) | 4 | 10 |
  | | U3 | reach check before a cached reconnect, open without waiting, storage told once, filed files at once (DF1, DF2, DF3, DF5) | 4 | 13 |
  | | U4 | the freeze measurement at every hop (DF4) | 3 | 5 |
  | | U5 | the crop previews together (CP5a) | 1 | 3 |
  | `CR13_instant_actions` | U1 | request ids (RQ1–RQ5) | 3 | 8 |
  | | U2 | prediction rules and the case file (PL2, PL3) | 3 | 10 |
  | | U3 | the pending layer and every action (PL1, PL4–PL6) | 8 | 19 |
  | `CR14_quick_picture` | U1 | kept, stored, passed on, served, removed (QP1–QP4, QP6) | 6 | 13 |
  | | U2 | the Mac shows it (QP3, QP4, QP8) | 3 | 6 |
  | | U3 | the phone shows it, frames on it, the shutter's own frame and advance (QP3–QP5, QP7, QP8; capture in the case file) | 5 | 11 |
  | **Total** | | | **46** | **118** |
- **Settings.** CR12 `depends_on: [CR11_all_fields_and_comparison]`, CR13 `[CR12_fewer_trips_and_fixes]`, CR14
  `[CR13_instant_actions]`; all `difficulty: high`, `projection: no` (reason in master plan §3 v8). Implementer Claude
  (`PSM_IMPLEMENTER=claude`, no `implementer:` key). The work-Mac builds after CR12 and CR14 need the helper built with `--sdk`.
- **Not touched.** Code and book are untouched. Nothing is committed.
- **Limit of this session.** The day's log (`~/Downloads/psm.2026-11-30.log`) is outside the folders this session may read;
  every log fact in the plans is the orchestrator's (cited as given), and every cause was found in code instead.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. LV-D23 and D27 decide the behaviour. Three readings go beyond the book's words and are recorded in
master plan §8 (v8) for the narratives, not as cards: framing on the quick picture opens once the photo's file has reached
the Mac (≈ 1–5 s after the shutter; before that there is no photo to frame); "missing images" count as unchangeable like a
deleted product (both come from the last publish's records, so only a new publish changes them); the quick picture outranks
the camera's embedded JPEG (the existing job keeps running behind it). The first is a Book-pending row CR14 adds.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR12_fewer_trips_and_fixes.md` | New: the milestone plan in CR11's format. Frontmatter; Tracker `NOT_STARTED`; units table; Read first; what planning found (verified in code, with fixtures counted by type and the earlier tests whose exact answers gain fields); shared fixtures; per unit: goal, read first, files, construction-only edits, earlier tests expected to change (each with its clause), core mechanisms, tasks, criteria with trace cells, delegated choices, notes, unit test commands; guide files; closing gate; review mode; manual try-out; empty Review log. |
| `docs/implementation/plans/CR13_instant_actions.md` | New: the same format; the 25 parity cases listed by name and order. |
| `docs/implementation/plans/CR14_quick_picture.md` | New: the same format; it rewrites CR13's case file (new fields, then two capture cases). |
| `docs/implementation/master_plan_corrections.md` | v8. **Header:** the v8 note. **§1** goal and what LV-D23 opens to the track. **§2** a D27 row; the contracts and plans lists. **§3** the CR12–CR14 delta (units, split reason, gates, implementer, projection off and why, perimeter). **§4.4** test stems; new **§4.13** (CR12), **§4.14** (CR13), **§4.15** (CR14). **§5** (dated v8, citing LV-D23/D27): **CP5a** (crop previews together), **SY** (SY1–SY6, Invariant SY), **RQ** (RQ1–RQ5), **PL** (PL1–PL6, the prediction table, the parity file; replaces PH9.5/PH9.5a), **QP** (QP1–QP8), **DF** (DF1–DF5), and v8 notes on CS, PB, LM, SW, PH. **§6** texts (v8: the notices per error code, the storage texts). **§7** tracker (v8). **§8** points (v8, incl. other tracks' stale rows). **§10** three rows, totals (14 milestones, 45 units, 193 criteria, 580 rows) and sequencing. |
| `docs/implementation/phases_corrections.txt` | Three header comments (CR12–CR14) and the three ids appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r8.md` | This file. |

Nothing else was touched: no code; no book chapter or evidence file; no guide file (the plans order the guide updates); no
other track's file (`master_plan_live.md` rows made stale are listed in §8 v8 for the orchestrator); no tracker row of
another phase; no `STATUS*.md`; no archgraph state (there is none in this repo); no scratch files.

## The milestones in plain words
**CR12 — fewer trips and the day's fixes.**
- **Fewer trips.** Every answer from the Mac carries a running number (the session's revision); the phone never replaces
  what it shows with an older answer, ignores "changed" messages it already has, and turns a burst of them into one read.
  The Mac answers each phone action with the new session, so the phone's own actions need no read at all. The phone keeps
  the app's files and versioned pictures; a picture request no longer writes the database (last seen is kept to the
  minute); each read checks each picture's file once; every request line has its time.
- **The day's fixes.** Before reconnecting to a camera it was just connected to, the helper checks in at most 3 s that the
  camera answers, so a switched-off camera no longer blocks the next attempt for 75 s. Opening or leaving a session returns
  as soon as photos are filed to it; Capture One follows behind in order. A storage warning that cannot change (product gone,
  or images the last publish recorded missing on Shopify) is told once, says why, and is not checked again until the item
  is published again. Files the ledger filed become photos without the 1 s wait. Every hop of the live picture now reports
  its longest stall and how many stalls passed 0.4 s, so the next log shows where a freeze starts.
- **Compare.** The two crop previews sit side by side, touching, under the two shots; both columns the same width.

**CR13 — instant actions.**
- Every phone action (tap a shot, Next, retake from the drawer or by swipe, drag, swipe to Main/Condition or delete,
  reframe Done/Reset) shows its result at the tap, worked out with the Mac's own rules, including where the current shot
  moves and the counts. Actions go to the Mac in order, one at a time, each with an id: a resend after a Wi-Fi hiccup is
  done once. A refused action goes back with a short reason, and so do only the actions that depended on it. An action
  the Mac never answers goes back after 8 s.
- One committed file of 25 recorded cases is produced by running the real Mac and checked against the phone's rules, so
  the two cannot drift apart silently.

**CR14 — the quick picture.**
- At each exposure (phone, Mac or the camera's own button) the Mac keeps the newest live frame. It shows at once in that
  shot on the Mac (container, grid, large view) and the phone (dock, Preview), under the loading sweep, until Capture
  One's picture is ready; with no live picture the shot shows the sweep as today. A crop made on it (once its file reached
  the Mac) is kept on the real photo. On the phone the shutter shows the phone's own last frame and moves to the next shot
  at once. Quick pictures go when Capture One's picture is ready, when their file never came, or after 24 h.

## What planning found beyond the prompt (verified in code)
1. **Events reach the sockets synchronously** (`EventHub::emit`), so a route that reads the revision after its service
   returns already counts the action's messages; reading the revision *before* building the view makes "a view tagged r has
   every change announced up to r" exact (SY1).
2. **A relaunched Mac restarts the counter**: the revision is seeded at the Mac's wall time × 1000 and the phone forgets its
   shown revision at every reconnect, so a relaunch is never ignored (SY1, SY3 (5)).
3. **The 75 s is not ours**: the first attempt after a drop goes to the cached endpoint (P63) and the SDK's fingerprint fetch
   opens a TCP connection to a camera that is off, which waits for macOS's own connect timeout; `connect_timeout_s` (20)
   bounds only a later step. A reach check before it bounds it, and a camera that is on answers in milliseconds (DF1).
4. **Opening a session already filed at once** (A16); only the command still waited for Capture One's ≈ 1.6 s (DF2).
5. **The 15-minute repeats are `VERIFY_RETRY`**; the Shopify adapter answers a deleted product with `NotFound`, and the
   expected images are the last Done publish's links, so neither case changes without a new publish (DF3).
6. **`filed_to_row_ms` ≈ 1.1 s is the arrival's fixed second look**, which a ledger-filed (size-checked, renamed) file does
   not need (DF5).
7. **Next could aim at a shot the Mac refuses**: the phone's `nextStep` ignores a shot whose photo is on its way, which the
   Mac counts as taken (`shot_filled`). PL2's `taken` fixes it.
8. **The Mac already holds a live frame without any viewer** (the helper streams whenever a link is up; the hub stores the
   newest frame whatever the demand), so the quick picture adds no pulls, only one file write per exposure (QP1).
9. **Framing on the quick picture reuses P58**: the provisional camera frame keeps the crop's fractions when Capture One's
   frame arrives and restores a shape the 1024×680 vs 3:2 difference breaks (`refit_rect`, 1 px tolerance); an upright
   photo turns a hand crop into "Re-frame" (visible) (QP4).
10. **Request ids travel in a header**, so the request bodies (and every earlier test asserting them) stay unchanged (RQ1).
11. **Earlier tests whose asserted answers gain fields** are listed per unit (CR12·U1: 4 files; CR12·U3: p62 `c2a`;
    CR13·U3: `lv10_c14d`, `lv10_c15b`, `lv8_c15c`).

## Choices made (master plan §8 v8; the narratives state them)
- A view with the same revision as the one shown is applied; actions go out one at a time; an unanswered action is
  dropped after 8 s; after a Mac relaunch unanswered actions are dropped, not resent.
- "Last seen" for a phone is up to a minute old.
- The camera check waits 3 s at most and repeats while the camera stays off within P63's recovery window.
- Missing images are treated like a deleted product; the line names each one's cause.
- Only files the ledger filed skip the 1 s look.
- The quick picture is the newest live frame when the Mac hears of the exposure (≈ 0.1–0.2 s around the shutter); a dark
  frame at the shutter would be kept and is measured by `quick.kept … age_ms=`.
- Framing on the quick picture opens once the photo's file has reached the Mac.
- Quick pictures are kept at most 24 h.

## For the orchestrator
- **Launch:** `PSM_IMPLEMENTER=claude tools/pipeline/run_phase.sh phase CR12_fewer_trips_and_fixes`, then, each once the
  previous is APPROVED, the same for `CR13_instant_actions` and `CR14_quick_picture`. CR11 is APPROVED (verified on its
  Tracker line).
- **Stale rows in other documents, to fold** (master plan §8, v8): `master_plan_live.md` §5 PH4 (answers, `boot`,
  `X-PSM-Request`), PH5 (`capture` + `rev`), PH6 (`example_version`, quick fields), PH6c (composition on a quick picture),
  PH7 (reads → SY3), PH9.5 / PH9.5a (→ PL), §4.6 (log lines); CS (predicted on the phone, PL3); SW (QP8); the Book-pending
  row CR14 adds (10J LV-D23 (3), framing once the file has arrived).
- **Counts.** CR12: 18 criteria, 51 rows; CR13: 14, 37; CR14: 14, 30. Track totals: 14 milestones, 45 units, 193 criteria,
  580 rows, from `grep` over the fourteen plan files.
