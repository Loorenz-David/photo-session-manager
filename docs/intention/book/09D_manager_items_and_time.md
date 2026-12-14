# 09D — Manager: finding items and the photographer's time

**Status: RATIFIED** (owner David Loorenz, 2026-12-11: "local it is. approved"; chapter 16 entry E31). Cards 1–9
answered (§16); read-only live check done, live writes against a local Manager (§14). Mechanism inventory done
2026-12-11 (§10A, chapter 16 E32): contracts MC-MG8…MC-MG16; resolutions R-MG1…R-MG8 ratified and card I1 answered (b)
the same day (E33, R48). Planning next.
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
  characters, by SKU or article number), on the same card as a shop result with Manager's preview photo (E36). The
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
- **Server address**, prefilled `https://api-manager.beyoworkaroundtheclock.com` (https only, or http to this Mac's own address — `localhost`, `127.0.0.1`, `[::1]` — for the local Manager of §14; calls go to `…/api/v1`),
  and the **wake address**, prefilled `https://manager.beyoworkaroundtheclock.com` (wake §3.1; never sent the key).
- **API key**, pasted by the owner, stored in the Keychain, shown masked; never logged, never sent to the window.
- **Test connection**: reads `GET /photography/workers` (`background`); answers "Connected", "Key refused" (401),
  "Manager is not ready yet" (404 `Not Found` body, contract §2), "Starting Manager…" (asleep: the owner is waiting,
  so it wakes, §6.7), or the network error.
- **Photographers**: who may be named as the photographer on this Mac, each linked to a Manager worker from
  `GET /photography/workers` (username shown). See card 1 for how the person shooting is chosen.
- **Published-item work is booked as**: one pause reason picked from `GET /photography/pause-reasons` (the list for
  the selected photographer). Stored as its id; the name is shown.
- **Time tracking on/off** (on once a key, the photographer shooting and a reason are set; its note names what is
  missing; when Settings lists exactly one photographer, that photographer is the one shooting: E37, MGC3).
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
  Manager's order (contract §5.1), each on **the same card as a shop result** (the same fields, Manager's preview photo
  as its picture; owner 2026-12-12, E36: the search shows no difference between found items, and upholstery is a
  later item property, not identity, so it is not shown); `truncated` shows "More in Manager: type more". An empty answer is "Nothing in Manager".
- A piece found in more than one place is shown once: a Manager hit whose SKU or article number equals a Mac item's or
  a shop product's SKU or barcode (exact) is folded into that row, which gains "· in Manager".
- **Picking a Manager hit** (card 5): makes a local item (or reuses the Mac item it folded into) with the hit's `sku`
  (if Manager has none: the house SKU `<prefix><N>-<DDMMYY>` of the chosen type, made as Manager makes it,
  05B MC-22 amended; owner 2026-12-14, E38), `barcode` = `articleNumber`, and an `item_links` row (`manager`,
  `itemId`). The item type is proposed from Manager's category name; the photographer confirms as for any new item.
  The preview photo is **never** stored, cached on disk or published (contract §5.1); upholstery is neither shown nor
  stored (E36).
- Manager unreachable or not configured: the group is absent (a small "Manager unavailable" note when configured);
  shop and Mac results are unaffected.
- **On the phone too** (owner 2026-12-11: "the phone should be capable of searching in manager results just like the
  pc"). The phone's New session search (10J, CR24 SX8) shows the same **"In Manager"** group: the same search, fold,
  order, texts, images as data (never a remote address), "type more", unavailable and waking states; picking a hit
  starts its session exactly as the Mac's pick does (one shared action), then the phone's usual set-fields step.
  A hit can always be tapped: the New item sheet shows the proposed SKU in an editable box (empty and required when
  the type has no house prefix), as the Mac's dialog does (owner 2026-12-14, E38: "on phone it doesn't let me do
  that").
- **Item types** (owner 2026-12-11): Manager's categories are the shop's product types ("the same system"), so the
  proposed type is the shop type whose name equals the category (trimmed, ignoring case); no mapping table is needed.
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

**In the header (owner 2026-12-12, E37; replaces the "Who's shooting?" text picker and the time indicator pill):** the
only Manager element in either header is a **round avatar with the initial** of the photographer shooting, at the
**right-most** place: after the ⋯ menu in a session's header, after New session on the Sessions page. It is shown once
a key is stored; with nobody chosen it shows an empty person mark. Tapping it opens a small panel with the rest: who is
shooting (pick another of Settings' photographers), the tracking state in words (the texts in the table below, or
"Time tracking off"), and "Manager settings". **A small dot on the avatar** (owner 2026-12-12: "yes small dot on the
avatar") appears only when something is wrong: tracking is on but refused ("Time tracking unavailable · Settings") or
offline (Manager unreachable, the wake failed or gave up), or completions are held because Manager refused them. Not
for tracking off by choice, starting Manager, idle, or another Mac tracking. No other Manager text, pill or picker is
in the header. The window never
computes time.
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
  `takeOver: false`). A `current` left from a crash is thereby stopped. **Crash relaunch (owner 2026-12-12, card MG3-1 (b), E36):** the Mac
  keeps its last launch's `instanceId`; when Manager's current activity is owned by that instance (this Mac's own
  leftover), the launch `set` carries `takeOver: true` and the time continues without the photographer acting. Another
  Mac's activity is never taken over; `INSTANCE_SUPERSEDED` (another Mac owns it) is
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
- **`markTimeInaccurate`** (card I1 = b, owner 2026-12-11): the mark is sent **only for a step this publish closes
  and that holds no real time**, never for time recorded earlier: just before delivering, the sender reads the item's
  status; the completion carries `markTimeInaccurate: true` only when a Photography step is `open`, its `stepState` is
  `pending` (never worked by anyone) and no task work on the item was accepted from this Mac; otherwise `false`
  (MC-MG13 §3).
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

## 10A. Inventory additions (mechanism inventory, 2026-12-11; chapter 16 E32)

The exact rules behind §5–§10. Where these and the sections above differ in detail, this section is the rule; the
meaning stays with §1–§9. Each contract names what it deepens. The resolutions R-MG1…R-MG8 (end of this section) are
listed for the owner's ratification; owner card I1 (§16) is open. Evidence for every Manager-side fact is the contract,
Manager's code (read-only) or a probe on a local Manager (`evidence/manager_api.md` §Inventory probes).

### MC-MG8 — The tracked session (deepens MC-MG1's "active session"; R-MG1, R-MG2)

1. The **tracked session** is the window's capture target (09B MC-C3.2 `captureTarget`: the route's session, or during
   a visit the visit's capture session) as last reported by the window, or the session a phone `open`, `leave`,
   `finish` or `start` (10J, `session_actions`) last set, whichever reached the backend last. Session 1 (Unassigned), a
   session without an item, or no session → no tracked item.
2. It is **not** the stored camera target (`Store::active_session_id`). That value does not move for an archived or
   shop-only item (10H MC-H3.4: `SessionsService::activate` returns before storing it, and the window never calls
   `session_activate` for such an item), it is written only after Capture One accepted the switch, and it is restored
   at launch. Card 4 books an open archived or shop-only item as published-item work, so the tracker follows the
   screen (R-MG1).
3. The window reports every change of its **own** capture target (a session, a remote item, or none on the Sessions
   page, Settings or Health) through one thin command. A change the window makes only to follow the phone (CR23 MF2
   `follow`) is not reported; the phone's action already set it. The backend applies reports and phone actions in
   arrival order.
4. Deleting the tracked session makes it none.
5. At launch the tracked session is the session the window resumes (P04 startup), and the idle state starts idle
   (MC-MG9), so the launch `set` (§6.5) names nothing (R-MG2).

### MC-MG9 — Idle (deepens card 3)

1. **Activity signals**, each refreshing `last_activity` (a monotonic instant held in the backend): (a) a key-down,
   pointer-down or wheel event in any window of the app (the window reports the first one after idle at once, then at
   most one per 15 s); (b) a phone request that is an action (`open`, `leave`, `finish`, `start`, capture, retake, set
   field; never a live-view frame or a read); (c) a photo row committed to the tracked session's item (05A MC-2
   arrival, a camera delivery of 10E MC-33); (d) **any input the photographer makes** (owner 2026-12-12, changelog
   D41): every edit the app records as the photographer's — a value written, cleared or accepted in any form (the
   item's properties, its details, the measuring run's typed or measured values, the count), from the Mac or the
   phone, and an undo or redo — and every **live tape press** (10I MC-MT1 `origin = live`, whether the run fills a
   step with it or not). Writes the photographer did not make (AI suggestions, research fills, defaults, values read
   from the shop or Manager) are not signals.
   **One central signal (owner 2026-12-12):** (a)–(d) all reach the tracker through one reusable backend entry, the
   *activity signal*; a feature adds a source by calling it, never by a rule of its own. Edits reach it from the one
   place every photographer edit already passes (the edit history's recording of a step, or the write path beside it
   where a photographer edit records none), so a future form counts without its own hook. Opening the measuring form
   on an item from the phone is a phone action on that item's session (its `open`); on the Mac the form sits over the
   session window, whose target already names that session.
2. **Idle** becomes true when `now − last_activity ≥ idle_minutes` (Settings, whole minutes 1…120, default 10), and at
   once on macOS "screen locked" (`com.apple.screenIsLocked` distributed notification) or "system will sleep"
   (`NSWorkspaceWillSleepNotification`). Unlocking and waking do not clear it; the next activity signal does. Screens
   sleeping without a lock are not a signal (the timer covers them). The no-sleep assertions of 10E and 10J change
   nothing here.
3. Idle → the desired activity is nothing (`takeOver: false`). Leaving idle → the tracked session's activity
   (`takeOver: true`), unless a latch holds (MC-MG11 §8).
4. At launch idle starts true.

### MC-MG10 — Published? (deepens MC-MG5, card 4; R-MG3)

For the tracked session's item, **published** ⇔ any of:
- (a) the session's `published_at` is set (this Mac committed a successful publish run, `complete_publish_item`);
- (b) `item_retention.cleared_at` or `restored_at` is set (archived by 10F, or brought back by 10H);
- (c) the item's **shop-pictures fact** is set: a new stored, write-once fact, set in the same transaction in which the
  first-open read (10H MC-H3.2, `ensure_record`) records **at least one** remote picture for an item with
  `origin = linked`. It is never cleared: not by Refresh from Shopify, bring back, clearing or a SKU edit. Migration
  backfill: set for every item with `origin = linked`, `remote_checked_at` set and at least one `archived_images` row.
  (`archived_images` itself is not the fact: clearing and Refresh rewrite it, and after bring back the item's remote
  state is `Local`, 10H MC-H3.1.)

Otherwise unpublished, with one exception: an adopted item whose first-open read has not succeeded (remote state
`Unknown`) reports **nothing** while that read is queued or running, and **published-item work** once it failed;
recomputed when a later read succeeds (R-MG3). The value is recomputed on the publish success commit, the first-open
read's commit, the bring-back commit and every change of tracked session. Manager is never asked; status
`completedBefore` is shown only.

### MC-MG11 — The activity sender (deepens MC-MG1, MC-MG2, MC-MG3; R-MG4, R-MG7)

1. **Desired value D**, a pure function recomputed on every input change, is one of: *Off*, *Nothing*, *Task(item)*,
   *Published(item reference)*, *Published-unlinked(description)*.
   - *Off*: the tracking switch is off, or no key, photographer or pause reason is set, or tracking was stopped by an
     answer (401; any 422, `WORKER_NOT_PHOTOGRAPHER` and `PAUSE_REASON_INVALID` included, an `INVALID_REQUEST` logged
     with the request's shape; 404 `WORKER_NOT_FOUND`) until the next save of Settings → Manager. Off sends nothing. Switching tracking off in
     Settings first sends one `set` nothing (`takeOver: true`) for the worker last reported, if anything was reported.
   - *Nothing*: no tracked item, idle, or an `Unknown` item whose first read is pending (MC-MG10).
   - *Task* / *Published* by MC-MG10. The §6.4 fallbacks are remembered in memory per item and its item reference:
     after `NO_PHOTOGRAPHY_TASK` or `ITEM_NOT_FOUND` to task work, *Published(item reference)*; after
     `ITEM_REF_CONFLICT` or `ITEM_AMBIGUOUS`, *Published-unlinked* with `description` `photographing <barcode, else
     sku>`. Forgotten when the item reference changes and at relaunch.
2. **One sender per app**, one activity request in flight at a time (sets, heartbeats, the photographer-change pair,
   the quit set). The `sequence` is one counter per instance, starting at 1, taken when a request is first built;
   requests leave in sequence order.
3. **Coalescing, no debounce timer.** When D changes and the sender is free, one `set` naming D is built and sent.
   While a `set` is in flight, waiting in a wake or waiting for a retry, further changes only update D. When the
   sender is free again and D differs from the activity of the last `set` built, exactly one new `set` naming the
   current D is built, and any pending retry is dropped. Example: A → B → A while B's `set` is in flight ends with one
   more `set`, naming A.
4. **Causes and `takeOver`.** `takeOver` is true iff at least one cause folded into the `set` is a photographer
   action: the window's own target change, a phone `open`/`leave`/`finish`/`start`, leaving idle, Continue, Track
   here, a photographer change, deleting the tracked session, switching tracking off. It is false for the launch
   `set`, a published? change, a first-read result, recovery sets (reconnect, `connection_lost`, a heartbeat whose
   `current` differs), going idle, and Settings saves other than the photographer.
5. **Retry identity.** A retry re-sends the stored bytes of the request: same `sequence`, `takeOver`, `observedAt` and
   `activity`. **Takeover window (R-MG4):** a `set` with `takeOver: true` that is still unanswered 60 s after it was
   built is not sent again; it is replaced by a new `set` (new sequence) naming the current D with `takeOver: false`.
   Manager accepts a late duplicate from an instance that is no longer the owner as a fresh takeover (probe P1); a
   minute-old retry is no longer the photographer acting here.
6. **Retry schedule** for a 5xx other than 502/503/504 (those, a connection error and the 15 s timeout are "asleep",
   MC-MG15): 1, 2, 4, 8, 16, 30, 30 … s, while D still equals the request's activity. Any other answer ends it.
7. **Heartbeats.** The *applied activity* is the `current` of the last 200 answer to a `set` of this instance whose
   `ownerInstanceId` is this instance. While it is not null, no latch holds, no `set` is in flight or waiting, and no
   wake runs: a heartbeat 60 s after the last activity request was sent, naming the applied activity. A failed
   heartbeat is dropped; the next one is due 60 s after it was sent. A 200 heartbeat whose `current` differs from the
   applied activity, or `applied: "ended"` with `ended` null (seen after a leave, probe P3), leads to a recovery
   `set` (`takeOver: false`) only if D is not nothing.
8. **Latches.** *Stopped in Manager* (`ended` · `changed_in_manager`) and *superseded* (409 `INSTANCE_SUPERSEDED`).
   While one holds, no heartbeat and no `set` leaves, except a `set` caused by Continue or Track here, a target change
   by the window or the phone, or a photographer change; that `set` (`takeOver: true`) clears the latch. Leaving idle
   and a published? change do not clear it (R-MG7). A launch starts with no latch.
9. **Photographer change.** If something was reported for the previous worker: `set` nothing for that worker
   (`takeOver: true`); after its answer or its giving up, the new worker's D (`takeOver: true`). Heartbeats only ever
   name the current worker.
10. **Quit** (Quit in the menu, Cmd-Q, logout or shutdown; not a hidden or closed window while the app keeps running):
    every retry, wake and heartbeat is abandoned; if the applied activity is not null and no latch holds, one `set`
    nothing (new sequence, `takeOver: false`, `user`) with a 2 s total deadline, never waking and never retried; the
    app then exits whatever the answer.

### MC-MG12 — The completion row (deepens MC-MG4; R-MG8)

1. **Seam.** The row is inserted in the transaction of `Store::complete_publish_item` (infra `sqlite/store.rs`), the
   single commit that sets `published_at` and `published_seq` for every kind of publish: first, republish, changes
   only, each item of a selection (each commits on its own), details only (10H MC-H3.6), archived and shop-only items,
   a held item released (08B MC-A10). A failed, cancelled or unfinished item never reaches it. Core decides and builds
   the row; the store inserts it in that transaction.
2. **Written iff**, at that commit, the tracking switch is on, a key is stored, and the publish item carries a frozen
   worker. The worker is frozen into the publish item in the confirming transaction: the photographer chosen on this
   Mac at confirmation (§7). No photographer chosen at confirmation → no worker → no row (R-MG8).
3. **Fields:** id (autoincrement, the delivery order), session id, item id, worker id, item reference built at the
   commit (MC-MG14), `photographyRef` and `markTimeInaccurate` (MC-MG13), state `pending | held | final`, attempts,
   next attempt at, held reason, final result, final at, created at.
4. **Sender.** One row at a time, in id order over `pending` rows; `held` rows never block. `X-Beyo-Activity:
   background`; never starts or joins a wake. `instanceId` = this launch's (logged only), `sessionRef` = the session
   id.
5. **Backoff** on a 5xx that is not "asleep": 1 s, doubling, at most 10 min, per row; later rows wait behind it.
6. **Asleep** (502/503/504, connection error, 15 s timeout): the sender waits until the first of (a) any Manager call
   of this app getting a non-asleep answer, or a wake flow reaching `READY`; (b) the next start of Manager's
   always-awake hours, 07:00 Monday–Friday and 10:00 Saturday–Sunday in Europe/Stockholm civil time, from the IANA zone
   database (chrono-tz, as `crates/research` already uses), whatever the Mac's own time zone. An asleep answer received
   inside the always-awake hours (07:00–20:00, weekends 10:00–20:00) uses the backoff of 5 instead.
7. **Answers.** Final: 200 `completed` / `already_completed`; 409 `NO_PHOTOGRAPHY_TASK`, `STEP_NOT_OPEN`; 404
   `ITEM_NOT_FOUND`. 409 `PHOTOGRAPHY_REF_MISMATCH`: the row's reference is removed and the row resent at once (once);
   that answer is then handled like any other. Held, with the code as the reason: 401; any 422; 404
   `WORKER_NOT_FOUND`; 409 `ITEM_REF_CONFLICT` / `ITEM_AMBIGUOUS`; 404 `{"detail": "Not Found"}` (reason
   `not_deployed`). Every save of Settings → Manager moves all held rows back to `pending`, once per save. With no key
   stored the sender is idle and rows stay `pending`.
8. On a 200 the answer's `photographyRef` is stored for the item (MC-MG13 §2).
9. **Retention.** Final rows are deleted 30 days after their final answer (a local cleanup at launch and after each
   delivery). Pending and held rows are never deleted.
10. **Two Macs.** Each Mac has its own outbox; both may complete the same item (Manager answers `already_completed`);
    nothing coordinates them.

### MC-MG13 — Accepted task work, `photographyRef`, `markTimeInaccurate` (deepens §7, §8; card I1)

1. **Accepted task work** on item X from this Mac: a 200 answer to a `set` or heartbeat of this instance whose
   `activity.ownerInstanceId` is this instance, `activity.current.kind` is `photography_task`, and
   `activity.current.sessionRef` names X's session (we send the session id as `sessionRef`). Recorded durably per item
   (first and last accepted at, the answer's `photographyRef`); survives relaunch; never cleared. Any other answer
   records nothing.
2. **Stored `photographyRef`** per item: the most recent non-null `photographyRef` of a 200 about that item: accepted
   task work, item status `open`, a completion answer or a correction answer. Never shown or interpreted.
3. **Frozen into the completion row** at the publish commit: `photographyRef` = the stored one, or null, and
   `untracked` = no accepted task work is recorded for the item. Why the mark is not frozen: Manager applies the mark
   even when it answers `already_completed`, to the latest completed step when no reference is sent (Manager
   `complete_photography.py`; probe P2), so a republish from a Mac that never tracked the item would mark real,
   tracked time. **Card I1 = (b), owner 2026-12-11; how (R-MG9, shaper, from Manager's code):** a separate
   `mark-time-inaccurate` after the completion cannot carry it out, because Manager refuses a step that was never
   worked on with `NO_RECORDED_TIME` (`mark_photography_time_inaccurate.py`: no WORKING record), and those zero-time
   steps are the ones the mark exists for; only the completion itself marks them (`mark_closing_record_inaccurate`).
   So at delivery the sender first reads `GET /photography/items/status` (item reference of the row; `background`;
   never wakes; an asleep or failed read is retried like the delivery), then sends the completion with
   `markTimeInaccurate: true` **iff** `status` is `open`, `stepState` is `pending` and `untracked`; with
   `photographyRef` = the status answer's reference when `open`, else the row's stored one. Any other status → `false`.
   A step that anyone worked on (`working` / `paused`: this Mac, the other Mac, Manager's own app) holds real minutes
   and is never marked by a publish; the correction (§8) remains for those. Known window: a step completed in Manager
   between the status read and the completion is answered `already_completed` and the mark (if sent) applies to that
   pending, never-worked step, which is still a zero-time step. Probe owed in the plan: on a local Manager, a pending
   step completed with the mark is marked; a paused one completed without is not.
4. **Correction** (§8): the stored reference; `user`; may wake; a 5xx is retried with the same body while its dialog
   waits.

### MC-MG14 — Item reference and the Manager fold (deepens MC-MG6)

1. **Item reference** of item X: `itemId` = X's `item_links` row with integration `manager`, if any; `articleNumber` =
   `items.barcode`; `sku` = `items.sku`. Each is sent only when it is non-empty after trimming and at most 128
   characters after trimming (Manager answers 422 otherwise), as stored. Built from the item's current values when a
   request body or a completion row is built; a retry or a row keeps its own. (Manager trims, matches exactly then by
   a unique case-insensitive match, ignores a field that matches nothing, and conflicts only when two fields resolve
   to different items: `resolve_item_ref.py`, contract §4.1.)
2. **Fold.** A Manager hit H folds into a Mac row or a shop row R iff (H.`sku` is not null and equals R's SKU) or
   (H.`articleNumber` is not null and equals R's barcode), byte for byte, **and** no identifier contradicts (not both
   SKUs set and different; not both barcode and article number set and different). A Mac row is preferred over a shop
   row; a row takes at most one fold, and when two hits qualify for the same row neither folds. Unfolded hits stay in
   "In Manager", in Manager's order. Only the answer to the box's current query is folded or shown.
3. **Picking.** A folded Mac row reuses its item; a folded shop row is adopted as today (`item_adopt`); an unfolded hit
   creates a local item under 05B (SKU collisions and the shop check are refused visibly, never merged). Then, in one
   transaction: the `manager` link with H.`itemId` is added when the item has none (a different existing one is kept
   and logged), and `barcode` = H.`articleNumber` when the item's barcode is empty. The item type is proposed when a
   shop product type equals Manager's category name ignoring case and surrounding spaces; otherwise none.
4. **Search call** only when the trimmed text has 3…128 characters. The preview photo's bytes are fetched by the
   backend (no disk cache) and given to the window in memory (for example as a data URL), never as a remote address
   the webview could keep in its disk cache; they are dropped with the result list.

### MC-MG15 — The wake flow (deepens MC-MG7; R-MG6)

1. **Joiners:** a `set`, a heartbeat, a search, an item status, Test connection, a correction. Never: the outbox, the
   launch `GET` and launch `set`, the quit `set`, Settings' worker and reason lists.
2. **Still waiting:** a `set` while it is the newest `set` and D is not Off; a heartbeat while the applied activity is
   not null (it is not re-sent: the next heartbeat goes on rhythm after `READY`); a search while its query is still
   the box's; Test connection and a correction while their screen waits. Nobody waiting → the flow stops. A `set` naming nothing never joins a wake (a sleeping Manager has already stopped all time, §6.5), and a change of D replaces a `set` waiting in a wake at once (planning, E34).
3. **After `READY`:** each waiting joiner is re-sent with its same bytes, up to 3 times 3 s apart while it gets
   502/503/504; then it follows its own rule (a `set` → the schedule of MC-MG11 §6, without a new wake).
4. **After a flow ends without `READY`** (`FAILED`, 15 minutes, 403/404 from the wake service, an unknown `version` or
   `state`): retries and heartbeats never start a new flow. After `FAILED` only Try again does; after the others the
   next photographer-caused call may (a `set` with `takeOver: true`, a search keystroke, Test connection, a
   correction).
5. The 15 minutes run on a monotonic clock from the flow's first `POST /system/wake`.

### MC-MG16 — Calls, headers and the key

| Call | `X-Beyo-Activity` | May wake |
|---|---|---|
| `set` (any cause) | `user` | yes, except the launch and quit `set` |
| heartbeat | `user` | yes |
| `GET` activity at launch | `user` | no |
| item search, item status | `user` | yes |
| workers and pause-reason lists (Settings) | `user` | no |
| Test connection | `background` | yes |
| `complete` from the outbox | `background` | no |
| correction pressed by the photographer | `user` | yes |
| `/system/wake`, `/system/status` | none (no key) | — |

The key lives in the Keychain through the secrets port and is registered for log redaction when saved and on its first
read (the 09B `RedactingSecrets` pattern). It is sent only as `X-API-KEY`, only to the configured https server address:
never to the wake address, and Manager calls never follow a redirect (a custom header would go with it). It never
appears in `settings.json`, an event, the window, an error text or a log. Every Manager call has a 15 s timeout.

### Inventory ledger rows (registered in chapter 14)

| ID | Contract | Measured true when | Guards |
|---|---|---|---|
| **M-MG8** | MC-MG8, MC-MG9 | For each enumerated input (window target with and without a visit, remote item, phone action, a follow, Unassigned, deleted session; idle by timer, lock, sleep; leaving idle by key, pointer, phone action, new photo, a photographer edit from any form (Mac or phone, undo/redo), a live tape press; an AI, research, default or read-back write never; launch) the desired activity is that row's single outcome; an archived or shop-only item on screen is published-item work while the camera target did not move; the launch `set` names nothing. | time on what the camera points at instead of what is on screen; lunch booked; time started by a launch |
| **M-MG9** | MC-MG10 | Published? equals its rule for every combination of `published_at`, cleared/restored, the shop-pictures fact and `Unknown` pending/failed; the fact survives Refresh, bring back and clearing. | a READY task reopened by a touch-up; first-time photography booked as published |
| **M-MG10** | MC-MG11 | Requests leave one at a time in sequence order; quick changes end in one `set` naming the latest state; a `takeOver` `set` unanswered after 60 s is replaced by one with `takeOver: false`; under a latch no `set` or heartbeat leaves except on Continue, Track here, open, leave or a photographer change; quit sends at most one `set` and exits within 2 s. | a forgotten Mac pulling time back; undoing a manager's pause; quit hanging |
| **M-MG11** | MC-MG12, MC-MG13 | A failure injected after the row's insert leaves neither the row nor `published_at`; held rows do not block; an asleep answer at night waits until 07:00 / 10:00 Stockholm (DST days included) or the next Manager answer; accepted task work is recorded only from a 200 owned by this instance whose `current` is task work for that session. | lost completions; night knocking; wrong accurate-time marks |
| **M-MG12** | MC-MG14, MC-MG16 | Item references omit empty and over-128 values; a fold happens exactly under its rule (enumerated SKU / barcode / contradiction / two-hit rows); each call carries the table's header and wakes only where the table says; the key never reaches the wake address, a redirect, a log, an event or the window; a preview's bytes never reach the disk. | duplicate or wrong items; a leaked key; a cached preview |

### Resolutions (inventory, 2026-12-11; ratified by the owner the same day: "eight calls are fine")

- **R-MG1** — Card 4 books an open archived or shop-only item as published-item work, while §2 and §6.1 say time
  follows "the active session", which for those items never moves (10H). Resolved for card 4: the tracker follows the
  screen (MC-MG8).
- **R-MG2** — §6.5 expects the launch `set` to be "normally nothing", but the app reopens the last session at launch.
  Resolved: the app starts idle, so time starts at the photographer's first input, not when the app opens.
- **R-MG3** — A shop product whose pictures could not be read yet: nothing while the read runs; published-item work if
  it failed (never reopens a task on a guess); corrected when a read succeeds.
- **R-MG4** — A photographer-action `set` retried more than 60 s after the action is sent as an automatic one
  (`takeOver: false`), so a late retry cannot pull time back from the Mac the photographer moved to.
- **R-MG5** — M-MG7's "zero calls for an hour after `activity: null`" contradicted §7's outbox backoff; the row now
  excludes deliveries of due outbox rows.
- **R-MG6** — §6.4's retry loop after a failed wake would start a new wake every 30 s (night alerts, wake §4). After a
  failed or timed-out wake only the photographer's next action (or Try again) wakes Manager again.
- **R-MG7** — Leaving idle does not override "stopped in Manager" or "continued on another device": a nudge on a
  forgotten Mac never resumes or takes time (§6.4 needs Continue / Track here or opening a session).
- **R-MG8** — The photographer named in a completion is frozen into the publish item when the publish is confirmed;
  without a chosen photographer then, no completion row.

## 11. Scope ladder (proposal)

| Must ship | Only if cheap | Deferred / non-goals |
|---|---|---|
| Settings → Manager (address, key, test, photographers, reason, on/off) | Item status before opening (contract §5.4): a line in the session header "Photography step waiting / will be added / no task" | Central Domain as a supplier (later; replaces Manager search) |
| Manager hits in New session search on the Mac and the phone; picking one | — (categories are the shop's product types: same-name proposal, §5) | Writing Manager's upholstery into a form field |
| Activity: set, heartbeat, answers, indicator, launch/quit, several Macs; the activity header and the wake flow | Health row for the outbox and the tracker | **Backfill**: completions for items published before this chapter (proposed non-goal: each republish completes them; say if you want a one-time run) |
| Completion outbox with `markTimeInaccurate` | | Any time computed or shown from our clock; Manager's task/step states in the UI |
| "Time on this item was wrong…" | | The measuring tape and shooting templates: untouched (contract §11) |

## 12. Measurement ledger entries (ratified 2026-12-11; copied verbatim into chapter 14)

| ID | Source | Measured true when | Guards |
|---|---|---|---|
| **M-MG1** | §6.1–6.2, MC-MG1 | For every sequence of photographer actions in the scripted day (open A, switch B, back to A, publish A, keep working, Sessions page, quit), each taken after the previous call was answered, Manager's fake receives exactly one `set` per change of the desired activity (MC-MG11), naming the right item and kind, never a nothing between two items, and nothing else but heartbeats; changes made while a `set` is in flight lead to at most one further `set`, naming the state current when the sender is free. *(Reworded by the inventory, E32.)* | time on the wrong item, on two items, or on none |
| **M-MG2** | §7, MC-MG4 | Every successful publish (first, republish, selection, changes-only) leaves exactly one completion row committed with it, a failed or cancelled one none; a row is delivered across a restart and a network loss until a final answer, and the completion carries `markTimeInaccurate: true` exactly when the status read at delivery shows an `open`, `pending` step and no task work on the item was accepted from this Mac (MC-MG13 §3), so a republish never marks a step that holds recorded time. *(Reworded, E32; card I1, E33.)* | lost completions; completions for failed publishes; Manager learning zero-minute photography |
| **M-MG3** | §6.3–6.5, MC-MG2, MC-MG3 | A new instance per launch; sequences strictly increase; a timed-out `set` is re-sent with the same body and sequence and a pending one is dropped when a newer `set` exists; failed heartbeats are not replayed; `takeOver` is true exactly on photographer actions (MC-MG11's cause list) and never on a `set` sent more than 60 s after the action. *(Reworded, E32.)* | double application; a forgotten Mac pulling time back |
| **M-MG4** | §6.4 | Each answer in §6.4's table (including `ended` by reason, `INSTANCE_SUPERSEDED`, `NO_PHOTOGRAPHY_TASK`/`ITEM_NOT_FOUND` fallback) leads to its stated next call or no call, and its indicator state; `changed_in_manager` is never followed by a `set` without a photographer action. | silently undoing a manager's pause; lost time on items Manager lacks |
| **M-MG5** | §1, §4 | With no key, a 401, a 404 `Not Found`, or no network: the capture, search (shop and Mac) and publish behaviour tests give the same outcomes as with the Manager integration absent, none of those operations waits on a Manager answer, and the indicator says why tracking is off. *(Reworded, E32.)* | photography blocked by Manager |
| **M-MG6** | §5, MC-MG6 | A Manager hit appears from 3 characters, folds into a matching shop/Mac row, and picking it makes an item with the hit's SKU, barcode = article number and the Manager link; the preview photo is never written to disk; the key never appears in a log, an event or the window. | duplicate items; leaked key; a transitional API woven into the app |
| **M-MG7** | §6.7 | Against stubbed answers (wake §5's table, every row): a 502/504 or timeout on a `set`, heartbeat or search starts exactly one shared wake flow and the waiting calls are retried with their same body and sequence after `READY`; the outbox and the launch reconciliation never wake; `FAILED`, 15 minutes, 429, unknown `version` behave as §6.7; every call carries the `X-Beyo-Activity` of MC-MG16's table; after `activity: null` an open app makes no call to Manager for an hour other than outbox deliveries of rows that are due. *(Reworded, E32, R-MG5.)* | Manager sleeping mid-session; night wake storms; time lost after a wake |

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
6. 2026-12-11 — **Mechanism inventory** (Opus, inventory role; chapter 16 E32). §10A added: MC-MG8 (the tracked
   session follows the screen, not the camera target), MC-MG9 (idle signals and macOS sources), MC-MG10 (published?
   from three stored facts, a new write-once shop-pictures fact), MC-MG11 (one activity sender: coalescing, causes,
   retry identity, a 60 s takeover window, latches, photographer change, quit), MC-MG12 (the completion row in
   `complete_publish_item`'s transaction, the worker frozen at confirmation, sender order, Stockholm hours, held rows,
   retention), MC-MG13 (accepted task work, `photographyRef`, `markTimeInaccurate`), MC-MG14 (item reference, the
   fold), MC-MG15 (wake joiners, no automatic re-wake), MC-MG16 (headers per call, the key). Ledger M-MG8…M-MG12; M-MG1,
   M-MG2, M-MG3, M-MG5, M-MG7 reworded so a test can decide them (§12, chapter 14). Probes on a local Manager
   (`evidence/manager_api.md`): a late takeover retry from a superseded instance takes the time back (P1); a republish
   without a reference marks a tracked step inaccurate (P2). Resolutions R-MG1…R-MG8 listed for ratification; owner
   card I1 open. Status stays RATIFIED (no material semantic change).
7. 2026-12-11 — Owner: card I1 = (b) ("about card I1: b"); R-MG1…R-MG8 ratified ("eight calls are fine"). Carried out
   as R-MG9 (MC-MG13 §3): the inventory's two-call note fails on never-worked steps (`NO_RECORDED_TIME`, Manager's
   code), so the sender reads the item status first and puts the mark on the completion only for an open, pending
   step on an item this Mac never tracked. M-MG2 reworded in §12 and chapter 14.
8. 2026-12-11 — Planning fold-backs (orchestrator, from the planner's handoff; neither changes what the owner
   ratified): §4 accepts http only to this Mac's own address, for the local Manager the owner chose (§14); MC-MG15 §2:
   a `set` naming nothing never joins a wake, and a change of D replaces a waiting `set`. Track planned as MG1…MG9
   (`docs/implementation/master_plan_manager.md`).
9. 2026-12-11 — Owner: the phone's New session search gets "In Manager" like the Mac (§5; the plan had left it out
   because the chapter did not name the phone); Manager's categories are the shop's product types, so the same-name
   proposal suffices and the mapping table leaves the scope ladder. Planned as MG6·U4 and MG8·U3.

10. 2026-12-12 — Owner, after MG1…MG9 were built: (i) the "In Manager" hits use the same card as shop results, no
   upholstery or swatch (upholstery is a later item property, not identity) (§2, §5); (ii) card MG3-1 answered (b):
   after a crash this Mac takes back its own leftover activity at launch (§6.5). Both are corrections still to build
   (`docs/implementation/corrections_manager.md`, MGC1–MGC2); changelog E36.

11. 2026-12-12 — Owner at the try-out, "the header is super cluttered": the header's "Who's shooting?" text and the
   time indicator pill are replaced by one round avatar with the initial, right-most (after ⋯ in a session, after New
   session on the Sessions page); tapping it shows who is shooting, the tracking state and Manager settings (§6.4); a small dot on it only when
   something is wrong.
   The tracking switch's note names what is missing, and a single listed photographer is the one shooting (MGC3).
   Correction MGC4; changelog E37.

12. 2026-12-12 — Owner, while the measuring tape (10I) was built: any input the photographer makes counts as activity
   for the idle rule, through one central reusable activity signal (MC-MG9 §1 (d)); built in the tape track
   (`docs/implementation/plans/MT1A_activity_signal.md`); changelog D41.

13. 2026-12-14 — Owner, at use: Manager hits could not be picked on the phone (the phone allowed a hit only with a SKU
   proposal, and none is made without `sku_prefix`), and on the Mac a hit without a SKU asked for one by hand. New
   SKUs are now made as Manager makes them, `<prefix><N>-<DDMMYY>` from the item type and the day, for every new item on
   the Mac and the phone; a type without a house prefix asks for the SKU; the prefix table is a fixed copy of Manager's
   (05B MC-22 amended). The phone's New item sheet gets an editable SKU box. Correction MGC5; changelog E38.

## 16. ⚠ OWNER DECISIONS REQUIRED (0; card MG3-1 answered (b) 2026-12-12; card I1 answered (b) 2026-12-11, R-MG1…R-MG8 ratified; cards 1–9 answered 2026-12-11)

**Card MG3-1 — After a crash, should this Mac take back its own leftover time at relaunch?** (answered (b), owner 2026-12-12: "yes b")
*Story.* The app crashes while you shoot PSMT-01; you restart it within a minute. Manager still holds the crashed
copy's time and refuses the new one as "another device", so nothing is booked until you act. *Branches.* (a) keep;
(b) the Mac remembers its last launch and takes back only its own leftover. *Answer.* (b), §6.5. *Trace.* MG3 review
r1, probe P4, MC-MG11 §4.

**Card I1 — When a piece is republished, may Session Manager mark Manager's photo time as wrong?** (answered (b), owner 2026-12-11; carried out as MC-MG13 §3)
*Story.* You shoot the armchair on the studio Mac; Manager books 40 real minutes, and the first publish closes the
step. Weeks later the work Mac fixes a typo and republishes. That Mac never tracked the armchair, so today's rule
sends "time inaccurate", and Manager marks your 40 minutes as wrong; the armchair's cost falls back to the typical
time. We made this happen on a local Manager.
*Branches.* (a) Keep the rule: a publish from a Mac that did not track the piece always marks the time. (b) Mark only
a step that this publish actually closes: send the completion, and only when Manager says it just closed a step this
Mac never tracked, mark that step.
*Recommendation.* (b): untracked new work is still marked, and real minutes recorded earlier are never undone.
*On silence.* The gate holds for the completion sender; the rest can be planned.
*Trace.* §7, §10A MC-MG13, M-MG2.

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
