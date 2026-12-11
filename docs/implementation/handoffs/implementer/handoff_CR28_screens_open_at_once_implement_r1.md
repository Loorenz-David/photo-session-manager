---
plan: CR28_screens_open_at_once
role: implement
round: 1
state: DONE
date: 2026-12-08
actor: codex gpt-6-sol (U1, U2) · claude opus 5.5 (U3, the closing gate, this handoff)
---
# CR28 — Screens open at once: implement r1

> **Orchestrator (2026-12-08):** state set to DONE after amending C11(a) (plan, Review log "Orchestrator decision");
> the review reads C11(a) as amended. Was: BLOCKED on C11(a)'s bound under a held store.

**Why BLOCKED.** One row cannot be met as written: **C11(a)** wants the phone's Sessions screen to answer in under
300 ms while another thread holds the store. Every phone route checks its pairing in the store before its body runs
(`phone/routes.rs` `verify` → `PhonePairings::verify` → `SqliteStore::phone_pairing_seen`, an UPDATE and a SELECT), and
`ws::ensure_fed` reads `active_session_id()`. With the store held 1.5 s the answer takes 1.5 s (measured 1.506 s) no
matter where the page comes from. Everything else of the row holds: the page is served from the kept set
(`screen.shown … from=kept`) and equals `open_sessions(h, 1)` read after the hold. Making the pairing check store-free
would change the pairing's security mechanism (PH1 revocation, SY5's seen write), which no contract of §5 KV covers, so
I did not improvise it. **Everything else is built, tested and committed; the closing gate is green.** The orchestrator
decides: (1) amend C11(a) to the outcome the shipped test asserts (kept page, equal to the store, `from=kept`; the bound
dropped or measured without a held store), or (2) a follow-up (a pairing check from memory with revocation clearing it)
as its own plan. No owner card: this is a plan amendment.

## What was built
- **Measured (U1, Codex, `38daa661`).** Every use of the app's one data connection is timed; a use that waits or works
  50 ms or more writes `store.slow` (where, which loop, which thread). Every read that feeds a screen writes `view.read`
  (from the kept views or the store, how long, how many connection uses). Each screen open writes `screen.shown`: the
  Mac's Sessions page, session and Details (through the new command `screen_shown`), the phone's Sessions screen and
  session open (at their routes).
- **The open never waits (U2, Codex, `14f14f0b`).** A session's view and its template view are each read under one use
  of the connection. A session switch a newer one overtook returns at once instead of waiting for Capture One. Every
  call to Capture One, the camera, the shop, Pricing and research's web reports `store.held_across` if it starts while
  its thread holds the connection (the suite's flows found no such place). The window loads a session's tile pictures,
  then the stage pictures of the active and next photo, ahead, once per URL per run.
- **Kept ready (U3, this session, `5a07422c`).** Every session that is not published (the Unassigned too) has its
  session view, template view, drawings list and phone view kept ready, read at start-up on the thread `kept-views`
  (`kept.ready sessions=<n> ms=<n>` once) and kept current by the change messages. The Mac's session open, template view
  and drawings, and the phone's Sessions screen and session view answer from them without the store when they are fresh
  (`from=kept`, `view=kept`); a template view with a shutter on its way or a phone view that ends by time is never
  served from them. Template edits (28 commands) tell the kept views; a deleted session is forgotten. Nothing is written
  from the kept views.

## Tests → criterion rows
| Row | Test | Shape |
|---|---|---|
| C1(a) | `cr28_measured::cr28_c1a_waiter_line` | as the row |
| C1(b) | `cr28_measured::cr28_c1b_holder_line` | as the row |
| C1(c) | `cr28_measured::cr28_c1c_quiet_when_quick` | as the row |
| C1(d) | `cr28_measured::cr28_c1d_tally_three_acquisitions` | as the row |
| C2(a) | `cr28_measured::cr28_c2a_session_read_line` | line as the row; the answer checked by its session id only |
| C2(b) | `cr28_measured::cr28_c2b_template_read_line` | as the row |
| C2(c) | `cr28_measured::cr28_c2c_drawings_read_line` | line as the row; answer compared by card count |
| C2(d) | `cr28_measured::cr28_c2d_page_and_form_lines` | lines as the row; page compared by row count, form by item id |
| C3(a) | `cr28_measured::cr28_c3a_screen_line_and_refusals` | as the row |
| C3(b) | `cr28_measured::cr28_c3b_phone_sessions_line` | one `screen.shown screen=phone_sessions id=-` line (does not check `from=read`) |
| C3(c) | `cr28_measured::cr28_c3c_phone_open_line` | one `screen.shown screen=phone_session id=<S>` line (does not check `from=read`) |
| C3(d) | `cr28_screen_lines.test.tsx` `cr28_c3d_workspace_reports_after_tiles_first_read_then_kept` | as the row |
| C3(e) | `cr28_screen_lines.test.tsx` `cr28_c3e_sessions_reports_after_rows` | as the row |
| C3(f) | `cr28_screen_lines.test.tsx` `cr28_c3f_details_reports_after_fields` | as the row |
| C4(a) | `cr28_open_never_waits::cr28_c4a_session_view_one_acquisition` | as the row |
| C4(b) | `cr28_open_never_waits::cr28_c4b_template_view_one_acquisition` | as the row |
| C5(a) | `cr28_open_never_waits::cr28_c5a_independent_open_and_view_during_switch` | as the row |
| C5(b) | core `services::sessions` `cr28_c5b_overtaken_does_not_claim` | as the row |
| C5(c) | core `services::sessions` `cr28_c5c_claimed_and_not_claimed` | as the row |
| C5(d) | `cr28_open_never_waits::cr28_c5d_tethered_switch_does_not_hold_store` | as the row |
| C5(e) | `cr28_open_and_preload.test.tsx` `C5(e) shows the session tiles while activation never settles` | as the row |
| C6(a)–(h) | `cr28_open_never_waits::cr28_c6a_…` … `cr28_c6h_…` (one each) | as the rows |
| C7(a) | `cr28_open_and_preload.test.tsx` `C7(a) opening a session loads …` | as the row (rewritten this session to open through the App) |
| C7(b) | `cr28_open_and_preload.test.tsx` `C7(b) leaving and opening the session again loads no URL again` | as the row (rewritten likewise) |
| C8(a) | `cr28_kept_views::cr28_c8a_startup_keeps_every_unpublished_session` | as the row |
| C8(b) | `cr28_kept_views::cr28_c8b_kept_parts_equal_the_store` | as the row (the four parts through `h.kept`'s serve methods) |
| C8(c) | `cr28_kept_views::cr28_c8c_the_shipped_start_fills_the_kept_set` | as the row |
| C9(a) | `cr28_kept_views::cr28_c9a_session_view_served_while_the_store_is_held` | as the row |
| C9(b) | `cr28_kept_views::cr28_c9b_template_and_drawings_served_while_the_store_is_held` | as the row |
| C9(c) | `cr28_kept_views::cr28_c9c_a_shutter_on_its_way_is_never_served` | as the row |
| C10(a) | `cr28_kept_views::cr28_c10a_a_change_elsewhere_is_kept` | as the row |
| C10(b) | `cr28_kept_views::cr28_c10b_opening_keeps_the_views` | as the row |
| C10(c) | desktop `cr28_tests::cr28_c10c_a_template_write_keeps_the_template_view_current` | as the row; "from kept" shown by answering in < 300 ms while the store is held (checked to fail without the announcement) |
| C10(d) | `cr28_kept_views::cr28_c10d_an_approved_drawing_is_kept` | as the row |
| C10(e) | `cr28_kept_views::cr28_c10e_published_deleted_and_started_sessions` | as the row |
| C11(a) | `cr28_kept_views::cr28_c11a_phone_sessions_screen_from_the_kept_set` | **weaker than the row**: no "< 300 ms" bound (plan defect above); equality and `from=kept` asserted after the hold |
| C11(b) | `cr28_kept_views::cr28_c11b_phone_open_answers_the_kept_view` | as the row |
| C11(c) | `cr28_kept_views::cr28_c11c_a_time_bound_phone_view_is_built` | as the row |
| C11(d) | `cr28_kept_views::cr28_c11d_the_active_session_after_a_change_is_kept` | as the row |

Every test in the three Rust files, the two vitest files, the two core inline tests and the desktop inline test is in
this map. Red baseline: not captured as executable cases before U3's production edits (the tests use `kept::start` /
`wait_idle`, which did not exist); U1–U2's baseline is the Codex session's and is not recorded here.

## Assumptions
1. A kept part is served only when its revision equals the session's revision now (besides KV4's conditions); a fresh
   part that is behind (an event bumped the revision before its observer ran, or a settings rebuild carried an older
   counter into the new App's hub) is marked stale and rebuilt.
2. The phone's open-sessions page 1 is built at start with the sessions (KV1 says "per page asked"; without it the
   first ask after start reads the store). Other pages join when asked.
3. The open-sessions pages are also marked stale on `ActiveSessionChanged { Some }` (a started session announces only
   that).
4. A session announced active again (`previous == s`) has its template and phone parts marked stale.
5. Kept thread order: newest created first, the Unassigned last; changes in arrival order, each session once; pages
   after the sessions.
6. The phone part is kept serialized (`serde_json::Value`, as SA2 keeps it).
7. C8–C10's U2 is the ID2 illustrator fixture (`TestApp::with_research_fakes_only`, a delivered Front drawing): the
   IC2 fixture has a guide but no drawing. C11's fixture is `TestApp::with_camera()` (C11(b)'s open must not wait for
   Capture One, OW2) with a templated U2 and no drawings.
8. `kept::start` runs at the end of `App::build` when `run_startup` is on: `App::open` (production) and the App rebuilt
   after a settings save both go through `build`; `open_with_adapter_bind` alone would miss the rebuild that KV2 names.

## Deviations
- `crates/integrations/src/session_delete.rs`: `app.kept.session_deleted(id)` after a delete. A17 emits no change
  message for the deleted session, so nothing else could remove its entry (C10(e) `not_found`).
- `crates/core/src/services/sessions.rs` and `crates/core/src/services/remote.rs` (`RemoteItems::connected`): U2's
  one-transaction `SessionsService::view` checked an item's remote state only when the service had a commerce
  integration, dropping the `with_remote` path of `remote_state`; an archived item's photos showed again and the
  closing gate's `h4_remote_workspace::h4_c3a_the_session_view_of_an_archived_item_has_no_photos` was red. Restored,
  still inside the one transaction (C4(a) still `locks=1`).
- `apps/desktop/src/features/workspace/__tests__/cr28_open_and_preload.test.tsx`: U2's C7 tests called `preloadSession`
  directly; rewritten to open the session through the App, the rows' boundary.
- `docs/guide/04_change_impact.md`: U2's "store holders ↔ slow steps" row sat above its table's header; moved into the
  table beside the two KV rows.
- `crates/integrations/src/session_actions.rs` (listed for U3) needed no edit.
- U1 and U2 (Codex) already deviated from their lists: U1 wired the workspace's `screen.shown` in
  `features/workspace/WorkspacePage.tsx` (not `useWorkspaceState.ts`); U2 changed `session_delete.rs` and
  `a16_switch_cost_and_filing_target.rs` for the `Claim` type (construction-only) and edited guides 02/04/05.

## Files changed
This session (U3 and the close, `5a07422c`):
- New: `crates/integrations/src/kept.rs`, `crates/testkit/tests/suite/cr28_kept_views.rs`.
- Edited: `crates/integrations/src/{lib.rs, instant.rs, views.rs, phone/routes.rs, session_delete.rs}`,
  `crates/core/src/services/{sessions.rs, remote.rs}`, `apps/desktop/src-tauri/src/{commands/templates.rs, lib.rs}`,
  `crates/testkit/tests/suite/main.rs`, `apps/desktop/src/features/workspace/__tests__/cr28_open_and_preload.test.tsx`,
  `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`,
  `docs/implementation/plans/CR28_screens_open_at_once.md` (tracker line, Review log).
- Not committed by me: this handoff (the runner commits handoffs).
U1 (`38daa661`) and U2 (`14f14f0b`): see `git show --stat` of each (20 and 26 files).
Probe edits applied and reverted (not in any commit): `apps/desktop/src-tauri/src/commands/templates.rs` (the
announcement removed once to see C10(c) fail; restored from a copy), `crates/testkit/tests/suite/cr28_kept_views.rs`
(C11(a)'s bound replaced by a print once to measure; restored from a copy).

## Checkpoint SHA
U1 `38daa661` · U2 `14f14f0b` · U3 and close `5a07422c` (tree clean after it).

## Stamp
Closing gate, once, one command after the other, on the working tree later committed as `5a07422c` (the only code
change after the gate was the C7 test rewrite, re-checked in the last row):
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok (chunk-size warning only) |
| `cargo test --workspace --no-run` then `cargo test -p psm-testkit` (the suite, 5 min 17 s) | 2206 passed, **1 failed**: `h4_remote_workspace::h4_c3a_…` (U2 regression, fixed — Deviations); re-run `cargo test -p psm-testkit --test suite -- h4_remote_workspace:: cr28_open_never_waits::cr28_c4` → 20 passed |
| `cargo test --workspace --exclude psm-testkit` (core, infra, integrations, research, desktop and the rest; split from `--workspace` to stay inside the tool's 10-minute bound) | 20 test programs, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 252 files, 1833 tests passed |
| after the C7 rewrite: `npx vitest run src/features/workspace` · `npm run typecheck` | 32 files, 225 tests passed · clean |
Unit commands for U3 also run: `cargo test -p psm-testkit --test suite -- cr28_kept_views:: cr23_session_actions::
cr15_shutter_first::` → 57 passed; `cargo test -p psm-desktop --lib cr28` → 1 passed. Pre-existing failures: none.

## Manual try-out
On the work Mac, with the camera and the phone as usual.
1. Start the app and wait a few seconds (the log gets one `kept.ready sessions=<n>` line). Open a session from the
   Sessions page: the photos show at once, before Capture One switches (Capture One follows a moment later).
2. Open several sessions one after the other, quickly: each shows at once; Capture One ends on the last one.
3. On the phone, open the Sessions screen and open a session: as fast as on the Mac (while nothing else is busy with
   the app's data; the phone's pairing check still uses it, see "Why BLOCKED").
4. Change a shot's zoom in a template, then open a session of that type: the new zoom shows.
5. After a working hour, send the day's log (Settings → Health → logs folder). Look for `screen.shown` (how long each
   screen took, `from=kept` or `read`), `view.read`, and `store.slow` / `store.held_across` (who held the app's data and
   for how long). A `store.held_across` line is something to fix next.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The blocked row is a plan amendment for the orchestrator (see "Why BLOCKED").
