---
plan: CR22_instant_everywhere
role: implement
round: 1
state: DONE
date: 2026-12-06
actor: claude-opus
---
# CR22 — Instant everywhere in the first wave — implement r1

I built all six units in order, each with its own checkpoint commit, and ran the closing gate once (see **Stamp**). The
Tracker now reads `IMPLEMENTED`. The prompt asked for the actor `codex`, so the line says that, although the session ran
on Claude Opus. Card 1 (U3 C11(c)) is built as the owner decided in r12 ("wait for the shop at new session"), so no card
is open.

## What was built

**In product terms.**
- **Moving photos on the Mac.** Reorder, move to another session, copy, and the template drop all show at the drag. A
  refusal puts the photo back with a short reason.
- **Framings.** Split / Normal, every framing save (photo and quick picture), Reset and Apply framing show at once. If
  you save the same photo again while an earlier save is still waiting, only the newest is sent.
- **Opening a session.** Opening or switching to a session already opened in this run shows it at the tap. It reads only
  if something changed since. A session never opened shows its SKU and title in the header at once, taken from the list.
- **Starting a session.** For a local item, or a linked item whose type has no rule keys, the session opens as soon as
  it is made; the shop's values land in the background. For a linked item whose type has rule keys, the properties step
  still waits for the shop (card 1, as you decided).
- **The template editor.** Saves on the Original and in sets show at the tap: split, zoom, frame position, names, the
  orders, leaving a card out of a set, a set's type label and photo reset. Writes go one at a time. A refused write goes
  back with its alert; the others stay.
- **The AI review page.** Decisions show at once, go one at a time, and the page no longer reads the whole form after
  each. Next to review and closing never wait. The page's own queue is gone.
- **The phone.** It behaves exactly as before. Its send loop now uses the shared lane rules. None of its tests changed.
- **The guide** now has "How to make an action instant", so later actions follow the standard by default.

**U1 — ids, revisions and the log for the remaining commands (IA3, IA4, IA9).**
- These commands now go through `psm_integrations::instant::act` with a request id, answer the source session's `rev`
  and log one `action.done`: `photos_reorder`, `photos_move`, `photos_copy`, `template_drop`, `composition_set`,
  `composition_reset`, `composition_apply`, `exposure_composition_set` and `exposure_composition_reset`.
- The template editor's predicted commands take a request id under `template:<id>` and answer their template or rules.
  The AI decision commands (`attribute_ai_accept`, …, `attribute_conflict_resolve`) take one under `form:<item>` and
  answer their row.
- `composition_set` / `composition_reset` answer a `CompositionAnswerDto` (`{composition, rev}`); `composition_apply`
  adds `rev`.
- Six new Mac parity cases (18 in all) are in `mac_prediction_cases.json`, and the TS side predicts all of them.

**U2 — the open session's other actions (IA1, IA2, IA5, IA12).**
- `instantWorkspace.ts` predicts reorder, move, copy, template drop and the composition values (`revision + 1`, as the
  phone's `composition` branch does).
- `useWorkspaceState` sends them on the session lane. Reorder, move, copy and drop settle by revision; framings settle
  by answer.
- `useCompositionSaves` and `ComposeMode` save through the lane. IA12 is built as "withdraw the unsent save of the same
  photo, then add".
- A refusal toasts `refusalText`'s line (`Not saved:` / `Not applied:` / `Not reset:` for framings).

**U3 — opening, switching and starting sessions (IA8, SH1).**
- `changes.ts` gains the window's view cache: `rememberView` / `rememberedView` for up to eight sessions (session view
  and template view, with their `rev`), `rememberRows` / `rememberedRow` for the list rows, and `forgetViews()`.
- `useWorkspaceState` shows the remembered view at once. It tells each `RevisionedRead` the revision `changes.ts`
  already knows, so a read happens only when that is higher. Every stored view it applies is remembered.
- `Header` shows the list row's SKU and title until its own read answers.
- `NewSessionDialog` starts `refreshItem` alongside `createSession`. It waits for it only when the type has rule keys.

**U4 — the template editor on the template's lane.**
- `TemplatesSection` keeps one `Lane` per template (`template:<id>`). `change` and `ruleChange` add predicted writes to
  it. Each answer becomes the stored template or rules, with later pending writes still folded on top.
- A refusal shows the alert, drops that write and re-reads the part it touched.
- `SetBar` writes through the same `change` (its `onSets` prop is gone). The set order is predicted.

**U5 — the AI review page on the item's lane.**
- `useReviewDecisions` keeps `predictForm` / `acceptAllKeys` and runs decisions on the lane `form:<item>`. The lane is
  held at module level, so it outlives the dialog.
- Each answer row is laid over the form until the next form read. A refusal toasts IR3's text and reloads the form
  once.
- `FormDialog`'s `actionQueue` is gone; its other writes (`act`) go on the same lane.

**U6 — the phone on the shared lane; the recipe.**
- `lane.ts` gains `requestIds(page)` and `nextToSend(pending, skip)`; the Mac's `Lane` now uses both.
- `PhoneApp` draws its ids from `requestIds()` and chooses what to send next with `nextToSend`.
- `state.ts` uses `ANSWERED_WITHOUT_REV` and `settled` from `lib/instant`.
- The wire, the capture lane, the resend, the bounds and `boot` are untouched.
- Guide 05: "How to make an action instant" (six steps, plus what is never instant, IA10).

## Tests → criterion rows

**Rust** (`crates/testkit/tests/suite/`)

| Row | Test |
|---|---|
| C1(a) | `cr22_instant_commands::cr22_c1a_a_repeated_reorder_acts_once` |
| C1(b) | `cr22_instant_commands::cr22_c1b_a_repeated_move_moves_once_and_answers_the_source_revision` |
| C1(c) | `cr22_instant_commands::cr22_c1c_a_repeated_framing_saves_once` |
| C1(d) | `cr22_instant_commands::cr22_c1d_a_repeated_copy_copies_once` |
| C1(e) | `cr22_instant_commands::cr22_c1e_a_repeated_editor_save_is_stored_once` |
| C1(f) | `cr22_instant_commands::cr22_c1f_a_repeated_ai_decision_decides_once` |
| C2(a) | `cr21_mac_prediction_cases::cr21_c4a_the_mac_case_file_is_what_the_mac_answers` (the CR21 recorder, now with the six new cases; writes and compares `mac_prediction_cases.json`). The TS side: `lib/instant/__tests__/cr21_mac_prediction.test.ts` › `cr21_c8a_every_mac_case_is_predicted` |
| C3(a) | `cr22_instant_commands::cr22_c3a_an_editor_save_logs_its_template` |
| C3(b) | `cr22_instant_commands::cr22_c3b_an_ai_decision_logs_its_form` |

**TypeScript** (`apps/desktop/src/`)

| Row | Test |
|---|---|
| C4(a) | `features/workspace/__tests__/cr22_session_actions.test.tsx` › `cr22_c4a_reorder_in_condition_shows_at_once` |
| C4(b) | same file › `cr22_c4b_a_refused_reorder_puts_the_stored_order_back` |
| C5(a) | same file › `cr22_c5a_the_moved_photo_leaves_and_the_next_is_active` |
| C5(b) | same file › `cr22_c5b_a_refused_move_puts_the_photo_back` |
| C6(a) | same file › `cr22_c6a_the_classify_shows_at_once_and_goes_after_the_copy` |
| C7(a) | same file › `cr22_c7a_the_extra_dropped_on_back_takes_its_place` |
| C8(a) | same file › `cr22_c8a_normal_on_backs_split_photo_shows_at_once` |
| C8(b) | same file › `cr22_c8b_a_newer_save_replaces_the_unsent_one` |
| C8(c) | same file › `cr22_c8c_a_refused_save_shows_the_stored_framing_again` |
| C9(a) | same file › `cr22_c9a_the_three_show_the_framing_at_once` |
| C9(b) | same file › `cr22_c9b_a_refused_apply_shows_the_stored_framings` |
| C10(a) | `features/sessions/__tests__/cr22_open_and_start.test.tsx` › `cr22_c10a_a_session_left_at_its_revision_opens_without_a_read` |
| C10(b) | same file › `cr22_c10b_a_session_whose_revision_moved_shows_its_last_view_then_reads_once` |
| C10(c) | same file › `cr22_c10c_a_session_never_opened_shows_its_header_from_the_list_row` |
| C10(d) | same file › `cr22_c10d_switching_to_a_session_read_earlier_shows_it_without_a_read` |
| C11(a) | same file › `cr22_c11a_a_local_item_opens_when_the_session_exists` |
| C11(b) | same file › `cr22_c11b_a_linked_item_without_rule_keys_opens_while_the_shop_is_read` |
| C11(c) | same file › `cr22_c11c_a_linked_item_with_rule_keys_shows_its_properties_after_the_shop_read` |
| C12(a) | `features/settings/__tests__/cr22_editor_instant.test.tsx` › `cr22_c12a_split_on_the_originals_card_shows_at_once` |
| C12(b) | same file › `cr22_c12b_leaving_back_out_of_a_set_shows_at_once` |
| C12(c) | same file › `cr22_c12c_a_sets_new_order_shows_at_once` |
| C13(a) | same file › `cr22_c13a_two_writes_show_at_once_and_go_in_order` |
| C13(b) | same file › `cr22_c13b_a_refused_write_goes_back_and_the_first_stays` |
| C13(c) | same file › `cr22_c13c_the_newest_zoom_replaces_the_unsent_one` |
| C14(a) | `features/form/__tests__/cr22_review_lane.test.tsx` › `cr22_c14a_the_answer_row_becomes_the_field_without_a_form_read` |
| C14(b) | same file › `cr22_c14b_two_decisions_show_at_once_and_go_one_at_a_time` |
| C15(a) | same file › `cr22_c15a_a_refused_decision_goes_back_and_the_next_still_goes` |
| C15(b) | same file › `cr22_c15b_next_to_review_opens_at_once_and_both_decisions_still_go` |
| C16(a) | the phone's own suite, `npx vitest run src/phone` (419 tests ✓). `git diff --name-only 203bb732^ 27d4642c -- apps/desktop/src/phone/__tests__` is empty. |
| C16(b) | `cr13_prediction_cases::` ✓. `git diff --name-only 203bb732^ 27d4642c -- crates/testkit/tests/suite/prediction_cases.json` is empty. |

Every one of the 39 rows has one boundary test.

## Assumptions

Where the plan left a choice, I took the smallest option:

1. **Subjects in Rust.** An editor command's `template:<id>` is found by a store lookup from the container or rule id it
   receives. The exposure framings (quick picture) take the active session as their subject.
2. **Command names.** The conflict decision is `attribute_conflict_resolve`, the existing name.
3. **Answer shapes.** `composition_set` / `composition_reset` answer `CompositionAnswerDto` `{composition, rev}`.
   `composition_apply` adds `rev`. `exposure_composition_*` add `rev`.
4. **How each action leaves pending.** Framings settle by answer: the answered composition becomes the shown one.
   Reorder, move, copy and template drop settle by revision. Reset reads the default shape once, at its answer.
5. **Off the lane, unchanged.**
   - The stand-in reset of the quick picture.
   - The template's Back / Shift back.
   - Both are local or have no prediction in the book's decision 3 list.
6. **IA11 "stacked".** It applies only to placing actions. A framing clears the IA11 place records it would invalidate.
7. **One lane per session.** Saves of different photos go one at a time on that lane (p31 C7(a) changed, below).
8. **IA12.** Built as `withdraw` (the unsent save of the same photo) followed by `add`.
9. **Refusal texts.** Framings: `Not saved:` / `Not applied:` / `Not reset:` followed by the message. Others use
   `refusalText`.
10. **The Mac's parity file** went from 12 cases to 18 (CR21's recorder extended; the TS test predicts all 18).
11. **Next active photo after a move.** It follows the existing `defaultActive` rule. In the fixture that is Front, and
    C5(a) asserts that.
12. **The view cache.**
    - It is memory only, for this run. It holds eight sessions and is keyed by session id.
    - It seeds each `RevisionedRead` through its first read, then tells it the revision `changes.ts` already knows.
    - The test setup clears it, the known revisions and the lanes after each test, as a reload of the app does.
13. **The header's row.** The Sessions page and the side panel hand their list rows to the cache, and the header uses
    them until its own read answers.
14. **C10(d).** The switch is done through app navigation to C, because the side panel's rows have no open control.
    Nothing is read for C.
15. **New session, rule keys.** They are read from the item's type before the refresh. A failed key read counts as no
    keys.
16. **Template refusals.** A refusal drops only that write; the editor's writes have no dependants. "Order reset" is not
    predicted; it shows at its answer.
17. **The review page.**
    - Answer rows are laid over the form until the next form read. Clear and Accept all answer no row, so their predicted
      field stays shown.
    - A refusal reads the form once.
    - Because the item's lane outlives the dialog, an item reopened while its decisions are unanswered shows them as
      decided.
18. **U6.** The phone keeps its reducer as its one pending list. It uses the shared `requestIds`, `nextToSend`,
    `settled` and `ANSWERED_WITHOUT_REV`. It does not adopt the `Lane` class, because the lane would then hold a second
    copy of the reducer's pending list. The plan's "nothing the phone shows or sends changes" is what C16 checks.

## Deviations

1. **Construction edits outside the Files lists.**
   - `features/sessions/SessionsPage.tsx` and `features/workspace/SessionsPanel.tsx` hand their rows to the view cache
     (`rememberRows`).
   - `src/test/setup.ts`: an `afterEach` that calls `forgetViews()` and `forgetLanes()`.
   - `lib/instant/lane.ts` in U5: `forgetLanes()`.
   - `services/{attributes, compositions, photos, templates, templateRules}.ts` and `bindings.ts`: the request-id
     parameters and the new answer types (U1's "TS services' signatures").
2. **Construction edits to earlier tests.** These are request ids (`expect.any(String)` or the `<page>-<n>` pattern) and
   `rev` on mocks; no behaviour changed:
   - workspace: `p08_workspace_ui`, `p19_drop`, `p20_drop_continuity`, `p22_workspace_tidy`, `p33_split_grid`,
     `p35_chrome`;
   - compose: `cr16_quick_framing`, `p32_keys`, `p34_clipboard`;
   - history: `p41_undo_ui`;
   - settings: `cr10_set_bar`, `cr10_set_orders`, `cr10_zoom_then_drag`, `cr17_template_keys`, `cr20_set_photos`,
     `cr7_frame_position`, `cr9_rule_shots`, `t1_templates_editor` (about 27 assertions);
   - form: `a11_ai_review_tab`, `a6_research_ui`, `cr17_instant_review`, `p11_form_ui`, `p22_form_tidy`,
     `r6_conflicts_in_form`, `w3_writer_review`;
   - `lib/instant/__tests__/cr21_mac_prediction.test.ts`: 18 cases.
   - At close, in `src-tauri/src/lib.rs`: `p28_tests` c7b reads `["composition"]` of the new answer; `p40_tests` c2c
     asserts `rev` and compares `applied` / `refused`.
   - At close, `p31_gestures` C6(b) and `p32_controls` C3(c): each reopens the editor inside one test. The fake Mac then
     answers a different view at the same revision. With the view cache, the window rightly keeps what it remembers (C10
     (a)). So these tests now call `forgetViews()` at the reopening, as a fresh window would.
3. **Behaviour changes in earlier tests** (the plan asked for them to be listed):
   - `p31_gestures` C7(a): two photos' saves; photo 2's save shows at once and is sent after photo 1's answer (one lane).
   - `p26_double_drag` C2(a): two quick reorders both show at once and go one at a time.
   - `cr17_instant_review` c9a: no form read after the decisions (IA5 (a) by answer).
   - `cr17_instant_review` c10a: the first decision is answered before the item reopens (the lane outlives the dialog).
   - `r6_research_panel` a18_c5a: accepts both suggestions on the one lane.
   - `a11_ai_review_tab` conflict rows and the a18 rows: they re-render between the two actions.
4. **Plan file paths.** The plan names `useTemplateView.ts`, but CR21 deleted it, so the template read lives in
   `useWorkspaceState.ts`. There are no `quick*.rs` commands; the exposure framings are in `compositions.rs`.
5. **Gate step 2 rerun.** The first `cargo test --workspace` stopped at the failing crate (`psm-desktop`). After the fix I
   re-ran `cargo test --workspace --no-fail-fast` once, rather than only the failing file, so every binary is shown
   passing. Everything passed (3,277 tests).

## Files changed

72 paths: `git diff --name-only 203bb732^ 27d4642c`, the same set as the checkpoints below. The plan file and this
handoff are not in it.

**Rust**
- `crates/integrations/src/instant.rs`
- `crates/testkit/tests/suite/cr22_instant_commands.rs` (new)
- `crates/testkit/tests/suite/main.rs`
- `crates/testkit/tests/suite/cr21_mac_prediction_cases.rs`
- `apps/desktop/src-tauri/src/commands/{attributes, compositions, photos, templates}.rs`
- `apps/desktop/src-tauri/src/lib.rs`

**TypeScript, app**
- `apps/desktop/src/services/{attributes, bindings, compositions, photos, templateRules, templates}.ts`
- `apps/desktop/src/lib/instant/{changes, lane}.ts`
- `apps/desktop/src/features/workspace/{instantWorkspace.ts, useWorkspaceState.ts, WorkspacePage.tsx, SessionsPanel.tsx}`
- `apps/desktop/src/features/compose/{ComposeMode.tsx, useCompositionSaves.ts}`
- `apps/desktop/src/features/sessions/{NewSessionDialog.tsx, SessionsPage.tsx}`
- `apps/desktop/src/features/shell/Header.tsx`
- `apps/desktop/src/features/settings/{TemplatesSection.tsx, SetBar.tsx}`
- `apps/desktop/src/features/form/{FormDialog.tsx, useReviewDecisions.ts}`
- `apps/desktop/src/phone/{PhoneApp.tsx, state.ts}`
- `apps/desktop/src/test/setup.ts`

**TypeScript, tests**
- New:
  - `features/workspace/__tests__/cr22_session_actions.test.tsx`
  - `features/sessions/__tests__/cr22_open_and_start.test.tsx`
  - `features/settings/__tests__/cr22_editor_instant.test.tsx`
  - `features/form/__tests__/cr22_review_lane.test.tsx`
- The parity file `features/workspace/__tests__/fixtures/mac_prediction_cases.json`.
- The earlier tests listed under Deviations 2–3, plus `lib/instant/__tests__/cr21_mac_prediction.test.ts`.

**Guide**
- `docs/guide/02_architecture.md`: §Workspace, §Events (view cache), §Shooting templates, the form paragraph, §The phone
  server.
- `docs/guide/03_rules_and_principles.md`: "One lane per subject" and "Opening a session reads only what changed".
- `docs/guide/04_change_impact.md`: five rows after the Revisions row.
- `docs/guide/05_working.md`: "How to make an action instant" and the 18-case count.

**Left uncommitted for the orchestrator**
- `docs/implementation/plans/CR22_instant_everywhere.md` (Tracker and Review log).
- This handoff.

There is no archgraph delta and no mutation-probe file; the flow has no mutation regime.

## Checkpoint SHA

1. `203bb732` — U1: ids, revisions and `action.done` for the remaining commands; six Mac parity cases
2. `1e0bf413` — U2: reorder, move, copy, template drop and framings on the session lane
3. `d6924f4d` — U3: view cache for opening and switching sessions; starting a session awaits only local steps
4. `15a63d98` — U4: the template editor's writes on the template lane
5. `6e901ae5` — U5: the AI review decisions on the item's lane; the dialog's queue retired
6. `1f259a74` — U6: the phone's send loop on the shared lane rules; the guide's recipe
7. `27d4642c` — closing: guide 03/04; p28/p40 read the new answer shapes; p31/p32 reopenings forget the view cache

## Stamp

I ran the closing gate once, one command at a time, at `1f259a74` plus the uncommitted guide 03/04 edits. The fixes are
in `27d4642c`.

| # | Command | Result |
|---|---|---|
| 1 | `cd apps/desktop && npm run build` | ✓ |
| 2 | `cargo test --workspace` | `psm-desktop` failed: `p28_tests::c7b`, `p40_tests::c2c` (the new answer shapes), and the run stopped there. Fixed (Deviation 2), then `cargo test --workspace --no-fail-fast` ✓, 3,277 tests (Deviation 5). |
| 3 | `cargo clippy --workspace --all-targets -- -D warnings` | ✓ |
| 4 | `cargo fmt --all -- --check` | ✗ on my step-2 fix in `lib.rs`. Ran `cargo fmt --all`, then the check ✓. |
| 5 | `tools/sidecar/build.sh --stub --test` | ✓ 5/5 |
| 6 | `cd apps/desktop && npm run typecheck` | ✓ |
| 7 | `npm test` | 222 files / 1612 tests: 2 failed (`p31_gestures` C6(b), `p32_controls` C3(c): a reopening inside one test met the view cache). Fixed (Deviation 2). Re-ran those two files: 25/25 ✓. |

During the units, each unit's test commands passed before its checkpoint. The phone suite passed 419/419, and
`cr13_prediction_cases::` passed.

## Manual try-out

This is the plan's list. I did not run it; it is for you on the work Mac and the phone.

1. **Move fast.** In an open session, drag photos to reorder them, drop one on another session, and change one to Normal
   and back to Split in Compose. Each should show at once.
2. **Open another session from the list**, go back, then open it again. The second time it should be there at once.
3. **Start a new session** for a saved item. It should open as soon as it is made. (If its type has set rules and it is
   linked to the shop, the properties step still waits for the shop, as you decided.)
4. **A template card in a set.** Go to Settings → Shooting templates and open a set. Drag a card, leave one out and
   change a zoom. Each should show at once.
5. **The review page.** Accept and keep suggestions quickly, then press Next to review. Nothing should wait.
6. **The phone.** Shoot, classify, move and reframe. It should work as before.

## ⚠ OWNER DECISIONS REQUIRED (0)

None. Card 1 (C11(c)) is built as you decided in r12.
