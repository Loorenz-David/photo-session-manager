---
plan: DS12_session_sequence
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: opus
---

# DS12_session_sequence review r1

**Gate.** Tracker read `IMPLEMENTED`; checkpoint `f09f0ce9` ("CHECKPOINT (not approved): DS12 …") is in `git log`. Passed.

**Perimeter.** `git show --stat f09f0ce9` = 38 paths = the handoff's Files changed list: the plan's expected files, plus four
disclosed extras (`crates/integrations/src/instant.rs`, `apps/desktop/src-tauri/src/mt_tests.rs`, `crates/testkit/src/fake_commerce.rs`,
`apps/desktop/src/features/measuring/__tests__/fixtures.ts`) and the re-derived test files. `crates/integrations/src/phone/measuring.rs`
(listed by the plan) was not changed, and nothing needed it: the `done` route already maps errors through `wire::error_code`. No
undeclared path.

## Verified correct

**Checks (reviewer run, tree `f09f0ce9`, one cargo command at a time):**
- `cargo test -p psm-testkit --test suite -- tape:: cr23_ cr24_ cr25_ cr28_ cr32_ lv2_phone_http sc1_plates cr13_prediction cr21_mac_prediction`: 422 passed, 0 failed.
- `cargo test -p psm-core --lib -- mechanisms::measuring`: 15/0. `cargo test -p psm-desktop --lib -- mt_tests`: 7/0.
  `cargo test -p psm-integrations --lib`: 202/0.
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `npm run typecheck`: green.
- `vitest run` on `src/lib/measuring`, `src/features/measuring`, `src/phone/__tests__`, `src/lib/query`, `src/lib/instant`: 85 files,
  667/667.
- The implementer's full-suite stamp stands (102 failures, all in the known camera/log modules plus `p42`'s settle flake, each module
  passing alone); nothing contradicts it.

**Rows (production read, then test):**
| Row | Production | Test observes / would fail on |
|---|---|---|
| C1 | `session_actions::property_fields` is the one list; `fields`, `set_field`, `measuring::properties::{fields, needs_properties}` and the phone route all go through it; measuring keys come from the run's own `build` (`MeasureRead::measuring_keys`), so a text dimension has no step and stays | `ds12_c1a/b`: exact keys `[material, height, extensions]`, width refused `invalid_value` on the Mac and 400 on the phone with nothing stored; phone list equals Mac list |
| C2 | `mechanisms::measuring::sequence_page` first match; `needs_properties` = no type or an empty non-measuring condition key (counts excluded) | `ds12_c2a–d`: each of the six inputs asserts page and run page (no run for `session`), active session asserted |
| C3 | `blocking` only uses MC-MT19's required keys, never the guide's own mark | `ds12_c3`: Dimensions on depth, `required` false, `blocking` empty, `done` closes |
| C4 | `sequence`: `switch_to` → `read_shop_first` → `begin`; `item_pick::read_values` is best effort and never returns an error | `ds12_c4a/b`: shop width filled and not the position; on failure and timeout the stored value (or none) decides, session active, and the fake's one-shot failure was consumed (the read happened) |
| C5 | `MeasuringService::join` raises origin to `new_session` only; `begin` runs after the session switch | `ds12_c5a–c`: same `run_id`, origin raised and kept; phone joins Mac run; `ActiveSessionChanged` precedes the arming `MeasuringChanged` |
| C6 | `MeasuringService::done` refuses `ValuesMissing{labels}` on a `new_session` run before `close` (H8: the gate is in the service); `wire::error_code` → 409 `values_missing`; `Error::code` data `labels` | `ds12_c6a–c` + `mt_tests::ds12_c6d`: refusal with "Still needed: Depth", snapshot unchanged, done after depth 45; tool run and `leave` never refused; the command answers `code`/`data.labels` |
| C7 | `blocking` = available ∧ required ∧ not filled; sizes through `drawing_size::size_filled` (PC-1), conditions any valid value; `required_keys` drops views whose size is `NotSet` (PC-3); `return_target` returns to a blocking step on `new_session` runs | `ds12_c7a–d`: exact `blocking == ["Depth"]` (0 condition and count-0 list filled, 0 size blocks); unavailable height required, named with its reason, not blocking; unconfirmed Side gives no `depth`; a skipped depth is visited before Done, a tool run ends at Done |
| C8 | `kept::build_session`/`phone_view` derive `dimensions_to_take` at each build; `offer_session` emits `SessionChanged` when the list differs; published and clean → empty | `ds12_c8a–c`, `ds12_c6d`: `["Depth"]` on both screens, empty after a product-form write with `SessionChanged` told, back after clear, gone after the Drawn at is removed; published and guideless empty; "Dimensions to take" opens Dimensions with origin `new_session` |

**Hard constraints.** H1: the sequence only reads the shop. H2, H3, H5: untouched. H4: `sequence_begin` repeated joins the same run.
H6: without a shop link `read_shop_first` returns at once. H7: `"shopify"` appears only in integrations; core adds generic fields.
H8: the `done` gate and the page decision live in `psm-core`; the command and the routes only call `session_actions::sequence_begin`.
No secret, no live service in the tests (fake shop, fake tape).

**Assumptions.** None contradicts 10I. Assumption 1 is the plan's delegated choice. Assumption 2 (a 0 size opens Dimensions) follows
MC-MT19's "the gate never opens onto a drawing that then waits". Assumption 6 (untyped shop item read first) widens MC-MT15 (2) in the
safe direction. All twelve are in the owner narrative in plain words.

**Re-derivations.** Declared in the plan's Review log with old → new and the book sentence (`ds11_c5b`, `ds11` `form()`, the feature
lists, `cr24_c2a`'s added `page`/`measuring`). Each matches MC-MT16 / the §4.5 registry. No older test loosened.

**Guide.** `02_architecture.md` and `04_change_impact.md` updated in the same change.

## Findings

None blocking (no B1–B4).

## Notes written to backlog

Under "DS12_session_sequence reviewer r1" in `docs/implementation/backlog.md`:
1. `run.ts` predicts `blocks` in TypeScript (a small reading of "is it filled" that PC-1 reserves to `drawing_size.rs`): harmless now
   because it only clears the mark and the Mac's snapshot replaces it; DS13 should not decide anything from it.
2. The `run.ts` return-to-blocking prediction has no UI test (disclosed).
3. `SessionViewResponse.dimensions_to_take` is optional in the TS type though always sent; make it required when DS13 reads it.
4. `dimensions_to_take` is derived on each kept-view rebuild; watch timing on the work Mac.
5. `p42_camera_runtime` flake again; add it to the known-module list.

**Carry-forward:** (1), (3) → DS13_sequence_on_mac; (2) → DS13 or DS14 (whichever touches `run.ts` next); (4) → owner try-out after
DS13; (5) → orchestrator (master plan sheet §7 known list).

**Lessons for the plans.** The plan has no Review mode / Closing gate section, so the reviewer used the prompt's default. PC-1's "no
second implementation in TypeScript" and the lane predictions of `run.ts` pull in opposite directions; DS13's plan should say whether
the screens may predict `blocks` at all.

**Write perimeter.** `docs/implementation/backlog.md` (append), `docs/implementation/plans/DS12_session_sequence.md` (Tracker line and
Review log entry), `docs/implementation/narratives/DS12_session_sequence.md` (new), this handoff. No production or test file touched; no
probe edits; no database or tool state changed (tests ran in their own temporary apps). Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
