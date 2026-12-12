---
plan: intention-09D
role: inventory
round: 1
date: 2026-12-11
---
# Mechanism inventory of 09D (Manager: finding items and the photographer's time), round 1

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-manager` (worktree, branch
`feature/manager-integration`). Read `docs/process/flow.md` first (project rules), then your doctrine's gate:
`docs/intention/intention.md` must read RATIFIED and its 09D row RATIFIED.

## Read
- `docs/intention/intention.md`, `book/01_objective_and_constraints.md`, `book/14_measurement_ledger.md` (always).
- **`book/09D_manager_items_and_time.md` in full** — the chapter under inventory (MC-MG1…MC-MG7, M-MG1…M-MG7).
- The external contract, Manager-owned, **never edited**: `docs/integration-manager-application/`
  (`SESSION_MANAGER_INTEGRATION_v2_20261211.md` = the authority on Manager's API; the story; the wake addendum
  `SESSION_MANAGER_WAKE_AND_ACTIVITY_v1_20261211.md`). Live answers: `docs/intention/evidence/manager_api.md`.
- Chapters 09D touches: `05B` (SKU/barcode identity), `07`/`07A` (publish steps, success commit), `09`, `09B` (the
  Pricing integration: settings, secrets, sender patterns to reuse), `10H` (remote items), `10J` (phone actions),
  `08E` (Settings kit), `11`, `12`.
- Code, to ground every contract: `crates/core/src/services/publish.rs` (where a run's success is committed),
  `crates/core/src/services/sessions.rs` and `psm_integrations::session_actions` (activate/deactivate, phone),
  `apps/desktop/src/features/conversations/visit.ts` (`captureTarget`), `crates/core/src/ports/{commerce,secrets,
  conversations}.rs`, `crates/core/src/domain/{item,session}.rs`, the Pricing adapter and its event pull/outbound
  sender in `crates/integrations/` (the nearest existing outbox/backoff/secret pattern), `crates/infra/src/sqlite/`.
- Manager's side, read-only, for how it really behaves: `~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app/`
  — `beyo_manager/routers/api_v1/{photography_activity,_session_manager_activity,session_manager_items}.py`,
  `beyo_manager/routers/middleware/activity.py`, `beyo_manager/services/commands/photography_activity/`,
  `beyo_manager/services/queries/{photography_activity,session_manager,items}/`, and
  `scripts/session_manager_simulator.py`. **Never edit, stage or commit anything in that repo.** Where its code and
  the contract disagree, record it as a finding (the contract is what we build against; a disagreement is an owner
  card or a note for Manager's owner).

## Inventory
Every load-bearing mechanism 09D relies on, ranked by silent-failure risk. At least: the desired-activity derivation
and its change detection (MC-MG1: what triggers a `set`, debouncing rapid switches, the Unassigned session, visits,
the phone, the photographer change, idle/lock/sleep signals and where they come from on macOS); sequence and retry
ownership across concurrent senders (MC-MG2: heartbeat vs `set` vs wake retries, "a newer set replaces a pending
retry", what "the same body" means when the activity changed meanwhile); takeOver classification (MC-MG3); the
completion outbox (MC-MG4: the exact transaction it joins for each publish path — single, selection, changes-only,
archived/remote — ordering, held rows, retention, behaviour across the two Macs); "published?" (MC-MG5: the exact
local facts, including "its shop product already had photos when the session took it" — where that fact is stored or
must be stored); the item-reference construction and the fold of Manager hits into shop/Mac rows (MC-MG6, 05B
identity, barcode written at first publish); the wake flow (MC-MG7: one per app, joiners, the 15-minute and
3×3 s rules, who may join); `markTimeInaccurate` derivation (what local record proves "task work accepted on this
item from this Mac"); `photographyRef` storage and freshness; quit within 2 s; time zones for "Manager's
always-awake hours"; secrets and redaction; the `X-Beyo-Activity` classification per call.

For each risky one write a contract-grade definition **into 09D as "Inventory additions"** under the contract it
deepens (new items `MC-MG8…` if needed; never renumber, never reopen product semantics). Reword any M-MG row a test
could not decide, keeping its intent, in both 09D §12 and chapter 14. Add a changelog entry to 09D §15 and chapter 16
(next E-number after the last one).

## Probes
You may run Manager **locally** to settle how it behaves: from `…/ManagerBeyo-app/backend/app`, with its venv
(`source .venv/bin/activate`), `python -m scripts.session_manager_simulator [--only <scenario>] [--keep-db]` creates an
isolated database, server and key and drops them afterwards (it refuses a non-localhost database). One run at a time.
Never call the production API except read-only GETs with the key in the macOS Keychain (service
`psm-manager-api-key`), never print the key, and record shapes only (the repo is public: no names, ids or item data).
Record what you ran and saw in `docs/intention/evidence/manager_api.md`. If something cannot be probed, mark it
`UNPROBED` with the exact command; never fabricate a result.

## Handoff
At `docs/implementation/handoffs/reviewer/handoff_manager_inventory_r1.md` (frontmatter `plan: intention-09D`,
`role: inventory`, `round: 1`, `state`, `owner_cards`, `date`, `actor`): inventory table (mechanism / risk / contract
status), probes table, what you added to the book, resolved contradictions (for owner ratification), contract-vs-
Manager-code disagreements, `⚠ OWNER DECISIONS REQUIRED (n)` in the charter's card format. Commit nothing; the
orchestrator commits.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_manager_inventory_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
