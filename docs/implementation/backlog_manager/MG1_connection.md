# Backlog: MG1_connection (reviewer notes; none of them blocks)

- **MG1 reviewer r1 (note): an incomplete setup also saves the tracking switch off, so "Nobody" → a photographer leaves tracking off.**
  - `WorkService::save` (`crates/core/src/services/work/mod.rs`) sets `enabled = false` whenever the key, `current` or
    `pause_reason` is missing after the merge (implementer assumption). `work_photographer_set(None)` therefore turns the
    switch off, and a later `work_photographer_set(Some(..))` does not turn it back on. Removing the current photographer
    from the list does the same. The plan asks for this only on key removal (C12(b)).
  - Why it matters: MC-MG11 §1 treats "the switch is off" (Off(Disabled)) and "no key, photographer or reason"
    (Off(NotConfigured)) as separate. MG3·C5(a) needs a "switch on, no `current`" state that cannot now be reached
    through the service (only by seeding `settings.json`). For the owner: picking Nobody in the header (MG2) over lunch
    and then picking a photographer leaves time tracking off until Settings → Manager's switch is turned on again.
    Route: orchestrator before MG3 is dispatched. Either keep the coupling (the narrative tells the owner; MG3·C5(a)
    seeds its fixture), or save `enabled` as the owner set it and let D report Off(NotConfigured).
- **MG1 reviewer r1 (note): Test connection's last answer is forgotten on any app rebuild.**
  - `WorkService.tested` lives in the service, and `build_work` runs on every `App::build`. A save of another Settings
    page rebuilds the App, and Settings → Manager's status falls back from "Connected" or "Key refused" to `configured`.
  - Why it matters: MG2's status pill would silently lose a "Key refused" after an unrelated save. Route: MG2/MG3 (keep
    the answer in `WorkRuntime`, which survives rebuilds, as `instance_id` does).
- **MG1 reviewer r1 (note): a wake-service transport error that is neither a timeout nor a connection error reads as `RateLimited`.**
  - `ManagerAdapter::wake_call` maps every `NetError` (including `Other`: a body that cannot be read, the transport's
    worker thread gone) to `WakeError::RateLimited`. AD.5 sends only "connection error or timeout" there and "anything
    else → Unavailable". (TLS failures surface as connection errors in reqwest, so they rightly retry.)
  - Why it matters: small. In MG4 a broken transport would keep the flow retrying every 5 s until the 15-minute "too
    long" instead of ending at once. Route: MG4 (one match arm), or record it as intended.
- **MG1 reviewer r1 (note): `--keep-db` (C16(c)'s parenthesis) is not exercised by `run.sh check`.** The code path
  exists (`manager_local.py`); nothing proves the database survives exit with it. Why it matters: a later try-out that
  relies on `--keep-db` could find its data gone. Route: MG9 (live check) or a later launcher touch.
- **MG1 reviewer r1 (note): `check`'s "`up` exited after SIGINT" also passes when the fallback `kill()` ended it.**
  `check.py` asserts only `returncode is not None` after `wait(timeout=90)` or `kill()`. Why it matters: a launcher that
  ignores Ctrl-C would still pass C16(c)'s first line (the database and process lines would still catch a leak).
  Route: a later launcher touch (assert the return code of the SIGINT path).
- **MG1 reviewer r1 (note): plan U4 step 3's `git -C ~/…/ManagerBeyo-app status --short` names a folder that is not a
  repository; Manager's repository is `ManagerBeyo-app/backend`.** `check.py` resolves the root itself. Why it matters:
  MG9's plan repeats the check. Route: orchestrator (fold into MG9's plan).
