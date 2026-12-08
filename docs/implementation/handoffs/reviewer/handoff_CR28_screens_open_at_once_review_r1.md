---
plan: CR28_screens_open_at_once
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-08
actor: claude opus 5.5 (pipeline-reviewer)
---
# CR28 — Screens open at once: review r1

**Verdict: CHANGES_REQUESTED.** One B1 and two B2 findings, all `route: production`. All checks are green. The measured
part (U1) and the open-never-waits part (U2) hold in production. The kept views (U3) are correct for every change
message they listen to, but they stay "fresh" after item and property writes that send no message (confirmed by a probe).

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The intention settles B1-1: kept views are "kept current" (book 11 rule 7). The fix is mechanical.

## Gate
The plan's Tracker line shows IMPLEMENTED (C11(a) amended by the orchestrator, handoff set to DONE). Checkpoints `38daa661` (U1),
`14f14f0b` (U2) and `5a07422c` (U3 and the close) are in `git log`.

## Verified correct
- **Perimeter.** `git show --stat` of the three checkpoints = the plan's Files per unit plus the handoff's declared
  deviations (U1 `WorkspacePage.tsx` instead of `useWorkspaceState.ts`; U2 `session_delete.rs`,
  `a16_switch_cost_and_filing_target.rs` (construction-only `Claim`), guides 02/04/05; U3 `session_delete.rs`,
  `core/services/remote.rs` (h4 regression fix); `commands/templates.rs` untouched in U1, `session_actions.rs` untouched
  in U3). No undeclared path.
- **Checks** (run once, tree `ebe4f131` clean; code identical to `5a07422c`):
  | Command | Result |
  |---|---|
  | `cargo test -p psm-testkit --test suite -- cr28_measured:: cr28_open_never_waits:: cr28_kept_views::` | 37 passed |
  | `cargo test -p psm-core --lib services::sessions::` | 2 passed |
  | `cd apps/desktop && npx vitest run src/features/workspace src/features/sessions src/features/form` | 474 passed |
  | `npm run typecheck` · `cargo fmt --all -- --check` · `cargo clippy --workspace --all-targets -- -D warnings` | clean |
  The implementer's full-suite stamp stands (flow §4A).
- **ML.** Only `timing::StoreGuard::acquire` locks `conn` (`grep` on `crates/infra/src/sqlite/`). `locked()` is
  `#[track_caller]`. `transaction` and `research_transaction` go through it. Wait and work are measured. `store.slow` is
  written at ≥ 50 ms with at/scope/thread. `measured` keeps a per-thread stack, so nested scopes each count.
  `view.read`'s `from` comes from the branch that actually served (`views::read_kept`). The phone's `screen.shown from=`
  is taken from the serve branch (the `kept` flag on `/sessions`, `ViewOf` on open). `screen_shown` refuses an unknown
  screen, an unknown `from` and a wrong id shape. The window lines fire once per open, after data renders (C3(d)–(f) tests).
- **OW.** `SessionsService::view` builds everything in one `store.transaction`, reading the same facts with the same
  helpers (`quick_of_photo`, `photo_link`, `session_photo_exposures`) in the same photo order. The `is_file` checks run
  after the connection is released. The remote rule is restored (`RemoteItems::connected`). `SwitchOrder::claim`
  returns `Overtaken` without calling the closure. `session_switch::switch` returns at once on `Overtaken` and stays
  synchronous on `NotClaimed` (A16). `slow_step` sits at every listed funnel. `SessionsService::activate` holds no
  transaction across a Capture One step (read). `preload.ts` loads in `PhotoTile` `Thumb`'s URL order, then the
  stage pictures by the `defaultActive` rule, each URL once.
- **KV.** A part is served only when it is fresh **and** at the session's revision now (Assumption 1, stricter than KV4).
  The hub bumps the revision before observers run, so there is no window in which a stale part is served. A
  generation ticket taken before the revision read rejects a build that an event overtook. Activation advances fresh parts (`advanced`
  covers a build in flight). The previously active session's template and phone parts go stale. Published or
  deleted sessions leave the set (C10(e)). All 28 template writes announce through `write` / `editor_run` /
  `rules_write` / `rules_editor_run` / `comparisons_write`; the reads use `run` / `rules_run` / `comparisons_run`.
  KV6 holds: only `instant::session_view` / `template_view`, `views::drawings` and the phone's `session_at` /
  `/sessions` read the set. Parts hold views (paths, numbers, text, JSON), never image bytes.
- **Rows.** C1(a)–(d), C2(b), C3(a), C3(d)–(f), C4(b), C5(a)–(e), C6(a), (b), (d)–(h), C7(a), (b), C8(a)–(c),
  C9(a)–(c), C10(a)–(e) and C11(a) (as amended)–(d): each test observes its row's outcome at its boundary and would
  fail on a wrong one. C2(a)/(c)/(d) and C3(b)/(c) are slightly looser than their rows (note, not blocking: the
  `from=` is structural and C8(b) proves kept = store).
- **H1–H8** hold: read-only caching, no external writes, no RAW or pixel work, core free of Tauri and platform ids.
  No secrets; no live services in tests.
- **Assumptions 1–8** are consistent with book 11 rule 7 and §5 KV; none contradicts the intention.

## Findings

### B1-1 — kept views stay stale after an item or property write (route: production)
**What is wrong.** `KeptViews` marks parts stale only on `SessionChanged`, `PhotoAdded`, `PhotoChanged`,
`IllustrationsChanged`, `ActiveSessionChanged`, `templates_changed()` and `session_deleted()`. Several writes change
what the `Session`, `Template` and `Phone` parts (and the phone's open-sessions page) show, but they emit no change
message and do not bump the revision:
- `item_type_set` (`ItemsService::set_type`);
- `item_update_identity` (SKU, barcode);
- title edits;
- `attribute_values_set`, AI accept / accept all, conflict resolve, clear (`commands/attributes.rs`);
- `session_actions::set_field` (the session's set fields, Mac and phone: RU6 chooses the set anew);
- the search dialog's value writes (`commands/search.rs`).

The effective template (which rule set is in use) is settled on read (`template_rules::settle`), and a kept read skips
that step. **Probe** (scratch test, reverted):
1. Kept set started and idle.
2. `set_type(item, "Table")` and `update_identity(item, "PROBE-NEW")`.
3. `instant::session_view` answers `item_type=Chair sku=PROBE-1` at the unchanged revision 1000.
4. `instant::template_view` answers `template_id=None`, while `session_view_with_current` from the store answers
   `Some(1)`.

Before CR28, Details' `onItemChanged` → `state.reload()` → `RevisionedRead.read()` (an equal `rev` is applied) read the
store and corrected the screen. It now gets the stale kept view. The phone keeps the stale view indefinitely; SA2's
entry used to expire after 2 s.

**Authority.** Invariant KV ("a part served from the kept set equals what a build from the store would answer at the
revision it carries"); book 11 rule 7 ("kept current by the change messages", "brought up to date in the background");
plan C8(b).

**Correction.** Every write path that changes an item's type, identity, title or attribute values marks stale the
`Session`, `Template` and `Phone` parts of that item's session, and the pages. Two ways: a
`KeptViews::item_changed(item_id)` called beside the writes, like `templates_changed`, or the write emitting
`SessionChanged`. Add one test row: after `item_type_set`, and after a property write that changes the set in use,
`session_get` and `template_session_view` answer what the store answers.

**Files the fix may touch.** `crates/integrations/src/{kept.rs, session_actions.rs, item_pick.rs, phone/routes.rs}`,
`apps/desktop/src-tauri/src/commands/{items.rs, attributes.rs, search.rs}`,
`crates/testkit/tests/suite/cr28_kept_views.rs`, `docs/guide/04_change_impact.md`.

### B2-1 — C4(a)'s test lacks the row's fixture (route: production)
**What is wrong.** `cr28_c4a_session_view_one_acquisition` builds 30 photos (Main / Condition / unreviewed) but not the
row's framed photo, split photo, `uploaded` photo link, quick-picture file and exposure. It checks `upload_states`,
`quick_previews` and `exposures` by length only, so all-`None` vectors pass. These are exactly the reads OW1 moved into
the one transaction. The handoff marks the row "as the row".
**Authority.** C4(a) ("equal to S's stored facts"); flow §5 B2.
**Correction.** Build the row's fixture and assert those three vectors, and the compositions, equal the stored facts.
**Files.** `crates/testkit/tests/suite/cr28_open_never_waits.rs`.

### B2-2 — C6(c)'s test never waits for the switches it guards (route: production)
**What is wrong.** `cr28_c6c_open_and_leave_never_hold_across_capture_one` uses `TestApp::with_camera()`, where the
Capture One part runs on the `capture-one-switch` thread. It calls open S, open T and leave back to back, then reads
`held_across_count()` as soon as `leave` returns. The two opens are overtaken by the next request and skip
`activate`, and the deactivate may not have run yet. A held-across site in `activate` or `deactivate`, the open path the
owner asked about, would leave this test green. The row says "each waits for its switch to finish".
**Authority.** C6(c); flow §5 B2.
**Correction.** After each open and leave, wait until the fake's captures show that switch (the `cr12_c12c` loop)
before the next step and before counting.
**Files.** `crates/testkit/tests/suite/cr28_open_never_waits.rs`.

## Notes written to backlog
Written to `docs/implementation/backlog_corrections/CR28_screens_open_at_once.md`, the plan's named notes file for this
track (the prompt's generic `backlog.md` is the main track's):
1. The kept thread re-reads four parts and page 1 (one cover read per row) after every change burst while shooting.
   This is new load on the shared connection; read `store.slow scope=kept` in the work Mac's log before tuning.
2. U1 tests compare answers loosely: C2(a) by id, C2(c) by card count, C2(d) by row count; C3(b)/(c) do not assert
   `from=read`.
3. `SessionsService::view` now orders compositions by photo order through a map. The two ORDER BYs match today and
   could drift apart silently.

## Lessons for the plans
- KV3 listed the change messages a kept view listens to, but not the writes that send none. Planning found the template
  writes (KV5) and stopped. A kept-view contract needs the inverse table: every write that changes a kept part → the
  message or announcement that marks it. CR29 (the window's TanStack Query client, invalidated by change messages)
  has the same exposure for item and attribute writes; its plan should carry that table.
- C4(a) named a rich fixture whose only job was to exercise the moved reads. A plan row should state that, so the test
  does not shrink to lengths.

## Write perimeter (this session)
- `docs/implementation/plans/CR28_screens_open_at_once.md`: Tracker line, Review log entry "review r1".
- `docs/implementation/backlog_corrections/CR28_screens_open_at_once.md`: section "Review r1 notes".
- This handoff.
- **Probe declaration:** `crates/testkit/tests/suite/zz_cr28_review_probe.rs` was created and deleted.
  `crates/testkit/tests/suite/main.rs` had one `mod` line appended, then was restored from a copy (sha1
  `c04295230a34462fc408f794bab8e3026e4c483c` before and after). `git status --porcelain` was clean afterwards.
  No production file was touched.
- No commits (the runner commits).
