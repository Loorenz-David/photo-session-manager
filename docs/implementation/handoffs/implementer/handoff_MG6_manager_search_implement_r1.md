---
plan: MG6_manager_search
role: implement
round: 1
state: DONE
date: 2026-12-12
actor: codex
---
# MG6 — Manager search, pick and correction (backend): implement r1

## What was built
- **Finding items in Manager (the backend for the New session dialog).** From 3 characters the app asks Manager's
  item search (as the photographer, header `user`). The answer is kept for that text: asking again does not call
  Manager again; a new text replaces it; closing the dialog drops it. If Manager is asleep the search answers
  "waking" at once, waits in the one shared wake-up (never a second one) and tells the window
  (`work_search_ready`) when Manager is up. No key → the group is off; any other failure → "Manager unavailable".
  The Mac and shop searches are untouched and never wait for Manager.
- **Folding.** A Manager hit with the same SKU or barcode as a row already on the Mac (or in the shop) is shown as
  that row, not twice; two hits wanting one row both stay separate.
- **Picking a hit.** Onto a Mac row: that item gains the Manager link and, if it has none, the barcode — both in one
  database step. Onto a shop row: adopted as today, then linked. A new hit: a new item (05B's refusals if the SKU is
  taken; nothing created). An existing different link is kept and logged. The item type is proposed from the shop's
  types by Manager's category.
- **Pictures.** The preview and the upholstery swatch are fetched by the backend and handed out only as `data:`
  images from memory: never a Manager address, never a file on disk.
- **"Time on this item was wrong…"** One correction call to Manager per request, with clear outcomes: done, "no time
  recorded", waking, failed; Manager hiccups (5xx) retried with the same bytes.
- **Phone.** The phone gets the same search (`GET /api/phone/v1/items/search/manager`), the pictures route, and
  starting a session from a Manager hit (`from: {kind: "supplier", …}`) through the same pick. A phone search keeps
  a wake-up going only while the phone keeps asking (10 s after the last ask).
- Commands (thin): `items_search_supplier`, `items_search_supplier_stop`, `items_supplier_fold`,
  `items_supplier_image`, `item_pick_supplier`, `work_item`, `work_correct`, `work_correction_get`,
  `work_correction_stop`; event `work_search_ready`; TS wrappers in `services/work.ts`, `events.ts`, read guard classes.
  No screen yet (MG8).

## Tests → criterion rows
| Rows | Tests |
|---|---|
| C1–C5 | `crates/testkit/tests/suite/manager/mg6_search.rs`: `mg6_c1a`, `c2a`, `c2b`, `c3a`, `c3b`, `c3c`, `c3d`, `c4a`, `c4b`, `c4c`, `c4d`, `c5a`, `c5b`; unit `mechanisms::work` `mg6_c5a_type_proposed` |
| C6 | unit `mechanisms::work` `mg6_c6a`…`mg6_c6d`; desktop `mg6_c6a_fold_command_maps_keys` |
| C7–C10 | `mg6_pick.rs`: `c7a`, `c7b`, `c8a`, `c9a`, `c9b`, `c9c`, `c10a`, `c10b`, `c10c`, `c10d`; unit `mg6_c10a_data_url` |
| C11–C14 | `mg6_correction.rs`: `c11a`, `c12a`–`c12d`, `c13a`, `c13b`, `c14a`, `c14b` |
| C15–C19 | `mg6_phone.rs`: `c15a`, `c15b`, `c15c`, `c16a`, `c16b`, `c17a`, `c17b`, `c17c`, `c18a`, `c18b`, `c19a`, `c19b`, `c19c` |

## Assumptions
- Core answer shape `SupplierSearch::{Hits{hits, truncated}, Waking{phase}, Unavailable, Off}` with URL-free hit
  views (`has_preview`, `has_swatch`, `proposed_type`) instead of the plan's `Hits{page, proposed_types}`.
- Base64 for `data:` URLs is a small encoder in `mechanisms::work` (core `Cargo.toml` outside the perimeter).
- Shop types read once per kept answer, outside the lock; fold treats empty strings as unset.
- A failed preview fetch answers `null`; a search 401 turns tracking Off (KeyRefused) like any 401.
- Correction: during 5xx retries the state reads `idle`; still asleep after re-sends → retry schedule.
- C3(b): a heartbeat after `READY` keeps its own rhythm. C10(b)/C16(a): new files checked in the data folder; the
  temp folder only for the preview's bytes (parallel tests share it).
- Phone fold: the same query's Mac items without a session and shop products (a shop error folds nothing).
- Phone refusals: today's wire maps both 05B errors to code `sku_collision` (the message names `sku_in_shop`);
  C18(a) checks the supplier start answers byte for byte as `StartFrom::New`.
- Phone `phase` is snake_case (`server`, `health_check`), like the window's DTO.

## Deviations
- `crates/core/src/services/work/tracker.rs` edited (not listed): `Inner` gains `search` and `corrections`,
  `answer_off` is `pub(super)`, `tick` runs the search and correction turns.
- `services/items.rs` not edited: the link goes through `Store::link_supplier_item` and `WorkService::link_pick`.
- `keys.ts` / `reads.ts` not edited (no screen reads `workItem` yet; MG8).
- `mg6_pick.rs` test helpers made `pub(crate)` for `mg6_phone.rs`.
- The plan header counts 3 units; Unit 4 (owner 2026-12-11) was built as well.

## Files changed
Code: `crates/core/src/services/work/{supplier.rs (new), correction.rs (new), mod.rs, tracker.rs, wake.rs}`,
`crates/core/src/mechanisms/work.rs`, `crates/core/src/events.rs`, `crates/core/src/ports/store.rs`,
`crates/infra/src/sqlite/store.rs`, `crates/integrations/src/session_actions.rs`,
`crates/integrations/src/phone/routes.rs`, `apps/desktop/src-tauri/src/commands/work.rs`,
`apps/desktop/src-tauri/src/lib.rs` (declared addition), `apps/desktop/src/services/{work.ts, events.ts,
bindings.ts (regenerated)}`, `apps/desktop/src/lib/query/readGuard.ts` (declared addition).
Tests: `crates/testkit/tests/suite/manager/{mod.rs, mg6_search.rs, mg6_pick.rs, mg6_correction.rs, mg6_phone.rs}`.
Docs: `docs/guide/{02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md}`,
`docs/implementation/plans/MG6_manager_search.md` (Tracker line, Review log), this handoff.
No tool-recorded state; no mutation files (no mutation regime, flow.md).

## Checkpoint SHA
1837e9f4 (U1) · 02932a22 (U2) · 7058cdfd (U3) · c202023b (U4) · final close commit (this handoff, plan, guide).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace` | ok (suite 2495 passed; all crates 0 failed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok, no warnings |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` | ok (303 files, 2173 tests) |

## Manual try-out
Nothing new on screen yet (the dialog's "In Manager" group is MG8). With a local Manager
(`PSM_DATA_DIR=$HOME/psm-manager-dev`): check that New session still finds Mac and shop items as before and that
time tracking behaves as before.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
