# Manager live check (MG9; book 09D §14, §14.1, MC-MG13 §3)

Written by `tools/manager_local/run.sh live`: our backend (the real Manager adapter and
`ReqwestManager`, fake Capture One and fake shop) against the isolated local Manager on this Mac
(`psm_local_manager`, seeded with 09D §14.1's items). Production Manager, its wake service and
Shopify were never called. Manager's own records were read back between steps (`run.sh read --json`).

- Date: 2026-12-14 09:29 CET
- Manager commit: `be2465fb`
- Session Manager commit: `18bf2e7c`
- Result: **32 passed, 0 failed**

## Checks

```
- MG9·C2(a) a new instance per launch
  PASS  MG9·C2(a) each launch's first `set` has sequence 1 and is accepted
  PASS  MG9·C2(a) two different instanceIds own the activity in Manager, one per launch
- MG9·C5(b) search and pick
  PASS  MG9·C5(b) search PSMT → 5 hits
  PASS  MG9·C5(b) picking PSMT-01 links Manager's itemId and sets barcode PSMA-01
  PASS  MGCb·C5(a) after a crash the launch set takes back this Mac's own activity (takeOver true, applied, owner the new instance)
  PASS  MGCb·C5(b) after the relaunch PSMT-01 is booked without Track here
- MG9·C3(c) stopped in Manager
  PASS  MG9·C3(c) after a pause in Manager the next heartbeat is answered ended · changed_in_manager
  PASS  MG9·C3(c) no `set` from us for 3 heartbeats' worth of time with input
  PASS  MG9·C3(c) after Continue a `set` (takeOver true) is applied
- MG9·C1 the scripted day
  PASS  MG9·C1(a) after each step Manager's current activity is: task 01, task 02, task 01, non_task 01 (reason), non_task 01, nothing, nothing
  PASS  MG9·C1(a) publish 01 succeeded and the outbox delivered its completion (completed)
  PASS  MG9·C1(a) keep working: 2 heartbeats, both accepted (unchanged); the quit sent nothing
  PASS  MG9·C1(b) PSMT-01: Photography step done, working records for psm-test with time > 0, task ready
  PASS  MG9·C1(b) PSMT-02: a Photography step added and started, paused at the switch
- MG9·C2(b) a retried set is harmless
  PASS  MG9·C2(b) the retry carries the same bytes and Manager answers unchanged or stale_ignored
  PASS  MG9·C2(b) exactly one working record started for that change
- MG9·C3(a) no task, unknown item
  PASS  MG9·C3(a) PSMT-04: task work → 409 NO_PHOTOGRAPHY_TASK; our next set is non_task, Manager's current non-task with the reason
  PASS  MG9·C3(a) PSMT-99: task work → 404 ITEM_NOT_FOUND; our next set is non_task, Manager's current non-task with the reason
- MG9·C3(d) another Mac
  PASS  MG9·C3(d) the first instance's next heartbeat gets 409 INSTANCE_SUPERSEDED; its state Superseded
  PASS  MG9·C3(d) Track here takes it back (set takeOver true, applied; this instance owns it)
- MG9·C3(b) can't tell which item
  PASS  MG9·C3(b) PSMT-01 with PSMA-02 → 409 ITEM_REF_CONFLICT; our non_task without item, `photographing PSMA-02`, accepted
- MG9·C5(a) correction
  PASS  MG9·C5(a) PSMT-05 before its publish → NO_RECORDED_TIME (no_time)
- MG9·C4 the completion mark
  PASS  MG9·C4(a) PSMT-05 published from an instance that never tracked it: markTimeInaccurate true; step done and marked
  PASS  MG9·C4(b) PSMT-03 (paused) published from the second instance: markTimeInaccurate false; step done, not marked
  PASS  MG9·C4(c) republish PSMT-01 from the second instance → already_completed; still not marked
  PASS  MG9·C5(a) PSMT-01 corrected twice → marked, then already_marked
  PASS  MGCc·C11(a) Manager's sku lookup holds PSMT-01 in any case and not the prefix PSMT-0
  PASS  MG9·C6(b) the host guard: every call went to 127.0.0.1
  (82 calls through the host guard, 0 elsewhere; 14 s)
- MG9·C6(b) production untouched
  PASS  MG9·C6(b) the run ended normally (no call refused by the host guard)
  PASS  MG9·C6(b) Manager's repository status is empty before and after
  PASS  MG9·C6(b) psm_local_manager was dropped
- MG9·C6(a) the evidence
  PASS  MG9·C6(a) the evidence lists every row with PASS/FAIL, the date and both commits; no key, no worker id
```

## How the run acts

- The photographer is `psm-test`, picked from Manager's own list, with the pause reason
  `Product photos`, as Settings → Manager is filled in by hand. Three app instances (three
  data folders, three launches) stand for this Mac, "another Mac" and a third one for C3(b).
- Our clock is a test clock moved forward by the run (heartbeats every 60 s of it); Manager's clock
  is real, so the whole run takes well under Manager's 3-minute heartbeat expiry.
- "In Manager" (C3(c)): `run.sh pause PSMT-01 psm-test` pauses the step through Manager's own
  step command (`transition_step_state`), as a manager would in Manager's app.
- C2(b): the run's transport sends the `set`, lets Manager apply it, then reports a timeout to
  the app instead of the answer; the app retries the same bytes (after its wake flow).
- C5(a), PSMT-05: the app stores Manager's step reference only from accepted task work, a
  completion or a correction, so a never-worked, unpublished item has none and its correction is
  not offered. The run stores the reference an `open` status read returns (MC-MG13 §2) before
  pressing the correction; everything after that is the app's own path.
