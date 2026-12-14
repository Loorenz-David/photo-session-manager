---
plan: MGCc_house_sku
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-14
actor: opus
---

# Review r1: MGCc_house_sku

**Gate.** The tracker showed `IMPLEMENTED`. Checkpoints `46aca8be` (U1), `a1ad5214` (U2) and the closing `77e5dd17` are in `git log`.

## Verified correct

- **Perimeter.** `git diff --stat 46aca8be^ 77e5dd17` matches the declared files exactly: U1 has 5 paths, U2 has 17. The closing commit adds only the clippy edit in `items.rs`, the plan's tracker and log, and the implementer handoff. The evidence file came from the orchestrator's live run (`fc20d09a`).
- **Checks.** The reviewer ran each check once, on tree `ebd1667f`:

  | Command | Result |
  |---|---|
  | `cargo test -p psm-core house_sku` | 3 passed |
  | `cargo test -p psm-testkit --test suite -- manager::mgcc_` | 33 passed |
  | `cargo test -p psm-testkit --test suite -- cr24_phone_start:: p07_shell_sessions_ui::c5e p13_publish_runs::c9g` | 19 passed |
  | `npm run typecheck` | clean |
  | `cargo test --workspace --no-fail-fast` | 4649 passed, 0 failed |
  | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
  | `cargo fmt --all -- --check` | clean |

  The last three ran because the implementer's closing gate was incomplete. Its workspace run stopped at `psm-illustrate`'s sandbox-only Vision failures before the app suite ran, and clippy was re-run only on the changed crates. Outside the sandbox the Vision tests pass. The implementer's `npm run build` and `npm test` (2324 passed) stand.
- **C11(a), live.** `docs/intention/evidence/manager_live_check.md` is dated 2026-12-14 09:29. It was run on Session Manager `18bf2e7c`, which comes after `77e5dd17`, the last production change. Result: 32 passed, 0 failed, and the `MGCc·C11(a)` line passes.
- **HS-1.** The 27-pair table matches 05B row by row. `house_prefix` trims both sides and ignores case. `house_sku.rs` has no Manager word or contract identifier, and no added line in `crates/core` names Manager (H7).
- **HS-2.** `house_number`:
  - trims the SKU;
  - compares the prefix bytes ignoring ASCII case, and `get` keeps that safe at a char boundary;
  - strips the day, then at most one `-`;
  - accepts digits only, parsed as `u64`; an overflow gives `None`.
- **HS-3.** `propose_sku`:
  - reads this Mac's items in one transaction, over the ASCII case variants of the prefix, through the existing `items_by_sku_range` (no new SQL);
  - uses `checked_add`;
  - asks the shop first, and a shop error stops asking the shop for this proposal;
  - asks Manager only when the shop does not hold the candidate; a `None` answer returns that candidate, which is equivalent to "not asked again";
  - falls back to the first candidate when all 50 are held;
  - closes the transaction before any network call.

  `next_sku` is unchanged.
- **HS-4.** `ManagerAdapter::find_sku` sends one `GET …/items/search?sku=<trimmed>` through `wire::query`, with `CallKind::User`, and parses the answer with `wire::search`. It counts a candidate as held only when a hit's trimmed `sku` matches ignoring case. The 3…128 character guard is in place. `AwakeWatch::find_sku` goes through `seen`.
- **HS-5.** `holds_sku`:
  - returns `None` with no call when no key is stored or a wake is running;
  - releases the lock before the call;
  - handles `Refused` like the search's 401 branch (`answer_off`, `recompute`, `settle`);
  - never touches `wake.join`, `wake.lift`, `inner.search` or `WorkSearchReady`.
- **HS-6.** `session_actions::next_sku(h, t)` is the contract's one line. The Tauri command and `GET /items/sku` are thin (H8): the token goes through `api`, and a missing `item_type` means `""`. `items_new` passes `""`. The bindings were regenerated, and `nextSku(itemType = '')` keeps every window call compiling.
- **Rows.** Each of the 42 rows has a test at its boundary that asserts the exact outcome and would fail on a wrong one. The call counts in C7(d), C9(b–e) and C9(g) are counts on the fake Manager's route, which is the boundary those rows name.
- **Variation run.** `mgcc_c4a` under `TZ=Pacific/Kiritimati` (UTC+14) fails with `Ch1-151226`. So the day comes from the local calendar (D32), and the test catches a wrong day.
- **Re-derivation and guide.** The declared re-derivation `mg6_c9c` changes only the call. Guide files 01–04 are updated as the plan lists.
- **Assumptions.** The implementer's three assumptions restate D27, D28 and D32. None contradicts 05B or 09D. They are in the narrative in plain words.
- **H1–H8 hold.** The probe is a read (H1). No commerce is needed (H6, C6(f)). No Manager word is in core (H7). The commands and routes are thin (H8). No live service is in the suite.

## Findings

None blocking.

## Notes written to backlog

`docs/implementation/backlog_manager/MGCc_house_sku.md` (the plan names this file for reviewer notes):
1. A Manager that hangs without answering is asked again by every proposal. Each proposal then waits up to the adapter's 15 s time-out before it falls back. This matters for MGCd's box that follows the type.

## Write perimeter

- `docs/implementation/plans/MGCc_house_sku.md`: tracker line and the Review r1 entry.
- `docs/implementation/backlog_manager/MGCc_house_sku.md`: new.
- `docs/implementation/narratives/MGCc_house_sku.md`: rewritten from the planning draft.
- This handoff.
- No production or test file was edited. No probe touched a file; the variation run changed only the `TZ` environment variable.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
