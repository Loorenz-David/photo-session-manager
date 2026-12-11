# 09D — Manager: finding items and the photographer's time

**Status: RATIFIED** (owner David Loorenz, 2026-12-11: "local it is. approved"; chapter 16 entry E31). Cards 1–9
answered (§16); read-only live check done, live writes against a local Manager (§14). Next: the mechanism inventory.
Owner David Loorenz. Shaper Claude. Branch `feature/manager-integration` (worktree
`../Photo-Session-Manager-manager`).

Source of the external contract: `docs/integration-manager-application/` (Manager owner, published 2026-12-11):
`SESSION_MANAGER_INTEGRATION_v2_20261211.md` (**the contract**, never edited; a change ships as v3) and
`SESSION_MANAGER_INTEGRATION_STORY_20261211.md` (a day in the studio, explanatory), and the addendum
`SESSION_MANAGER_WAKE_AND_ACTIVITY_v1_20261211.md` (**"wake §n"**: Manager's server sleeps; the `X-Beyo-Activity`
header and the wake flow; it changes nothing in the contract). That contract is the authority on
Manager's API; this chapter is the authority on what Session Manager does with it. Where this chapter quotes the API
it names the contract section as "contract §n".

## 1. Outcome

Manager is the owner's operations application: it owns tasks, the Photography working section, worker time and item
costs. Until now a piece could only be photographed after Manager had created its Shopify product. With this chapter:

- **Session Manager finds the piece in Manager.** The New session search also shows Manager's items (from three typed
  characters, by SKU or article number), with Manager's category, upholstery and a preview photo to recognise it. The
  photographer picks one and shoots; the Shopify product is created at the first publish, as for any local item.
- **Session Manager tells Manager, moment to moment, which piece the photographer is working on**, and whether it is
  first-time photography (the piece was never published) or work on an already-published piece. Manager turns that
  into its own step starts, pauses, resumes, clock-ins and time records. Session Manager never learns how.
- **After every successful publication Session Manager tells Manager the Photography work is done**, durably (it
  survives a crash or a lost network), and says whether the time Manager holds for it is real.
- **Photography never depends on Manager.** No key, Manager down, Manager not deployed, the network gone: the app
  shoots, finds items elsewhere and publishes as today, and shows that time tracking is off.

## 2. What exists today (grounding)

| Fact | Where |
|---|---|
| No accounts: one person at a time uses the app on a Mac; two Macs (studio/dev, work), each with its own database; no server. | guide `01_product.md`; book `03` |
| New session search covers the shop and this Mac's items by title, SKU or barcode (`items_search`, `items_search_shop`); a shop hit is adopted (`item_adopt`), a new item is created locally (`item_create`). | `psm_integrations::session_actions`; book `05B` |
| An `Item` has `sku`, `barcode`, `item_type`, `origin` (`linked` / `local`) and `item_links` rows (`integration`, `external_id`). | `crates/core/src/domain/item.rs` |
| The **active session** (camera target) is the session open on screen; a visit (09B) keeps the shot session; the Sessions page, Settings and Health have none. Opening/leaving goes through `session_activate` / `session_deactivate`, also from the phone (10J, CR23). Archived and shop-only items (10H) open in the workspace without becoming the active session (`remote_item`). | `features/conversations/visit.ts` `captureTarget`; guide `02_architecture.md` §Capture target switches |
| A local item's first publish creates the Shopify product as **DRAFT** with `sku` and `barcode` (`item_create_stocked`); the pricer activates it later in Pricing. A session records `published_at` and `published_seq` when a publish run succeeds. | `crates/core/src/ports/commerce.rs`; `domain/session.rs`; book `07` |
| Secrets live behind the `secrets` port (macOS Keychain); Pricing's key (09B §4) is the pattern. | `crates/core/src/ports/secrets.rs` |
| Settings pages use the Settings kit and shell (08E). | book `08E` |

## 3. Vocabulary and boundaries

- **Worker** — a person in Manager who may be booked time; here, a photographer. Identified by Manager's opaque
  `workerId`.
- **Activity** — what a worker is doing *now*, as Session Manager tells it: nothing, **task work** on an item
  (contract `photography_task`: the piece was never published) or **published-item work** on an item (contract
  `non_task`, booked under one configured pause reason).
- **Item reference** — the identifiers sent to name a piece: Manager's `itemId` when known, the `articleNumber`
  (= our `barcode`) and the `sku`. Always every identifier we have (contract §4.1).
- **Completion** — "the Photography work on this item is done", sent after every successful publication.
- **Architecture (01, 11, H7, H8).** Core gets two platform-neutral ports: an **item supplier** (search by typed text;
  Manager is one supplier, the shop another) and a **work tracker** (set activity, heartbeat, read activity, complete,
  mark time inaccurate, list workers, list pause reasons, item status). Core words: *worker, activity, task work,
  published-item work, completion*. No Manager names, ids' prefixes or error codes in core; the Manager adapter lives
  in `integrations` and maps contract codes to core outcomes. Tauri commands stay thin. All calls go from the Rust
  backend (the contract forbids the browser: CORS refuses `X-API-KEY`).
- **The transitional surface.** `/session-manager/items/*` will be replaced by Central Domain (contract §0). It sits
  behind the item supplier only; nothing from its answer except the item reference reaches the work tracker.

## 4. Connection and settings

**Settings → Manager** (a new page in the Settings shell, 08E):
- **Server address**, prefilled `https://api-manager.beyoworkaroundtheclock.com` (https only; calls go to `…/api/v1`),
  and the **wake address**, prefilled `https://manager.beyoworkaroundtheclock.com` (wake §3.1; never sent the key).
- **API key**, pasted by the owner, stored in the Keychain, shown masked; never logged, never sent to the window.
- **Test connection**: reads `GET /photography/workers` (`background`); answers "Connected", "Key refused" (401),
  "Manager is not ready yet" (404 `Not Found` body, contract §2), "Starting Manager…" (asleep: the owner is waiting,
  so it wakes, §6.7), or the network error.
- **Photographers**: who may be named as the photographer on this Mac, each linked to a Manager worker from
  `GET /photography/workers` (username shown). See card 1 for how the person shooting is chosen.
- **Published-item work is booked as**: one pause reason picked from `GET /photography/pause-reasons` (the list for
  the selected photographer). Stored as its id; the name is shown.
- **Time tracking on/off** (on once a key, a photographer and a reason are set).
- **Look** (card 7, owner 2026-12-11): the page is composed from the Settings kit (`components/settings-kit/`:
  `PageHeader`, `FormGrid`, `ItemList`, `QuietSelect`/`FieldSelect`, `Switch`, `Segmented`, buttons, `SaveStatus`,
  `Dialog`), minimal and modern; no Claude Design. A part the kit lacks (e.g. a status pill or a masked secret field)
  is added **to the kit**, generic and reusable, never page-local. The header time indicator and the "In Manager"
  search group reuse the same kit parts and tokens.

With no key, the page says "Not connected"; the rest of the app behaves exactly as before this chapter. A 401 at any
time turns tracking off with "Manager refused the key", logs it once, retries nothing (contract §3), and Settings
shows it. A `PAUSE_REASON_INVALID` or `WORKER_NOT_PHOTOGRAPHER` / `WORKER_NOT_FOUND` answer points the owner to this
page with the reason.

## 5. Finding items in Manager

- The New session search sends the typed text to Manager **as `q`** once it has 3 or more characters (debounced as
  the shop search), alongside the shop and Mac searches. Manager hits form their own group, **"In Manager"**, in
  Manager's order (contract §5.1), each with SKU, article number, category, upholstery (name, swatch), and the preview
  photo; `truncated` shows "More in Manager: type more". An empty answer is "Nothing in Manager".
- A piece found in more than one place is shown once: a Manager hit whose SKU or article number equals a Mac item's or
  a shop product's SKU or barcode (exact) is folded into that row, which gains "· in Manager".
- **Picking a Manager hit** (card 5): makes a local item (or reuses the Mac item it folded into) with the hit's `sku`
  (proposed by 05B rules if Manager has none), `barcode` = `articleNumber`, and an `item_links` row (`manager`,
  `itemId`). The item type is proposed from Manager's category name; the photographer confirms as for any new item.
  The preview photo is **never** stored, cached on disk or published (contract §5.1); upholstery is shown only.
- Manager unreachable or not configured: the group is absent (a small "Manager unavailable" note when configured);
  shop and Mac results are unaffected.
- A piece found through the shop or the Mac works with the work tracker too: its item reference is `sku` +
  `barcode`; Manager matches by them (contract §4.1, scenario 11).

## 6. The photographer's time

### 6.1 What Session Manager reports

The activity always describes **the active session** (§2), for the photographer chosen on this Mac (card 1):
- no active session → **nothing**;
- an active session → its item, as **task work** while the item is unpublished, **published-item work** once it is
  published (card 4 defines "published"). The decision is Session Manager's alone (contract §1).
- The Unassigned session reports nothing.
- Card 2 confirms "the active session" as the rule; card 3 adds idle pauses.

### 6.2 When a change is sent (`intent: set`)

One `set` per change of what §6.1 describes, naming the new state (never a "nothing" before a switch):
| Moment | `takeOver` |
|---|---|
| The photographer opens, switches or leaves a session on the Mac or the phone (10J) | true |
| The photographer confirms "I'm continuing" after tracking stopped in Manager (§6.4) | true |
| The photographer resumes after an idle pause (card 3) | true |
| The item becomes published while its session is active (switch to published-item work, after the completion is queued) | false |
| App launch, reconnect after a network loss, `connection_lost` seen | false |
| The photographer changes in Settings or the header (card 1): `nothing` for the previous worker, then the state for the new one | true |
| App quits normally | false (`activity: null`) |

### 6.3 Heartbeats

While the reported activity is not nothing: a `heartbeat` every 60 s (new sequence, `takeOver: false`, the activity
we believe current). Failed heartbeats are never queued or replayed (contract §6.5); the next one is simply sent on
the rhythm. Heartbeats run in the backend, not the window, and keep running while the window is hidden.

### 6.4 Answers and what the photographer sees

A small **time indicator** in the header (design: card 7) shows the tracking state; the window never computes time.
| Answer | State shown | Session Manager then |
|---|---|---|
| `started`, `resumed`, `switched`, `paused`, `unchanged` | "Tracking · <SKU>" (task) / "Tracking · <SKU> · published" / nothing | reconciles to `activity.current` (contract §6.2) |
| `stale_ignored` | as `activity.current` | reconciles; sends a `set` only if it differs from §6.1 |
| `ended` · `connection_lost` | "Tracking resumed" (brief) | `set` (`takeOver: false`) |
| `ended` · `changed_in_manager` | "Tracking was stopped in Manager · Continue" | nothing until the photographer presses Continue (`set`, `takeOver: true`) or opens/leaves a session |
| `ended` · `completed` | — | `set` as published-item work if the session is still active |
| 409 `INSTANCE_SUPERSEDED` | "Continued on another device · Track here" | stops heartbeats; Track here = `set` with `takeOver: true` |
| 409 `NO_PHOTOGRAPHY_TASK`, 404 `ITEM_NOT_FOUND` on task work | "Tracking · <SKU> · no Photography task" | the same `set` as published-item work with every identifier (contract §6.3 step 2, scenario 12) |
| 409 `ITEM_REF_CONFLICT` / `ITEM_AMBIGUOUS` | "Tracking · <SKU> · Manager can't tell which item" | published-item work **without** an item, described as `photographing <sku or barcode>` (time kept, no item guessed); logged for the owner to fix the identifiers |
| 422 `WORKER_*`, `PAUSE_REASON_INVALID`, 404 `WORKER_NOT_FOUND`, 401 | "Time tracking unavailable · Settings" | tracking off until Settings changes |
| other 5xx; the wake flow failed or gave up | "Time tracking offline" | retries the same body and sequence (1, 2, 4 … 30 s) while the session stays active; a newer `set` replaces a pending retry |
| 404 `Not Found` (route not deployed) | "Manager is not ready yet" | no retry loop and no timer; tries again at the next state change |
| 502 / 503 / 504, connection error, 15 s timeout | "Starting Manager… time tracking starts when it is ready" | the wake flow (§6.7), then the same body and sequence |

### 6.5 Launch, quit, crash

- Each launch makes a new `instanceId` (UUID); the sequence starts at 1 and lives in memory.
- On launch, `GET` the activity (`user`): whatever it says, send a `set` of §6.1's state (normally nothing;
  `takeOver: false`). A `current` left from a crash is thereby stopped; `INSTANCE_SUPERSEDED` (another Mac owns it) is
  shown, not fought. **This launch reconciliation never wakes Manager**: asleep means its sweeper already stopped any
  left-over time (Manager sleeps only after 30 quiet minutes), and nobody is waiting; the first `set` the photographer
  causes does the work instead (shaper's resolution: stricter than wake §3.3, avoids night-time wake alerts, wake §4).
- Normal quit: `set` nothing, waiting at most 2 s; a crash is covered by Manager's 3-minute sweeper.
- Mac sleep stops heartbeats like a crash; on wake the next heartbeat or `set` recovers per §6.4.

### 6.6 Several Macs (and several photographers)

Each Mac is one instance. The last place the photographer acted wins (contract §6.6); the other shows "Continued on
another device". Publication knowledge (card 4) is per Mac: a piece published on the other Mac is known as published
here once its shop product has photos (card 4).

### 6.7 Manager asleep, and the activity header (wake addendum)

- **Every call carries `X-Beyo-Activity`** (wake §2.1): `user` on every activity `set` and heartbeat, on search,
  item status, the launch `GET`, Settings' worker and reason lists, and a correction the photographer pressed;
  `background` on outbox deliveries and on Test connection. Always explicit, never the default.
- **No timed calls** (wake §2.3): the only repeating calls are heartbeats while an activity runs, status checks while
  a wake runs, and the outbox's backoff (§7). No keep-alive, refresh, prefetch or scheduled health check.
- **Asleep** = 502/503/504 (body not parsed) or a connection error or 15 s timeout on a call. 200/401/404/409/422 are
  never "asleep".
- **Who may wake**: a `set`, a heartbeat, a search, an item status, Test connection, a correction the photographer
  pressed. **Never** the outbox, never the launch reconciliation (§6.5).
- **The wake flow** is one per app (all waiting calls share it), in the backend: `POST /system/wake`, then
  `GET /system/status` every `retry_after_seconds` while `STARTING`; `SLEEPING` → wake again; `READY` → retry each
  waiting call with its same body and sequence, up to 3 times 3 s apart on a 502; `FAILED` → stop, "Manager couldn't
  start · Try again" (with `needs_operator`: "contact the Manager admin"); 15 minutes without `READY` → "Manager is
  taking too long to start"; 429 or 5xx/timeout from the wake service → wait 5 s and continue; 403/404 → stop with a
  settings error; an unknown `version` or `state` → "Manager unavailable". The flow stops when nobody waits (session
  left, app quit). No heartbeats while it runs. A retried `set` answering `stale_ignored` is success; a newer `set`
  replaces an older waiting one.
- The indicator shows the phase in words (wake §3.4 labels). Photography continues throughout; time starts when the
  `set` lands after `READY` (Manager's clock).

## 7. Completion after publication

- **Every successful publish run** of a session whose item can be named (first publish, republish, publish of
  changes, a selection publish, an archived item's publish) writes **one completion row** to a durable **outbox** in
  the **same database transaction** that records the success (`published_at` / `published_seq`). A failed, cancelled
  or partial run writes none (contract §7 scenario 9).
- The row holds: worker (the photographer chosen when the publish was confirmed), item reference, the last
  `photographyRef` Manager gave for this item, `markTimeInaccurate`, session id.
- **`markTimeInaccurate` = true** unless Manager accepted task work on this item from this Mac at least once
  (any applied answer to a task-work `set` naming it) — i.e. the work was booked as published-item work, untracked,
  or done before this chapter (contract §7 "Accurate time").
- A backend sender delivers rows in order, one at a time (`X-Beyo-Activity: background`, never waking Manager), with
  backoff (1 s doubling, capped at 10 min), across restarts, until a **final answer**. When a delivery finds Manager
  asleep (§6.7), the sender waits instead for the next call that Manager answers, or for the start of Manager's
  always-awake hours (Mon–Fri 07:00, Sat–Sun 10:00, Europe/Stockholm; wake §1), whichever comes first, so a sleeping
  Manager is not knocked on all night. Final answers: 200 (`completed` / `already_completed`), or `NO_PHOTOGRAPHY_TASK`,
  `STEP_NOT_OPEN`, `ITEM_NOT_FOUND` (done, nothing to complete); `PHOTOGRAPHY_REF_MISMATCH` → resent once without the
  reference; 401/422/`WORKER_NOT_FOUND`/ref conflicts → **held** with the reason, shown in Settings → Manager and
  Health, resent when Settings changes. Rows are kept 30 days after their final answer for support.
- No configured Manager when the publish succeeds → no row (nothing is owed for time never tracked).
- After a completion, if the session is still active, §6.2 switches it to published-item work.

## 8. Correcting the time

A session's ⋯ menu gains **"Time on this item was wrong…"** (only when tracking is configured and Manager knows the
item): a confirmation, then `POST /photography/items/mark-time-inaccurate` with the stored `photographyRef`.
`marked` / `already_marked` → "Manager will use the typical time"; `NO_RECORDED_TIME` / `NO_PHOTOGRAPHY_TASK` →
"Manager has no time for this item". There is no unmark (contract §7a).

## 9. H1 and Manager

H1 ("nothing is written to an external platform without an explicit, recorded confirmation") was written for
customer-facing listings. Activity and completion calls are internal bookkeeping driven by the photographer's own
actions (opening, leaving, confirming a publish). Proposed reading (card 6): **H1 governs the commerce platform; work
tracking is confirmed by the action that causes it**, and a completion rides on the publish confirmation.

## 10. Mechanism contracts (initial; the mechanism inventory deepens them)

- **MC-MG1 — One reported state.** At any instant the backend holds one desired activity derived only from (active
  session, chosen photographer, item published?, idle state, tracking enabled). Every change of that value produces
  exactly one `set`; no other path sends a `set` except the recoveries named in §6.4–§6.5.
- **MC-MG2 — Sequence and retry.** Per instance the sequence is strictly increasing over every request sent; a retry
  re-sends the identical body and sequence; a pending retry is dropped once a newer `set` exists; heartbeats are never
  retried or replayed.
- **MC-MG3 — takeOver.** `true` exactly on the photographer actions in §6.2's table; never on launch, reconnect,
  heartbeat or automatic recovery.
- **MC-MG4 — Completion outbox.** A completion row exists iff a publish run's success was committed with Manager
  configured; it is written in that commit; it is deleted or marked final only on a final answer (§7).
- **MC-MG5 — Published?** The task/published-item decision is a pure function of local facts (card 4), recomputed on
  each change; it never asks Manager (contract §1: Manager does not know).
- **MC-MG6 — The transitional surface.** Only the item reference (`itemId`, `sku`, `barcode`) crosses from the item
  supplier into the work tracker; no Manager response is stored as a session asset.

- **MC-MG7 — Waking.** At most one wake flow exists per app; only the calls §6.7 names may join it; a call that joined
  is retried with its original body and sequence, unless a newer `set` replaced it; the flow ends on `READY`,
  `FAILED`, 15 minutes, or nobody waiting.

## 11. Scope ladder (proposal)

| Must ship | Only if cheap | Deferred / non-goals |
|---|---|---|
| Settings → Manager (address, key, test, photographers, reason, on/off) | Item status before opening (contract §5.4): a line in the session header "Photography step waiting / will be added / no task" | Central Domain as a supplier (later; replaces Manager search) |
| Manager hits in New session search; picking one | Manager's category → item type mapping table in Settings (beyond same-name) | Writing Manager's upholstery into a form field |
| Activity: set, heartbeat, answers, indicator, launch/quit, several Macs; the activity header and the wake flow | Health row for the outbox and the tracker | **Backfill**: completions for items published before this chapter (proposed non-goal: each republish completes them; say if you want a one-time run) |
| Completion outbox with `markTimeInaccurate` | | Any time computed or shown from our clock; Manager's task/step states in the UI |
| "Time on this item was wrong…" | | The measuring tape and shooting templates: untouched (contract §11) |

## 12. Measurement ledger entries (ratified 2026-12-11; copied verbatim into chapter 14)

| ID | Source | Measured true when | Guards |
|---|---|---|---|
| **M-MG1** | §6.1–6.2, MC-MG1 | For every sequence of photographer actions in the scripted day (open A, switch B, back to A, publish A, keep working, Sessions page, quit), Manager's fake receives exactly one `set` per change, naming the right item and kind, never a nothing between two items, and nothing else but heartbeats. | time on the wrong item, on two items, or on none |
| **M-MG2** | §7, MC-MG4 | Every successful publish (first, republish, selection, changes-only) leaves exactly one completion row committed with it, a failed or cancelled one none; a row is delivered across a restart and a network loss until a final answer, and `markTimeInaccurate` is true exactly when no task work on the item was accepted. | lost completions; completions for failed publishes; Manager learning zero-minute photography |
| **M-MG3** | §6.3–6.5, MC-MG2, MC-MG3 | A new instance per launch; sequences strictly increase; a timed-out `set` is re-sent with the same body and sequence and a pending one is dropped when a newer `set` exists; failed heartbeats are not replayed; `takeOver` is true exactly on photographer actions. | double application; a forgotten Mac pulling time back |
| **M-MG4** | §6.4 | Each answer in §6.4's table (including `ended` by reason, `INSTANCE_SUPERSEDED`, `NO_PHOTOGRAPHY_TASK`/`ITEM_NOT_FOUND` fallback) leads to its stated next call or no call, and its indicator state; `changed_in_manager` is never followed by a `set` without a photographer action. | silently undoing a manager's pause; lost time on items Manager lacks |
| **M-MG5** | §1, §4 | With no key, a 401, a 404 `Not Found`, or no network: capture, search (shop and Mac), and publish behave and pass exactly as without this chapter, and the indicator says why tracking is off. | photography blocked by Manager |
| **M-MG6** | §5, MC-MG6 | A Manager hit appears from 3 characters, folds into a matching shop/Mac row, and picking it makes an item with the hit's SKU, barcode = article number and the Manager link; the preview photo is never written to disk; the key never appears in a log, an event or the window. | duplicate items; leaked key; a transitional API woven into the app |
| **M-MG7** | §6.7 | Against stubbed answers (wake §5's table, every row): a 502/504 or timeout on a `set`, heartbeat or search starts exactly one shared wake flow and the waiting calls are retried with their same body and sequence after `READY`; the outbox and the launch reconciliation never wake; `FAILED`, 15 minutes, 429, unknown `version` behave as §6.7; every call carries the right `X-Beyo-Activity`; after `activity: null` an open app makes zero calls to Manager for an hour. | Manager sleeping mid-session; night wake storms; time lost after a wake |

## 13. Owner's day, as Session Manager sees it

The contract's story (Noor's day) holds with these mappings: "opens a session" = the session becomes active on the
Mac or the phone; "closing the app" = quit; "the other studio's tablet" = the other Mac; "republishes" = any publish
run; "15:00 wrong item" = §8.

## 14. Evidence owed

Manager is **live** (owner, 2026-12-11; the contract's "not deployed" line is out of date).
- **Read-only check: done 2026-12-11** (`docs/intention/evidence/manager_api.md`): every read answered as the contract
  says. Its list, for the record: `GET /photography/workers`, `GET /photography/pause-reasons`, item search with
  `q` (hits, `truncated`, a value under 3 characters → 422), `GET /photography/items/status` for one item of each
  kind (`open`, `addable`, `unavailable` where they exist), `GET /photography/workers/{id}/activity`, a wrong key → 401
  body. These reads change nothing in Manager. The key is read from the Keychain, never pasted into chat or files.
- **Live writes: against a local Manager, never production** (owner, 2026-12-11: "start the manager app locally …
  you can create and modify the local data"). Manager's repo (`~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/
  backend`, read-only for this track) ships `app/scripts/session_manager_simulator.py`, which creates its own
  database on the local Postgres (refuses a non-localhost `DATABASE_URL`), migrates it, seeds a workspace,
  photographers and items, starts its own server with its own Session Manager key and Redis prefix (and with
  `--with-workers` the scheduler and worker that run the 3-minute sweeper), and drops the database afterwards unless
  `--keep-db`. Run on the dev Mac 2026-12-11: **55 passed, 0 failed** (evidence `manager_api.md`). Session Manager's
  live checks use the same isolation: a local Manager seeded with the scenarios below, our app pointed at it through
  Settings → Manager's address, and Manager's own records read back to see the time it booked. How the launcher is
  built (a script in our `tools/`, reusing the simulator's setup) is the plan's call; Manager's repo is not edited.
- **Staging** (the owner may set one up for these changes): an optional last run before merge, same scenarios.
- **Waking** has no local service: stubbed in our suite (wake §5's table); production's `/system/status` is read
  only.

### 14.1 Scenario items for the live write check (card 9)

Seeded in the local Manager (the owner need not create them; on staging, created by the owner the same way):
| SKU | Article number | Set up in Manager | Checks |
|---|---|---|---|
| `PSMT-01` | `PSMA-01` | Category Armchair (seat), an upholstery; a task whose **only** open step is a Photography step, pending | `open`; start, heartbeat, leave, switch, resume; completion → task READY; published-item work after; completion again → `already_completed`; correction → `marked`, again `already_marked`; the owner pauses the step in Manager once → `changed_in_manager` |
| `PSMT-02` | `PSMA-02` | A wood category; a task in READY, all steps done, no Photography step | `addable`; task work adds a step and reopens the task (`started`); completion → READY again |
| `PSMT-03` | `PSMA-03` | No category; a task still in work with another open step (e.g. restoration), no Photography step | `addable`; null category; completion leaves the task in work |
| `PSMT-04` | `PSMA-04` | An item with **no** task (or only a closed one) | `unavailable`; task work → `NO_PHOTOGRAPHY_TASK` → published-item work; completion → `NO_PHOTOGRAPHY_TASK` |
| `PSMT-05` | `PSMA-05` | A task with a Photography step, pending, never started; not touched otherwise | correction → `NO_RECORDED_TIME` |

Not created: `PSMT-99` (an item Manager lacks → `ITEM_NOT_FOUND` → published-item work). `PSMT-01` with `PSMA-02`
gives `ITEM_REF_CONFLICT`. A **test worker** in the Photography section (e.g. username `psm-test`), allowed the pause
reason chosen for published-item work, receives the time. Locally a second photographer is seeded too, for two
Macs as one photographer and for switching the photographer on one Mac (card 1).

## 15. Changelog (this chapter; mirrored in chapter 16)

1. 2026-12-11 — Shaped from Manager's contract v2 and story. Grounded in the active-session rule, the New session
   search, local-item publish and the secrets port. DRAFT with owner cards 1–8.
2. 2026-12-11 — Owner: cards 1–7 as recommended ("1-7 yes recommendation is the correct approach"): a "Who's
   shooting?" picker in the header remembered across launches (1); time follows the active session, the Sessions page
   stops it (2); idle pause after 10 min (editable) and on lock/sleep, resumed by the next action (3); published = this
   Mac published it or its shop product already had photos, archived/shop-only items as published-item work (4); a
   Manager pick becomes a local item with barcode = article number written at first publish and the type proposed from
   the category (5); H1 covers the shop, Manager calls are confirmed by the action causing them (6); Settings → Manager
   from the Settings kit, the owner designs the header indicator and the search group (7). Card 8: Manager is **live
   now**; the owner provides the key for a check. New card 9 (live writes). Backfill stays a non-goal (§11, not
   objected). Status COLLABORATING.
3. 2026-12-11 — Owner: the wake addendum `SESSION_MANAGER_WAKE_AND_ACTIVITY_v1_20261211.md` added to the sources
   (§6.7 new: activity header, no timed calls, one shared wake flow, the outbox and launch never wake; §4 addresses;
   §6.4 the 15-minute recheck removed; §7 the sender waits for Manager's hours; M-MG7). Card 7 revised: no Claude
   Design; the Settings layout and kit, minimal and modern, new parts added to the kit for reuse. Card 9: test items
   created by the owner (§14.1, five items and a test worker). Read-only live check done (evidence
   `manager_api.md`). Shaper's resolutions, for the ratification surface: launch reconciliation never wakes (§6.5),
   the outbox waits for Manager's hours when asleep (§7). Status READY_FOR_RATIFICATION.
4. 2026-12-11 — Owner: live writes against a **local Manager** (or the owner's staging), never production; Manager's
   simulator ran here, 55/55 (§14). The scenario items are seeded locally, not created by the owner.
5. 2026-12-11 — **Ratified** by the owner ("local it is. approved"). Surface presented: the outcome (find pieces in
   Manager; tell Manager what the photographer works on, task vs published-item work; a durable completion after every
   successful publish; photography never depends on Manager), measurements M-MG1…M-MG7, the scope ladder (must ship /
   only if cheap / non-goals incl. no backfill), no open decisions, and the shaper's two resolutions (launch never
   wakes; the outbox waits for Manager's hours). Then the testing route changed to a local Manager (entry 4), accepted
   in the same answer.

## 16. ⚠ OWNER DECISIONS REQUIRED (0; cards 1–9 answered 2026-12-11)

Answers: cards 1–6 = the recommendation; card 7 = no Claude Design, the Settings layout and kit, minimal and modern,
new parts reusable (§4); card 8 = Manager is live, read-only check done (§14); card 9 = writes only against a local
Manager seeded with the scenario items (§14, §14.1), staging optional.

**Card 9 — May the live check write to Manager?** (answered: on test items the owner creates, §14.1)
*Story.* Reads change nothing. A test of time tracking starts and pauses a real Photography step and books minutes to
a real person; a test completion closes a real step and may set a task back to READY. Done on a real piece, a
colleague would see it move.
*Branches.* (a) Reads only; writes are checked first in the studio with the finished app. (b) Writes too, on one test
item you name, booked to you, then corrected with "time inaccurate". (c) Writes in a separate test workspace, if
Manager has one (its own key).
*Recommendation.* (c) if it exists, else (b): the activity rules are the riskiest part and deserve one real run
before the studio relies on them.
*On silence.* Reads only; the gate holds for writes.
*Trace.* §14, M-MG1–M-MG4.

---
The cards as presented on 2026-12-11 (answered):

**Card 1 — Who is the photographer on a Mac?**
*Story.* Manager books time to a person, but Session Manager has no logins. If the work Mac always says "David" and
Vitalii shoots on it on Tuesday, Vitalii's whole day lands on your timeline and costs.
*Branches.* (a) One photographer per Mac, set in Settings. (b) "Who's shooting?" in the header: picked once, remembered
across launches, changed in one click. (c) Asked at every launch.
*Recommendation.* (b): a shared Mac stays right with one click, and nobody is asked every morning.
*On silence.* The gate holds.
*Trace.* §4, §6.2, M-MG1.

**Card 2 — Time follows the session open on screen?**
*Story.* You open the armchair: its time runs. You go back to the Sessions page to find the next piece, or to publish
a selection: time stops until you open the next session. Answering a pricer question by visiting the sofa keeps time
on the armchair (a visit is not a switch).
*Branches.* (a) Yes, exactly the active session; the Sessions page and Settings stop time. (b) Keep the last session
running while on the Sessions page, until another opens.
*Recommendation.* (a): Manager's records match what the camera points at; (b) books list-browsing to the last piece.
*On silence.* The gate holds.
*Trace.* §6.1, M-MG1.

**Card 3 — Pause when nobody is working?**
*Story.* You leave the armchair open and go to lunch. Without a rule, the armchair gets 50 minutes of Photography and
its cost rises; with a rule it stops after a few quiet minutes and resumes when you touch the app.
*Branches.* (a) Pause after 10 minutes with no input in the app and no new photo, and when the Mac locks or sleeps;
resume on your next action in the session. (b) No idle rule: only quitting or leaving stops time.
*Recommendation.* (a), the 10 minutes editable in Settings: costs stay honest without you remembering.
*On silence.* The gate holds.
*Trace.* §6.1, §6.2, M-MG1.

**Card 4 — When is a piece "published" (published-item work instead of task work)?**
*Story.* After your first publish, the product stays a Shopify draft until the pricer activates it. If "published"
meant "active in Shopify", touching the piece after publishing would make Manager add a new Photography step and
reopen a finished task.
*Branches.* (a) Published = this Mac published it successfully, or its shop product already had photos when the session
took it (old flow, the other Mac); archived and shop-only items open count as published-item work. (b) Same, but
archived/shop-only items track nothing.
*Recommendation.* (a): matches Manager's "first-time photography" and still books later touch-ups.
*On silence.* The gate holds.
*Trace.* §6.1, MC-MG5.

**Card 5 — A piece picked from Manager becomes…**
*Story.* You pick the armchair "T3-201126 · A-104233 · Armchair" from Manager. If its article number is not written
as the Shopify barcode at publish, Manager can later find it only by SKU, and a SKU edit loses the link.
*Branches.* (a) A local item with Manager's SKU, barcode = article number (written to Shopify at the first publish),
the Manager link kept, item type proposed from the category name. (b) The same without the barcode.
*Recommendation.* (a): the barcode is how Manager and the shop recognise the same piece.
*On silence.* The gate holds.
*Trace.* §5, M-MG6.

**Card 6 — Is H1 about Manager too?**
*Story.* H1 says nothing is written outside without your recorded confirmation. Read strictly, every switch of
sessions would need a "Tell Manager?" click, many times an hour.
*Branches.* (a) H1 covers the shop; Manager's time calls are confirmed by the action that causes them, completion by
the publish confirmation. (b) Ask before each Manager write.
*Recommendation.* (a): the time is yours being recorded, not a public listing.
*On silence.* The gate holds.
*Trace.* §9.

**Card 7 — Will you design the new screens first?**
*Story.* New pieces of UI: the header time indicator with its states, Settings → Manager, the "In Manager" search
group, the ⋯ correction. You usually bring a Claude Design prototype; it often adds things the plan missed.
*Branches.* (a) You bring a design; ratification waits for it. (b) Built from the Settings kit and today's header
patterns; you review it on screen.
*Recommendation.* (b) for Settings (the kit exists), (a) for the header indicator and search group if you want a
say in their look.
*On silence.* The gate holds.
*Trace.* §4, §5, §6.4.

**Card 8 — How do we check against the real Manager?** (answered: Manager is live; key provided for a check)
*Story.* Manager is built but not deployed: every path answers "Not Found". Our tests use a fake Manager; without one
real run, a misread field could surface only on the first studio day.
*Branches.* (a) Run Manager's backend locally on the dev Mac with a test workspace and key for a live check before
merge. (b) Wait for Manager's deployment and check there. (c) Fake only.
*Recommendation.* (a), if you can start it locally: it unblocks us now and never touches real time records.
*On silence.* The gate holds.
*Trace.* §14.
