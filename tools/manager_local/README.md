# The local Manager (MG1·U4; book 09D §14)

An isolated copy of Manager running on this Mac, so Session Manager can be tried against a real Manager
without touching production. It reuses Manager's own simulator machinery
(`scripts/session_manager_simulator.py`) and **never edits Manager's repository**.

**Production is never touched.** The launcher refuses to start unless `DATABASE_URL` points at localhost,
it uses its own database (`psm_local_manager`), its own API key and its own Redis prefix, and its wake stub
answers on `127.0.0.1`. Nothing here calls production Manager, its wake service or Shopify.

## What it needs

- Manager's backend at `~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app` with its `.venv`
  (or set `PSM_MANAGER_APP` to the `backend/app` folder).
- The local Postgres and Redis that Manager's `.env` points at (Docker: `app-postgres-1`, `app-redis-1`).

## Commands

| Command | What it does |
|---|---|
| `tools/manager_local/run.sh up [--port 8765] [--wake-port 8766] [--keep-db]` | Creates `psm_local_manager`, migrates it to head, seeds the test data, then starts the server on `http://127.0.0.1:8765`, the workers (the sweeper) and the wake stub on `http://127.0.0.1:8766`. Runs in the foreground. Ctrl-C stops everything and removes the database (`--keep-db` keeps it). |
| `tools/manager_local/run.sh key` | Copies the local Manager's API key to the clipboard (paste it into Settings → Manager → API key). Nothing is printed. The key lives in `~/.psm-local-manager/key` (mode 600), is made once and stays the same between runs. |
| `tools/manager_local/run.sh sleep` | Makes the running local Manager "fall asleep": its server stops and the wake stub answers `SLEEPING` until something calls `POST /system/wake`. |
| `tools/manager_local/run.sh read [SKU…]` | Shows Manager's own records of the test items: task state, step states, working records (count, minutes, who has one open), and per test photographer the open non-task declaration and the last heartbeat. |
| `tools/manager_local/run.sh check` | The launcher's self-check (plan rows MG1·C16–C18). It starts `up` on free ports, runs the checks and stops it, then prints `N passed, M failed`. Refuses to run while an `up` is running. |
| `tools/manager_local/run.sh live` | Runs the MG9 scripted day through Session Manager's real Manager adapter against an isolated local Manager, reads Manager's records, drops the database, and writes `docs/intention/evidence/manager_live_check.md`. Refuses non-loopback hosts. Requires the local Postgres and Redis. |
| `tools/manager_local/run.sh read --json [SKU…]` | Prints the same local records as one marked JSON line for the live check. |
| `tools/manager_local/run.sh pause SKU USERNAME` | Pauses that photographer's working Photography step through Manager's own service code; used by the live check to model a manager's action. |

## Pointing the dev app at it

Settings → Manager: server address `http://127.0.0.1:8765`, wake address `http://127.0.0.1:8766`
(plain `http` is accepted only for localhost), API key from `run.sh key`.

## The test data (09D §14.1)

- Photographers `psm-test` and `psm-test-2` (Photography section), each with the pause reason `Product photos`.
- `PSMT-01` (`PSMA-01`): an Armchair (`seat`) with an upholstery. Its task's only open step is Photography, pending.
- `PSMT-02` (`PSMA-02`): a Sideboard (`wood`). Its task is READY, all steps done, no Photography step.
- `PSMT-03` (`PSMA-03`): no category. Its task is in work with an open Restoration step and no Photography step.
- `PSMT-04` (`PSMA-04`): no task.
- `PSMT-05` (`PSMA-05`): a task with a pending Photography step, never started.

All names and values are made up.
