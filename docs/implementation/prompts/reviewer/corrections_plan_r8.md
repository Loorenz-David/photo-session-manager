---
plan: corrections
role: plan
round: 8
date: 2026-11-30
---
# Plan instant response, the quick picture, fewer trips and the day's fixes (book 10J LV-D23, 10G §12 rule 6 amendment, changelog D27) — two or three milestones

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR11 are APPROVED (`docs/implementation/STATUS_corrections.md`). The owner worked a real day with the CR11 build
and decided what changelog **D27** records. Read `docs/intention/book/10J_live_preview.md` row **LV-D23** whole (and
LV-D21 (1), LV-D22, MC-LV1–3), `10G_shooting_templates.md` §12 rule 6 with its 2026-11-30 amendment, changelog D23–D27,
`docs/implementation/master_plan_live.md` (PH6/PH6a, PH7, PH9.5a pending chain, CS contracts), this track's
`master_plan_corrections.md` (PB playout, RV, LM, FP, ET/RU, comparison contract) and `docs/process/flow.md` §10, §4,
§7A. The day's log is `/Users/davidloorenz/Downloads/psm.2026-11-30.log` (outside the repo; never copy it in; cite
times and counts only).

## What the orchestrator already found (verify each before writing rows)
**Phone today (map by a read-only explorer, file:line in this worktree):**
- One `useReducer` in `apps/desktop/src/phone/PhoneApp.tsx` (~:61; reducer `state.ts` ~:92–200). `view: PhoneSession`
  is replaced wholesale by `readSession()` (PhoneApp.tsx ~:110–125, "last request wins" by an `asked` counter, no state
  version). Reads are triggered by every WS `{type:'session'}` (~:161), every (re)connect (~:198), after every
  successful POST (~:286, 318, 360, 455, 492) and after most refusals (`refused()` ~:128–139). No polling.
- Every POST answers `{ok:true}` (reframe answers `{revision}`, ignored). Waiting actions: `choose()` / Next
  (~:278–290 → POST `/current`, `CurrentShots::set` in memory, `crates/core/src/services/current_shot.rs` ~:303–334),
  retake from the photo drawer (~:310–322), reframe Done/Reset (~:350–377). Already optimistic: drops and swipes via
  the PH9.5a pending chain (`pending = applyDrop(view, …)`, `arrange.ts` ~:102–135, settlement ~:394–434, 8 s
  `DRAG.pendingMs`), but it covers only `Dock`; `currentShot`, `nextStep`, item rows, `previewSubject`,
  TemplateLayer/Stage read the Mac's `view`, and `applyDrop` does not change `current`/`counts`. Focus is optimistic;
  the shutter only flashes; the waiting tile (`shot.incoming`) comes from the server after `bind_exposure`
  (`current_shot.rs` ~:361–441).
- Server (`crates/integrations/src/phone/routes.rs`, `ws.rs`): each POST runs `verify()`, which writes
  `last_seen_at` on every request including images (`pairing.rs` ~:71–77). One move/classify/retake emits a
  `PhotoChanged` per changed photo plus `SessionChanged` (`template_placement.rs` ~:715–732); each becomes a WS
  `session` message (`ws.rs` ~:129–159; `rev` is a global counter the phone ignores and GET `/session` does not
  carry), each a full GET running `phone_view()` (a DB transaction plus a stat+hash of every preview file,
  `phone_view.rs` ~:128–139). Every file response is `Cache-Control: no-store`, no ETag (`routes.rs` ~:212–222),
  including hashed `/assets/*` and versioned previews (`?v=`); container examples have no version (`api.ts` ~:198).
  No request ids; POSTs are not idempotent.
- Mac workspace (`apps/desktop/src/features/workspace/useWorkspaceState.ts`): custom hooks + Tauri; `run()` applies an
  optional optimistic `setView`, defers event reloads while commands are in flight, reloads once after (precedent).

**The day's log (counts):** 952 GET `/session`, 235 of them < 100 ms after the previous; an action's result shows
0.4–0.9 s after the POST (the server decided in < 1 ms). Shutter → photo on the phone ≈13 s median: exposed 0.6 s,
→ FTP start 0.9 s, upload 3.3 s (≈39 MB), filed → row 1.1 s (`filed_to_row_ms`; find what takes it), row → preview
6.8 s median, p90 8.2 s, max 11.5 s (Capture One import + style + render). 98 of 132 exposures were fired on the
camera body (`association=none`), 34 from the phone. Photos all landed in the right shot (0 `bound exposure=none`).
Live: ≈17.4 fps, frame age ≈165 ms avg, a ≥ 400 ms gap in 98 of 328 visible 10-s windows (CR6 log: 29 of 63), not
correlated with FTP uploads or preview downloads. Four camera drops (`sdk_error=0x8207`, ≈17 s after
`NetworkErrorOccurred`; no uploads during, i.e. camera asleep/off); when back it connected in ≈1 s, but the first
attempt after each drop ended `GetFingerprint failed … duration_ms=75001`. Capture One `open_session` switch ≈1.6 s
avg (max 2.3 s), `leave_session` ≈1.0 s. `storage.not_cleared` for the same 5 items every ≈15 min all day (one
`read failed error=not_found: product …`, the others `missing=n`).

## What to plan (LV-D23 and the 10G amendment are the contract)
1. **Fewer trips (LV-D23 (4))**: a session revision carried by GET `/session`, the WS `session` message and every POST
   answer; POSTs answer with the new `PhoneSession` (or the phone reads once if a POST cannot); the phone applies a view
   only if its revision is newer than what it shows; several WS `session` messages in a row become one read (state the
   rule); cache headers: hashed `/assets/*` and versioned previews kept (immutable), container examples get a version
   and are kept, `phone.html` revalidated; `verify()` stops writing per picture request (state how `last_seen_at`
   stays useful, e.g. at most once a minute); `phone_view()` cost per read stated and reduced if it stats/hashes every
   preview each time.
2. **Instant actions (LV-D23 (1)(2))**: one general pending layer (extend the PH9.5a chain, do not add a second
   mechanism) holding the actions not yet confirmed, re-applied over every incoming view until the Mac's revision
   includes them, read by **every** consumer of `view` (Stage/TemplateLayer, currentShot, nextStep, item rows,
   previewSubject, Dock, Preview). Covers choose/Next, retake (drawer and swipe), move, classify (Main/Condition and
   the emptied shot becoming current), delete, reframe Done/Reset. The phone predicts with the same rules as the Mac
   (CS1 advance rules `current_shot.rs` ~:235–270, 401–409; `shot_filled`, `not_in_template`): say where the rules live
   on each side and how a test keeps them the same. Requests sent in order, each with a client request id; the server
   remembers recent ids per pairing and answers a repeat without doing it twice (state the window). A refusal undoes
   only that action and what was stacked on it, with the reason's short text (list the texts per error code in
   `wire.rs`). Reconnect: unconfirmed actions are resent with their ids. The 8 s timeouts: restate.
3. **The quick picture (LV-D23 (3))**: at the camera's exposure (`capture.exposed`, whoever fired: phone, Mac or the
   camera body) the Mac keeps the newest live frame as that exposure's quick picture and shows it at once in the shot
   (Mac workspace containers, browser and photo view; phone dock, Preview, photo drawer), under the loading sweep, until
   the real photo's Capture One preview exists, then the quick picture goes (state retention/cleanup). On the phone a
   phone shutter also shows its own last drawn frame and moves to the next shot immediately (pending layer), reconciled
   with the exposure. Find out: whether the Mac holds live frames when no viewer demands live (MC-LV2 demand; if not,
   decide the smallest sound rule, e.g. keep pulling at a low rate while connected, or "no live picture at that
   moment → the sweep only", and measure the cost); where the quick picture lives before the photo row exists (the
   exposure / incoming shot) and how it passes to the photo at arrival; geometry (live frame size vs RAW aspect; how a
   crop made on the quick picture maps to the real photo — compositions are stored relative to the picture; state it
   and test it), crop and framing (Mac reframe and phone ReframeEditor) allowed on the quick picture and kept when
   the real photo arrives; a file that never comes (the not-received notice) and a retake while a quick picture shows.
   No RAW built-in JPEG step (owner). Additive storage only (`ensure.rs`, no numbered migration).
4. **The day's fixes**: (a) the first reconnect attempt after a drop gives up much sooner than 75 s (find the
   connect/`GetFingerprint` timeout in the sidecar or adapter; state the new bound and that a slow-but-good connect
   still succeeds); (b) opening a session does not wait for Capture One's folder switch (state the ordering guarantee
   so a photo arriving during the switch still files into the right session/folder and Capture One catches up);
   (c) a `storage.not_cleared` that cannot change on its own (product gone on Shopify) is told to the person once and
   not retried all day; the `missing=n` cases: find out why they stay and say what the person sees; (d) one measurement
   that locates the remaining live freezes (camera → Mac vs Mac → phone vs phone draw), LM-style, in the existing
   summaries; (e) `filed_to_row_ms` ≈1.1 s: find what it waits on and remove avoidable waiting if cheap.
5. **Compare previews together (10G §12 rule 6 amendment)**: the two crop previews together, side by side and touching,
   same size, in one place under the two shots (`TemplateExample.tsx` / the CR11 comparison view); also the CR11
   backlog note "compared picture about 12 px narrower".

## Constraints
- **Two or three milestones** as sizing demands, ordered by risk: e.g. CR12 = fewer trips + fixes + compare previews;
  CR13 = instant actions (pending layer, request ids); CR14 = quick picture on both apps (or CR13 = both if it fits).
  Ids `CR12_…` (`depends_on: [CR11_all_fields_and_comparison]`), then `CR13_…`, `CR14_…`. Projection off; ordered units;
  ≤ 8 criteria per unit. Implementer: Claude (`PSM_IMPLEMENTER=claude`).
- Behaviour tests at boundaries: testkit suite (revision on reads/answers, request-id repeat, quick picture through
  exposure → arrival → preview with a crop made before arrival, no-live-frame case, file never comes, old database),
  the phone server's test client (WS coalescing, cache headers), vitest for the phone (instant choose/Next/retake/move/
  delete/classify/reframe, a refusal undoing one action of a stack, a stale view not overwriting a newer one, the
  shutter's quick picture and advance, reconnect resend), vitest for the Mac (quick picture in the workspace, compare
  previews), the sidecar's ctest in stub mode for the connect timeout if it lives there. No camera, phone, Capture One,
  Shopify or network in the suite. Mind the phone's slow Android (keep the pending layer cheap per frame: it must not
  run on every live frame).
- Keep it simple, the owner's style; no design prototype; reuse the loading sweep, the pending chain, the reframe
  editors.
- Format as `plans/CR11_all_fields_and_comparison.md`. Manual try-out in owner words per milestone (a real session,
  wireless: shutter from the phone and from the camera body, crop on the quick picture, change shots fast, drag and
  swipe, switch the camera off and on, open a session).
- Guide updates (flow §7A): `02_architecture.md` (phone sync model: revision, pending layer, request ids; quick
  picture), `03_rules_and_principles.md` if a rule changes (client prediction must match the Mac's rules),
  `04_change_impact.md` (CS rules ↔ the phone's prediction; preview pipeline ↔ quick picture; cache headers ↔ versions),
  `05_working.md` (new or changed log lines; a `phone.request` duration if added). Amend master plan contracts (dated,
  citing LV-D23): a sync contract (revision, answers, coalescing, request ids), the pending-layer contract (replaces
  PH9.5a's scope), a quick-picture contract, and notes on CS, PB, LM.
- Planner lessons from earlier reviews: search every component that renders a changed element (the phone has several
  readers of `view`; the Mac shows photos in several places); count fixtures by type; write rules an editor or a
  predictor depends on into the contract before the rows that use them.

## Write
- `docs/implementation/plans/CR12_….md`, `CR13_….md` (and `CR14_….md` if split); append to
  `docs/implementation/phases_corrections.txt`; amend `docs/implementation/master_plan_corrections.md` (names,
  contracts, tracker, sequencing).
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r8.md` (as r7), the milestones in plain
  words, `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap LV-D23 leaves open.
Commit nothing. Change no code. Do not edit the book.
