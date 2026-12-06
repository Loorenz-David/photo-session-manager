---
plan: CR21_instant_standard
role: implement
round: 1
state: DONE
date: 2026-12-06
actor: claude-opus
---
# CR21 — The instant standard — implement r1

I built all three units in order, each with its own checkpoint commit, and ran the closing gate once (see **Stamp**). The
Tracker now reads `IMPLEMENTED`. The prompt asked for the actor `codex`, so the line says that, although the session ran on
Claude Opus.

## What was built

**In product terms.**
- **Classify and delete.** On the Mac, Main, Condition and Delete (A, C, ⌫, the toggle, the drag) show at the key press or
  tap, and the next photo opens at once. Several actions in a row never wait for each other: they go to the Mac's backend
  one at a time, in the order they were made.
- **Delete toast.** The delete toast shows at the tap.
- **Refusals.** If an action is refused, only that photo goes back (with anything made on top of it), and a short reason
  shows. The others stay.
- **Undo and redo.** ⌘Z and ⇧⌘Z work while actions are still on their way. An undo of an action that hasn't been sent yet
  simply withdraws it.
- **"Arranged — next".** It now opens the Sessions page and the New session search at the tap. "Arranged" (or "Arranged ·
  AI research queued") shows a moment later. A failure says so, and the person stays where they are.
- **Changes are read once.** Each change is announced once. Every view that shows a session reads it at most once per
  announcement. A burst of changes during a read costs one more read, not one per change.
- **Timing log.** Every action logs its background time (`action.done … ms=…`).
- **The phone.** It behaves as before: same wire, same tests. It now shares one classify rule with the Mac.

**U1 — the Mac's commands on the standard (IA3, IA4, IA7, IA9).**
- Core gained `services::revisions` and `services::requests`:
  - `services::revisions` is one counter. Every announced change takes a revision, and the event hub carries it. This is
    the phone's counter, moved.
  - `services::requests` is one memory of request outcomes, keyed by origin (`Phone(pairing)` / `Mac`). This is the phone's
    memory, moved.
- `psm_integrations::instant::act` handles the request id `<page>-<n>`: a repeat returns the remembered outcome, the
  answer carries the revision, and each action writes one `action.done` line.
- Five commands go through `act`: `photos_classify`, `photos_delete`, `history_undo`, `history_redo` and
  `session_arrange_next`.
- `session_get` and `template_session_view` answer `rev`.
- There is a new `session_rev` event.
- `template_placement::classify` is the one classify rule (IA7). The phone's `POST /photos/<id>/classify` and the Mac's
  `photos_classify` both reach it. The history label is `label_classify`'s, and the classified photo is named first.
- Arranged no longer does the next-session scan.
- The Mac's parity file is `mac_prediction_cases.json` (12 cases).

**U2 — the shared rules and the Mac's session lane (IA1, IA2, IA5, IA6, IA11).**
- New `lib/instant/` modules:
  - `arrangement.ts`: the arrangement rules, which the phone's `predict.ts` / `arrange.ts` now import.
  - `pending.ts`: `fold`, `dropWithDependants` and `settled`.
  - `lane.ts`: one action at a time, request ids, `withdraw`, `settle`, and a per-subject registry.
  - `revisioned.ts`: `RevisionedRead`, which is the phone's `SessionSync`, moved and made generic. `sync.ts` re-exports it.
- `features/workspace/instantWorkspace.ts` is the Mac's prediction over the session view and the template view.
- `useWorkspaceState` keeps the stored session view and the stored template view, each with its own `RevisionedRead`. It
  shows them with the lane's pending actions folded. Actions leave when both stored views hold their answered revision.
  Refusals drop their dependants and toast the reason.
- Undo and redo run in the lane with place records. `useHistory` routes ⌘Z / ⇧⌘Z to the registered session lane.

**U3 — told once, read once; Arranged — next (IA8).**
- `lib/instant/changes.ts` has a single `session_rev` listener with per-session followers (`onSessionRevision`,
  `useSessionRevision`) and any-session followers (`onAnyRevision`). It also provides `revisionedLoad`, which lists use.
- These views now read through `RevisionedRead` on the signal and no longer re-read on `session_changed`,
  `photo_changed`, `photo_added` or `history_changed`:
  - the workspace (session view and template view), the header identity and the remote item;
  - the sessions panel, the sessions page, the review queue and the research pill;
  - the visit bar and the publish state.
- "Arranged — next" runs `arrangeAtTap`: `#/` plus the New session dialog first, then `arrange` on the session's lane.
- `useTemplateView.ts` was removed; its read now lives in `useWorkspaceState`.

## Tests → criterion rows

**Rust** (`crates/testkit/tests/suite/`)

| Row | Test |
|---|---|
| C1(a) | `cr21_instant_commands::cr21_c1a_a_repeated_classify_acts_once` |
| C1(b) | `cr21_instant_commands::cr21_c1b_a_repeated_delete_denies_once` |
| C1(c) | `cr21_instant_commands::cr21_c1c_a_refusal_is_remembered` |
| C1(d) | `cr21_instant_commands::cr21_c1d_an_id_of_the_wrong_form_is_refused` |
| C1(e) | `cr21_instant_commands::cr21_c1e_the_phone_and_the_mac_never_share_an_id` |
| C2(a) | `cr21_instant_commands::cr21_c2a_a_view_read_after_an_answer_holds_it` |
| C2(b) | `cr21_instant_commands::cr21_c2b_one_counter_across_sessions` |
| C2(c) | `cr21_instant_commands::cr21_c2c_the_phone_and_the_mac_read_one_counter` |
| C3(a) | `cr21_instant_commands::cr21_c3a_a_shot_photo_to_condition_on_the_mac` |
| C3(b) | `cr21_instant_commands::cr21_c3b_the_same_through_the_phone_route` |
| C3(c) | `cr21_instant_commands::cr21_c3c_the_phone_classifies_an_unreviewed_photo` |
| C3(d) | `cr21_instant_commands::cr21_c3d_one_mirror_tag_per_classify` |
| C4(a) | `cr21_mac_prediction_cases::cr21_c4a_the_mac_case_file_is_what_the_mac_answers` (writes and compares `mac_prediction_cases.json`) |
| C5(a) | `cr21_instant_commands::cr21_c5a_arranged_queues_research_and_answers_its_revision` |
| C5(b) | `cr21_instant_commands::cr21_c5b_arranged_without_research` |
| C5(c) | `cr21_instant_commands::cr21_c5c_an_unknown_session_is_not_found` |
| C6(a) | `cr21_instant_commands::cr21_c6a_an_arrival_takes_a_revision_the_phone_hears` |
| C7(a) | `cr21_instant_commands::cr21_c7a_each_classify_logs_its_time` |
| C7(b) | `cr21_instant_commands::cr21_c7b_a_refusal_logs_its_code` |

**TypeScript**

| Row | Test |
|---|---|
| C8(a) | `lib/instant/__tests__/cr21_mac_prediction.test.ts` › `cr21_c8a_every_mac_case_is_predicted` (the parity file) |
| C9(a) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c9a_condition_on_back_shows_at_once` |
| C9(b) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c9b_main_on_a_condition_photo_goes_to_the_extras_end` |
| C9(c) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c9c_delete_on_front_shows_at_once_with_its_toast` |
| C10(a) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c10a_three_actions_show_at_once_and_go_one_at_a_time` |
| C11(a) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c11a_a_refused_action_leaves_and_the_rest_stay` |
| C11(b) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c11b_what_was_stacked_on_a_refused_action_is_never_sent` |
| C12(a) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c12a_it_stays_until_the_stored_views_hold_it` |
| C13(a) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c13a_undo_while_the_action_is_unanswered` |
| C13(b) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c13b_five_classifies_then_two_undos` |
| C13(c) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c13c_undo_of_a_stored_action` |
| C13(d) | `features/workspace/__tests__/cr21_instant_review.test.tsx` › `cr21_c13d_redo` |
| C14(a) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c14a_a_burst_during_a_read_costs_one_more_read` |
| C14(b) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c14b_a_signal_the_view_holds_reads_nothing` |
| C14(c) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c14c_another_sessions_signal_reads_nothing_here` |
| C15(a) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c15a_the_workspace_reads_each_view_once` |
| C15(b) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c15b_the_header_and_the_sessions_panel_read_once` |
| C15(c) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c15c_the_review_queue_and_the_publish_state_read_once` |
| C15(d) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c15d_five_sessions_changing_during_a_read_cost_one_more_read` |
| C16(a) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c16a_the_sessions_page_and_the_dialog_open_at_the_tap` |
| C16(b) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c16b_the_answer_says_research_was_queued` |
| C16(c) | `features/shell/__tests__/cr21_read_once.test.tsx` › `cr21_c16c_a_failure_says_so_without_taking_the_person_back` |

Every one of the 41 rows has one boundary test. The core mechanisms are also covered by the existing phone suite, which
runs unchanged on the moved code: `src/phone/__tests__/`, including `prediction_cases.json` and the `SessionSync` tests
now running on `RevisionedRead`.

## Assumptions

**Parity file and names.**
1. **Parity file shape.** `mac_prediction_cases.json` projects the fields the prediction reads and writes:
   `{name, before:{view, template}, action, after}`. Undo/redo cases carry the `place` record the lane keeps.
2. **Service names.** The plan's `photosClassify` / `photosDelete` are the existing TS services
   `classifyPhoto` / `deletePhoto`, which now take a request id and answer `rev`.

**Backend behaviour.**
3. **Revisions and request memory.** They live in core and are reached through the event hub (`advance()` at each
   announced change). The phone's route reads the same counter; its wire is unchanged. The Feed fallback (no hub) keeps
   counting locally.
4. **P66.** Approve-on-arrival stays on its own path.
5. **The Mac's turn lock.** A Mac instant command that carries a request id holds the Mac's turn (`mac_turn()`) from
   recall through the act to store, so a repeat that arrives meanwhile reads the stored outcome instead of acting twice.
6. **`arrange_and_next` removed.** `session_arrange_next` keeps its name and now answers `{rev, research_queued}`.
7. **`rev: 0` elsewhere.** DTOs outside the instant commands carry `rev: 0` where a shared type needs the field.
8. **The classify label.** A classify names the classified photo first, so undo makes it the active photo (06).

**The Mac's lane.**
9. **C11(b), the stacked rule.** A ⌫ on the photo of a refused classify is dropped with it, besides IA5(b)'s
   dependants. Source: the 06 amendment, "puts that photo back where it was". This is Mac-only; the phone's rule is
   unchanged. **The reviewer should confirm this reading.**
10. **C13(b).** I read it as the five classifies being answered before the two undos. Otherwise IA11 would withdraw the
    unsent ones, which the row's expected outcome does not show.
11. **Page ids.** They are drawn per lane (one page per lane instance).
12. **Undo records.** `run` (any non-lane command) clears the lane's undo and redo records. Undo with no record falls back
    to the unpredicted `history_undo`. Undo and redo set the active photo from the answer.
13. **Answers without `rev`.** An answer without a revision (an older Mac or a test fake) settles at the next stored view
    applied (`ANSWERED_WITHOUT_REV = 0`).
14. **The lane outlives its view.** What was made is still sent after the view closes. The lane is registered per subject,
    so "Arranged — next" goes on the session's lane (it waits for the classifies before it). With no lane registered, a
    fallback lane is used.
15. **The next shot.** The `next_shot` prediction follows the active-session rule (only the active session's current shot
    moves).

**Reading once.**
16. **The template view's read** moved into `useWorkspaceState`, beside the session view's read, so both stored parts
    settle the lane together.
17. **No-progress guard in `RevisionedRead.read`.** A read that brings no newer `rev` than the one shown ends the chase;
    the next signal reads again. Without it, an announced revision the owner never reaches (a signal for a change outside
    this view) looped reads. The phone suite still passes.
18. **Lists use `revisionedLoad`.** Each list follows the highest revision any session announced (`onAnyRevision`), so a
    burst during a read costs one more read.
19. **`actRevision`.** `RevisionedRead.actRevision` is the answer-without-view form of rule 4 (the Mac's instant commands
    answer a revision, not a view).
20. **Publish progress.** It is not a session revision, so the workspace and the publish state read on
    `publish_progress` itself, once per message.

## Deviations

1. **`useTemplateView.ts` deleted.** It is outside U3's Files list. Its only user was `WorkspacePage.tsx`, which now uses
   `workspace.template`.
2. **Construction-only edits outside the Files lists** (§3 Perimeter rule):
   - **Backend (U1):** `crates/core/src/error.rs` (refusal codes for the request id), `crates/core/src/ports/events.rs`
     (the revision hook), `src-tauri/src/commands/items.rs` and `src-tauri/src/lib.rs` (the revision hook and
     registration), `crates/testkit/tests/suite/research/r11_arranged.rs` (the new answer shape) and `main.rs`
     (modules).
   - **TS mocks given `rev`:** `cr15_quick_readers`, `cr16_quick_framing`, compose `harness`, the `a12`–`a18` search
     tests, `p19_navigation`, `cr14_quick_picture`, `cr8_rule_in_use`, `p20_drop_continuity`, `p22_workspace_tidy`,
     `p26_double_drag`, `t2`, `t3` and `t4`.
   - **The request-id argument in call assertions:** `p08_workspace_ui`, `p19_drop`, `p66_approve_on_arrival_ui` and
     `p41_undo_ui`.
   - **Tests now delivering `session_rev` in place of the old events:** `cr1_header_steady`, `h4_capture_target`,
     `h4_remote_workspace`, compose `harness` (an exported `announce`), `cr16_quick_framing`, `p41_editor_sync`,
     `p58_compose_on_camera_preview` and `p08_workspace_ui`.
   - **`t2_c8e`:** rewritten to drive `useWorkspaceState(7)`, since `useTemplateView` is gone.
   - **Types:** `Header.tsx` imports the lane action types from `useWorkspaceState`.
3. **Two earlier tests changed in behaviour:**
   - **`r11_arranged_button`:** the tap now goes to the Sessions page first (C16). On a failure the person stays at `#/`
     and sees "Could not mark the session arranged: …".
   - **`lv8_phone_sort::lv8_c1a`:** the phone's classify history step is now labelled by `label_classify` ("Approve 06"),
     not "Move image". IA7 and row C3(b) require the phone's label to equal the Mac's. The closing gate found this test
     and I fixed it in the closing checkpoint. `lv8_c3a` is a move, so its "Move image" stays.
4. **The phone's guard.** The `RevisionedRead` no-progress guard (Assumption 17) changes the phone's shared reader too. No
   phone test changed, and all pass.
5. **Perimeter checks.** No file under `apps/desktop/src/phone/__tests__/` changed, and `prediction_cases.json` is
   unchanged (checked with `git diff --name-only 4796c24d HEAD`).

## Files changed

The whole range `4796c24d..HEAD` (86 paths, plus this handoff and the plan file).

**Rust**
- `apps/desktop/src-tauri/src/commands/{history,items,photos,sessions,templates}.rs`
- `apps/desktop/src-tauri/src/lib.rs`
- `crates/core/src/error.rs`
- `crates/core/src/ports/events.rs`
- `crates/core/src/services/{mod,template_placement}.rs`
- `crates/core/src/services/requests.rs` (new)
- `crates/core/src/services/revisions.rs` (new)
- `crates/integrations/src/{arranged,lib}.rs`
- `crates/integrations/src/instant.rs` (new)
- `crates/integrations/src/phone/{requests,routes,ws}.rs`
- `crates/testkit/tests/suite/cr21_instant_commands.rs` (new)
- `crates/testkit/tests/suite/cr21_mac_prediction_cases.rs` (new)
- `crates/testkit/tests/suite/{lv8_phone_sort,main}.rs`
- `crates/testkit/tests/suite/research/r11_arranged.rs`

**TS production**
- `apps/desktop/src/lib/instant/{arrangement,changes,index,lane,pending,revisioned}.ts` (new)
- `apps/desktop/src/features/workspace/instantWorkspace.ts` (new)
- `apps/desktop/src/features/workspace/{useWorkspaceState.ts,WorkspacePage.tsx,SessionsPanel.tsx}`
- `apps/desktop/src/features/workspace/remote/useRemoteItem.ts`
- `apps/desktop/src/features/workspace/useTemplateView.ts` (deleted)
- `apps/desktop/src/features/history/useHistory.ts`
- `apps/desktop/src/features/shell/Header.tsx`
- `apps/desktop/src/features/sessions/{ResearchPill.tsx,SessionsPage.tsx,reviewQueue.ts}`
- `apps/desktop/src/features/conversations/VisitBar.tsx`
- `apps/desktop/src/features/publish/usePublish.ts`
- `apps/desktop/src/phone/{arrange,predict,state,sync}.ts`
- `apps/desktop/src/services/{bindings,events,history,photos,sessions}.ts`

**TS tests**
- New: `lib/instant/__tests__/cr21_mac_prediction.test.ts`, `features/workspace/__tests__/cr21_instant_review.test.tsx`,
  `features/shell/__tests__/cr21_read_once.test.tsx`, `features/workspace/__tests__/fixtures/mac_prediction_cases.json`.
- Edited: the files named under Deviations 2–3 (`components/photo/…/cr15_quick_readers`, compose ×4, `history/p41_undo_ui`,
  search ×5, shell ×4, workspace ×13).

**Docs**
- `docs/guide/02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md`, `05_working.md`
- `docs/implementation/plans/CR21_instant_standard.md` (only the Tracker line and the Review log)
- this handoff

**Tool-recorded state:** none (no archgraph in this project).

## Checkpoint SHA

1. `3e6c5452` — U1, the Mac's commands on the standard
2. `f63521e8` — U2, the shared rules and the Mac's session lane
3. `6e8fe905` — U3, told once, read once; Arranged — next
4. `3281c48a` — closing: LV8·C1(a) now expects IA7's classify label

The plan file (Tracker and Review log) and this handoff are left uncommitted for the orchestrator.

## Stamp

I ran the closing gate once, one command at a time, at `6e8fe905`; the fix is in `3281c48a`.

| # | Command | Result |
|---|---|---|
| 1 | `cd apps/desktop && npm run build` | ✓ (chunk-size warning only) |
| 2 | `cargo test --workspace` | 1 failed / 1977 passed in `suite`: `lv8_c1a` ("Approve 06" ≠ "Move image"). Fixed (Deviation 3). Re-ran only that file: `cargo test -p psm-testkit --test suite lv8_phone_sort` → 14/14 ✓. Every other test binary passed. |
| 3 | `cargo clippy --workspace --all-targets -- -D warnings` | ✓ |
| 4 | `cargo fmt --all -- --check` | ✓ |
| 5 | `tools/sidecar/build.sh --stub --test` | ✓ 5/5 |
| 6 | `cd apps/desktop && npm run typecheck` | ✓ |
| 7 | `npm test` | ✓ 217 files / 1583 tests |

## Manual try-out

This is the plan's list. I did not run it; it is for the owner on the work Mac.

1. **Classify twenty photos fast.** Open a session with 20 or more photos and press A, C and ⌫ quickly, one photo after
   another. Each press should show at once, the next photo should open at once, and the delete toast should show at once.
   Then press ⌘Z twice: the last two come back where they were.
2. **A refusal** (rare in practice). A photo that cannot be moved goes back with a short message, and the others stay.
3. **Arranged — next.** The Sessions page and the New session search open at the tap, and you can type the next SKU
   straight away. A moment later "Arranged" (or "Arranged · AI research queued") shows.
4. **The phone.** Classify and move a few photos on the phone. They show at once as before, and the Mac shows them too.
   The phone's undo label for a classify now reads like the Mac's (for example "Approve 06").
5. **The log.** The day's log should have one `action.done kind=… subject=… request=… ms=… outcome=…` line per action.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
