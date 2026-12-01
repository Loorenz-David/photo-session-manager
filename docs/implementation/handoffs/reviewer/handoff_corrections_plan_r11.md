---
plan: corrections
role: plan
round: 11
state: DONE
date: 2026-12-01
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 11: milestone CR19 (changelog D30; book 10J LV-D25, 10G §14)

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24); D30's book entries are committed (`8d02a6f4`,
  "intention D30 …": 10J row LV-D25, 10G §14, changelog D30). CR18's Tracker line reads APPROVED (2026-12-01); every
  CR1–CR18 Tracker line reads APPROVED. Worktree clean at `48085994` before this session.
- **Cause 1 verified (the no-refocus shutter).** The tap's focus job (`live_runner.cpp:110–135` → `CameraSession::
  autofocus`, `live_view.cpp:209–236`) writes S1 Unlocked in every case (`:231`), so the camera's focus lock is gone
  0.1–0.4 s after it was found; CR15's adapter then sends `af=0` on any remembered `focus.result focused`
  (`adapter.rs:149–152`, `:785–809`), and the helper's `af=false` capture is a bare 35 ms full press
  (`camera_capture.cpp:132–212`). Nothing reports a press that brought no exposure: only `capture.acknowledged` (SDK
  acceptance).
- **Cause 2 verified, with a correction to the prompt's wording.** The **Mac** moves its current shot **only at the
  exposure** (`CurrentShots::bind_exposure`, called from `exposure_observed`, which the adapter calls only for
  `capture.exposed`); accepting a capture moves nothing. The **phone** moves it **at the press**: the pending `capture`'s
  prediction (`predict.ts:225–247`) marks the shot on its way and advances `current` at once; it stays so until
  `exposed`, `failed` (which today comes only from an SDK refusal or a later capture's exposure), or the 8 s bound — which
  dropped it **silently**. A second press within those 8 s names the shot after the missing one (SF6). That is the
  owner's "moves to the next shot; it never took that picture". So the fix on the phone is AX; the Mac's rule is stated,
  not changed.
- **Cause 3 verified.** `fits` gives `choice`/`text` only `any_of` (`property_rules.rs:38–53`); the editor offers number
  tests only for `NUMBER_KINDS`. Found beyond the prompt: **an older build reading a stored `greater_than` would fail the
  whole rule read** (`store.rs:287–318`, `TestKind::parse(..).ok_or(InvalidData)`), breaking every session of that type.
  NC8 therefore keeps the `test` column old-readable (`greater_than` stored as `at_least` + a new `test_exact` column).
- **Design choices made from the book and the code (no card; each in master plan §8 v11):** the hold and the retry live
  in one helper class (`ShutterControl` over `ShutterOps`) so the stub ctest proves the decisions; the retry reuses the
  capture id and one pending entry, so a late first exposure names the capture, and a second exposure of one capture takes
  the first's binding without moving on (its photo goes to Condition by CS3); `af=0` without a hold focuses anyway; the
  phone shows a pending capture as `taking` (its frame on the shot, no advance) until `exposed`; `predict` and the
  prediction case file stay unchanged; "values in use" for a text field = its saved values (P67).
- **Milestone.** One, four units, counted with `grep` on `^| CR19·C<k>(<row>)`:

  | Milestone | Unit | What | Criteria | Rows |
  |---|---|---|---|---|
  | `CR19_shutter_always_fires_and_number_conditions` | U1 | the helper holds the tap's focus, presses again once with focusing, reports a press with no exposure, associates a retry's exposures (FH1–FH3, NR1–NR4; stub ctest) | 3 | 15 |
  | | U2 | the app sends `af=0` only on a held focus; not taken → phone `failed`, Mac toast, log, nothing moves; a second exposure of one capture stays on its shot (FH4, NR5–NR6, AX1) | 4 | 11 |
  | | U3 | the phone moves on at the exposure; "The camera did not take the picture" at `failed` or after 8 s (AX2–AX4) | 1 | 6 |
  | | U4 | number conditions: greater/less than; numeric choice/text fields; read-back; storage readable by older builds (NC1–NC8) | 4 | 17 |
  | **Total** | | | **12** | **49** |
- **Settings.** `depends_on: [CR18_smooth_updates]`, `difficulty: high`, `projection: no` (reason in master plan §3 v11:
  every row's observable is ours; the SDK's S1/Release/notifications are used exactly as the existing code uses them and
  no row asserts them; the camera's real behaviour is the try-out's). Implementer Claude (`PSM_IMPLEMENTER=claude`, no
  `implementer:` key). U1 changes the helper's camera work: the work-Mac build after CR19 is made with
  `tools/release/release.sh --sdk <root>`.
- **Carry-over done.** Master plan §5 RS3 now reads `codesign -dv --verbose=2` (CR18 backlog note 1), with a dated note.
- **Totals after v11** (recounted over all plan files): 19 milestones, 64 units, 257 criteria, 760 rows.
- **Not touched.** Code and book are untouched. Nothing is committed.
- **Limits of this session.** The work Mac's log was not available (the owner's copy stopped before those shots, per the
  book); causes are from code. Whether the a7R V keeps a remote S1 lock for 10 s, and drops it when the connection ends,
  cannot be known here: FH falls back safely (an `unlocked` notification ends the hold; NR covers any press that does not
  fire), and the try-out is the proof.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. LV-D25 (1)–(3) and 10G §14 settle the behaviour. Readings beyond the book's words are recorded
in master plan §8 (v11) for the narrative, not as cards: a second press before the first report names the same shot (an
extra photo goes to Condition, never to the next shot); the shutter waits for the previous one's answer (≈ 0.2–0.5 s); a
press after the hold ended focuses rather than pressing blind; long exposures (over ~1 s) may be pressed again; text
fields count as numbers by their saved values; an older zip keeps every set (there "greater than" acts as "at least").

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR19_shutter_always_fires_and_number_conditions.md` | New: the milestone plan in CR18's format (frontmatter; Tracker `NOT_STARTED`; units table; read first; what planning found, with `file:line` and fixtures by type; per unit: goal, read first, files, earlier tests expected to change, ordered tasks, criteria with trace cells, delegated choices, notes, unit test commands; guide files; closing gate; review mode; manual try-out in the owner's words; empty Review log). |
| `docs/implementation/master_plan_corrections.md` | v11. **Header:** the v11 note. **§1** goal and what D30 opens. **§2** a D30 row; contracts and plans lists. **§3** the CR19 delta (units, gate, implementer, projection off and why, perimeter). New **§4.20** (helper class and constants, helper events, Rust/TS names, storage column, log lines, stems). **§5** (dated v11): **FH1–FH4**, **NR1–NR6**, **AX1–AX4**, **NC1–NC8**, the v11 amendments of SF4, SF6, QP7, PL5 (d), PR1/3/4/6, RE1/3; **RS3** corrected (`--verbose=2`). **§6** v11 texts. **§7** tracker (v11). **§8** points (v11). **§10** the CR19 row, totals (19 / 64 / 257 / 760) and sequencing. |
| `docs/implementation/phases_corrections.txt` | One header comment (CR19) and the id appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r11.md` | This file. |

Nothing else was touched: no code; no book chapter; no guide file (the plan orders `02`, `04`, `05`); no other track's
file; no tracker row of another phase; no `STATUS*.md`; no prompt or other role's handoff; no archgraph state (none in
this repo); no scratch files (one background `grep` was started and stopped; it wrote nothing in the repo).

## The milestone in plain words
**CR19 — the shutter always takes the photo, and tables can be chosen by "greater than".**
- After you tap to focus, the camera keeps that focus (the helper keeps the shutter half-pressed) until you take the
  picture, tap again, clear the focus, or 10 seconds pass. The shutter then fires at once, with no second focusing.
- If a press ever does not fire, the helper presses once more, this time letting the camera focus. If the camera still
  takes nothing, the phone and the Mac say "The camera did not take the picture".
- The phone shows your picture on the shot as soon as you press, but moves on to the next shot only when the camera
  says it fired. If nothing was taken, you stay on the same shot.
- Set conditions on Quantity and Extension Quantity (choices that are numbers) offer is, greater than, less than, at
  least, at most, between, and is any of. Number fields gain greater than and less than. A set reads, for example,
  "Tables where Extension Quantity is greater than 2". Sets you already have keep working, and an older version of the
  app still opens them.
