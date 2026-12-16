---
phase: UCi_trusted_fields
title: Usage corrections UC12–UC13, backend — trusted research fields and writer texts (`research.trusted_keys`, `writer.trusted_keys`); one "waits for review" predicate used by every count and list; the per-field record; trusted values published at any confidence, a trusted title accepted at the publish confirmation; Accept all leaves trusted rows alone
difficulty: normal
projection: no
depends_on: [UCh_writer_plain_words]
blocked_on: none
---
# UCi — Trusted fields, backend (book `08A` §7B; `08B` MC-A10 amended; `08C` §7A.5; E41; corrections UC12–UC13)

**Tracker:** APPROVED (2026-12-16, opus, review r1: APPROVED_WITH_NOTES — perimeter = declared paths (643118eb, 31033058, 5b95e1f8); review-mode checks green; 34 rows read at their boundaries; H1–H8 hold; C9(d) popover clause is a plan contradiction with WC4.8, not a defect; notes N1–N5 in the lane backlog)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/UCh_writer_plain_words.md`.)

## Goal
The owner can mark research fields and writer texts as not needing his approval. Two settings keys hold them
(`research.trusted_keys`, `writer.trusted_keys`; empty by default; exported with the writer settings). One core
predicate, `waits_for_review`, decides whether an AI suggestion waits for him — trusted rows do not, except a conflict
(always listed) and a writer text still carrying a "Check:" note (low) — and every backend count and list uses it: the
research status and overview (`to_review`), `AttributeValueDto.waits_for_review` for the window, Accept all. Publishing
freezes trusted suggestions at any confidence, keeps trusted conflicts pending, and accepts a trusted title inside the
confirmation (feedback action `trusted`, no undo step, the item's title follows). A per-field record ("a of n approved
unchanged" over the last 100 checks) is served for the settings screens. A later run may still replace a trusted
suggestion.
**Not here:** any screen (UCj: the switches with their records, the form's lists, the Research panel, the AI review
tab's wording). Until UCj, trust can be set only by editing `settings.json`; the window's lists keep their own rule
until UCj switches them to the DTO field. The AI popover at publish is unchanged (it shows `n_withheld`, now computed
with trust).

## How to work this plan (flow.md §10, master_plan_uc_review.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `UCi·C<n>(<row>)`. Tests are named after their row (`uci_c6a_<slug>`).
- **Open details:** book `08A` §7B (points 1–6 and "one predicate"), `08B` MC-A10 (the amended paragraph), MC-A1
  (conflict), `08C` §7A.5, `08D` §25 (E25: approving at the publish confirmation, the precedent); `master_plan_uc_review.md`
  §4.4 (names), §5 WR, PT, TR, §6 D-R12–D-R14; then the smallest option. Record each under **Assumptions** in the Review
  log.
- **Declared re-derivations** (master plan §8): the unit tests of `crates/core/src/mechanisms/publish_partition.rs`
  call `partition(…, &TrustedKeys::default())`; outcomes unchanged. Any other `partition` caller in tests likewise
  (compile-only).
- **Must stay green unchanged:** every `research::r5_publish_hold`, `research::r5_feedback_and_undo`, `research::w3_title`,
  `research::w5_*` row (nothing trusted by default ⇒ today's behaviour); the `accept_all` callers
  (`w3_title.rs:360`, `r5_feedback_and_undo.rs:139`, `r5_publish_hold.rs:640`, `p40_undo_history_values.rs:432`,
  `p10_attributes.rs:409`) — `accept_all` keeps its behaviour; `crates/research/tests/engine/overview.rs`.
- **Never in the suite:** OpenAI, SerpApi, Shopify. Publishing uses the fake shop; trust is set by writing the settings
  the tests' app reads (`settings.json` under the test app's paths, or the settings service it uses).
- **Test homes:** C1, C6 unit tests in `crates/core/src/mechanisms/review.rs` and `publish_partition.rs`; C2(e) unit tests
  in `crates/research/src/trust.rs`; C2(a–d), C3, C4 in `crates/research/tests/engine/uci_trust.rs` (new; `main.rs`
  gains it); C5 in `apps/desktop/src-tauri/src/uci_tests.rs` (new, `mod uci_tests;` in `lib.rs`, the `a12_tests.rs`
  pattern); C7–C10 in `crates/testkit/tests/suite/research/uci_trusted_publish.rs` (new; `research/mod.rs` gains it).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The predicate, the settings keys, the research counts, the record, the window DTO field and command | 5 | 20 | yes (core, research, integrations, desktop) |
| U2 | Publishing with trust (partition, title at confirmation), Accept all, later runs | 5 | 14 | yes (core, integrations, desktop, testkit, guide) |
| **Total** | | **10** | **34** | |

## Read first (whole milestone)
- Book `08A_research_agent.md` §7, §7B; `08B_research_contracts.md` MC-A1, MC-A10 (with its amended paragraph), HA1;
  `08C_publication_writer.md` §7A.5; `08D` §25; changelog E41.
- `master_plan_uc_review.md` §3, §4.4, §5 WR, PT, TR, §6, §8; `master_plan_research.md` §5 (seams), §6 (registry).
- Evidence: `docs/intention/evidence/usage_2026-12-15.md` §Research (1 134 of 1 234 low suggestions accepted unchanged).
- Code: `crates/core/src/mechanisms/publish_partition.rs` (`is_conflict` 19, `Partition` 30, `partition` 61);
  `crates/core/src/services/publish.rs` (`PublishService`, its `OnceLock` setters `set_drawings`/`set_work`,
  `partition_in` ~148, the confirmation and its recheck ~985–1000 (`Error::SuggestionsChanged`));
  `crates/core/src/services/attributes.rs` (`accept_all` 1031, the title-follows rule, feedback writes);
  `crates/core/src/domain/research.rs` (`FeedbackAction` 7); `crates/infra/src/sqlite/ensure.rs` ~63
  (`research_feedback`); `crates/research/src/config.rs` (`ResearchSettings` ~330, snapshot ~596, `validate` ~606);
  `crates/research/src/writer/config.rs` (`WriterSettings`, export/import); `crates/research/src/writer/input.rs`
  (`text_keys`); `crates/research/src/service.rs` (`derived_counts` 217, `writer_settings` ~172);
  `crates/research/src/runs.rs` (`settings` ~60, `overview` ~948); `crates/integrations/src/lib.rs` ~913–928 (the
  publish wiring; `SettingsStockDefaults::new(paths)` is the live-settings pattern);
  `apps/desktop/src-tauri/src/commands/attributes.rs` (`AttributeValueDto`, `of` at 113, 259, 353; `From<Value>`;
  `attribute_ai_accept_all` ~401); `apps/desktop/src-tauri/src/commands/settings.rs` (`ResearchSettingsDto`);
  `apps/desktop/src-tauri/src/commands/writer.rs` (settings get/save/export/import); `apps/desktop/src-tauri/src/
  commands/research.rs`; `apps/desktop/src/services/research.ts`; `apps/desktop/src/lib/query/readGuard.ts`.

## What planning found (verified 2026-12-16, HEAD `bbd5adc9`)
- "Waits for review" is computed in four places today with slightly different words: `derived_counts` (live `ai` +
  `suggested` rows in the layout), `partition` (withheld = `ai` + `suggested` + low, no prior), `accept_all` (skips low
  and conflicts) and the window's `FormDialog.tsx` `toReview()` / `useReviewDecisions.ts` `acceptAllKeys` /
  `ResearchPanel.tsx`. `apps/desktop/src/features/sessions/reviewQueue.ts` (named by the corrections list) has no rule
  of its own: its "Next to review" queue reads the research overview's `to_review` state, which `derived_counts`
  decides (C3), so it follows trust with no change of its own.
- Core cannot read research settings (the research crate depends on core, not the reverse), so publish needs a port
  read at confirmation time, as `SettingsStockDefaults` reads stock defaults live.
- The confirmation already rechecks `n_withheld` and the conflict keys against the preview and refuses with
  `SuggestionsChanged`; reading trust once per confirmation for both makes a trust change between preview and confirm
  refuse the same way.
- `research_feedback` has no `trusted` action; adding one value to `FeedbackAction` needs no migration (the column is
  text).

## Unit 1 — The predicate, the settings, counts, the record

**Unit id:** `UCi·U1` · **Rows:** UCi·C1–C5 · **Changes app files:** yes

### Goal
WR as one core function; the two settings keys and their validation and export; `derived_counts` with the predicate;
TR; the window's DTO field and the record command.

### Files
New: `crates/core/src/mechanisms/review.rs`, `crates/core/src/ports/trust.rs`, `crates/research/src/trust.rs`,
`crates/research/tests/engine/uci_trust.rs`, `apps/desktop/src-tauri/src/uci_tests.rs`. Edited:
`crates/core/src/mechanisms/mod.rs`, `crates/core/src/ports/mod.rs`, `crates/research/src/lib.rs` (`pub mod trust;`),
`crates/research/src/config.rs`, `crates/research/src/writer/config.rs`, `crates/research/src/service.rs`
(`derived_counts`, `trust_records`), `crates/research/tests/engine/main.rs`, `apps/desktop/src-tauri/src/commands/
attributes.rs` (`waits_for_review`), `apps/desktop/src-tauri/src/commands/settings.rs`, `apps/desktop/src-tauri/src/
commands/writer.rs`, `apps/desktop/src-tauri/src/commands/research.rs` (`research_trust_records`),
`apps/desktop/src-tauri/src/lib.rs` (`collect_commands!` append; `mod uci_tests;`), `apps/desktop/src/services/
bindings.ts` (regenerated), `apps/desktop/src/services/research.ts` (`trustRecords`), `apps/desktop/src/lib/query/
readGuard.ts` (class `read`).

### Core mechanisms (the only place unit tests are allowed)
- `review::is_trusted`, `review::waits_for_review` (WR) — C1. `trust::trusted_keys` (intersections, D-R12/13) — C2(e).

### Ordered tasks
1. `review.rs` per §4.4/WR (uses `publish_partition::is_conflict`); `ports/trust.rs`.
2. Settings: `ResearchSettings.trusted_keys`, `WriterSettings.trusted_keys` (serde default empty; snapshot; validation:
   writer keys must be among `text_keys`' field keys, else the save is refused with the existing validation error;
   research keys are not validated beyond being strings, D-R13); writer export/import carry the key.
3. `psm_research::trust`: `trusted_keys`, `TrustRecord`, `TRUST_RECORD_WINDOW`; `ResearchService::trust_records` per TR.
4. `derived_counts`: `to_review` counts rows with `waits_for_review` (trust from `settings()` and `writer_settings()`).
5. `AttributeValueDto.waits_for_review` (computed in `of` with the definition and the current trust;
   `From<Value>` → the untrusted rule); the DTOs' `trusted_keys`; `research_trust_records`; bindings; `trustRecords`
   in `services/research.ts` + read guard.

### Criteria (5 criteria, 20 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCi·C1(a) | `review::waits_for_review` (unit) | a live `ai` `suggested` `low` row `country`, no prior; trusted `research = {country}` | `false` | 08A §7B.3 "trust works at any confidence" |
| UCi·C1(b) | the same | the same row; nothing trusted | `true` | WR |
| UCi·C1(c) | the same | `product.description` `ai` `suggested` at `low` (a "Check:" note), then at `medium`; trusted `writer = {product.description}` | `true`; `false` | 08C §7A.5 "a text still carrying a Check: note is low and always listed" |
| UCi·C1(d) | the same | `country` trusted, `ai` `suggested` with a prior of a different value (a conflict) | `true` | 08A §7B.4 "conflicts are always listed"; MC-A1 |
| UCi·C1(e) | the same | rows `accepted`; owner-typed; `Cleared`; each with the key trusted and not | `false` each | WR (only live `ai` `suggested` rows wait) |
| UCi·C2(a) | research settings read (engine `uci_trust.rs`) | no `trusted_keys` in the stored slot | `ResearchSettings.trusted_keys == []`, `WriterSettings.trusted_keys == []` | 08A §7B.1 "off by default" |
| UCi·C2(b) | research settings save then read | `trusted_keys = ["country", "wood"]` | read back equal; `settings.json` holds `research.trusted_keys` | 08A §7B.1 |
| UCi·C2(c) | writer settings save | `trusted_keys = ["product.title", "country"]` | refused (validation error naming `country`); `["product.title", "product.description"]` saved | D-R12 |
| UCi·C2(d) | writer Export… then Import… on a fresh app | `trusted_keys = ["product.title"]` | the imported settings hold `["product.title"]` | 08A §7B.1 "carried by Export/Import"; 08C §8 |
| UCi·C2(e) | `trust::trusted_keys` (unit) | research `trusted_keys {country, wood}`, `fill_keys {country}`; writer `trusted_keys {product.title, legacy.key}` | `research == {country}`; `writer == {product.title}` | D-R12, D-R13 |
| UCi·C3(a) | `ResearchService` status / `overview` (engine) | an item with three `ai` `suggested` rows (`country` low, `wood` medium, `era` high), `country` and `wood` trusted | `to_review == 1`; the overview row's state is `to_review` | 08A §7B.3 "every count uses it" |
| UCi·C3(b) | the same | all three trusted | `to_review == 0`; the overview state is not `to_review` | 08A §7B.3 |
| UCi·C3(c) | the same | then `trusted_keys` emptied | `to_review == 3` (no stored state) | 08A §7B "turning it off lists them again" |
| UCi·C4(a) | `ResearchService::trust_records(["country"])` (engine) | feedback rows for `country` over three items: 6 `accepted`, 2 `edited`, 1 `cleared`, 1 `kept_previous`, 3 `trusted` | `{key: "country", accepted_unchanged: 6, checked: 10}` | 08A §7B.2; TR; D-R14 |
| UCi·C4(b) | the same | 120 `country` rows: the oldest 20 `accepted`, the newest 100 `edited` | `accepted_unchanged: 0, checked: 100` | TR "the latest 100" |
| UCi·C4(c) | the same | no rows for `wood` | `{key: "wood", accepted_unchanged: 0, checked: 0}` | TR |
| UCi·C5(a) | `AttributeValueDto::of` (desktop lib, `uci_tests.rs`) | C1(a)'s row with its definition; `country` trusted in the app's settings | `waits_for_review == false` | WR (the window reads it) |
| UCi·C5(b) | the same | C1(d)'s conflict | `waits_for_review == true` | WR |
| UCi·C5(c) | the same | `AttributeValueDto::from(value)` without a definition, `country` trusted, `ai` `suggested` | `waits_for_review == true` | §4.4 (never hides a suggestion without its definition) |
| UCi·C5(d) | the command `research_trust_records(["country"])` | C4(a)'s rows | one `TrustRecordDto` with `accepted_unchanged 6`, `checked 10` | 08A §7B.2 |

### Unit test commands
`cargo test -p psm-core mechanisms::review` · `cargo test -p psm-research --lib trust` ·
`cargo test -p psm-research --test engine uci_` · `cargo test -p psm-research --test engine overview` ·
`cargo test -p psm-desktop --lib uci_tests` · `cd apps/desktop && npm run typecheck` ·
`npx vitest run src/lib/query/__tests__/cr30_read_guard.test.ts`

## Unit 2 — Publishing with trust, Accept all, later runs

**Unit id:** `UCi·U2` · **Rows:** UCi·C6–C10 · **Changes app files:** yes

### Goal
PT in `partition` and the confirmation; `accept_all_with`; HA1 unchanged for trusted suggestions.

### Files
New: `crates/testkit/tests/suite/research/uci_trusted_publish.rs`. Edited: `crates/core/src/mechanisms/
publish_partition.rs` (`partition(…, trusted)`; its unit tests), `crates/core/src/services/publish.rs` (`set_trust`,
`partition_in` reads trust once, the trusted-title acceptance in the confirmation), `crates/core/src/domain/research.rs`
(`FeedbackAction::Trusted`), `crates/core/src/services/attributes.rs` (`accept_all_with`), `crates/integrations/src/
lib.rs` (`SettingsTrust`, `set_trust` wiring; or new `crates/integrations/src/trust.rs`), `apps/desktop/src-tauri/src/
commands/attributes.rs` (`attribute_ai_accept_all` → `accept_all_with`), `crates/testkit/tests/suite/research/mod.rs`;
guide files.

### Core mechanisms
- `publish_partition::partition` with trust (PT) — C6.

### Ordered tasks
1. `partition(values, definitions, layout, trusted)`: a trusted, non-conflict `ai` + `suggested` row with no prior →
   `frozen` at any confidence; trusted conflicts → `pending`; the rest unchanged.
2. `PublishService::set_trust`; `partition_in` and the confirm recheck read `trust.trusted()` once per confirmation
   (default: nothing trusted); wire `SettingsTrust` (reads `settings.json` at each call via
   `psm_research::trust::trusted_keys`).
3. In the confirmation transaction, before the title is frozen: a `product.title` row that is `ai` + `suggested`,
   `is_trusted` and not a conflict → status `accepted`, prior dropped, one `research_feedback` row with action
   `trusted`, no history step, `items.title` set (the attribute service's title-follows code path, without its undo
   step).
4. `accept_all_with(item_id, trusted)`: skips rows that `is_trusted` (they stay `suggested`) besides today's skips; the
   command passes the settings' trust.
5. HA1 (a later run's suggestion replaces a `suggested` row) is not changed: assert it for a trusted row (C10).

### Criteria (5 criteria, 14 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCi·C6(a) | `partition` (unit) | `country` `ai` `suggested` `low`, no prior; trusted `research {country}` | `frozen` holds `country`; `withheld` empty | 08B MC-A10 amended "a trusted row is never withheld" |
| UCi·C6(b) | the same | the same row, nothing trusted | `withheld == ["country"]` (as at `bbd5adc9`) | MC-A10 |
| UCi·C6(c) | the same | `country` trusted and a conflict (prior differs), in the layout | `pending` holds `country`; not in `frozen` | MC-A10 amended "a trusted conflict is still pending" |
| UCi·C6(d) | the same | `product.description` `low`, writer-trusted | `withheld` holds it | 08C §7A.5 (low text always listed) |
| UCi·C7(a) | preview then confirm a publish to the fake shop (`uci_trusted_publish.rs`) | an item with `country` `ai` `suggested` `low` = `"Denmark"`, trusted | the popover's `n_withheld == 0`; the shop receives `country = "Denmark"` | 08A §7B.5 "trusted values are published at any confidence" |
| UCi·C7(b) | the same | trust changed (emptied) between preview and confirm | the confirmation is refused with `SuggestionsChanged`; nothing sent to the shop | PT ("read once per confirmation"), MC-A10 recheck |
| UCi·C8(a) | `attribute_ai_accept_all` body (`accept_all_with` with the settings' trust) | rows: `country` (trusted, medium), `wood` (untrusted, medium), `era` (untrusted, low) | `wood` accepted; `country` still `suggested`; `era` still `suggested`; the returned count is 1 | 08A §7B.3 "Accept all leaves trusted rows alone" |
| UCi·C8(b) | `AttributesService::accept_all(item)` (no trust) | the same rows | `country` and `wood` accepted; count 2 (unchanged behaviour) | §4.4 (`accept_all` unchanged) |
| UCi·C9(a) | confirm a publish (fake shop) | `product.title` `ai` `suggested` `medium` = `"Teak stool"`, `writer.trusted_keys = ["product.title"]`, no prior | after confirm: the row's `ai_status == accepted`; exactly one `research_feedback` row for it with `action = "trusted"`; the item's undo history unchanged (same count); `items.title == "Teak stool"`; the shop's product title is `"Teak stool"` | 08B MC-A10 amended "a trusted title is accepted at the confirmation"; 08D §25 |
| UCi·C9(b) | the same | the title untrusted | the row stays `suggested`; no feedback row; the title published as at `bbd5adc9` | MC-A10 |
| UCi·C9(c) | the same | the title trusted but `low` (a "Check:" note) | the row stays `suggested`; no `trusted` feedback row | 08C §7A.5 |
| UCi·C9(d) | the same | the title trusted and a conflict | the row stays `suggested`; the conflict is listed in the popover's conflicts | 08A §7B.4 |
| UCi·C10(a) | a later research run (scripted) over the item | `country` trusted and `suggested` `"Denmark"`; the run suggests `"Sweden"` | the row's value `"Sweden"`, still `suggested` | 08A §7B.3 "A later run may still improve it"; HA1 |
| UCi·C10(b) | the same | `country` accepted by the owner (`"Denmark"`), trusted | the row stays `"Denmark"`, `accepted` (HA1: accepted rows are never overwritten) | HA1 |

### Unit test commands
`cargo test -p psm-core mechanisms::publish_partition` · `cargo test -p psm-testkit --test suite --
research::uci_trusted_publish` · `cargo test -p psm-testkit --test suite -- research::` ·
`cargo test -p psm-testkit --test suite -- p40_undo_history_values p10_attributes` · `cargo test -p psm-desktop --lib`

## Closing gate (once, after the last unit; master_plan_uc_review.md §7.2)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/01_product.md` the research and publish rows: trusted fields and texts don't wait for approval; conflicts
  always listed; trusted values published at any confidence; a trusted title accepted at publish.
- `docs/guide/02_architecture.md` §Research / §Publish: `mechanisms::review` (the one predicate), `TrustSource` +
  `SettingsTrust`, `partition(…, trusted)`, `FeedbackAction::Trusted`, `accept_all_with`, `trust_records`,
  `AttributeValueDto.waits_for_review`, settings keys `research.trusted_keys`, `writer.trusted_keys`.
- `docs/guide/03_rules_and_principles.md` §Research hard rules: "whether a suggestion waits for review is decided only by
  `mechanisms::review::waits_for_review`".
- `docs/guide/04_change_impact.md` (append): "Change what waits for review → only `mechanisms/review.rs`; its readers:
  `derived_counts`, `partition`, `accept_all_with`, `AttributeValueDto`, and the window's lists (UCj)".

## Review mode
The reviewer runs, once: `cargo test -p psm-core mechanisms::` · `cargo test -p psm-research --test engine uci_` ·
`cargo test -p psm-testkit --test suite -- research::` · `cargo test -p psm-desktop --lib uci_tests`. The implementer's
closing stamp stands. Also check by reading: no second "waits for review" rule exists in Rust (grep `Suggested` near
counts and lists); trust is read once per confirmation; the trusted-title acceptance writes no history step;
`accept_all`'s existing callers see no change.

## Manual try-out (the narrative is built from this)
Nothing new on screen in this milestone (the switches come in UCj). In this worktree, on scratch data
(`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev`):
1. Quit the app, open `$HOME/psm-uc-review-dev/settings.json`, and add `"trusted_keys": ["<a field research fills>"]`
   inside `research` (for example the country field's key); start the app again.
2. Research an item: the sessions list and the research status count one less to review for that field; the field's
   AI value is still shown in the form.
3. Publish the item: the AI popover no longer counts that field as withheld, and the shop gets its value.
4. Remove the key again: the field waits for review as before.

## Review log

### 2026-12-16 · implement r1 (Claude Opus 5.5, runner implementer)
**Built.** U1 (`643118eb`): `mechanisms::review` (`TrustedKeys`, `is_trusted`, `waits_for_review`, WR verbatim);
`ports::trust::TrustSource`; `research.trusted_keys` and `writer.trusted_keys` (serde default empty; research: a list of
text; writer: each key one of `text_keys`' field keys, else refused naming the key; carried by Export/Import as part of
the slot); `psm_research::trust` (`trusted_keys`, `TrustRecord`, `TRUST_RECORD_WINDOW`, `ResearchService::trusted`,
`trust_records`); `derived_counts` uses WR with the live trust; `psm_integrations::trust::SettingsTrust`;
`AttributeValueDto.waits_for_review` (`of(v, definition, &trusted)`; `From<Value>` → the untrusted rule), `FormDto::of`;
`trusted_keys` on both settings DTOs; `ResearchApi::trust_records` + command `research_trust_records` (appended to
`collect_commands!`); bindings regenerated; `trustRecords` in `services/research.ts` (read guard `READ`).
U2 (`31033058`): `partition(…, trusted)` (withheld only when WR says the low row waits; the rest unchanged);
`FeedbackAction::Trusted`; `PublishService::set_trust`, trust read once per preview and once per confirmation (the
confirm's own preview and its recheck share the read); `attributes::accept_trusted_title` called in the confirmation
transaction before the title is frozen (accepted, prior dropped, one `trusted` feedback row, `items.title` set, no
history step); `accept_all_with` (+ `accept_all` = nothing trusted); `attribute_ai_accept_all` passes the settings'
trust; `SettingsTrust` wired beside `set_drawings`; guide 01–04.
**Assumptions.** (1) C3's fields are test text fields `uci.country`, `uci.wood`, `uci.era` added to the Chair layout and
`fill_keys`. (2) Trust is not part of a run's settings snapshot (`ResearchConfig`): it changes no run and is read live
(08A §7B.6 "no stored state"). (3) Without its definition a trusted row does not wait (WR as written; the DTO's
`From<Value>` uses no trust, so the window never hides one). (4) The desktop reads trust per command call from
`settings.json` (same `SettingsTrust` as publish). (5) C10 drives "a later run" through the research write path
`psm_research::writes::suggest` (the one door every run's writes pass, HA1), not a full staged run. (6) The trusted title
acceptance also applies to details-only items; `items.title` is written only when it differs. (7) "Reset research
settings to defaults" is unchanged, so it empties `research.trusted_keys` (it keeps only the lists it kept before);
UCj or the orchestrator may want it kept beside `fill_keys`.
**Deviations.** `crates/research/src/api.rs`, `api_impl.rs` (`ResearchApi::trust_records`, needed by the command over
`Arc<dyn ResearchApi>`); `crates/integrations/src/trust.rs` created in U1 (the DTO needs live trust in U1); 26 UI test
fixtures gain `waits_for_review` / `trusted_keys` (compile-required; values follow the plain rule); re-derived
(new default field only, every old value unchanged): `writer/config.rs` `w2_c1a_the_defaults_are_the_master_plans_list`
and desktop `w4_c1a_without_a_writer_slot_every_field_shows_its_default` gain `"trusted_keys": []`; the declared
`publish_partition` re-derivation done. Closing gate: `cr32_query_plans` (the query-plan guard) found the record's
query scanning `research_feedback`; fixed with `CREATE INDEX IF NOT EXISTS research_feedback_key_at ON
research_feedback(key, at, id)` in `crates/infra/src/sqlite/ensure.rs` (the research schema's ensure step, never a
numbered migration).
**Plan defect (C9(d)).** "the conflict is listed in the popover's conflicts" cannot hold: `partition` skips every
`product.title` row (WC4.8; must-stay-green `w3_partition_skips_every_product_title_row`, `w3_c3b`), so a title is never
pending and never in the publish popover's conflicts. The test asserts the rest of the row and that the trusted title
conflict still waits for review (`waits_for_review == true`, 08A §7B.4). Fold-back for the orchestrator: amend the row
(listed for review), or decide that title conflicts hold the item (a WC4.8 change).

### 2026-12-16 · review r1 (opus) — APPROVED_WITH_NOTES
**Perimeter.** `git diff --stat 643118eb^ 5b95e1f8`: the declared files of U1, U2 and the closing commit (incl. the
disclosed `api.rs`/`api_impl.rs`, `integrations/src/trust.rs` in U1, `infra/sqlite/ensure.rs` index, 26 UI fixtures);
nothing undeclared (`STATUS_uc_review.md` and the prompt are runner commits).
**Checks (Review mode, once, sequential).** `psm-core mechanisms::` 319/0 · engine `uci_` 10/0 · suite `research::`
161/0 · `psm-desktop --lib uci_tests` 4/0. Implementer's closing stamp stands (clippy, fmt, typecheck, UI 2358, full
workspace with the `cr32_query_plans` re-run after the index).
**Verified correct.** WR in `mechanisms::review` is the contract verbatim (writer trust off at `low`; conflict needs the
definition). By reading: no second waits-for-review rule in Rust — the remaining `Suggested` checks are action
preconditions (accept/keep previous/title clear), the writer's never-re-raise predicate, HA1's write table and property
rules, none a count or list. `derived_counts` filters the layout's definitions through WR with live trust (C3 a–c
discriminating: 1/0/3). `partition` withholds only when WR says the low row waits; trusted conflicts fall in the
earlier prior branch and stay pending (C6 a–d). Trust is read once in `confirm` and shared by its preview and the
in-transaction recheck (C7(b) refuses with `SuggestionsChanged`, no run, no shop mutation). `accept_trusted_title`
runs inside the confirming transaction after the recheck and before `PublishItem.title` is frozen; it writes the
accepted row, one `trusted` feedback row and `items.title`, and no history step (C9(a) asserts undo depth unchanged and
the shop title). `accept_all` = `accept_all_with(default)`; existing callers unchanged (suite green). TR query counts
only the four check actions over the latest 100 by `at, id` (C4 a–c). DTO `of` uses the definition + live trust,
`From<Value>` the untrusted rule (C5). Research Settings UI saves by spreading the read block, so `trusted_keys`
survives a save from the current screen. H1 (the publish confirmation is the recorded confirmation), H4 (one
transaction), H7 (core carries generic keys only), H8 (commands only read settings and call services) hold.
**Assumptions** 1–8: none contradicts 08A §7B / 08C §7A.5; 7 (Reset empties trust) and 6 are reported to the owner.
**C9(d).** The clause "listed in the popover's conflicts" contradicts WC4.8 and two must-stay-green rows (partition
skips every title); the test asserts the rest of the row plus WR = true. Plan lesson, not a finding: amend the row to
"listed for review".
**Notes** N1–N5 → `backlog_uc_review/UCi_trusted_fields.md`.
