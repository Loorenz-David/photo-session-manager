---
plan: corrections
role: plan
round: 13
state: DONE
date: 2026-12-06
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 13: milestones CR23, CR24 (changelog D32; book 10J LV-D26 "Sessions from the phone")

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24). CR22's Tracker line reads APPROVED (2026-12-06);
  every CR1–CR22 Tracker line reads APPROVED. HEAD `261d5067` (D32 and LV-D26 committed there, with this round's prompt).
- **Verified in code** (each plan's "What planning found" has `file:line`):
  - **Nothing on the Mac listens to `active_session_changed`.** Activation comes only from the window's route
    (`useCaptureTarget`, `useResumeActiveSession`). A follower that only navigated would make the route activate the
    session a second time (a second Capture One switch), or deactivate it on a leave.
  - **The phone with no session** shows one line of text. Every phone action is guarded by the active session, and the
    send loop refuses an action with no view, so session actions cannot simply go through today's path.
  - **Next** is drawn in one place only (`ControlBar.tsx`, label from `state.ts` `nextStep`). The Menu is `ItemDrawer.tsx`.
  - **Search** matches title and SKU only. `SessionListRecord` has no barcode, but `items.barcode` exists, so no schema
    change is needed.
  - **Covers.** A 640 px thumbnail already exists for each adjusted preview (`thumbnail_path`). No phone route serves it.
  - **The Mac's New session logic** lives in private helpers of the desktop crate (`search_local`, `search_shop`,
    `session_page`, and the item and session-creation commands).
  - **The barcode decoder** has no package today. `zxing-wasm` 3.1.8 (MIT) was read from its installed type files: about
    43 kB of script and 946 kB of wasm. Its wasm loads **from jsDelivr by default**, so `locateFile` must point at the
    file the Mac serves. The phone server has no `wasm` content type yet.
- **Design** (master plan §5 v13, written before the rows):
  - **SX1–SX10: one set of session actions.** A Tauri-free module, `session_actions`, that the Mac's commands and the
    phone's routes both call: search (SKU, title or barcode), the open sessions, covers (thumbnail only), open, leave,
    finish (arrange then leave), the items, start, and the set fields. Request ids, one `action.done … by=mac|phone`
    line, and one event, `PhoneOpenedSession`, sent only for phone-made switches.
  - **MF1–MF4: the Mac follows.** The event moves the window with `follow`, which marks the target as already switched,
    so nothing is switched twice. If one of the Mac's own switches is still answering, it reads the active session once
    afterwards and shows that. Following closes the New session and assign dialogs and keeps the leave guards.
  - **PS1–PS11: the phone.**
    - Gated by two new `FEATURES` entries, so old and new pages and Macs work together.
    - The phone's target is predicted from its pending session actions.
    - Session actions run on the phone's one lane, with the log subject `sessions` (this is the IA amendment). They wait
      for a pending capture of the session they leave, so no photo lands in Unassigned.
    - Covers the Sessions screen, ‹ SKU, Done (same element), the Menu, starting, the set-fields step and the scan.
  - **v13 notes:** IA1, IA9, PH4, SY, SH1 (card 1 of r12 as the owner answered it: the step waits for the shop's
    values), LV-D18.
- **Milestones.** Counted with `grep` on `^| CR<n>·C<k>(<row>)`:

  | Milestone | Unit | What | Criteria | Rows |
  |---|---|---|---|---|
  | `CR23_phone_sessions` | U1 | the shared session actions and the phone's session routes; barcode in session search; covers; the event (SX1–SX7) | 7 | 21 |
  | | U2 | the Mac follows the phone ("Opened on the phone"; no double switch; dialogs, leave guard, visit) (MF1–MF4) | 2 | 8 |
  | | U3 | the phone's Sessions screen, open at the tap, ‹ SKU (PS1–PS6) | 5 | 14 |
  | | U4 | Done in place of Next; the Menu's Arranged — next and Sessions (PS7–PS8) | 2 | 8 |
  | `CR24_phone_start_session` | U1 | starting on the shared actions; the Mac's item commands moved; the set fields; `application/wasm` (SX8–SX10) | 7 | 18 |
  | | U2 | starting on the phone: the groups, the set-fields step, New item, the barcode scan (PS9–PS11) | 4 | 9 |
  | **Total** | | | **27** | **78** |
- **Settings.**
  - Gates: CR23 needs CR22; CR24 needs CR23. Both are `difficulty: high` and `projection: no`. Master plan §3 v13 gives
    why projection is off: every observable is ours, and the decoder never runs in the suite (a fake `loadDecoder`).
  - Implementer: Claude (`PSM_IMPLEMENTER=claude`, no `implementer:` key).
  - Schema: none. The phone wire only gains things (new routes, `"sessions"` and `"start_session"` at the end of
    `FEATURES`).
  - The suite needs no camera, phone, Capture One, Shopify, OpenAI or network.
- **Guide updates (flow §7A)** are named in each plan:
  - `02` architecture: the shared session actions, the Mac following, the phone's screens, starting, the scan.
  - `04` change impact: `session_actions` ↔ the Mac's commands ↔ the phone's routes; `phone_opened_session` ↔ the Mac's
    route and `useCaptureTarget`; the barcode in `SessionListRecord`; the decoder ↔ `content_type`.
  - `05` working: the routes, the `action.done … by=` lines, and the decoder (version, licence, size, lazy load).
- **Choices made where the prompt or book left room** (master plan §8 v13; none needs the owner):
  - ‹ SKU, Menu → Sessions, Done and Arranged — next all **leave** the active session. LV-D26 (8) files camera photos to
    Unassigned on the Sessions screen. To go back, tap the session in the list; it opens at once from the view cache.
  - The Mac's Header "Arranged — next" stays as CR21 made it, on the session's lane. The phone's `finish` composes the
    same two functions. The prompt asked to switch the Header "with no behaviour change", and sharing the functions
    meets that without moving a lane action off its subject.
  - The Mac's New session dialog TypeScript is unchanged. CR24 moves only its commands' Rust bodies.
  - The Sessions list reads once per showing, plus once per higher `rev` on the socket. The Mac sends nothing new for
    sessions that are not active (item 6).
  - Smaller choices:
    - ‹ SKU is hidden in simplified view.
    - Remote sessions are refused on the phone and show no cover.
    - A New item's title is the typed text, or the SKU when nothing is typed.
    - On iOS the search box after Done may need one tap before the keyboard shows.
- **Totals after v13** (recounted over all 24 plan files): 24 milestones, 81 units, 326 criteria, 946 rows. Every unit
  has at most 8 criteria.
- **Not touched.** No code was changed. No book chapter was edited. Nothing is committed.
- **Limits of this session.**
  - The decoder's API was read from its type files in a scratch install (`/tmp/psm-zx`, left in place). It was not run
    on a real label; CR24's try-out does that.
  - iOS focus behaviour after Done is known, not measured.
  - A tethered camera's switch may exceed the phone's 8 s bound (§8 v13). The owner's wireless camera does not wait for
    it.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner: the book (LV-D26, D32, the r12 card answered) settles every behaviour the rows check.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR23_phone_sessions.md` | New. The milestone plan in CR22's format: frontmatter; Tracker `NOT_STARTED`; the units table; read first; what planning found, with `file:line` and fixtures by type; per unit the goal, files, earlier tests expected to change, ordered tasks, criteria with trace cells, delegated choices and unit test commands. Then guide files, the closing gate, review mode, the manual try-out in the owner's words, and an empty Review log. |
| `docs/implementation/plans/CR24_phone_start_session.md` | New: the same format. |
| `docs/implementation/master_plan_corrections.md` | v13, dated 2026-12-06, citing D32 / LV-D26. **Header:** the v13 note. **§1** goal. **§2** a D32 row; contracts and plans lists. **§3** the CR23–CR24 delta (gates, why projection is off, schema none, additive wire, perimeter). New **§4.22** names and routes. **§5**: **SX1–SX10**, **MF1–MF4**, **PS1–PS11**, and v13 notes on IA1, IA9, PH4, SY, SH1, LV-D18. **§6** v13 texts. **§7** tracker (v13). **§8** points (v13). **§10** two rows, totals (24 / 81 / 326 / 946), sequencing and runner lines. |
| `docs/implementation/phases_corrections.txt` | Two header comments (CR23, CR24) and the two ids appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r13.md` | This file. |

Nothing else was touched:
- no code;
- no book chapter;
- no guide file (the plans order `02`, `04`, `05`);
- no other track's file;
- no tracker row of another phase;
- no `STATUS*.md`;
- no prompt or other role's handoff;
- no archgraph state (there is none in this repo);
- no commits.

Outside the repo: a scratch `npm` install in `/tmp/psm-zx`, used only to read the decoder's files.

**Other tracks' documents made stale** (for the orchestrator to fold; master plan §8 v13): `master_plan_live.md` PH4
(the guard's scope), LV-D18's screen list, §4.6 (the `by=` field).

## The milestones in plain words
**CR23 — Moving between sessions from the phone.**
- **Done.** After the last shot of a template, the arrow on the phone becomes **Done**, in the same place and size. Tap
  it and the session is marked arranged. The Sessions screen opens at once with the search ready, so you can type the
  next SKU while walking.
- **The Sessions screen.** Search by SKU, title or barcode number, or pick from the open sessions (newest first, with
  small pictures). A tap opens the session at once on the phone.
- **The Mac follows.** The Mac window moves to the session you opened and says "Opened on the phone". Capture One
  switches once.
- **‹ SKU and the Menu.** "‹ 4412" at the top left takes you to the Sessions screen. The Menu has "Arranged — next" and
  "Sessions" at the top.
- **The Mac's own Sessions page** can now find a session by its barcode too.

**CR24 — Starting a new session from the phone.**
- **Search results** also list Mac items and shop products to start a session for, plus "New item · <next SKU>".
- **Starting.** A tap starts the session. When the item's type has set rules (a table with Extension Quantity), a
  short step shows only those fields, filled from the shop, and "Set in use: …". Change a field and the set follows.
  Then tap Start shooting.
- **New item** asks only for the type.
- **Scan.** The scan button takes a photo of a barcode label and searches its number.
- **The Mac's New session** works exactly as before; it now uses the same code underneath.
