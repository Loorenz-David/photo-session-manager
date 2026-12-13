---
plan: tape
role: plan
round: 1
state: DONE
owner_cards: 0
date: 2026-12-12
actor: opus (pipeline-planner)
---
# Planning of the measuring tape track (10I), round 1: handoff

DONE. Gate passed: `intention.md` RATIFIED; 10I header "RATIFIED 2026-12-11 (owner; changelog D38), inventory done
2026-12-12 (D40)"; D40 ratified 2026-12-12 under the owner's delegation; the inventory handoff has 0 cards. The track is
planned as 5 milestones (14 units, 57 criteria, 218 rows; counts derived from the plan files by
`grep -cE '^\| MT[0-9]·C[0-9]+\([a-z]\)'` and distinct `MT<n>·C<k>`), executable without a question. Nothing committed,
no code changed, the book not edited.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner before the build. Everything the book leaves open is a delegated choice (`master_plan_tape.md`
§6 and each plan's Delegated choices), each one sentence in a narrative's "Choices made for you". The one thing the
owner does is the morning hardware check (M-MT5, MT5's Manual try-out), which is operational, not a decision.

## Files written (write perimeter; all new, all documents)
- `docs/implementation/master_plan_tape.md`
- `docs/implementation/phases_tape.txt`
- `docs/implementation/STATUS_tape.md`
- `docs/implementation/plans/MT1_tape_and_run.md`, `MT2_mac_measuring.md`, `MT3_phone_api.md`,
  `MT4_phone_measuring.md`, `MT5_reekon_adapter.md`
- `docs/implementation/narratives/MT1_tape_and_run.md`, `MT2_mac_measuring.md`, `MT3_phone_api.md`,
  `MT4_phone_measuring.md`, `MT5_reekon_adapter.md` (drafts; the reviewer rewrites each at approval)
- this handoff
- Outside the repository: a scratch crate `/tmp/psm_btle_probe` (to check that `btleplug = "=0.13.5"` resolves; it
  needs the network). It is still there: deleting it was refused by the session's permissions. It is harmless and
  can be removed with `rm -rf /tmp/psm_btle_probe`.
No code, no `Cargo.lock`, no book, no other role's file, no tracker row of another track. No archgraph in this
repository.

## Phase map (five plain lines per milestone)
**MT1_tape_and_run** — backend; default implementer; difficulty high; 4 units, 20 criteria, 95 rows.
- Builds the tape's port and service (repeats dropped, the 2-second sync window, statuses, Health), the fake tape.
- Builds the one measuring run: arming, joining, closing, steps, the acceptance table, the half-second pause, choosing, typing, Done.
- Builds the writes (whole cm rounded up, undo per reading), list steps and their count, the count field setting, the tape setting.
- Builds the Mac commands and events, the run holder that survives a settings save, the development tape (`PSM_DEV_TAPE=1`).
- The owner can try: nothing on screen; `cargo test -p psm-testkit --test suite -- tape::` is green.

**MT2_mac_measuring** — screens; `implementer: fable`; 3 units, 13 criteria, 42 rows.
- Builds the **Measure** button in the product form (and the Dimensions strip) and the popup from the owner's design.
- Properties first, then Dimensions: the drawing zoomed to the line, the list, the current card, the Type field, the count question, Done.
- The ⋯ tape menu (status, battery, Reconnect tape); a debug-only dashed "Press tape" button.
- Settings › Tape (pick/forget) and the Count field in Settings › Dimensions; the Health name.
- The owner can try: measure an item on the Mac by typing, and with the development tape, in a scratch library.

**MT3_phone_api** — backend; default implementer; 2 units, 8 criteria, 25 rows.
- Builds the phone routes for the run and the tape state, and the two socket messages.
- Phone views with the 60-second rule; request ids applied once; `run_changed` refusals (409).
- The phone's Properties read and writes; the drawing and its lines for the phone.
- The hello feature `measuring`.
- The owner can try: nothing on screen; its tests are green.

**MT4_phone_measuring** — screens; `implementer: fable`; 2 units, 8 criteria, 25 rows.
- Rebuilds the phone's Fill item properties page from the owner's design: Properties, then Dimensions.
- The stage drawing, the card, the list, typing by the phone's keypad, the count question, notices.
- The Measuring tape drawer (status, battery, Reconnect tape).
- Done returns to the session's photos; Mac and phone stay on the same step.
- The owner can try: measure from the phone, with the Mac's development tape pressing.

**MT5_reekon_adapter** — backend; default implementer; difficulty high; `projection: yes`; 3 units, 8 criteria, 31 rows.
- Builds the REEKON byte decoder and advert reader on fixtures derived from the SDK facts (the projection's focus).
- Builds the reconnect policy (pure, over the clock) and the adapter's connect sequence on a scripted Bluetooth link.
- Lazy Bluetooth (no prompt without a chosen tape), the macOS usage text, binding the adapter in the app.
- A Terminal hardware check `psm-tape-check` that uses the same tape code; needs the network once for btleplug.
- The owner can try: the morning hardware check with the real T1M (M-MT5), then measure in the app.

## Estimated size
About 6.5–8.5 hours of runner time if nothing stops: MT1 ~2.5 h (the largest: 95 rows, high), MT2 ~1.5 h, MT3 ~1 h,
MT4 ~1 h, MT5 ~1.5–2 h (plus its projection session), each including its review and, if needed, one fix. A cut after
MT2 already gives a usable Mac popup with typed entry.

## Process deltas (all in `master_plan_tape.md` §3)
- Milestones of units (flow §10) as the owner asked: one runner phase per milestone, units ≤ 8 criteria, a
  `CHECKPOINT (not approved):` commit per unit, one review, one fix budget, one narrative per milestone.
- Implementers: fable on MT2 and MT4; runner default on MT1, MT3, MT5.
- Projection only on MT5; difficulty high on MT1 and MT5.
- No Bluetooth in any session: the suite binds `FakeTape` and (MT5) `ScriptedLink`; the adapter creates its Bluetooth
  manager lazily; the check binary is run only with `--help` by sessions.
- Layout is not a criterion; the reviewer reads CSS against the design files.
- Shared registries (events, errors, settings keys, command lists, suite `main.rs`, read guard, keys, bridge, Health
  names, phone `FEATURES`) are edited append-only, so the merge with the Manager track (09D, approved on its own
  branch and touching the same registries) is mechanical. No change to `App::build`, `App` fields or
  `SettingsSetContext` fields.

## Findings beyond the book (recorded in `master_plan_tape.md` §10; none changes semantics)
1. The run holder lives outside `App` and resolves the App's current handles per action (the phone server's
   `HandlesFn` pattern), so an App rebuild is invisible to it with no change to `App`.
2. The holder's event observer must queue, never lock: the run's own write emits `SessionChanged` while it holds the
   run lock.
3. `received_at` is stamped at the sink and only `pump()` processes, which makes "before arming" and "before ready"
   (acceptance rows 3 and 10) decidable on `ManualClock`.
4. Health is per App (`App::build` makes a new `HealthService`): the runtime re-applies the `tape` entry after a
   rebuild (MT1·C16(e)).
5. The phone's action answers get the session feed's `rev` written at the top level by `routes.rs` `with_session`, so
   the measuring snapshot is nested under `measuring` in action answers (GETs return it bare).
6. The snapshot's step gains `drawing: {view_id, view_name, line_id} | null` (additive to MC-MT11) so both screens can
   name the view and highlight the line; the phone needs two drawing routes because it cannot read the Mac's files.
7. No code path changes a session's item today; the `item_changed` closing row rewrites it by SQL in the test, as other
   suites read the database directly.
8. `btleplug = "=0.13.5"` resolves only online (`bluez-async`, Linux-only, is not in the local index): MT5 stops
   BLOCKED if the network is unreachable.
9. A Terminal-run Bluetooth check could be refused by macOS without a usage text, so the check binary embeds a minimal
   Info.plist (MT5·C8(b)).

## Notes for the orchestrator
- Start with `tools/pipeline/run_phase.sh phase MT1_tape_and_run` (the phases are in `phases_tape.txt`, not
  `phases.txt`).
- MT5's projection: anything but `PROJECTED_CLEAN` stops the runner (exit 10); amend `master_plan_tape.md` or the MT5
  plan, never the decoder's facts (they are the book's S-facts).
- After MT5 is approved: push, open the PR; record the owner's hardware check in `evidence/reekon_t1m.md` §Probes
  before merging.
