# Manager API — live evidence

Source contract: `docs/integration-manager-application/` (contract v2, story, wake addendum v1). This file records
what the live Manager answered; the contract stays the authority. **The repo is public: no worker names, ids, item
data or keys are recorded here**, only status codes and shapes.

## Read-only check — 2026-12-11, Fri 18:08 Europe/Stockholm (inside the always-awake hours)

Key read from the macOS Keychain (service `psm-manager-api-key`), sent in `X-API-KEY` from a shell on the dev Mac,
with `X-Beyo-Activity: background` on every call (so none counted as activity). Base
`https://api-manager.beyoworkaroundtheclock.com/api/v1`.

| Call | Answer | Matches |
|---|---|---|
| `GET https://manager.beyoworkaroundtheclock.com/system/status` (no key) | 200 `{version: 1, state: "READY", phase: null, retry_after_seconds: 30, estimated_remaining_seconds: null}` | wake §3.4 (note: `retry_after_seconds` was 30 when READY; it is only used while STARTING) |
| `GET /photography/workers` | 200, `{ok, data: {workers: [1× {workerId, username}]}, warnings: []}` | contract §5.2. One photographer in the section today. |
| `GET /photography/pause-reasons` | 200, 14 reasons `{pauseReasonId, name, requiresDescription, imageUrl}` | §5.3 |
| `GET /photography/pause-reasons?workerId=<the one>` | 200, 9 reasons (per-worker restriction applied) | §5.3 |
| `GET /photography/workers/<id>/activity` | 200, ActivityState with every field null (nothing running, nothing ended) | §6.7 |
| `GET /session-manager/items/search?q=PSMT` | 200, `items: []`, `truncated: false` (an empty answer is a 200) | §5.1 |
| `…search?q=ab` | 422 `INVALID_REQUEST` | §5.1 (3-character minimum) |
| `…search?q=T3-` | 200, 10 items, `truncated: true`; item keys `articleNumber, canHaveUpholstery, itemId, itemType{id, majorCategory, name}, match{field, kind}, previewImage{heightPx, url, widthPx}, sku, upholstery` (null on the first hit); `match: {field: "sku", kind: "prefix"}` | §5.1 |
| `GET /photography/items/status?itemId=<first hit>` | 200, `{status: "addable", completedBefore: false, photographyRef: null, stepState: null, taskState: "ready"}` | §5.4 |
| `…/items/status?sku=PSMT-99` | 404 `ITEM_NOT_FOUND` | §5.4 |
| wrong key, no key | 401 `{"ok": false, "error": "Unauthorized."}` both | §3 |
| `GET /photography/nope` | 404 `{"detail": "Not Found"}` (the "not deployed" body) | §2 |

The scripts are not kept in the repo (they read the Keychain); they printed shapes only.

## Local Manager — 2026-12-11

Manager's backend (`ManagerBeyo-app/backend`, `main` at `944cb02c` "Session Manager calls keep production awake; wake
addendum") runs on the dev Mac: Postgres and Redis in Docker (healthy), the app from `app/.venv`. Its contract
simulator, `python -m scripts.session_manager_simulator` from `app/` (own database `beyo_sm_simulator`, own server,
key and Redis prefix, database dropped afterwards), ran every fast scenario: **55 passed, 0 failed** — canonical flow,
switch to published, READY item, published with open step, retry after timeout, second tablet, no-task fallback,
historical steps, worker-app work running, identifiers (article number, case, conflict), unknown item, normal close,
mark after complete. Not run yet: `--crash` / `--with-workers` (the sweeper, ~5 min). The local `.env` has no
Session Manager key of its own; the simulator sets one for its server.

## Inventory probes — 2026-12-11 (09D §10A)

Run by the mechanism inventory on the dev Mac against Manager `main` at `944cb02c`, through Manager's own simulator
machinery (its isolated database `beyo_sm_simulator`, its own server, key and Redis prefix; the database dropped
afterwards; nothing in Manager's repo edited or staged). A throwaway script outside both repos registered four extra
scenarios into the simulator's table and ran only them:
`cd …/ManagerBeyo-app/backend/app && source .venv/bin/activate && python /tmp/psm_probe_09d/probe_09d.py --only
p1_late_takeover_retry p2_republish_mark_tracked p3_heartbeat_after_leave p4_launch_nothing_vs_owner`.
Outcomes only (no ids):

| Probe | Calls | Answer | Consequence |
|---|---|---|---|
| P1 late takeover retry | instance 1 `set` seq 1 `takeOver` (task A) → instance 2 `set` `takeOver` (task B) → instance 1 re-sends seq 1, same body | 200 `started`; 200 `switched`; **200 `switched`, owner = instance 1** | Contract §6.2 says `stale_ignored` ("≤ the last one seen from this instance"); Manager checks the sequence only for the owner (`set_worker_activity.py` `_apply`). A late retry from a forgotten Mac takes the time back → 09D MC-MG11 §5 (60 s takeover window, R-MG4). |
| P2 republish mark | `set` task A → heartbeat → `complete` with the reference, `markTimeInaccurate: false` → `complete` without a reference, `markTimeInaccurate: true` | `completed`, not marked; **`already_completed`, `timeMarkedInaccurate: true`, the same (tracked) step** | Without a reference Manager falls back to the latest completed step and marks it (`complete_photography.py`, as contract §7 says "also applied on `already_completed`"). A republish from a Mac that never tracked the item marks real time → owner card I1. |
| P3 heartbeat after leave | `set` task → `set` null → heartbeat (owner) | 200 `ended`, `activity.ended` null | `ended` without a reason; 09D MC-MG11 §7 handles it. |
| P4 launch reconciliation vs another owner | instance 2 records task A; a new instance sends `set` null, `takeOver: false` | 409 `INSTANCE_SUPERSEDED`; instance 2's heartbeat then 200 `unchanged` | The launch `set` never disturbs another Mac (09D §6.5). |

Not probed (no local wake service; covered by stubs in our suite, 09D §14): the wake flow. Not probed here: the
3-minute sweeper (`--crash --with-workers`, ~5 min), already in the simulator's own scenario list.

## Live writes — owed

Against a local Manager seeded with `PSMT-01…05` and test photographers (book `09D` §14.1), before merge; staging
optional.
