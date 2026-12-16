---
plan: UCi_trusted_fields
role: implement
round: 1
state: DONE
date: 2026-12-16
actor: claude-opus (runner implementer; tracker actor `codex` as the prompt asks)
---
# Handoff — UCi_trusted_fields, implement r1

## What was built
- **Trusted fields and texts.** The owner can mark research fields (`research.trusted_keys`) and writer texts
  (`writer.trusted_keys`) as not needing his approval. Both are empty by default. The writer's list travels with
  Export…/Import…. Saving a writer key that is not one of the five texts is refused, and the message names the key.
  There is no switch on screen yet (that comes in UCj). Until then, trust is set by editing `settings.json`.
- **One rule for "waits for review".** `mechanisms::review::waits_for_review` is the only rule. An AI suggestion that
  has not been checked waits for review unless it is trusted. Two exceptions always wait: a conflict, and a writer
  text still at low confidence (it carries a "Check:" note). These all use it:
  - the research status and overview count ("n to review", the sessions' pills, the "To review" queue);
  - the list of values publishing holds back;
  - Accept all;
  - the window's new `waits_for_review` field on every value (the window switches to it in UCj).
- **Publishing.** A trusted suggestion is published at any confidence, so a trusted low value is no longer held back. A
  trusted conflict still holds the item. A trusted title is accepted inside the publish confirmation, and the shop gets
  it. That records one `trusted` feedback row, adds no undo step and sets the item's title. Trust is read once per
  preview and once per confirmation. If it changes between the popover and Confirm, the confirmation is refused with
  "suggestions changed".
- **Accept all** leaves trusted rows as suggestions. The old service call (`accept_all`) is unchanged for its existing
  callers.
- **The record.** Each field gets a record: "*a* of *n* approved unchanged" over its last 100 checks. "Looks right"
  counts as approved unchanged. An edit, Clear or Keep previous counts as checked but not approved. A trusted acceptance
  at publish is not a check. The record is served by `research_trust_records` and `trustRecords` in
  `services/research.ts` for UCj's screens.
- **A later research run** can still replace a trusted suggestion. An accepted value is never overwritten.

## Tests → criterion rows
| Row | Test (exact outcome asserted) |
|---|---|
| C1(a)–(e) | `crates/core/src/mechanisms/review.rs` `uci_c1a_…`, `uci_c1b_…`, `uci_c1c_…` (low true, medium false), `uci_c1d_…`, `uci_c1e_only_live_ai_suggestions_wait` (accepted/typed/cleared × trusted/not → false) |
| C2(a)–(d) | engine `uci_trust::uci_c2a_nothing_is_trusted_by_default`, `uci_c2b_…_saved_and_read_back` (read back + `settings.json` `research.trusted_keys`), `uci_c2c_…` (refusal names `country`; valid list saved), `uci_c2d_…export_and_import` |
| C2(e) | `crates/research/src/trust.rs` `uci_c2e_trust_is_the_intersection_with_fill_keys_and_the_writer_texts` |
| C3(a)–(c) | engine `uci_trust::uci_c3a_…` (`(1, "to_review")`), `uci_c3b_…` (0, not `to_review`), `uci_c3c_…` (3, `to_review`) |
| C4(a)–(c) | engine `uci_trust::uci_c4a_…` (6 of 10), `uci_c4b_…latest_100` (0 of 100), `uci_c4c_…` (0 of 0) |
| C5(a)–(d) | desktop `uci_tests::uci_c5a_…` (false), `uci_c5b_…` (true), `uci_c5c_…` (`From<Value>` true with `country` trusted in the app), `uci_c5d_…` (IPC `research_trust_records` → `[{key, 6, 10}]`) |
| C6(a)–(d) | `publish_partition.rs` `uci_c6a_…` (frozen, origin `frozen`, withheld empty), `uci_c6b_…` (`withheld == ["country"]`), `uci_c6c_…` (pending, not frozen), `uci_c6d_…` (low text withheld) |
| C7(a)–(b) | suite `research::uci_trusted_publish::uci_c7a_…` (`n_withheld == 0`; shop receives `country = "Denmark"`), `uci_c7b_…` (`SuggestionsChanged`; no publish run; no shop mutation) |
| C8(a)–(b) | suite `uci_c8a_…` (`accept_all_with` with `SettingsTrust` → 1; wood accepted; country, era suggested), `uci_c8b_…` (`accept_all` → 2) |
| C9(a)–(c) | suite `uci_c9a_…` (accepted, prior none, one `trusted` feedback, undo depth unchanged, `items.title`, shop title "Teak stool"), `uci_c9b_…`, `uci_c9c_…` |
| C9(d) | suite `uci_c9d_…`: stays suggested, no feedback, title unchanged, **still waits for review**. The row's clause "listed in the popover's conflicts" is a **plan defect** (see Deviations); not asserted |
| C10(a)–(b) | suite `uci_c10a_…` ("Sweden", suggested), `uci_c10b_…` ("Denmark", accepted; write not `Written`) |

Every test in the new files maps to a row above; there are no extra tests.

## Assumptions
1. C3's "country, wood, era" are the test text fields `uci.country`, `uci.wood`, `uci.era`, added to the Chair layout
   and to `fill_keys`.
2. Trust is not part of a run's settings snapshot (`ResearchConfig`). It changes no run and is always read live
   (08A §7B.6: "no stored state"). I read the plan's word "snapshot" as the tolerant settings read (`from_slot`).
3. Without its definition, a trusted row does not wait (WR as written: a conflict cannot be decided without one). The
   DTO's `From<Value>` uses no trust, so the window never hides a value it has no definition for.
4. The desktop reads trust from `settings.json` at each command call. It uses the same `SettingsTrust` as publishing.
5. C10's "later research run" goes through the research write path `psm_research::writes::suggest`. Every run's writes
   pass through it (HA1). It is not a full staged run.
6. The trusted-title acceptance also applies to details-only items. `items.title` is written only when it differs.
7. "Reset research settings to defaults" is unchanged, so it empties `research.trusted_keys`. Before this phase it kept
   only `fill_keys` and the other lists. UCj or the orchestrator may want trust kept beside `fill_keys`.
8. Research `trusted_keys` validation only checks that it is a list of text (D-R13). Writer validation checks each
   key against the five text keys. The condition report's key is taken from the same value, or the default when the
   value has none.

## Deviations
- **Plan defect, C9(d) (one clause).** The row asks that the trusted title conflict be "listed in the popover's
  conflicts". `partition` skips every `product.title` row (WC4.8). A title is therefore never pending and never in the
  publish popover's conflicts, and two tests that must stay green pin this: `w3_partition_skips_every_product_title_row`
  and `w3_c3b`. I did not change WC4.8. The test asserts the rest of the row, plus that the conflict still waits for
  review (08A §7B.4, the row's trace). **For the orchestrator:** either amend the row to "listed for review", or decide
  that title conflicts hold the item, which changes WC4.8.
- **Outside the unit file lists:**
  - `crates/research/src/api.rs` and `api_impl.rs`: `ResearchApi::trust_records`, which the command needs over
    `Arc<dyn ResearchApi>`.
  - `crates/integrations/src/trust.rs`: created in U1 instead of U2, because the DTO needs live trust in U1.
  - `crates/infra/src/sqlite/ensure.rs`: the index `research_feedback_key_at (key, at, id)`. The closing gate's
    query-plan guard (`cr32_query_plans`, 7 tests) found the record's query scanning `research_feedback`.
- **Compile-required.** 26 UI test fixtures gain `waits_for_review` (set by the plain rule) and `trusted_keys: []`. The
  DTO fields are required, with no serde default.
- **Re-derived.** Two tests gain only the new default `"trusted_keys": []`; every old value is unchanged:
  `writer/config.rs` `w2_c1a_the_defaults_are_the_master_plans_list` and desktop
  `w4_c1a_without_a_writer_slot_every_field_shows_its_default`. The declared `publish_partition` re-derivation
  (`&TrustedKeys::default()`) is done.

## Files changed
- **U1** (`643118eb`):
  - core: `mechanisms/review.rs` (new), `mechanisms/mod.rs`, `ports/trust.rs` (new), `ports/mod.rs`.
  - research: `trust.rs` (new), `lib.rs`, `config.rs`, `writer/config.rs`, `service.rs`, `api.rs`, `api_impl.rs`.
  - research tests: `tests/engine/uci_trust.rs` (new), `tests/engine/main.rs`.
  - integrations: `trust.rs` (new), `lib.rs` (`pub mod trust`).
  - desktop: `commands/{attributes,research,settings,writer}.rs`, `lib.rs`, `uci_tests.rs` (new).
  - frontend: `services/bindings.ts`, `services/research.ts`, `lib/query/readGuard.ts`, and 26 UI test fixtures.
- **U2** (`31033058`):
  - core: `mechanisms/publish_partition.rs`, `services/publish.rs`, `services/attributes.rs`, `domain/research.rs`.
  - integrations: `lib.rs` (`set_trust` wiring).
  - desktop: `commands/attributes.rs`; `services/bindings.ts` (doc comment).
  - suite: `crates/testkit/tests/suite/research/uci_trusted_publish.rs` (new), `research/mod.rs`.
  - guide: `docs/guide/01_product.md`, `02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md`.
- **Closing commit:** `crates/infra/src/sqlite/ensure.rs`, `docs/implementation/plans/UCi_trusted_fields.md` (Tracker
  line, Review log), this handoff.
- No mutation probes (flow §4).

## Checkpoint SHA
U1 `643118eb` · U2 `31033058` · closing (index, tracker, review log, handoff): the commit after them, subject
`CHECKPOINT (not approved): UCi closing gate …`.

## Stamp
Tree: `31033058`, plus the `ensure.rs` index. The gate ran once, one command at a time:
- `cd apps/desktop && npm run build`: ok.
- `cargo test --workspace --no-fail-fast`: everything green except the suite (2787 passed, 7 failed). All 7 failures
  were `cr32_query_plans::*`, from one finding: the scan in `crates/research/src/trust.rs`. Fixed with the index.
  Re-run `cargo test -p psm-testkit --test suite -- cr32_query_plans`: 22 passed. Re-run `--test engine uci_` (10)
  and `psm-desktop --lib uci_tests` (4): green.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo fmt --all -- --check`: clean.
- `npm run typecheck`: clean.
- `npm test`: 335 files, 2358 tests passed.

The full Rust suite ran in the harness's background mode (it takes longer than the 10-minute foreground limit). No
other command ran at the same time. No pre-existing failures.

Unit test commands run as the plan lists:
- U1: `mechanisms::review` 5; `--lib trust` (includes C2e); engine `uci_` 10; engine `overview` 5; `uci_tests` 4;
  typecheck; `cr30_read_guard` plus the touched UI files (26 files, 191 tests).
- U2: `publish_partition` 8; suite `research::uci_trusted_publish` 10; suite `research::` 161;
  `p40_undo_history_values p10_attributes` 49; `psm-desktop --lib` 168.
- Also run: the whole engine suite (723 tests).

## Manual try-out
Nothing new on screen yet; the switches come in UCj. On scratch data
(`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev`):
1. Quit the app. In `$HOME/psm-uc-review-dev/settings.json`, inside `research`, add `"trusted_keys": ["<a field
   research fills>"]`. Use a key that is also in `fill_keys`, for example the country field's key. Start the app again.
2. Research an item. The sessions list and the research status count one fewer to review for that field. The field's
   AI value still shows in the form, with its AI popover. (The form's own AI review list switches over in UCj.)
3. Publish the item. The AI popover no longer counts that field as withheld, and the shop gets its value, even at low
   confidence.
4. Optional: add `"trusted_keys": ["product.title"]` inside `writer`. A medium-confidence title suggestion becomes the
   item's title when you confirm the publish.
5. Remove the keys again. The fields wait for review as before.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The C9(d) plan defect is the orchestrator's to fold: it is a wording slip against an approved writer contract,
not a product choice.
