---
plan: VA4a_setup_agent
role: implement
round: 1
state: DONE
date: 2026-12-10
actor: codex
---

# VA4a setup agent — implement r1

The backend can ask about a drawn measurement line, check the answer, snap its ends, and keep it as a draft until the photographer accepts it. Later answers, adding an offered field, setting the line by hand, and reporting a wrong landing are wired through the app commands. The phase cannot be marked implemented because one availability row conflicts with the command contract, and the full Rust closing suite stopped at an existing macOS Vision model failure.

## ⚠ OWNER DECISIONS REQUIRED (0)

None. The availability contradiction is a plan-authority issue for the orchestrator to resolve from the book and command contract.

## What was built

- One paid setup turn per drawn line, with a default medium-effort points model, a strict answer schema, checks before applying any field or end, and snapping against the shared outline cases.
- Draft state and history for a proposal, a question, an answer, an offered shop field, by-hand setup, and a correction after a line landed wrong. The confirmed guide line remains unchanged until Accept.
- App commands and generated bindings for availability, ask, answer, by hand and fix. Ask answers with `thinking` before its model call finishes. Confirmation logs whether the owner changed the last proposal.
- Guide docs for the call, the checked answer, snapping and the log lines.

## Tests → criterion rows

| Rows | Boundary test |
|---|---|
| C1(a) | `va4a_c1a_model_setting_merges` |
| C2(a) | `va4a_c2a_availability_order` covers key, cap, offline, available, and key before offline; **no-engine `no_research` is unresolved** (see Deviations) |
| C3(a), C3(b), C3(c) | `va4a_c3a_one_call_and_request`, `va4a_c3b_input_content`, `va4a_c3c_thinking_refuses_second_begin` |
| C4(a), C4(b), C4(c), C4(d) | `va4a_c4a_proposal_writes_draft`, `va4a_c4b_question`, `va4a_c4c_cannot_tell`, `va4a_c4d_add_field_offer` |
| C5(a), C5(b), C5(c) | `va4a_c5a_invalid_answers_unplaced`, `va4a_c5b_failed_call_keeps_reason_and_record`, `va4a_c5c_no_key_no_call` |
| C6(a), C6(b) | `va4a_c6a_snap_table`, `va4a_c6b_answer_ends_snap` |
| C7(a), C7(b) | `va4a_c7a_choice_makes_second_turn_with_history`, `va4a_c7b_free_answer_in_history` |
| C8(a), C8(b), C8(c) | `va4a_c8a_add_field_to_original_then_call`, `va4a_c8b_add_field_to_set_only`, `va4a_c8c_pick_another_adds_nothing` |
| C9(a), C10(a) | `va4a_c9a_by_hand_stops_calls`, `va4a_c10a_landed_wrong_revises_draft_only` |
| C11(a), C11(b), C11(c), C11(d) | `va4a_c11a_confirmation_log_distinguishes_proposal_edit_and_by_hand`, `va4a_c11b_setup_commands_refuse_without_illustrator`, `va4a_c11c_ask_returns_thinking_before_finish_and_emits_after`, existing `cr30_read_guard.test.ts` (green) |

## Assumptions

- The backend uses a 9-outline-pixel snap radius because no canvas display scale reaches the model turn. The two implementations still use the same candidate and tie rules.
- When the photographer accepts an add-field offer, the new field is added before the second call. The second checked answer can then choose a field.
- The status command follows §4.6's explicit `research_unavailable` error when the illustrator handle is absent. This leaves C2(a)(i)'s `no_research` status unfulfilled.

## Deviations

- U1 additionally changed `crates/research/src/config.rs` and `adapters/openai/schema.rs`; without these, `Stage::Setup` would use the general stage model and an empty response schema. The test module's `main.rs` gained its required `mod` line.
- U2 additionally changed `crates/research/src/api_impl.rs` for the trait implementation, `crates/infra/src/sqlite/{ensure.rs,guide.rs}` and the core draft type to persist `last_proposal`, `apps/desktop/src/lib/query/bridge.ts` to refresh availability, and desktop `Cargo.toml`/`Cargo.lock` for the log test. No migration was rewritten; the ensure step adds the nullable column for existing databases.
- Plan conflict: C2(a)(i) says availability with no research engine is `no_research`; C11(b) and §4.6 say every VA4a command returns `research_unavailable` when `illustrator` is absent. `AppHandles::illustrator` is absent whenever the research engine is absent. Both outcomes cannot hold at `view_assistant_status`. Tracker left NOT_STARTED for correction.
- Closing Rust suite environmental failure: three untouched `psm-illustrate` Vision tests could not load `/System/Library/Frameworks/Vision.framework/Resources/subject_lifting_gen1_rev5_gv8dsz6vxu_multihead_int8.espresso.net` (`ANECF ... failed to load ANE model`). No Vision code or test was changed in this phase. The suite stopped at this test program, so it is not a green full-suite stamp.

## Files changed

- U1: `crates/research/src/{config.rs,adapters/openai/schema.rs,illustrator/config.rs,illustrator/setup.rs}`; `crates/research/tests/engine/{main.rs,va4a_setup_call.rs}`.
- U2: `Cargo.lock`; `apps/desktop/src-tauri/{Cargo.toml,src/commands/view_setup.rs,src/lib.rs}`; `apps/desktop/src/{lib/query/bridge.ts,lib/query/keys.ts,lib/query/readGuard.ts,lib/query/reads.ts,services/bindings.ts,services/viewSetup.ts}`; `crates/core/src/{domain/dimension_guide.rs,services/dimension_guide.rs}`; `crates/infra/src/sqlite/{ensure.rs,guide.rs}`; `crates/research/src/{api_impl.rs,illustrator/api.rs,illustrator/setup.rs}`; `crates/research/tests/engine/va4a_setup_call.rs`; `docs/guide/{02_architecture.md,03_rules_and_principles.md,04_change_impact.md,05_working.md}`.
- Closing docs: `docs/implementation/plans/VA4a_setup_agent.md` and this handoff. No mutation probes were run; the project flow turns that regime off.

## Checkpoint SHA

1. U1 `7cd785a4` — setup turn.
2. U2 `4f14c93c` — later turns, commands and logs.

## Stamp

| Command | Result |
|---|---|
| U1 `cargo test -p psm-research --test engine -- va4a_ va3a_` | 49 passed at checkpoint; later VA4a-only run: 21 passed |
| U1 `cargo test -p psm-research --lib illustrator` | 9 passed |
| U2 `cargo test -p psm-research --test engine -- va4a_` | 21 passed |
| U2 `cargo test -p psm-desktop --lib` | 146 passed |
| U2 desktop build, `cargo test -p psm-desktop export_bindings`, `npx vitest run src/lib/query`, desktop typecheck | passed; query 25 tests |
| Closing desktop build | passed |
| Closing `cargo test --workspace` | **failed**: three `psm-illustrate --test engine` Vision ANE model-load errors; 110 other tests in that program passed; subsequent workspace programs did not run |
| Closing `cargo clippy --workspace --all-targets -- -D warnings` | passed |
| Closing `cargo fmt --all -- --check` | passed |
| Closing desktop typecheck | passed |
| Closing desktop `npm test` | 285 files, 2,048 tests passed |

The first U2 `npm run typecheck` at repository root returned ENOENT because the root has no `package.json`; running it from `apps/desktop` passed. No command was refused by the sandbox.

## Manual try-out

1. Open Settings → Dimensions → Views and continue drawing, placing and accepting lines by hand as after VA3b. VA4b has not yet exposed the setup-agent controls.
2. Open Settings → AI spending; the new backend should add no cost until a setup turn is triggered by the forthcoming VA4b screen.
3. For developer verification, run `cargo test -p psm-research --test engine -- va4a_` and `cd apps/desktop && npx vitest run src/lib/query` on this Mac. Neither needs OpenAI or a camera.

## Orchestrator resolution (2026-12-10)
The C2(a)(i) / C11(b) conflict was resolved in master plan v6 (f58d07d6): `view_assistant_status` answers
`{available: false, reason: 'no_research'}` without an illustrator; the other VA4a commands answer
`research_unavailable`. The orchestrator made that change in `commands/view_setup.rs` and moved the status out of the
refusing lists in `lib.rs` (`id2_c29c_…`, `va4a_c11b_…`, which now asserts the `no_research` answer); both tests green.
The three Vision tests (ANE model load) are environmental: the reviewer re-runs them once (v6).
