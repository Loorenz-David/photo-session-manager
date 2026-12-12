---
plan: manager
role: plan
round: 1
state: DONE
owner_cards: 0
date: 2026-12-11
actor: pipeline-planner (Claude Opus 5.5)
---
# Planning of 09D (Manager: finding items and the photographer's time) — handoff, round 1

**Summary.** Gate passed: 09D reads `Status: RATIFIED` (owner 2026-12-11, E31), the mechanism inventory is done
(§10A, E32–E33) and §16 holds zero open cards. Planned the track as **9 milestones, 24 units, 123 criteria, 312 rows**
(counts derived from the plan files: `grep -cE '^\| MG[0-9]+·C[0-9]+\([a-z]\)'` per file, distinct `MG…·C<n>` for
criteria; every unit ≤ 8 criteria). MC-MG8…MC-MG16 are implemented verbatim and cited in the rows; every MC-MG and
M-MG has a home (`master_plan_manager.md` §9 table). Documents only: no code, no book edit, nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)

None. Two planning resolutions are recorded for the orchestrator (not owner cards; neither changes what the owner
ratified), each with a proposed fold-back:
1. **Loopback http** (`master_plan_manager.md` §5 AD.1, §6 D1): 09D §4 says the server address is "https only"; the
   owner's own route for live writes is a local Manager (09D §14), which serves `http://127.0.0.1`. The address check
   accepts `http://` only for `localhost`, `127.0.0.1`, `[::1]`; production stays https; the key never leaves the Mac.
   *Proposed fold-back to 09D §4:* "https only, or http to this Mac's own address (local testing)".
2. **A `set` naming nothing never joins a wake** (§5 WJ.4) and a change of D replaces a `set` waiting in a wake at once
   (WJ.5). This is how MC-MG15 §2 ("still waiting: a `set` while it is the newest `set`") and §6.7 ("the flow stops
   when nobody waits (session left)") hold together; the reasoning is 09D §6.5's own (a sleeping Manager has already
   stopped all time). *Proposed fold-back to 09D §10A MC-MG15 §2:* one sentence saying so.

## Files written (the whole write perimeter)
- `docs/implementation/master_plan_manager.md` (new)
- `docs/implementation/phases_manager.txt` (new)
- `docs/implementation/STATUS_manager.md` (new; empty tracker table + one dated line)
- `docs/implementation/plans/{MG1_connection.md, MG2_settings_page.md, MG3_activity_tracker.md, MG4_wake_flow.md,
  MG5_time_indicator.md, MG6_manager_search.md, MG7_completion_outbox.md, MG8_search_and_correction_screens.md,
  MG9_live_check.md}` (new)
- `docs/implementation/narratives/{MG1_connection.md, …, MG9_live_check.md}` (new; 9 drafts, same stems as the plans)
- `docs/implementation/handoffs/reviewer/handoff_manager_plan_r1.md` (this file)

Nothing else: no code, no book, no other role's prompt or handoff, no other tracker row, no archgraph delta (this
project's process has none). **Outside the repository:** one run of Manager's simulator to verify the environment
(`--only canonical_flow`, 12 passed, 0 failed); it created and dropped its own database `beyo_sm_simulator` on the
local Postgres; Manager's repository status was empty before and after (HEAD `944cb02c`). Production Manager was not
called.

## Phase map
**MG1_connection** (backend, normal)
- Builds: core's work-tracker and item-supplier ports, the Manager adapter (addresses, envelope, codes, headers, key,
  no redirects, 15 s), Stockholm's hours, the fake Manager, the settings slot and Keychain key, the Settings commands.
- Builds: `tools/manager_local/`, a launcher for an isolated local Manager seeded with PSMT-01…05 and two photographers,
  with a wake stand-in and a readback; no edit of Manager's repository.
- Size: 4 units, 18 criteria, 48 rows.
- Owner can try: start the local Manager, read its five test pieces, stop it (database removed).
- Useful alone: yes, the ground and the test Manager; nothing on screen.

**MG2_settings_page** (fable, normal)
- Builds: Settings → Manager in the Settings shell, from the kit; adds two generic kit parts (status pill, masked key
  field).
- Builds: the header's "Who's shooting?" picker, remembered across launches.
- Size: 3 units, 10 criteria, 24 rows.
- Owner can try: connect to the local Manager, Test connection, choose photographers, the reason, switch on.
- Useful alone: yes, the connection is set up.

**MG3_activity_tracker** (backend, high)
- Builds: the tracked session (screen and phone, not the camera target), idle (input, phone, photos, lock, sleep),
  published? with the write-once shop-pictures fact.
- Builds: one sender (sequence, coalescing, takeOver causes, retry identity, 60 s takeover window, heartbeats), every
  §6.4 answer, latches, fallbacks, accepted task work, photographer change, launch and quit; the window's two reports.
- Size: 4 units, 25 criteria, 68 rows.
- Owner can try: open/switch/leave sessions and read the booked time back from the local Manager.
- Useful alone: yes, Manager books time (a sleeping Manager is retried, not woken, until MG4).

**MG4_wake_flow** (backend, high)
- Builds: one shared wake flow (status machine, phases, FAILED and Try again, 429/5xx, refused, unknown, 15 minutes).
- Builds: who joins and who never wakes, the re-send after READY, no automatic re-wake, the quiet hour.
- Size: 2 units, 13 criteria, 30 rows.
- Owner can try: put the local Manager "to sleep" and see it woken by work, not by leaving.
- Useful alone: yes.

**MG5_time_indicator** (fable, normal)
- Builds: the header indicator with every state, the wake phases, and Continue / Track here / Try again / Settings.
- Builds: no time is computed or shown by the window.
- Size: 2 units, 8 criteria, 20 rows.
- Owner can try: see each state while using the local Manager.
- Useful alone: yes.

**MG6_manager_search** (backend, normal)
- Builds: the supplier search (3…128 characters, wakes, kept answer), the fold, picking (reuse, adopt, create; link and
  barcode in one transaction; type proposal).
- Builds: images as data URLs from memory only; the correction backend.
- Size: 3 units, 14 criteria, 36 rows.
- Owner can try: nothing new on screen; everything as before.
- Useful alone: groundwork only.

**MG7_completion_outbox** (backend, high)
- Builds: the photographer frozen at confirmation; one completion row in the publish success commit.
- Builds: the sender (order, held rows, backoff, final/held answers, mismatch resent once), the status read that
  decides the mark, never waking (Stockholm's hours), release on save, retention, Health row.
- Size: 3 units, 20 criteria, 48 rows.
- Owner can try: publish and read back completed and marked steps on the local Manager.
- Useful alone: yes, Manager hears of every publish.

**MG8_search_and_correction_screens** (fable, normal)
- Builds: the "In Manager" group in New session with fold marks, waking and unavailable states, and picking.
- Builds: "Time on this item was wrong…" in the session menu; held completions on Settings → Manager; Health's name.
- Size: 2 units, 9 criteria, 23 rows.
- Owner can try: find and pick PSMT pieces; correct a time; see and release held completions.
- Useful alone: yes, the whole chapter on screen.

**MG9_live_check** (backend/tools, normal)
- Builds: a scripted run of our real Manager connection against the local Manager, reading Manager's own records back
  (M-MG1–M-MG4, the MC-MG13 §3 probe, correction, search).
- Builds: an evidence file; a host guard refuses any non-local address.
- Size: 1 unit, 6 criteria, 15 rows.
- Owner can try: one command, about two minutes, ends "… passed, 0 failed".
- Useful alone: the end-to-end evidence before merge.

## Estimated size
Nine implementer sessions plus nine reviews. Backend milestones of `difficulty: high` (MG3, MG7) are the largest
(≈ 2–3 k lines of Rust and tests each); MG1 ≈ 1.5 k lines of Rust plus ≈ 600 lines of Python tools; MG4, MG6 ≈ 1–1.5 k;
screen milestones ≈ 0.5–1 k lines of TypeScript each; MG9 ≈ 600 lines. Full suite runs ≈ 9 min warm per closing gate.

## Process deltas (all in `master_plan_manager.md` §3)
- Cut changed from the suggestion with reasons: the launcher moved into MG1 (try-outs need it from the start); tracker
  and wake split (review size); the mixed "indicator + search + correction" split into MG5 (screen), MG6 (backend),
  MG8 (screen) by the owner's own rule.
- MG3 (backend) carries two window hooks without any visual (the capture-target report and the input signal), because
  the tracker cannot work without them; tested by vitest.
- Persistence by an ensure step, not a numbered migration (the parallel measuring-tape branch could take `024`).
- Fake Manager at HTTP level (behind the adapter's transport), so every suite row runs the real adapter.
- Two background lanes (activity, outbox) so an outbox call never delays a `set`.
- Declared re-derivations: `va1_shell.test.tsx`'s category lists (MG2), `mg1_c13c` and `mg3_c9d` (MG4), plus the
  literals and test lists each plan names.

## Notes for the orchestrator
- Try-outs set **both** addresses to the local launcher (`http://127.0.0.1:8765`, wake `http://127.0.0.1:8766`); the
  dev app's default wake address is production's, so a try-out that skipped that step could wake production. Each
  plan's try-out says so; worth repeating when relaying MG2.
- The dev app on scratch data shares the Mac's Keychain with the installed app: the local test key stored under
  `work-tracker-api-key` must be replaced by the real key when the owner goes live.
- Fold-backs proposed above (loopback http; a nothing `set` never joins a wake).
- The scope ladder's "only if cheap" items: the Health row ships (MG7); the item status line and the category mapping
  table do not (D9) — the owner can ask for them later.
