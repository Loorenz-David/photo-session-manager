---
plan: VA5a_drawing_by_example
role: implement
round: 1
state: DONE
date: 2026-12-10
actor: codex
---

# VA5a implement r1

## What was built
New piece drawings can place a view's example lines from its annotated example drawing. Accepted ends must land on the piece outline; a line the model cannot place still asks for points. Try on's backend lists 12 recent drawings and produces previews without changing those pieces. Its paid calls appear in today's spending. The desktop commands, generated bindings, query read, logs and guide are wired. The VA4b carried failure reason and thinking-state fixes are included.

## Tests → criterion rows
- C1(a)–C6(a): 13 `va5a_c*` tests in `va5a_example_call.rs`; the recorded request and answer tests use the captured pairs. U1 research command: 138 passed.
- C7(a)–C9(a): six `va5a_c*` tests in `va5a_try_on.rs`; C9(b): `va5a_c9b_try_commands_refuse_without_illustrator` in desktop `lib.rs` and `cr30_read_guard.test.ts`. U2 research command: 20 passed (includes the carried failure test); desktop library: 146 passed, with one binding assertion fixed by export and its test rerun green. Query and carried UI test files: 36 passed.
- Carried VA4b: `va5a_carried_finish_error_frees_thinking_with_reason` and `va5a_carried_failed_turn_shows_its_reason` passed. The existing example-render tests cover the shared published-line builder.

## Assumptions
- Multiple ready view examples for one drawing are annotated in guide order into one reference image.
- Try on accepts IDs from its latest 12 view candidates; previews use content-addressed render-cache files.
- Assistant availability is checked before rule-only previews, following TO.2's AV-first order.
- A failed example answer leaves that line unplaced while the other lines compose.

## Deviations
- U1 also needed `config.rs`, OpenAI adapter/schema, and fakes for stage configuration and recorded request testing. U2 also needed `api_impl.rs` for trait wiring and `LineCard.tsx`, its test, and `va4a_setup_call.rs` for carried review items.
- The `result` transaction has a local Clippy argument-count allowance to retain its distinct placement inputs.
- The U1 illustration-engine run and full workspace suite each failed the same three previously documented macOS Vision tests: `ic4_c4c_vision_scaled_mask`, `ic4_c4d_vision_empty_corner`, `id1_c2b_vision_cutout`. Apple Vision reports `failed to load ANE model` from its system `subject_lifting_gen1...espresso.net` file. No changed VA5a test failed.

## Files changed
- U1: `crates/research/src/adapters/openai/{adapter.rs,schema.rs}`, `crates/research/src/{config.rs,fakes.rs}`, `crates/research/src/illustrator/{actions.rs,config.rs,example.rs,mod.rs,run.rs}`, `crates/research/tests/engine/{id2_calls.rs,main.rs,va5a_example_call.rs}`.
- U2: `crates/research/src/{api_impl.rs,illustrator/api.rs,illustrator/setup.rs}`, `crates/research/tests/engine/{main.rs,va4a_setup_call.rs,va5a_example_call.rs,va5a_try_on.rs}`, `apps/desktop/src-tauri/src/{commands/view_setup.rs,lib.rs}`, `apps/desktop/src/services/{bindings.ts,viewSetup.ts}`, `apps/desktop/src/lib/query/{keys.ts,readGuard.ts,reads.ts}`, `apps/desktop/src/features/settings/{dimensions/LineCard.tsx,__tests__/va4b_proposals.test.tsx}`, `docs/guide/{02_architecture.md,03_rules_and_principles.md,04_change_impact.md,05_working.md}`.
- Closing: `crates/research/src/illustrator/{run.rs,setup.rs}`, `crates/research/tests/engine/va5a_try_on.rs`, this handoff and the plan's Tracker and Review log.

## Checkpoint SHA
1. U1: `b6608131` — `CHECKPOINT (not approved): VA5a U1 example placement`.
2. U2: `dc1162e9` — `CHECKPOINT (not approved): VA5a U2 try on and commands`.
3. Closing fixes, tracker and handoff: the commit containing this handoff.

## Stamp
- U1: `cargo test -p psm-research --test engine -- va5a_ va3a_ id2_ cr36_` — 138 passed; `cargo test -p psm-illustrate --test engine` — 110 passed, three Vision/ANE failures named above.
- U2: `cargo test -p psm-research --test engine -- va5a_` — 20 passed; `cargo test -p psm-desktop --lib` — 146 passed, one generated-binding assertion failed, then `cargo test -p psm-desktop export_bindings` and the one failing `id2_c29c` test passed; `npm run build`, `npx vitest run src/lib/query src/features/settings/__tests__/va4b_proposals.test.tsx` (36 passed), and `npm run typecheck` passed.
- Closing, run once in plan order: `npm run build` passed; `cargo test --workspace` stopped at the three Vision/ANE tests (110 illustration-engine tests passed); `cargo clippy --workspace --all-targets -- -D warnings` passed after fixing its new warnings; `cargo fmt --all -- --check` passed; `npm run typecheck` passed; `npm test` passed (287 files, 2068 tests).

## Manual try-out
On the work Mac with an AI key and a ready view example, draw and confirm a line between two inner features in Settings. Open or capture a new piece of that type and let its illustration finish: the line should appear without Place points; if the model cannot locate it, the card should still offer Place points. Check Settings → AI spending and the `illustrator.example` log line. The Try on screen that calls this backend belongs to VA5b.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
