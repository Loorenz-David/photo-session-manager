---
plan: MG1_connection
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-11
actor: opus (pipeline-reviewer)
---
# Handoff: MG1_connection, review r1

**Verdict: APPROVED_WITH_NOTES.** All 48 rows (C1–C18) have a test at their boundary that fails on a wrong outcome.
Review mode is green, and the launcher check is 36/0 on the reviewer's own run. H1–H8, the secrets rule and the
no-live-services rule hold. No B1–B4 finding. There are 6 notes in `docs/implementation/backlog_manager/MG1_connection.md`
(the plan's named notes file). One note has a product consequence and goes to the owner through the narrative's
"Choices made for you": an incomplete setup saves the tracking switch off, so "Nobody" followed by picking a
photographer leaves tracking off.

## ⚠ OWNER DECISIONS REQUIRED (0)
none. The switch coupling is an implementer assumption that does not contradict 09D. The narrative tells the owner
what to say to change it, and backlog note 1 routes it to the orchestrator before MG3.

## Gate
- The Tracker line read `IMPLEMENTED`.
- The checkpoints `4ba7a8f0`, `05cdf4e2`, `73f6287d`, `a25c92cc`, `e297f862` and the close commit `b61a13fc` are in
  `git log`.

## Verified correct
- **Perimeter.**
  - `git diff --stat 4ba7a8f0^ e297f862` gives 43 paths, exactly the handoff's "Files changed" list (code, tools,
    guide).
  - The close commit adds the plan (Tracker line and Review log) and the implementer handoff.
  - No existing test file changed. Declared additions only: `collect_commands!`, the `TauriEvents` arm, `CLASSES` and
    `Settings.work_tracker`.
- **Checks** (reviewer run, code tree `e297f862`, one cargo command at a time):

  | Command | Result |
  |---|---|
  | `cargo test -p psm-core --lib work` | 9/0 |
  | `cargo test -p psm-integrations --lib work::` | 1/0 |
  | `cargo test -p psm-testkit --test suite -- manager::` | 31/0 |
  | `cargo test -p psm-desktop --lib` | 154/0 |
  | `cd apps/desktop && npx vitest run src/lib/query` | 25/0 |
  | `tools/manager_local/run.sh check` | 36 passed, 0 failed (Docker up, 13 s) |

  The implementer's closing-gate stamp (workspace, clippy, fmt, typecheck, `npm test`) stands: the tree is unchanged
  since it was taken.
- **Read checks (plan Review mode).**
  - `X-API-KEY` appears only in the adapter (`work/manager/mod.rs:86`), its transport unit test and the fake.
  - The only `Policy::` in `transport.rs` is `none()`.
  - No contract field name or code outside `wire.rs`, except the header name `X-Beyo-Activity` in the adapter's
    `mod.rs` (same adapter folder, master plan AD.2).
  - Core has no contract word: C4(c) covers the three core files, and the reviewer grepped `services/work/mod.rs` and
    `events.rs` too.
  - Manager's repository `ManagerBeyo-app/backend`: status empty, HEAD `944cb02c`.
- **Rows.**
  - **C1–C4 (pure helpers):**
    - `item_ref` trims, then omits values that are empty or over 128 characters (character count).
    - `search_text` requires 3…128 characters.
    - `set_retry_delay_s` gives 1·2·4·8·16 and then 30.
    - `outbox_backoff_ms` doubles from 1000 and caps at 600000.
    - `unlinked_description` uses the barcode, or the SKU when the barcode is blank.
    - C4(c) splits each word into two literals, so the test file never matches itself.
  - **C5 (`wire::classify`, the AD.3 table, in order):**
    - 502–504 → Asleep, before the body is read.
    - 401 → Refused.
    - 3xx → `BadReply("redirect")`, before any parse.
    - Other 5xx → `Server`.
    - 200 needs `ok:true` and `data`.
    - A 404 whose body is only `{"detail":"Not Found"}` → NotDeployed.
    - A 422 without `ok` → InvalidRequest.
    - A 404/409/422 envelope → the code before the first `:`.
    - Everything else → BadReply.
    - C5(c) sends all 13 codes through `put_activity`, one call each.
  - **C6 (headers and redirects):**
    - The key is read from the secrets on every call and attached only under `<server>/`.
    - Wake calls carry only `Accept`.
    - The real-socket test asserts that the 307 comes back. If the redirect were followed, the destination (accepting,
      never answering) would leave the request hanging until the timeout, and the test would panic. So the test fails
      on a wrong policy.
  - **C7 (bodies):** compared as whole JSON. The heartbeat keeps the `activity: null` key. The published body without
    an item has no `item` key.
  - **C8 (wake answers, AD.5):**
    - 200 or 202 → parsed; `version` ≠ 1 or an unknown `state` → Unknown.
    - 429, 5xx and transport errors → RateLimited.
    - 403/404 → `Refused(status)`.
  - **C9 (`checked_server`):** checks the scheme, the loopback host (`[::1]` comes back bracketed from `host_str`), the
    path, the query, the fragment and the user info.
  - **C10 (hours):** computed in `chrono_tz::Europe::Stockholm` only. The reviewer re-derived all six instants,
    including both DST Sundays. C10(c) sets `TZ`, so a `Local`-based implementation would fail it.
  - **C11–C15 (`WorkService`):**
    - It merges, then validates idle minutes, then the switch.
    - The address is refused in `SettingsFileSlot::write` before `settings.json` is opened, so C11(c) proves nothing
      is saved.
    - The key goes through a second `RedactingSecrets`.
    - C12(a) captures the log *unredacted*, so a leaked key would show.
    - Test connection is `background`. The lists are `user`, make no `/system` call, and make no call at all without a
      key.
    - C15(c) has zero fake calls and the same photo and search outcome as an app without Manager.
  - **Desktop:**
    - The 8 commands are thin (`spawn_blocking` → service).
    - The bindings are regenerated. `WorkSettingsPatchDto_Deserialize` keeps every field optional, so a save from the
      window without `current` never clears the photographer.
    - `services/work.ts` wraps all 8 commands.
    - `CLASSES`: READ `workSettingsGet`; ON_DEMAND `workTest`, `workWorkers`, `workPauseReasons`; ACTION the 4 writes.
  - **C16–C18 (launcher):**
    - `check.py` asserts real outcomes: exact usernames, status/stepState pairs, the 404/409 codes, the item type and
      major category, the process names under `up`, the phases in order, the database gone after exit, and Manager's
      repository status equal before and after.
- **Assumptions** (handoff §Assumptions), read against 09D §4, card 1, MC-MG11 §1, MC-MG14, MC-MG16 and the master plan
  D1/D2:
  - None contradicts the intention.
  - C15(c) compares against `with_fake_shop()` instead of `new()`. That keeps the row's intent (an app that can
    receive a photo).
  - The switch coupling is the only assumption with a product consequence (note 1).
- **Guide:** `02_architecture`, `03_rules_and_principles`, `04_change_impact` and `05_working` are updated as the plan
  lists. No stale row for the changed area.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
All six are in `docs/implementation/backlog_manager/MG1_connection.md`.
1. **The switch is coupled to the key, the photographer and the reason.**
   - The implementer's assumption saves `enabled=false` whenever any of the three is missing. So `photographer(None)`
     followed by `photographer(Some)` leaves tracking off.
   - MC-MG11 §1 keeps Off(Disabled) and Off(NotConfigured) apart. MG3·C5(a)'s "switch on, no `current`" state is
     unreachable through the service.
   - Route: orchestrator, before MG3 (keep it and seed the MG3 fixture, or decouple).
2. **Test connection's last answer (`WorkService.tested`) is lost on every `App::build` rebuild.** Route: MG2/MG3 (keep
   it in `WorkRuntime`).
3. **`wake_call` maps `NetError::Other` to `RateLimited`;** AD.5 says Unavailable for anything other than a connection
   error or a timeout. Small. Route: MG4.
4. **`--keep-db` is not exercised by `check`.** Route: MG9 or a later launcher touch.
5. **`check`'s "exited after SIGINT" also passes after the fallback `kill()`.** Route: a later launcher touch.
6. **The plan's `git -C ManagerBeyo-app` is not a repository** (`backend` is). Route: fold into MG9's plan.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 switch coupling | orchestrator before MG3 dispatch (MG3·C5(a) fixture or decouple); owner told in the narrative |
| 2 Test answer lost on rebuild | MG2 (status pill) / MG3 |
| 3 wake `Other` → RateLimited | MG4 |
| 4 `--keep-db` unproven | MG9 |
| 5 SIGINT exit check | a later `tools/manager_local/` touch (MG9) |
| 6 Manager repo path | MG9 plan |

## Lessons for the plans
- **C3(b):** the row lists 12 outputs for 11 inputs. The implementer checked 1..=12, which is correct.
- **MG3·C5(a):** the row assumes a "switch on, no photographer" state. After MG1 that state is reachable only by
  seeding `settings.json`. Name how the fixture is made, or settle note 1 first.
- **C16(c):** a parenthetical option inside a row ("`--keep-db` keeps it") reads as part of the outcome but was not
  given an input. Give options their own row or leave them out.

## Mutation-probe declaration
- No production file, test file or database was edited by the reviewer.
- Running `run.sh check` created and dropped `psm_local_manager` on the local Postgres. It is gone after the run (C16(c)
  PASS).
- It refreshed `~/.psm-local-manager/` (`up.json` is removed on exit; the `key` file was already there).

## Write perimeter (this session)
- `docs/implementation/plans/MG1_connection.md`: the Tracker line, and the Review log entry "review r1".
- `docs/implementation/backlog_manager/MG1_connection.md` (new).
- `docs/implementation/narratives/MG1_connection.md`.
- This handoff.
- Nothing committed (the runner commits).
