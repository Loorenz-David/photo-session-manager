---
plan: MGCc_house_sku
role: implement
round: 1
state: DONE
date: 2026-12-14
actor: codex
---

# What was built

New items can be offered a house SKU based on their type and the Mac's local day. The proposal counts matching items on this Mac, then skips candidates held by the shop or Manager. Manager's `sku=` lookup is exact ignoring case and never joins a wake or changes the New session search's kept result. The Mac command and a paired phone's new `GET /items/sku?item_type=` route use one shared action. The no-type proposal and both screens remain as before until MGCd. A live scenario was added but could not be run in this sandbox.

# Tests → criterion rows

| Rows | Boundary test |
|---|---|
| C1(a–c) | `house_sku::tests::c1_prefixes` (all 27 literal pairs, case/trim, absent types) |
| C2(a–b) | `house_sku::tests::c2_day_and_format` |
| C3(a–c) | `house_sku::tests::c3_number` |
| C4(a–d) | `manager::mgcc_house_sku::mgcc_c4a_first_house_sku`, `mgcc_c4b_local_max_and_prefix_boundary`, `mgcc_c4c_next_day`, `mgcc_c4d_type_case_and_space` |
| C5(a–d) | `manager::mgcc_house_sku::mgcc_c5a_legacy_for_unknown_type`, `mgcc_c5b_legacy_for_no_type`, `mgcc_c5c_no_prefix_gives_none`, `mgcc_c5d_house_wins` |
| C6(a–h) | `manager::mgcc_house_sku::mgcc_c6a_shop_skips_held` through `mgcc_c6h_proposal_does_not_reserve` |
| C7(a–d) | `manager::mgcc_probe::mgcc_c7a_exact_case_insensitive_sku` through `mgcc_c7d_dialog_keeps_its_answer` |
| C8(a–c) | `manager::mgcc_probe::mgcc_c8a_manager_skips_first`, `mgcc_c8b_shop_then_manager_then_free`, `mgcc_c8c_local_then_manager` |
| C9(a–g) | `manager::mgcc_probe::mgcc_c9a_no_key_no_probe` through `mgcc_c9g_server_error_is_skipped` |
| C10(a–c) | `manager::mgcc_probe::mgcc_c10a_shared_action_house_and_fallback`, `mgcc_c10b_phone_matches_shared_action`, `mgcc_c10c_phone_without_type_or_house_prefix` |
| C11(a) | `manager_live.rs` scenario added; **not run** because the local Manager launcher was blocked |

All 41 automated rows have passing boundary assertions. `mg6_c9c_no_sku_in_manager` changed its call from `next_sku(&h)` to `next_sku(&h, "")`; its no-type outcome stayed the same.

# Assumptions

- The plan's fixed noon UTC instants are the service fixtures for the Mac's local day.
- A missing key, a running wake, or an unreachable Manager skips its probe for that proposal; no state is reserved.
- Shop lookup stays first and exact, so a later held number does not raise the Mac's local maximum.

# Deviations

- The local Manager check did not run. Exact command: `tools/manager_local/run.sh live`. Exact failure: `PermissionError: [Errno 1] Operation not permitted: '/Users/davidloorenz/.psm-local-manager/key'` at `os.chmod(KEY_FILE, 0o600)` in `tools/manager_local/manager_local.py`. No workaround was attempted. The runner must run C11 outside the sandbox before review. `docs/intention/evidence/manager_live_check.md` was therefore not regenerated.
- `npm run build` first failed because the prior generated binding had zero arguments; `cargo test -p psm-desktop export_bindings` first failed because `dist` did not exist. A temporary binding edit allowed the build, after which `export_bindings` succeeded and regenerated that same signature.
- The full suite stopped at the known sandbox-only Vision/ANE failures listed below. No full-suite retry was made.

# Files changed

Unit 1: `crates/core/src/mechanisms/{mod.rs,house_sku.rs}`, `crates/core/src/services/items.rs`, `crates/testkit/tests/suite/manager/{mod.rs,mgcc_house_sku.rs}`.

Unit 2: `crates/core/src/ports/work.rs`, `crates/core/src/services/work/{wake.rs,supplier.rs}`, `crates/integrations/src/work/manager/mod.rs`, `crates/integrations/src/session_actions.rs`, `crates/integrations/src/phone/routes.rs`, `apps/desktop/src-tauri/src/commands/items.rs`, `apps/desktop/src/services/{bindings.ts,items.ts}`, `crates/testkit/tests/suite/manager/{mod.rs,mg6_pick.rs,mgcc_probe.rs}`, `crates/testkit/examples/manager_live.rs`, `docs/guide/{01_product.md,02_architecture.md,03_rules_and_principles.md,04_change_impact.md}`.

Closing: `crates/core/src/services/items.rs` (Clippy style fix), `docs/implementation/plans/MGCc_house_sku.md` (tracker and Review log), this handoff. No mutation probes touched files.

# Checkpoint SHA

1. U1: `46aca8be`.
2. U2: `a1ad5214`.

# Stamp

| Command | Result |
|---|---|
| `cargo test -p psm-core house_sku` | 3 passed |
| `cargo test -p psm-testkit --test suite -- manager::mgcc_house_sku::` | 16 passed |
| `cargo test -p psm-testkit --test suite -- p07_shell_sessions_ui::c5e p13_publish_runs::c9g` | 2 passed |
| `cargo test -p psm-testkit --test suite -- manager::mgcc_probe::` | 16 passed, 1 test assertion corrected and that test reran green |
| `cargo test -p psm-testkit --test suite -- manager::mg6_` | 44 passed |
| `cargo test -p psm-testkit --test suite -- cr24_phone_start::` | 17 passed |
| `cargo test -p psm-desktop --lib` | 164 passed |
| `npm run build`; `cargo test -p psm-desktop export_bindings` | passed after the binding/dist bootstrap described above |
| `tools/manager_local/run.sh live` | **BLOCKED** by sandbox `chmod` error above; C11 unverified |
| Closing `npm run build` | passed |
| Closing `cargo test --workspace` | **SANDBOX-ONLY:** `ic4_piece::ic4_c4c_vision_scaled_mask`, `ic4_piece::ic4_c4d_vision_empty_corner`, `id1_clearing::id1_c2b_vision_cutout` failed loading the Vision ANE model; 133 other engine tests passed before Cargo stopped |
| Closing `cargo clippy --workspace --all-targets -- -D warnings` | `single_match` warning in new `items.rs`; fixed; scoped reruns on `psm-core`, `psm-integrations`, `psm-testkit`, `psm-desktop` passed |
| Closing `cargo fmt --all -- --check` | passed |
| Closing `npm run typecheck` | passed |
| Closing `npm test` | 328 files, 2324 tests passed |

# Manual try-out

1. In this worktree, start the dev app on scratch data: `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-manager-dev npm run tauri -- dev`. Open New session: the SKU box still shows the existing no-type proposal (or stays empty), until MGCd changes the screen.
2. Outside this sandbox, run `tools/manager_local/run.sh live`. It should finish with zero failures and pass `MGCc·C11(a)` for exact, case-insensitive SKU lookup and rejection of a shorter prefix.

# ⚠ OWNER DECISIONS REQUIRED (0)

None. The runner needs an outside-sandbox live check, not a product decision.

# Orchestrator note (2026-12-14)

The live row was run by the orchestrator outside the sandbox, as for MG9 and MGCb: `tools/manager_local/run.sh live`
→ **32 passed, 0 failed**, including `MGCc·C11(a) Manager's sku lookup holds PSMT-01 in any case and not the prefix
PSMT-0`; evidence regenerated in `docs/intention/evidence/manager_live_check.md`. State set to DONE so the runner resumes
into review (RESUME=1). The three Vision/ANE failures are the known sandbox-only ones; the reviewer runs the gate outside
the sandbox.
