---
plan: corrections
role: plan
round: 4
state: DONE
date: 2026-11-29
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 4: milestone CR6 (changelog D23)

**Summary.**
- **Gate.** Passed: the intention map reads **RATIFIED** (2026-10-24), and D23 is recorded in `16_changelog.md` (owner
  2026-11-29).
- **Milestone.** One milestone, `CR6_right_shot_and_smooth_live`: 3 units, 12 criteria, 30 rows (counted with `grep`
  on `^| CR6·C<k>(<row>)`):

  | Unit | What | Criteria | Rows |
  |---|---|---|---|
  | U1 | the right shot | 4 | 9 |
  | U2 | the loading sweep | 2 | 6 |
  | U3 | the live picture | 6 | 15 |
- **Settings.** `depends_on: [CR5_live_measurements]` (CR5's Tracker line reads APPROVED). `difficulty: high`.
  `projection: no`. Implementer Claude (`PSM_IMPLEMENTER=claude`, no `implementer:` key).
- **Not touched.** Code and book are untouched. Nothing is committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. D23 decides all three points. The bounds it leaves open are planning choices stated below and
in master plan §8: the 15 s late-report window, the 150 ms playout delay and the 3 s probe. The narrative will tell the
owner how to change them.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR6_right_shot_and_smooth_live.md` | new: the milestone plan in CR5's format (frontmatter, Tracker `NOT_STARTED`, units table, Read first, what planning found, shared fixtures, per-unit goal / read first / files / changed earlier tests / core mechanisms / tasks / criteria with trace cells / delegated choices / notes / unit test commands, guide files, closing gate, review mode, manual try-out in owner words, empty Review log) |
| `docs/implementation/master_plan_corrections.md` | v4. Header note; §1 goal and the "Not in this track" exception for CR6; §2 rows (D23, the contracts, the plan); §3 CR6 delta (unit order, implementer, projection off and why, perimeter expectation: 11 test files with `ExposureObserved` literals); §4.4 test stems; new §4.7 names. §5 new contracts: **LR** (LR1, LR2, Invariant LR), **SW** (SW1–SW3, Invariant SW), **PB** (PB1–PB4, Invariant PB), **CK** (CK1, CK2), **LM6a**, **RV** (RV1), **HC** (HC1, HC2), **LM1a**. Also §6 CR6 texts (none new), §7 tracker, §8 eight v4 points (incl. other tracks' stale rows), §10 CR6 row, totals (6 milestones, 18 units, 65 criteria, 230 rows) and sequencing |
| `docs/implementation/phases_corrections.txt` | header comment (CR6 line) + `CR6_right_shot_and_smooth_live` appended |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r4.md` | this file |

Nothing else was touched: no code, no book chapter or evidence file, no other track's file, no tracker row of another
phase, no `STATUS*.md`, no archgraph state (none in this repo). The owner's log
(`~/Downloads/psm.2026-11-29.log`) was read in place, never copied. No scratch files.

## The milestone in plain words
**U1: the right shot.** When the camera reports a shutter, the app may still give that shutter a file that came
*before* the report. That only happens when the camera's report was late. From now on this needs three things:
- the file was filed in the same session (or both with no session);
- it was filed at most 15 seconds before the report;
- for a shot the app asked for, it was filed after the app asked.

The shutter's session is never overwritten. A matched file writes one log line, `ledger.late_match`. The helper
already says how long ago the app asked (`ms_since_capture_request`), and the adapter now reads it. With this, the
29 November case goes right: two stray files from no session, filed minutes earlier, can no longer take the shutters.
Each shutter's own file finds it and lands in the shot it was taken on. A shutter whose file never comes is again
reported by the "taken but not received" notice.

**U2: the loading sweep.** Every photo tile on the phone shows one clearly visible moving gradient: in the live
screen's strip, in the Preview's photo row and in the Preview's large picture. It runs from the shutter until the
picture has actually loaded, now including the download, which used to show nothing. A newer version of a picture
already shown just replaces it, with no sweep. A picture that gave up stays plain grey.

**U3: the live picture.** It has six parts:
- **Pacing.** The phone shows frames at the camera's spacing, using the Mac's time stamp on each frame, and adds at
  most 0.15 s. After a stall it jumps to the newest frame instead of fast-forwarding.
- **Coming back.** When the screen comes back, a socket that went silent is replaced at once.
- **Picture age.** The phone measures how old each picture is when drawn: a small clock exchange with the Mac, and
  two new fields in its 10 s report and the Mac's log line.
- **Helper summary.** The camera helper's 10 s summary now carries all its fields. A C++ temporary was destroyed too
  early.
- **Helper copy.** The Mac logs whether it refreshed the installed helper copy, with a short hash.
- **Helper build.** The helper logs the build it came from.

**The owner can try:** the plan's Manual try-out:
- shoot and move to the next shot right after each shutter, including once with a stray photo taken with no item open;
- watch the tiles sweep until each picture is there;
- watch the live picture move evenly;
- lock the phone for 30 s and come back;
- bring back the day's log.

## What planning found beyond the prompt (verified in code and in the log)
1. **The binding still advanced on a stray claim, and that is why the chain formed.** When the late match claims a
   delivery whose photo has no bound place row, it returns no binding and `bind_exposure` advances anyway
   (`current_shot.rs:389–403`). So 2303 was logged as bound to 57 with `set 58 by=advance`, and only later its own
   file found no exposure (log line 8272 shows the same pattern for DSC07585: `bound … exposure=none`). The exposure's
   status `received` and its session NULL then hid it from `hold_times`, CS4a and the FIFO candidates. The investigation's
   reading is confirmed.
2. **`exposed_at` is the helper's own stamp, not the Mac's read time** (`protocol.rs:198–220`; the adapter passes
   `stamped.timestamp_ms`). So "late" means a late helper report (F16/F20), and the helper's `ms_since_capture_request`
   is on the same clock. **No new storage is needed for the request rule:** the helper already emits the field
   (`camera_connection.cpp:150–153`); the parser dropped it.
3. **The non-transaction `Store::match_late_exposure` has no caller.** It carried the same wrong SQL, so it is
   removed rather than fixed twice.
4. **Proposed rows folded or dropped, with reasons (plan, "What planning found"):**
   - R2: the tap is inside C3(a); `lv2_c3b` covers it alone.
   - R6: existing `lv2_c7b` and `p57::c3a` (both sessions NULL, so the same-session rule is NULL-safe), plus C1(b)
     and C1(f).
   - R7: `lv5_c3a` and `lv5_c3b`.
   - R9: the same `bind_exposure` path. C1(a)–(e) cover its single causes, and `lv2_c5b` covers placement.

   The R1 log shape is C3(a), deliberately a whole-chain regression. Its stray is excluded by two rules at once, so
   the single-cause rows C1(a) (session only), C1(b)/(c) (the 15 000 / 15 001 ms edge), C1(d)/(e) (before / after the
   request) and C2(a) (the adapter's request time) each make one predicate the only cause.
5. **Today's loading cue already vanishes during the download.** `PhotoImage.tsx:46–51` swaps the placeholder for the
   `<img>` the moment the URL exists, and `lv7_c1b` cannot fail on that. "Photo drawer" in D23 is the Preview's photo
   row, which is the same `Dock`; `PhotoDrawer.tsx` has no image.
6. **The Mac already stamps each frame** (`live_view.rs:137` → header bytes 24..32). So pacing needs no Mac change,
   and the frame age needs only a clock offset. The `clock` text doubles as the visibility probe, because the browser
   hides WebSocket pings from the page.
7. **The drop at 12:40–12:42 in the log.** The phone was hidden (`hidden_ms=13293 drawn=0`). Its pongs slowed to
   3.5 s while its radio slept, then the Mac closed it idle. It came back with `closes=1006:6613:-` and
   `gap_ms_max=87624.0`. Hence the 3 s probe.
8. **Helper summary bug confirmed in the log** (e.g. log line 8388: `liveview.stats epoch=1 errors=3 fps=… frames=…
   repeats=…`, no window field). In the stub build `LiveRunner` never streams (`live_runner.cpp:146–150`), so the test
   reaches the merge through `stats_event_fields`, which `emit_stats` calls.
9. **The helper copy may be refreshed at every start** (the installed copy is re-signed, so its hash differs from the
   bundle's). Not verified on the work Mac. The new line shows it. Not changed.
10. **Changed earlier tests, named in advance.**
    - U1: the 11 `ExposureObserved` literal files (construction only).
    - U2: `lv6_c4b`, `lv6_c4c` and `lv9_c4d` (the placeholder now stays until `load`).
    - U3: `cr5_c7a` (three frames with one stamp delivered in the same instant cannot all be drawn under PB; it gets
      spaced stamps and a 150 ms advance, assertions unchanged) and `cr5_c6a` (the expected line gains
      ` age_ms_avg=- age_ms_max=-`).

## Choices made (the narrative states them)
- The late-report window is **15 s**: F16/F20's ~12 s plus a margin. A later report leaves the photo where it
  arrived, and the notice shows.
- **A known limit stays.** A shutter whose file never comes still takes its session's next file within 300 s (the
  FIFO rule of 10E). The notice shows it. Fixing it needs a new association idea and is recorded for later.
- The playout adds **at most 0.15 s**. The first frame after a hold shows at once, and after a stall the newest
  frame shows.
- The probe waits **3 s** after the screen comes back. A false alarm costs one quick reconnect.
- The sweep covers the download. A refresh of an already shown picture does not sweep. The reframe editor is
  unchanged.
- `client_stats` stays `v: 1`, with two optional age keys.
- The sweep's base is the phone's divider grey, or darker. The band is white at ≥ 90 %, about 1.4 s per pass.

## For the orchestrator
- **Launch:** `PSM_IMPLEMENTER=claude tools/pipeline/run_phase.sh phase CR6_right_shot_and_smooth_live` (CR5
  APPROVED, verified).
- **Work-Mac build after approval:** rebuild the helper with `tools/sidecar/build.sh --sdk …/CrSDK_v2.02.00_Mac` before
  `npm run tauri -- build`. The new `sdk.init … build=` then names the commit.
  - If it ends `-dirty` or reads `unknown`, the helper is not from the tree.
  - `camera.helper_copy state=refreshed|current` confirms the installed copy at the first start.
- **Stale rows in other documents, to fold** (master plan §8):
  - `master_plan_live.md` §5 CS5, PH5, PH6a (LV-D21 (1) look), PH7, and §4.6.
  - `docs/implementation/backlog.md`: the P57 late-match note (resolved by LR).
  - The book needs no fold beyond the two Book-pending rows CR6 adds in `01_product.md`: D23 already decides.
- **Counts.** CR6 has 12 criteria and 30 rows. Track totals are 6 milestones, 18 units, 65 criteria, 230 rows, from
  `grep` over the six plan files: 37 + 53 + 59 + 22 + 29 + 30.
