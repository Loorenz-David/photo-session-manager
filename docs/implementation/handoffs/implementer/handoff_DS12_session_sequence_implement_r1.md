---
plan: DS12_session_sequence
role: implement
round: 1
state: DONE
date: 2026-12-25
actor: Claude Opus 5.6
---

# DS12_session_sequence implement r1 handoff

## What was built

Nothing new shows on screen yet: this is the part behind the Mac's and the phone's screens (DS13, DS14).

- **One way to start.** New session now has one sequence for both screens: the session is opened, the shop's values are read,
  then the app decides what comes first: Properties, Dimensions, or straight to the session when nothing is missing. If the
  shop fails or takes too long, the values on the Mac decide and the session still starts.
- **Properties asks only for what the tape cannot measure:** the item type, the set fields that are no measurements, and the
  counts. A width a set asks for is a measurement, so it is on Dimensions. Mac and phone use the same list.
- **Open session is held while a needed measurement is missing,** and says which: "Still needed: Depth". Needed are the
  measurements a set asks for and those an exported view's size is made of. A 0 is not a size. Measuring from the tape button
  is never held, and closing never is.
- **A needed measurement skipped earlier comes back at the end,** before Open session. An optional one does not.
- **"Dimensions to take":** every unpublished session now knows which needed measurements are missing. The list empties by
  itself however the value arrives; both screens are told.

## Tests → criterion rows

`crates/testkit/tests/suite/tape/ds12_sequence.rs` (22 tests: real runtime, fake tape and shop, real phone server):

| Row | Tests (`ds12_…`) |
|---|---|
| C1 | `c1a_properties_ask_for_what_the_run_cannot_measure`, `c1b_the_phones_fields_are_the_same_list` |
| C2 | `c2a_a_missing_type_or_property_opens_properties`, `c2b_a_missing_dimension_opens_dimensions_also_one_a_set_asks_for`, `c2c_an_empty_count_alone_opens_nothing`, `c2d_nothing_to_ask_opens_the_session_without_a_run` |
| C3 | `c3_an_optional_dimension_opens_dimensions_and_holds_nothing` |
| C4 | `c4a_a_width_the_shop_has_is_not_asked`, `c4b_without_an_answer_from_the_shop_the_stored_values_decide` |
| C5 | `c5a_new_session_raises_the_run_of_the_tape_button_and_nothing_lowers_it`, `c5b_the_phone_joins_the_macs_run_the_same_way`, `c5c_the_session_is_the_active_one_before_its_run_starts` |
| C6 | `c6a_open_session_is_refused_until_the_depth_is_there`, `c6b_the_phone_is_refused_the_same_way`, `c6c_a_run_from_the_tape_button_is_never_refused_and_closing_never_is`; the Mac command: `c6d_the_mac_commands_begin_the_sequence_and_refuse_open_session` in `mt_tests.rs` |
| C7 | `c7a_zero_fills_a_set_field_and_a_list_of_none_but_not_a_size`, `c7b_a_required_field_that_cannot_be_filled_here_is_named_not_blocking`, `c7c_a_view_without_a_confirmed_size_requires_nothing`, `c7d_a_required_step_skipped_earlier_is_visited_before_the_end` |
| C8 | `c8a_the_session_and_the_phones_feed_name_what_is_missing_until_it_is_there`, `c8b_a_published_session_and_a_type_without_a_guide_name_nothing`, `c8c_taking_them_opens_dimensions_for_open_session` |

Core mechanism unit tests, in `mechanisms/measuring.rs`: `ds12_the_sequence_opens_…`, `ds12_required_keys_come_from_…`,
`ds12_blocking_is_…`, and `ds12_next_empty_returns_to_what_blocks_open_session` (the existing `next_empty` mechanism).

**Two limits of these tests.** C4's "runs past its limit" is the fake shop answering `timeout`, which is what the transport
answers after its 30 s; the 30 s themselves are not waited for. The matching changes in `lib/measuring/run.ts` (what a tap
shows before the Mac answers) have **no new test**: the plan allows unit tests only for the Rust mechanisms, and only
existing UI tests cover that file.

## Assumptions

1. **The phone page until DS14.** It sends `open_when_no_fields: true` and has its own "Start shooting" step. Such a start keeps
   the older answer and arms no run, because a press would write into a run that page cannot show. **DS14 must stop sending
   the flag**; without it `sessions/start` runs the sequence and answers the page and the run.
2. A step that blocks opens Dimensions, and is returned to, even when it holds a value: a size of 0 is not "filled" (MC-MT19).
3. The step just left is never the one returned to. After a 0 or a refused value on the only needed step, the run ends at Done,
   where Open session stays refused with its name.
4. A step the run returned to counts like one that joined late (`late`): from it the run goes only to the other such steps.
5. A run already open for the item is joined where it stands, and the answer names that page. "Dimensions to take" moves it
   to Dimensions. If nothing is missing, an open tape-button run is left as it is.
6. A linked shop item **without a type** also has its shop values read first; the book names only types with set fields or a guide.
7. "Dimensions to take" reads the shop first too, since the book says it starts the sequence.
8. "Not published" is the session list's meaning: a published session changed since is open again, so it can show them.
9. A count field that is itself a set's condition still opens Properties when empty (it is "a condition key that is not a
   measuring field"); a count field alone does not.
10. A list without a count field, answered "0", still blocks when a view's size uses it: the drawing would wait too.
11. `RunView.blocking` holds labels, as the book says. `StepView.blocks` (new, additive) says which step it is.
12. `blocking` is filled on tape-button runs too; only `done` looks at the origin.

## Deviations

- **One more message.** A value written in the product form told no screen that the session changed. When the missing
  measurements are other ones than before, the kept views now send one `SessionChanged`. The plan asked for the messages that
  already exist; without this the header and the phone would show an old list until their next read.
- **Kept views** are also marked stale by a saved guide, a changed template (session part) and research results.
- **Outside the plan's file list:** `crates/integrations/src/instant.rs` (the session read with the names),
  `apps/desktop/src-tauri/src/mt_tests.rs` (C6's command), `crates/testkit/src/fake_commerce.rs` (a read that times out),
  `apps/desktop/src/features/measuring/__tests__/fixtures.ts` (new fields), and the tests named under Files changed.
- **`dimensions_to_take` is optional in the TypeScript type** (`#[specta(optional)]`); the Mac always sends it. Required, it
  would have changed about 20 unrelated test files.
- **Re-derived tests:** listed in the plan's Review log. Only `ds11_c5b` tests another input than before. The CR24 and UCf rows
  the plan expected to change kept their outcomes.

## Files changed

Production (Rust): `crates/core/src/{error.rs, domain/measuring.rs, mechanisms/measuring.rs}`,
`crates/core/src/services/{measuring.rs, phone_view.rs}`, `crates/integrations/src/{session_actions.rs, kept.rs, instant.rs}`,
`crates/integrations/src/measuring/{mod.rs, properties.rs}`, `crates/integrations/src/phone/{routes.rs, wire.rs}`,
`apps/desktop/src-tauri/src/{lib.rs, commands/measuring.rs, commands/sessions.rs}`.

Production (TypeScript, under `apps/desktop/src/`): `services/{bindings.ts (generated), measuring.ts}`,
`lib/measuring/run.ts`, `lib/query/readGuard.ts`, `phone/api.ts`.

Tests, new: `crates/testkit/tests/suite/tape/ds12_sequence.rs`.

Tests, changed: `crates/testkit/src/fake_commerce.rs`, `crates/testkit/tests/suite/{cr23_session_actions, cr24_phone_start,
cr25_rule_units, cr28_kept_views, lv2_phone_http, native/sc1_plates, tape/mod, tape/ds11_steps, tape/mt3_phone}.rs`,
`apps/desktop/src-tauri/src/mt_tests.rs`, `apps/desktop/src/features/measuring/__tests__/fixtures.ts`,
`apps/desktop/src/phone/__tests__/fixtures/prediction_cases.json` (written by the suite: 52 times the new empty list).

Documents: `docs/guide/{02_architecture, 04_change_impact}.md`, the plan (Tracker line and Review log only), this handoff.
No mutation probes (project process), no other tool state.

## Checkpoint SHA

The commit that adds this file (`CHECKPOINT (not approved): DS12 …`); one commit cannot name its own SHA, so the closing
message gives it.

## Stamp

- `npm run build`: passed.
- `cargo test --workspace --no-fail-fast`: **5 493 passed, 102 failed**.
  - 101 are in the modules the prompt names as known: `p45` 3, `p46` 23, `p48` 30, `p49` 1, `p50` 15, `p51b` 4, `p53` 1,
    `p54` 6, `p55` 2, `p57` 6, `p60` 5, `p63` 2, `ucn_settings_log` 3.
  - 1 is **not** in that list: `p42_camera_runtime::c3a_restarts_at_bounded_offsets`, "camera result did not settle". P62's log
    records the same 3 s settle flake under load, and the DS6 and DS7 reviews ask to add `p42` to the list.
  - All 14 modules, each run alone directly after, passed completely.
- The run outlasted the tool's 10-minute foreground limit, so **the tool moved it to the background by itself**. It ran once,
  with no other cargo command beside it.
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `npm run typecheck`: passed.
- `npm test`: 394 files, **2 700 passed**.
- No code changed after the gate; only the plan and this file.

## Manual try-out

Nothing new on screen before DS13, as the plan says. Not tried by hand: no app, shop or tape was used in this session.

⚠ OWNER DECISIONS REQUIRED (0): none.
