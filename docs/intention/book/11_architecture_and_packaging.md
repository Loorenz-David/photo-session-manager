# 11 — Architecture and packaging

## Processes
One native process: the Tauri application. Its Rust side is the backend (application services,
domain, persistence, jobs, provider queues, watcher); its webview hosts the React UI. In
development the UI runs from Vite inside the Tauri dev window. There is no second backend
process. **Python is optional**: introduced only as a Tauri sidecar when a concrete need is
demonstrated (local vision, image processing, a specialised model); none exists in the MVP. **One native sidecar exists:
the camera sidecar** (C++, built with CMake against a vendor SDK kept outside the repo, shipped as `externalBin`; its vendor runtime
is installed by the user as a camera support package): chapter 10E. The FTP receiver runs inside the Rust process.
The camera runtime (sidecar, receiver, ledger) is created once per process, outside the runtime a settings save rebuilds
(10E MC-31, **ratify R-I18**); the sidecar runs from the support package folder; `Info.plist` declares
`NSLocalNetworkUsageDescription` (10E §Camera support packages, **ratify R-I36**, spike S4).

## Frontend ↔ backend (A1, resolved R26)
The window calls typed Tauri commands and subscribes to Tauri events. Command and event types are
generated from the Rust signatures into TypeScript (tool chosen by the planner); components never
call `invoke` directly, they call `services/`. The phone remote (chapter 04 S-M, N3) is served
later by an HTTP + WebSocket server embedded in the same Rust process, exposing the same
application services; under H8 it is an addition, not a change.

## Layers (owner memo, 2026-10-24) and the dependency rule
```
frontend         React/TS/shadcn; services/ (typed bindings); no business rules
core             domain: Item, Session, Photo, Attribute, schemas, states, publish/export jobs
services         session, photo, file, jobs, integration coordination, AI orchestration (later)
integrations     camera providers, editing providers, commerce/publishing adapters
infrastructure   Tauri commands/events, SQLite, filesystem, OS APIs, task execution, config
```
Rule: core depends on nothing above it. Services depend on core and on the *interfaces* (traits)
of integrations and infrastructure, never on Capture One, Shopify, SQLite or Tauri types.
Adapters and infrastructure implement those traits. Tauri commands are thin: parse, call a
service, serialize. Services are callable from tests with in-memory implementations. These are
boundaries, not a framework: the MVP implements only what it needs inside them.

## Repository layout (proposal; the planner fixes crate names)
```
apps/desktop/src/          React app
apps/desktop/src-tauri/    Tauri app: commands, events, lifecycle, config (infrastructure edge)
crates/core/               domain + services (no Tauri, no SQL, no HTTP)
crates/integrations/       camera/, editing/capture_one/ (with jxa/ scripts), commerce/shopify/
crates/infra/              SQLite storage + migrations, fs + watcher, job runner, osascript runner
docs/                      intention book, evidence, checklists, plans
claude_design/             design handoff (reference, read-only)
```
A Cargo workspace. Fewer crates are acceptable if module boundaries keep the dependency rule.

## Packaging spike (first stage, before UI features)
Build the Tauri app and verify on this Mac: macOS Automation permission for Apple Events to
Capture One, attributed to the bundle and remembered (`NSAppleEventsUsageDescription`); spawning
`osascript` from the bundle; FSEvents watch on the capture folder; SQLite in the app data
directory; the capture-done hook reaching the app (VERIFY-8); an ad-hoc-signed `.app` copied to
the work Mac launches (Gatekeeper right-click Open). Outcome recorded in evidence before any UI
phase.

## Phone remote (book `10J`, ratified 2026-11-26)
The owner's **Shoot Companion** design (10J LV-D15): a separate mobile entry of the same React/TypeScript
frontend, served on the LAN by the embedded HTTP + WebSocket server, opened via a QR code with a pairing token
(per phone, revocable), **plain HTTP for now** and no secure-context API (HTTPS later on an owner domain, 10J card
LV3). It follows the Mac's active session (LV-D18). Live frames: WebSocket to phones; a Tauri channel for a later
desktop live view. New services for live view, focus and the current shot sit behind the same application
services; the server and Tauri stay thin (H8).

## Updating to a new version (owner 2026-12-01, changelog D29)

Owner: "the new app version is packed in a zip that I take to the work pc … I unpack it and then move it to the
applications replacing the old one, but then after I do that and I try to open that new app it doesn't open, it stays
opening (the icon on the bottom bar jumping); I have to command + option + esc to force quit, then I have to restart
the pc to be able to open it, and then after that when I open the app it asks me about the keychain permissions. I
should be able to open the new app without having to go through all that." The work Mac's log of that morning: the old
version stopped writing at 07:24 without a clean exit and the new one started only at 07:32, after the restart; macOS
kept the stuck old copy and the new one could not start beside it. Every build was signed with a one-off signature, so
macOS treated each version as a new app and asked again for every saved key.

Decided:
1. **Quitting always finishes:** the app quits within a few seconds whatever the camera, the phone server or Capture
   One are doing; anything still running is left behind cleanly, and the camera helper ends with the app.
2. **A new version starts even after an untidy end:** at start, a camera helper or other leftover of an earlier run is
   ended before anything waits on it.
3. **One installer step:** the zip holds the app and an "Install Session Manager" step. Opening it quits a running
   Session Manager (it asks first, and ends it if it does not quit), puts the new app in Applications in place of the
   old one, and opens it. Moving the app by hand keeps working.
4. **One signature for every version:** builds are signed with the same local signature (made once on the build Mac),
   so macOS knows each new version as the same app and does not ask again for the saved keys. The first version with
   that signature asks one last time ("Always Allow").

## Instant actions, one standard (owner 2026-12-06, changelog D31)

Owner: "the current pc system is reacting slow, we need to work on optimistic behaviour: when I classify images on the
pc (approve, condition, delete) it takes time for the UI to react, I need optimistic reactions so that I can work
fast"; "when I finish shooting on a session I tap Arranged — next and that sends me to the session listing with the
search bar open, this is also taking its time, it needs to react fast (standardised optimistic approach)"; "have a
look at the optimistic system to see if we can centralise it to standardise it … we will start applying it to the
majority of actions regarding the photographer flow to move and work fast; the system shouldn't slow down the physical
part of the work."

What the code does today (orchestrator's reading, 2026-12-06): the phone has its own instant layer (LV-D23: a
predicted result shown at the tap, actions sent in order with an id, a refusal undone with a notice); the Mac's AI
review page has a second, separate one (D28); everywhere else on the Mac an action waits for the Mac's answer and
then re-reads the whole session before anything moves (Main / Condition / Delete included), and every "changed"
message makes several parts of the window re-read their data again. "Arranged — next" waits for the arranging (which
also looks through every session for a next one it no longer uses) before the Sessions page opens.

Decided:
1. **One way to act, everywhere in the photographer's flow, on the Mac and the phone:** the result shows at the tap;
   the work is done in the background, in the order the person acted, each action once (a resend never doubles it);
   the person keeps working while earlier actions are on their way; a refusal undoes only that action, quietly, with
   a short reason; nothing waits for a whole page to be read again.
2. **One set of rules for the shown result:** the Mac and the phone work out the shown result with the same rules
   (one shared piece, kept equal to what the Mac stores), so both show the same thing.
3. **Where it applies first:** in an open session on the Mac: Main, Condition, Delete (keys, buttons, swipe, menu,
   drag) with the next photo opening at once, undo and redo, move and reorder, Split / Normal, framing saves and
   applying a framing; "Arranged — next" (the Sessions page with the New session search opens at the tap; the session
   is marked arranged and research is queued in the background, and a failure says so without taking the person
   back); opening and switching sessions; starting a new session; the template editor's saves; the AI review page
   and the phone move onto the same standard. Later actions of the photographer's flow use it by default.
4. **Told once, read once:** a change is announced once, and each part of the window re-reads what it shows at most
   once per change (not three or four times).
5. **Measured:** the log tells how long each action took in the background, so a slow one can be found and fixed.
6. **Not faked:** work whose outcome the person must see happen (publishing to Shopify, a research run's progress,
   the camera taking a photo) keeps showing its real progress.
7. **Screens open with what was last seen (owner 2026-12-08, changelog E14).** Owner: "every time I go back to the
   session listing it reloads the items — why, when it already loaded them once? If something new changes it should
   update"; "opening a session is slow on the images, and opening the Details tab is slow: can we implement the
   optimistic principle here?" Today every screen starts empty and reads everything again each time it opens
   (orchestrator's reading: `lib/pending.ts` `usePageData` keeps nothing between visits). Decided:
   - **One place keeps the last answer of each screen** (the Sessions page per search, filter and page; an open
     session's photos, drawings and header; an item's Details and its AI review), for the life of the app. Going back to
     a screen shows that answer **at once**, and it is brought up to date in the background; only what changed moves.
     The change messages that already exist (rule 4) update the kept answers, so a screen not on view is current when it
     comes back. A screen seen for the first time loads as fast as it can and shows what it has as soon as it has it.
   - **A session opens without waiting for anything else (defect, owner 2026-12-08: "capture one opens the session
     after about one and a half second, then the session manager shows the session after about half more second — why
     does session manager need to wait on capture one? can't it open the images first independently?").** By design
     the Capture One switch runs in the background and the session's view is read from the app's own data, yet on the
     work Mac (log of 2026-12-08, 51 opens) the open action takes ~0.9 s (median; up to 2.8 s) before Capture One is
     even asked, and the window shows the session only after Capture One has switched. The app's data is one shared
     connection, so a read waits behind any other work holding it (the switch's bookkeeping, the camera, the phone).
     From now on the session shows at the tap from what is kept (below), is never held by the open action, the Capture
     One switch or the shop, and a fresh read follows without queueing behind them; whatever holds the shared data
     across a slow step (Capture One, the camera, the network) stops doing so.
   - **Open sessions are kept ready (owner: "caching open sessions because they will 100 % be opened constantly until
     resolved, and there are no more than 60 sessions open in a week").** Every unpublished session's view (photos,
     template, drawings, header) is read once when the app starts and kept current by the change messages, on the Mac
     and for the phone (the phone's Sessions screen and session open answer from the same kept views, so the phone
     opens a session as fast as the Mac). Their small pictures (the existing 640 px thumbnails; the stage's picture of
     the likely next photo) are loaded ahead. A session leaves the kept set when it is published; a published one is
     read on demand as today.
   - **Details opens at once** with the item's last known form, values and suggestions; anything still loading shows
     in place, never as an empty dialog.
   - **Measured:** the log says, per screen open (Sessions page, a session on the Mac, a session on the phone,
     Details), how long until its data showed, whether it came from what was kept, and for each read of the app's data
     how long it waited for the shared connection and how long it worked, so a slow one is found from the log.
   - **The window keeps its answers with TanStack Query (owner 2026-12-08: "this sounds like a state machine issue,
     where the frontend uses something like TanStack and Zustand to manage the obtained info, caching and keeping data
     fast accessible while still being capable of updating any new incoming data from the backend").** The window's
     kept answers (bullet 1, Details, the drawings) live in one TanStack Query client: shown at once, refreshed in the
     background, updated or invalidated by the change messages, prefetched where a next screen is likely. The instant
     layer of rules 1–3 (actions shown at the tap) stays as it is; Zustand is not added.
   - **All of the window's data, one understanding (owner 2026-12-08: "shouldn't we treat the whole frontend with that?
     the status pills, AI research, the AI illustrations, everything handled through frontend state, so that a new
     window somewhere doesn't fetch data again but uses what is already brought, all having the same understanding,
     nothing drifts apart, all fast and responsive").** Every read of the app's data in the window goes through the
     one query client: sessions and their pills, an open session, research and AI review, drawings, labels, badges and
     conversations, templates, settings, health, publish. Two parts of the window showing the same thing read the same
     kept answer, so they never disagree; opening a panel or dialog that shows data already brought reads nothing
     again. The change messages are listened to once for the whole window and update the kept answers. An action's
     shown result (rules 1–3) is written into the same kept answers, so every part of the window shows it at once. A
     check in the test suite refuses a screen that reads the app's data around the client. The phone's page does the
     same with its own client (it cannot share the Mac window's memory; the Mac keeps both in step, bullet 3).
   Nothing here changes what is stored or published; a kept answer is never used to write.

## The app's database stays fast as it grows (owner 2026-12-09, changelog E15)

The app's data is one SQLite file on the Mac (WAL mode, one shared connection: every read and write takes turns,
rule 7). A year of work is about 3,000 sessions, 60,000 photos and several hundred thousand background-job rows
(~60 sessions a week, owner). Measured by the orchestrator on a copy of that size (2026-12-09): opening a session is
fast because its questions are indexed, but the background job table has no index and is never cleared, and three
job workers each ask it for their next job every 50 ms. Each ask reads the whole table while holding the shared
connection: 0.13 ms at today's 6,000 rows, 8 ms at a year's 400,000 rows, about half of every second during which no
screen can read. Finding a photo by its file (each arrival, render, hash) reads the whole photos table too. The owner
decided ("let's fix it"):

1. **Every question the app asks often is answered by an index.** No query the app runs during work reads a whole
   table that grows with work (jobs, photos, sessions, items, links, publish, notifications, research, drawings). A
   check in the test suite asks SQLite for the plan of every query the app runs, on a database the size of a year's
   work, and fails on such a read. A list shown on purpose (all sessions, all templates) is allowed with a written
   reason.
2. **Background jobs are kept only as long as they are useful.** Waiting and running jobs are never cleared.
   Finished and failed jobs are cleared after two weeks, except a job still needed: the export of a session not yet
   published, a publish step not yet confirmed, and the last job of each kind for a photo of a session not yet
   published, so "retry failed renders" still finds it. A question that asked "was this ever done?" (has this file
   been hashed) reads the result itself (the photo's hash, the preview's file), never an old job row. Clearing runs
   in small batches in the background, never in one long hold of the connection. The Capture One hook log (about
   15 rows a photo, never read once handled) is cleared after two weeks the same way.
3. **A retry does not add a row.** Rendering a preview again for the same file reuses its job row, so a file that
   keeps failing does not grow the table (one test photo had 1,131 rows).
4. **SQLite is kept in shape.** It refreshes what it knows about the tables (`PRAGMA optimize`) at start-up and after
   clearing. Writes use SQLite's usual setting for WAL mode (`synchronous=NORMAL`), which keeps the file intact
   if the app stops. A Mac power cut can lose at most the last moments of writes.
5. **Measured.** At start-up the log states the size of the jobs table and how many rows were cleared. A job worker's
   ask that takes longer than a few milliseconds is logged like any slow store call (`store.slow`).

Nothing here changes what the app shows, stores for an item or publishes.

## Not in the MVP
Signed or notarised installer, auto-update, licensing, multi-window, Python component.
