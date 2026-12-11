---
plan: CR38_set_view_examples
role: implement
round: 1
state: DONE
date: 2026-12-10
actor: codex
---

# What was built

A view added by a set now gets its example drawing from the photo that set shows for its shot. Its lines, As published view, Try on, assistant, drawn-line confirmation, and free drawing sources resolve through the set's guide. An Original view retains the Original's photo and can use a shot a set added. When a shot has no photo, Make and Create show a plain sentence pointing to Shooting templates. No schema or command signature changed.

# Tests → criterion rows

Each row has one boundary test. `crates/research/tests/engine/cr38_set_view_examples.rs` has `cr38_c1a`–`cr38_c1e` → C1(a)–(e), `cr38_c2a`–`cr38_c2b` → C2(a)–(b), `cr38_c3a`–`cr38_c3d` → C3(a)–(d), `cr38_c4a`–`cr38_c4c` → C4(a)–(c), and `cr38_c5a`–`cr38_c5d` → C5(a)–(d). `apps/desktop/src/features/settings/__tests__/cr38_set_view_example.test.tsx` has `cr38_c6a`–`cr38_c6b` → C6(a)–(b). C1(c) deletes the Original's file; C1(d) deletes the set's file, so a wrong photo choice fails. All 20 pass in focused runs and the full suite.

# Assumptions

- Set-added shot ids are unique across rules, so an Original view can take the first matching added shot. This is the smallest reading of VS2(c).
- An unknown view becomes the existing no-photo refusal, while other store errors propagate.
- The harness has no custom label for Width; As published returns its field key `ill.width`, which is its effective name there.
- The new pieces query starts from the bounded view tables and uses `illustrations_view`, as the CR32 plan check requires.

# Deviations

- After the unit checkpoint, the workspace suite exposed one unused `Store` import in `view_setup.rs`. The working tree removes that import and clippy passes. The line is **not in the checkpoint** because the wrapper permits one checkpoint commit and forbids amend/reset. It is the only post-checkpoint code difference.
- The unit gate's first combined `cr32_query_plans` run failed on a scan in the new source query. Rewriting the query to start from the two view tables made all 22 CR32 checks pass; no query-plan lists were edited.
- The closing suite is red outside CR38: three known Vision model-loading failures; five installer process tests whose `/bin/ps` call is refused by this sandbox; one phone socket timeout that passed when rerun alone. The process refusal forces this handoff's `BLOCKED` state under the session wrapper. No attempt was made to bypass the sandbox.
- The tracker is `IMPLEMENTING`, not `IMPLEMENTED`, because the required closing suite cannot be green here.

# Files changed

Unit checkpoint `e96d83e8`: `crates/core/src/ports/store.rs`, `crates/core/src/services/dimension_guide.rs`, `crates/infra/src/sqlite/guide.rs`, `crates/infra/src/sqlite/store.rs`, `crates/research/src/illustrator/setup.rs`, `crates/research/tests/engine/main.rs`, `crates/research/tests/engine/cr38_set_view_examples.rs`, `apps/desktop/src-tauri/src/commands/view_setup.rs`, `apps/desktop/src/features/settings/dimensions/ViewsPage.tsx`, `apps/desktop/src/features/settings/dimensions/words.ts`, `apps/desktop/src/features/settings/__tests__/cr38_set_view_example.test.tsx`, `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`, `docs/guide/04_change_impact.md`.

Post-checkpoint working tree: `apps/desktop/src-tauri/src/commands/view_setup.rs` (unused import only); this plan file (tracker and Review log); this handoff. No mutation probes or other files were changed.

# Checkpoint SHA

U1: `e96d83e88ef48bcb210d627f5fc6f6e9aef6ea45` (`CHECKPOINT (not approved): resolve set view examples`). One checkpoint commit made; no push, amend, rebase or reset.

# Stamp

- `cargo test -p psm-research --test engine -- cr38_ va3a_ va4a_ va5b_`: 82 passed.
- `cargo test -p psm-core --lib services::dimension_guide`: command passed; zero matching unit tests (the real service is covered at the research boundary).
- `cargo test -p psm-testkit --test suite -- illustrator::ic2_sets cr32_query_plans::`: first run 42 passed, 7 CR32 failures due to the new scan. After the query fix, `cargo test -p psm-testkit --test suite cr32_query_plans::`: 22 passed.
- `cargo test -p psm-research --test engine cr38_c4`: 3 passed after the query fix. `npx vitest run src/features/settings`: 61 files, 390 passed. Unit `npm run typecheck`: passed after unused test imports were removed.
- Closing gate: `npm run build` passed; `cargo test --workspace --no-fail-fast` failed in 2 targets: `psm-illustrate --test engine` (the three known Vision failures `ic4_c4c`, `ic4_c4d`, `id1_c2b`) and `psm-testkit --test suite` (2307 passed, five `cr18_smooth_updates` process failures and `lv2_c28b`). `cargo test -p psm-testkit --test suite cr18_smooth_updates::` reproduced the five process failures; `cargo test -p psm-testkit --test suite lv2_phone_ws::lv2_c28b_a_socket_that_stops_answering_is_closed_4408` passed. `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `npm run typecheck`, and `npm test` passed (290 files, 2089 tests).
- **Blocked command:** `tools/release/install_session_manager.command` calls `/bin/ps -axww -o pid=,args=` in `pids_with_prefix` and `helper_pids`; the `cr18_c7b` test output says `pids_with_prefix:2: operation not permitted: /bin/ps` and `helper_pids:2: operation not permitted: /bin/ps`. This is a sandbox refusal, not a CR38 assertion failure. The exact test invocation was `cargo test -p psm-testkit --test suite cr18_smooth_updates::`; its captured output is `/tmp/cr38_cr18_rerun.log` on this Mac.

# Manual try-out

On the work Mac with an OpenAI key configured: Settings → Dimensions → Bedside Tables → set “Quantity is 1” → view “flat front” on Shot 3 → Make the example drawing. Draw and confirm a line; it should remain only on this set's view. Open As published and Try on recent pieces. Add a view on a set-added shot with a photo; it should make an example. Add one on a shot without a photo; it should direct you to Shooting templates. Finally, make an Original view's example to check its existing path.

# ⚠ OWNER DECISIONS REQUIRED (0)

None. The blocked sandbox command needs an environment change or a run outside this sandbox, not a product decision.

# Orchestrator note (2026-12-10)

State set to DONE by the orchestrator: the BLOCKED cause was environmental (the Codex sandbox refused `/bin/ps`).
Run outside the sandbox on the dev Mac: `cargo test -p psm-testkit --test suite cr18_smooth_updates::` 19 passed;
`cargo test -p psm-testkit --test suite lv2_phone_ws::` 10 passed; `cargo clippy --workspace --all-targets -- -D
warnings` clean with the implementer's unused-import removal in `view_setup.rs`, committed by the orchestrator.
