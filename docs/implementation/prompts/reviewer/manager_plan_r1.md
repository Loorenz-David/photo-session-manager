---
plan: manager
role: plan
round: 1
date: 2026-12-11
---
# Plan the Manager integration track (book 09D) — finding items in Manager, the photographer's time, completion after publish, waking Manager

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-manager` (a git worktree, branch
`feature/manager-integration`; the build runs here). Write documents only. The build runs unattended after you: every
plan must be executable without a question; anything the book leaves open is a **Delegated choice** or an implementer
**Assumption**, never a card, unless it is a material semantic change.

## Gate and read order
Gate: `docs/intention/book/09D_manager_items_and_time.md` reads **RATIFIED** (owner 2026-12-11, E31) with its
mechanism inventory done and ratified (§10A, E32–E33; no open card). Its contracts MC-MG1…MC-MG16 are contract grade:
plans implement them verbatim and cite them; do not restate product semantics.

Read, in order:
1. `docs/process/flow.md` (process authority; **§10 milestones of units** applies to this track), `docs/guide/README.md`,
   `02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md`.
2. `docs/intention/book/09D_manager_items_and_time.md`, **all of it** (§1–§16, §10A MC-MG8…MC-MG16, R-MG1…R-MG9,
   the scope ladder §11, M-MG1…M-MG12 in §12 and chapter 14). `01_objective_and_constraints.md`, `14_measurement_ledger.md`.
3. The external contract (Manager-owned, never edited): `docs/integration-manager-application/` — contract v2 (the API
   authority), the story, the wake addendum. Live evidence: `docs/intention/evidence/manager_api.md`.
4. What 09D builds on: `05B` (SKU, barcode, identity at publish), `07`, `07A` (publish steps; the success commit),
   `09B` (the Pricing integration: settings page, Keychain secret, background sender — the nearest pattern), `10H`
   (remote items), `10J` (phone session actions), `08E` (Settings kit and shell), `11` (E14: every window read through
   the one TanStack Query client), `12`.
5. Code to read before writing a row that touches it: `crates/core/src/ports/` (`commerce.rs`, `secrets.rs`,
   `conversations.rs`, `store.rs`), `crates/core/src/services/{publish,sessions,items,conversations}.rs`,
   `crates/core/src/domain/{item,session,publish}.rs`, `crates/infra/src/sqlite/` (`store.rs`
   `complete_publish_item`, `ensure.rs`), the Pricing adapter and its sender in `crates/integrations/`,
   `psm_integrations::session_actions`, `apps/desktop/src-tauri/src/commands/`, `apps/desktop/src/App.tsx`,
   `apps/desktop/src/features/conversations/visit.ts`, `apps/desktop/src/features/shell/` (the header),
   the New session dialog, `apps/desktop/src/features/settings/` (`SettingsPage.tsx`, `categories.tsx`,
   `LegacyPages.tsx`), `apps/desktop/src/components/settings-kit/`, `apps/desktop/src/lib/query/`,
   `crates/testkit/` (fakes, `TestApp`, `tests/suite/`).
6. Manager's side, read-only, when a row depends on its behaviour:
   `~/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app/` (`beyo_manager/routers/api_v1/`,
   `beyo_manager/services/commands/photography_activity/`, `beyo_manager/services/queries/`,
   `scripts/session_manager_simulator.py`). Never edit, stage or commit there.

## Owner constraints for this plan
- **Milestones** (flow §10): each one runner phase made of units ≤ 8 criteria, a `CHECKPOINT (not approved):` commit
  per unit, one review and one fix budget per milestone, one narrative each; strictly sequential; ordered so a run
  that stops part-way leaves something usable and Manager-off behaviour (M-MG5) is never broken. A suggested cut, yours
  to change with a reason: (1) work-tracker and item-supplier ports, the Manager adapter (HTTP, envelope, error codes,
  headers, key), Settings storage and the Keychain secret; (2) Settings → Manager page and the header photographer
  picker; (3) the activity tracker (desired state, sets, heartbeats, answers, latches, idle/lock/sleep, launch/quit,
  several Macs) and the wake flow; (4) the header time indicator, "In Manager" search group and picking a Manager hit,
  the "Time on this item was wrong…" action; (5) the completion outbox (publish transaction, status read and the
  accurate-time mark per MC-MG13 §3, sender, held rows, Stockholm hours); (6) the local-Manager live check.
- **Implementers:** `implementer: fable` on milestones that are mainly screens (owner: Fable builds the UI); the
  runner's default (Codex) on backend milestones. A milestone that mixes both is split into a backend and a screen
  milestone.
- **UI (owner, card 7):** no Claude Design. Every screen is composed from `components/settings-kit/` and the app's
  tokens, minimal and modern; a part the kit lacks (status pill, masked secret field, …) is added **to the kit**,
  generic and reusable, with its own test, never page-local. Settings → Manager is a page in the Settings shell.
- **Projection off. `difficulty: high`** where a milestone carries a silent-failure mechanism (the tracker's desired
  state and sequence/takeOver rules, the outbox in the publish transaction, the wake flow).
- **Tests (flow §4):** one behaviour test per criterion row at its boundary. A **fake Manager** (in `crates/testkit`,
  an HTTP fake or a port fake — your choice, recorded) replays the contract's answers, including the probe findings
  (late takeover retry applied, `ended` with `ended: null`, `NO_RECORDED_TIME`); the wake flow is tested against
  stubbed answers covering every row of the wake addendum §5; time and the Stockholm hours through the clock port.
  **No test calls production Manager or Shopify.**
- **Live check (owner: "local it is"):** the last milestone adds a launcher in our `tools/` that starts an isolated
  local Manager by reusing Manager's simulator machinery (own database, server, key, Redis prefix, `--with-workers`
  for the sweeper; refuses a non-localhost database; drops it afterwards), seeds the scenario items of 09D §14.1
  (`PSMT-01…05`, two test photographers, a pause reason), and a scripted run of our backend against it that reads
  Manager's own records back for M-MG1–M-MG4 and the MC-MG13 §3 probe. Production stays read-only. Manager's repo is
  not edited; if the launcher cannot work without editing it, say so in the handoff.
- **Guide:** each milestone updates `docs/guide/` for what it changes (02, 04, 03 if a rule is added).
- **Manual try-out** per milestone in plain steps, for the owner, against the local Manager.

## Write
- `docs/implementation/master_plan_manager.md` (thin: goal, sources of truth, standing rules by reference to flow §10
  with the deltas above, naming registry (ports, adapter, tables, settings keys, commands, events, log lines (never a
  key), test stems, exact UI texts), contract resolution (MC-MG1…MC-MG16 → milestone/unit), environment topology
  verified by running the commands (including starting Manager's simulator once), tracker, sequencing).
- `docs/implementation/phases_manager.txt` (header comments in the style of `phases_settings.txt`, then the milestone
  ids in order, prefix `MG`).
- One plan per milestone `docs/implementation/plans/MG<n>_*.md` with frontmatter `phase`, `title`, `difficulty`,
  `projection: no`, `depends_on`, `implementer: fable` where it applies; units with criteria tables (row id, boundary,
  input, exact outcome, trace to MC-MG*/M-MG*), Core mechanisms, Files expected to change, Delegated choices, Manual
  try-out, empty Review log.
- One narrative draft per milestone in `docs/implementation/narratives/` in the style of
  `narratives/CR35_export_shape.md`.
- `docs/implementation/STATUS_manager.md` (empty tracker in the style of the other STATUS files).
- The handoff `docs/implementation/handoffs/reviewer/handoff_manager_plan_r1.md` (frontmatter `plan: manager`,
  `role: plan`, `round: 1`, `state`, `date`, `actor`): files written, the phase map in five plain lines per milestone
  (what it builds, what the owner can try after it), estimated size, process deltas, `⚠ OWNER DECISIONS REQUIRED (n)`
  (expected 0).

Every path or symbol you cite must exist or be marked new; every count is derived. Commit nothing. Change no code. Do
not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_manager_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
