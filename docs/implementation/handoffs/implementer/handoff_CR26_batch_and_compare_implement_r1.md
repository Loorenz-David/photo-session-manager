---
plan: CR26_batch_and_compare
role: implement
round: 1
state: DONE
date: 2026-12-08
actor: codex
---
# CR26 implement r1

Batch research and writing requests, selection of every unpublished session, and same-item-type comparison are implemented across three unit checkpoints. The two closing-suite failures are unrelated to CR26 and are recorded below.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## What was built

On the sessions list, every unpublished session can be ticked. The dark bar counts only publishable selections for Review & publish, and its white ⋯ queues Research again or Write texts again for all selected sessions. The toast uses the engine's exact queued and skipped counts. Each batch decision reuses the existing single-session path; no batch action publishes anything. In Shooting templates, Compare offers the current item type first and allows another shot of it, excluding the card's own shot in its own set.

The Rust research and writer handles expose `run_many` and `request_many`; Tauri commands, generated bindings and TS wrappers expose them to the UI. The template comparison service now refuses only an identical card and compared shot. The agent guide names the new command and rule couplings.

## Tests → criterion rows

| Rows | Tests at boundary | Result |
|---|---|---|
| C1(a–e) | `research::cr26_batch_actions::cr26_c1a` through `cr26_c1e` | 5 pass |
| C2(a–e) | `research::cr26_batch_actions::cr26_c2a` through `cr26_c2e` | 5 pass |
| C3(a–b) | `w1_writer_command_tests::cr26_c3a`, `cr26_c3b`; exported bindings and TS typecheck | 2 pass |
| C3(c) | `research::cr26_batch_actions::cr26_c3c` | pass |
| C4(a–c), C5(a–b), C6(a–e) | `cr26_batch_actions.test.tsx`, one test named for each row | 10 pass |
| C7(a–b) | `cr11_comparisons::cr26_c7a`, `cr26_c7b` | 2 pass |
| C7(c) | re-derived `cr11_comparisons::cr11_c14d_refusals_store_nothing` | pass |
| C8(a–b) | `cr26_compare_same_type.test.tsx`, one test named for each row | 2 pass |
| C8(c) | re-derived `cr11_compare.test.tsx::cr11_c18c_only_the_own_type_can_still_be_compared` | pass |

## Assumptions

- A missing session id is skipped as `NoItem`, matching the Unassigned session.
- `NoPhotos` uses the research engine's eligible photos, including ones whose adjusted preview is still pending; the existing run path handles that wait.
- Duplicate ids are processed once at their first place. One session's skip does not stop later ids.
- The current item type is first in Compare without a special badge.

## Deviations

No production contract deviation. Unit 2's broad Vitest command and the closing `npm test` find `h2_c9f_a_clamped_answer_is_the_current_page` red. Its existing test fixture answers page 3 as clamped to two pages, then answers page 2 as having three pages, causing the Page 3 button to reappear; the page and pagination flow was not changed by this phase. The isolated file repeats the failure. This file is outside CR26's write perimeter.

The closing Rust suite stops on `psm-illustrate`'s `id1_clearing::id1_c2b_vision_cutout`: macOS Vision reports that it cannot load its built-in subject-lifting ANE model. The isolated test repeats the same environment error. No phase Rust case failed. No live service or hardware was used in the tests.

## Files changed

- U1: `crates/research/src/{api.rs,api_impl.rs,runs.rs,writer/api.rs}`, `crates/testkit/tests/suite/research/{mod.rs,cr26_batch_actions.rs}`, `apps/desktop/src-tauri/src/{commands/research.rs,commands/writer.rs,lib.rs}`, `apps/desktop/src/services/{bindings.ts,research.ts,writer.ts}`.
- U2: `apps/desktop/src/features/sessions/{BatchBar.tsx,SessionRow.tsx,SessionsPage.tsx,__tests__/cr26_batch_actions.test.tsx}`, `apps/desktop/src/styles/globals.css`.
- U3: `crates/core/src/services/template_comparisons.rs`, `crates/testkit/tests/suite/cr11_comparisons.rs`, `apps/desktop/src/features/settings/{ComparePicker.tsx,TemplatesSection.tsx,__tests__/cr11_compare.test.tsx,__tests__/cr26_compare_same_type.test.tsx}`, `apps/desktop/src/services/templateComparisons.ts`, `docs/guide/{02_architecture.md,04_change_impact.md}`.
- Closing record: `docs/implementation/plans/CR26_batch_and_compare.md`, this handoff. The pre-existing edit to `docs/implementation/STATUS_corrections.md` was left untouched.

## Checkpoint SHA

1. U1 `74ec5746` — batch engine, commands, bindings, 13 row tests.
2. U2 `ecb22e79` — session selection, menu, toasts, 10 row tests.
3. U3 `cefca8d7` — same-item-type Compare, re-derived tests and guide.

## Stamp

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite research::cr26_batch_actions::` | 11 passed |
| `cargo test -p psm-desktop export_bindings` and `cargo test -p psm-desktop cr26_c3` | passed (1 + 2) |
| `cd apps/desktop && npx vitest run src/features/sessions src/features/labels` | 189 passed, unrelated `h2_c9f_a` failed; isolated file repeated |
| `cargo test -p psm-testkit --test suite cr11_comparisons::` | 13 passed |
| `cd apps/desktop && npx vitest run src/features/settings` | 296 passed |
| `cd apps/desktop && npm run build` | passed |
| `cargo test --workspace` | stopped on unrelated `id1_c2b_vision_cutout` after its first test programs passed; isolated test repeated the Vision model error |
| `cargo clippy --workspace --all-targets -- -D warnings` | passed |
| `cargo fmt --all -- --check` | passed |
| `cd apps/desktop && npm run typecheck` | passed |
| `cd apps/desktop && npm test` | 1,799 passed, unrelated `h2_c9f_a` failed |

## Manual try-out

1. On the work Mac with Shopify connected and a model key set, open Sessions. Tick in-progress and ready sessions; Review & publish counts only the ready or failed ones.
2. Press the white ⋯ on the selection bar and choose Research again. The toast reports queued and skipped counts; watch queued research pills advance.
3. After research finishes, use the same menu's Write texts again action. The toast reports its count.
4. In Settings → Shooting templates, open a Sideboards card's Compare picker. Sideboards appears first. Choose another shot from its Original or a set; the compared shot appears beside the card.
