---
plan: UCh_writer_plain_words
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: claude-opus (runner implementer, resumed after the first session's usage limit)
---
# Handoff — UCh_writer_plain_words, implement r1

## What was built
- **The writer's lengths come from one place.** The target lengths in Settings › Writer are written into every request
  after the instruction (shipped or the owner's own), in English or Swedish; the check after writing uses the same
  numbers. The shipped instructions no longer contain any length numbers.
- **Old saved settings move once.** Settings saved before this build that still hold 60–120 words for the description
  become 40–100, and a 45-word condition report limit becomes 35. Each is checked on its own. An instruction that is
  still the old shipped text follows the new one. An instruction the owner edited is never changed.
- **A short description stays short.** Being under the minimum no longer counts as a problem, so the rewrite never pads
  it. Going over the maximum still counts.
- **Plain buyer words.** The new shipped instruction (English and Swedish) asks for everyday words and short sentences.
  It forbids hardware and hidden parts, lists of what is missing, and photo-note construction detail. It carries the
  owner's defaults (item type, shop-default condition values, outside and inside extension, research values, never ask
  about measurements, ask how many when Quantity is empty) and the notes paragraph. The built-in banned list gains 11
  words and 4 phrases (44 and 22 entries). The style examples are now the owner's three shop texts (stool, bookshelf,
  Santos rosewood table), plus their Swedish versions. Each example passes its own check.
- **Fewer questions.** The writer's questions are filtered after writing. Four kinds are dropped before the
  question limit counts them: a question about no field (such as the item type), anything asked about a measurement
  field of the item type's Dimension guide, anything asked to confirm a value research found, and a question about a
  condition field left at its shop default. The "how many are sold" question still passes.
- **Notes for the publisher (Mac only).** Every form's Details step has a free-text box called "Notes for the
  publisher" (`local.writer_note`). It is never published and never researched. The writer receives it trimmed as
  `owner_note` and never as a field. Names in it pass the names, years and models check. When the note has changed
  since the texts were written, the writer block in AI review shows "Notes changed since the texts were written · Write
  texts". Nothing rewrites by itself.

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a)–(d) | `writer::defaults::tests::uch_c1a_…`, `uch_c1b_…`, `uch_c1c_…`, `uch_c1d_the_shipped_instructions_hold_no_length_number` |
| C2(a)–(c) | engine `uch_writer::uch_c2a_…`, `uch_c2b_…`, `uch_c2c_the_post_check_uses_the_lengths_the_request_stated` |
| C3(a)–(e) | `writer::config::tests::uch_c3a_…` … `uch_c3e_a_slot_at_2_is_read_as_stored` |
| C4(a), (b) | `writer::postcheck::tests::uch_c4a_a_short_description_is_no_length_hit`; engine `uch_c4b_a_short_description_is_offered_as_written_without_a_retry` |
| C5(a)–(c) | `writer::postcheck::tests::uch_c5a_…`, `uch_c5b_…`, `uch_c5c_the_lists_hold_44_words_and_22_phrases` |
| C6(a)–(e) | `writer::defaults::tests::uch_c6a_…`, `uch_c6b_…`, `uch_c6d_…`, `uch_c6e_…`; `writer::postcheck::tests::uch_c6c_every_shipped_example_passes_its_own_post_check` |
| C7(a)–(f) | `writer::safeguard::tests::uch_c7a_…` … `uch_c7f_a_dropped_question_is_not_counted_against_the_cap` |
| C8(a), (b) | engine `uch_c8a_a_run_asks_only_the_quantity_question`, `uch_c8b_without_a_guide_a_question_on_a_width_field_is_asked` |
| C9(a)–(c) | suite `research::uch_writer_note::uch_c9a_…`, `uch_c9b_a_publish_never_sends_the_note`, `uch_c9c_research_never_writes_the_note` |
| C10(a)–(c) | engine `uch_c10a_…`, `uch_c10b_a_blank_note_is_not_sent`, `uch_c10c_names_from_the_note_are_facts_for_the_post_check` |
| C11(a), (b) | suite `uch_c11a_a_note_changed_after_the_texts_were_written_is_shown`, `uch_c11b_no_written_texts_no_hint_and_nothing_rewrites_by_itself` |
| C11(c) | `apps/desktop/src/features/form/__tests__/uch_note_hint.test.tsx` (two cases: shown + one write call; absent when unchanged) |

## Assumptions
- **Resume.** The first session had already finished and checkpointed U1 (`14627e30`) and U2 (`bcad94b3`), and it
  left U3 half done in `617a8444`. I checked U1 and U2 against the plan by running the writer unit tests and the engine
  `uch_` rows, and by confirming that `INSTRUCTION_EN_V1` / `INSTRUCTION_SV_V1` are byte-equal to `bbd5adc9`'s shipped
  texts. I kept them as they were. I also kept the U3 work in `617a8444` (field, `never_written`, `owner_note`, facts,
  `WriterStatus.note_changed`) and finished the rest.
- **NC counts "unchanged" as written.** `note_changed` looks at the latest `write` run with at least one write whose
  outcome is `written` or `unchanged`. The run itself counts both as written. Without this, rewriting with a new note
  that gives the same texts would wrongly keep showing the hint.
- **The hint is hidden while the writer is writing.** It shows again once the run ends, if it still applies.
- **The hint's Write texts** runs the same `writer_request(session, 'write_texts')` as the block's Try again. That
  request is now one shared helper in `WriterBlock.tsx`.
- **The note in other field lists.** "Notes for the publisher" now also appears in the photo-note stage's `note_fields`
  and in the measuring tape's rule-field list, the same way `local.restoration` does. Keeping it out would mean changing
  `stages.rs` or the rules service, which is outside this plan's perimeter. This is harmless because research can never
  write the field (`never_written`; C9(c) proves it).
- **Phone.** The phone has no attribute form, so the field is Mac only without any extra code.

## Deviations
Construction and test changes outside the declared files, each a direct consequence of the plan's own changes:
- **Re-derived tests (old → new outcome):**
  - `writer/config.rs` `cr17_c14a_missing_in_text_is_a_note_by_default`: `WRITER_DEFAULTS_VERSION == 1` → `== 2` (declared).
  - `writer/config.rs` `cr17_c14b_an_unchanged_stored_copy_follows_the_new_defaults`: `read.defaults_version == 1` → `== 2`.
  - `writer/config.rs` `w2_c1b_the_shipped_instruction_and_examples_resolve_until_a_text_is_saved`: Swedish example names `["D"]` → three names (D-R9).
  - `writer/postcheck.rs` `w2_c5b_description_length_in_words`: `at(39) == [Length]` → `at(39) == []`; `at(101)` unchanged (declared).
  - `writer/postcheck.rs` `w2_c11a_every_shipped_example_passes` → merged into `uch_c6c_every_shipped_example_passes_its_own_post_check` (same check, run on the new examples with each example's own facts).
  - `writer/safeguard.rs` `w2_c21e_at_most_max_questions_asks_and_questions`: the question `"Is it a set?"` names `[WOOD]`, was `[]` (N1 would drop a question about no field; the row tests the cap).
  - engine `cr3_mentions::cr3_c6f_the_writer_reads_and_stores_photo_mentions`: before the writer run, WOODS gets a typed owner value and `field_vs_photos` is set to `note`. Old: both candidates were on research suggestions (N3 now drops them). The stored mention texts are unchanged.
  - engine `lifecycle::a13_c7c_the_start_transaction_snapshots_settings_and_form`: the first keys gain `local.writer_note` before `custom.scratches` (the end of the Details step).
  - engine `w1_note::w1_c2a_stage_1_asks_for_a_note_over_the_details_and_condition_fields`: `note_fields` gains `{local.writer_note, "Notes for the publisher"}` after the Details fields.
  - desktop `w4_tests::w4_c1a_without_a_writer_slot_every_field_shows_its_default`: Swedish example names `["D"]` → `["D","E","F"]`.
  - core `services::attributes::tests::w5_append_always_present_leaves_other_steps_alone`: Details `["custom.material"]` → `["custom.material", LOCAL_WRITER_NOTE]` (Details gains only its own key).
  - suite `cr11_all_fields::cr11_c6a_rule_fields_are_every_form_field_but_photo_lists`: the list gains `local.writer_note` at the end.
  - suite `p10_attributes::c6a_preset_orders_details_and_prefills_defaults`: Details keys gain `local.writer_note`.
  - suite `p13_publish_runs::c9b_schema_refresh_replaces_definitions_and_links_atomically`: `builtin_definitions().len()` 6 → 7.
- **Compile-required:** `note_changed: false` added to the `WriterStatus` fixtures of `a24_writer_visibility`,
  `cr29_details_kept`, `cr3_mentions_ui`, `w3_writer_panel`, `w3_writer_review`, `w5_carried`, `w3_writer_triggers`
  (UI tests).
- `cargo fmt` placed `pub mod uch_writer_note;` in sorted order in `research/mod.rs`, not at the end.
- No publish adapter change: the fake shop received no `local.*` key (C9(b) passes unchanged).

## Files changed (write perimeter, whole phase)
- Research: `crates/research/src/writer/{defaults,config,run,postcheck,safeguard,input,api}.rs`,
  `crates/research/src/rules/write_table.rs`; tests `crates/research/tests/engine/{uch_writer (new),main,cr3_mentions,lifecycle,w1_note}.rs`.
- Core: `crates/core/src/services/attributes.rs`.
- Desktop: `apps/desktop/src-tauri/src/commands/writer.rs`, `apps/desktop/src-tauri/src/lib.rs` (test only),
  `apps/desktop/src/services/bindings.ts` (regenerated), `apps/desktop/src/features/form/WriterBlock.tsx`,
  `apps/desktop/src/features/form/writerWords.ts` (new), `apps/desktop/src/features/form/__tests__/uch_note_hint.test.tsx`
  (new) and the seven UI fixtures above.
- Testkit: `crates/testkit/tests/suite/research/uch_writer_note.rs` (new), `research/mod.rs`, `cr11_all_fields.rs`,
  `p10_attributes.rs`, `p13_publish_runs.rs`.
- Docs: `docs/guide/01_product.md`, `02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md`; the plan
  file (Tracker line, Review log); this handoff.
- No mutation-probe files (flow.md: no mutation regime). No archgraph state.

## Checkpoint SHA
U1 `14627e30` · U2 `bcad94b3` · U3 partial (first session) `617a8444` · U3 `c0a6adcf` · closing commit (gate fixes, tracker,
review log, handoff): the commit after `c0a6adcf` with subject `CHECKPOINT (not approved): UCh closing gate …`.

## Stamp
Run once, one after the other (2026-12-16):
- `cd apps/desktop && npm run build`: ok.
- `cargo test --workspace --no-fail-fast`: 4734 passed, 4 failed. All four failures came from the new always-present
  Details field: core `w5_append_always_present_leaves_other_steps_alone` and suite `cr11_c6a`, `p10 c6a`, `p13 c9b`.
  I re-derived them as listed above and re-ran only those tests: 4/4 pass.
- `cargo clippy --workspace --all-targets -- -D warnings`: ok.
- `cargo fmt --all -- --check`: ok.
- `npm run typecheck`: ok.
- `npm test`: 335 files, 2358 tests passed.
Unit runs during the work: `cargo test -p psm-research --lib writer::` 122 ok; `--test engine` 713 ok (after the
re-derivations); `--test suite -- research::` 151 ok; `cargo test -p psm-desktop --lib` 164 ok; `npx vitest run
src/features/form …` 177 ok. No pre-existing failures.

## Manual try-out
In this worktree: `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev`.
1. Settings › Writer: the target lengths read 40–100 words (description) and 35 (condition report). If you edited the
   instruction yourself, it is unchanged. Remove any lengths you typed into it, and add the plain-word rules by hand if
   you want them.
2. Open an item with a few fields set and choose Write texts. The description uses everyday words, with no screws or
   stretchers and no list of what is missing. A short one stays short.
3. Count the questions. None should be about the item type, measurements or values research found. The quantity
   question still comes when several chairs are photographed and Quantity is empty.
4. On the Details step, type a maker and model you found yourself into "Notes for the publisher", then choose Write
   texts. The title and description use them. Change the note: the writer block in AI review says "Notes changed since
   the texts were written · Write texts", and nothing rewrites until you choose it.
5. Publish the item: the note is not on the shop.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
