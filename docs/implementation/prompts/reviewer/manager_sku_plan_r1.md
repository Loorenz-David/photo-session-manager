---
plan: manager_sku
role: plan
round: 1
date: 2026-12-14
---
# Plan correction MGC5 — the house SKU, as Manager makes it (book 05B MC-22 amended, 09D §5, E38)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-sku` (git worktree, branch
`feature/manager-sku`, from `origin/main` 8830853b; the build runs here). Write documents only. The build runs
unattended after you: every plan must be executable without a question; anything the book leaves open is a
**Delegated choice** or an implementer **Assumption**, never a card, unless it is a material semantic change.

## Gate and read order
Gate: book `05B_sku_generation_and_change.md` §"MC-22 amended — the house SKU" and `09D_manager_items_and_time.md` §5,
§15 entry 13 (changelog E38 in `16_changelog.md`). The list to plan is `docs/implementation/corrections_manager.md`
row **MGC5**: plan exactly that, nothing else.

Read: `docs/process/flow.md` (§10 milestones of units), `docs/guide/README.md`, `02_architecture.md`,
`03_rules_and_principles.md`, `04_change_impact.md`; 05B whole; 09D §5, MC-MG14, MC-MG15, MC-MG16 (which calls carry
which header and which may wake: the SKU check must never wait for a wake); `docs/implementation/master_plan_manager.md`
(registry, topology, §11 phone search, §12 corrections: reuse their names and rules) and
`docs/implementation/master_plan.md` §6 for the MC-22 names. The code:
- core: `crates/core/src/services/items.rs` (`next_sku`, `create_local`, `check_shop_sku`), `crates/core/src/ports/work.rs`
  (`ItemSupplier::search`), `crates/core/src/ports/commerce.rs` (`item_search`);
- integrations: `crates/integrations/src/session_actions.rs` (`next_sku`, `create_item`, the supplier pick),
  `crates/integrations/src/work/` (the Manager adapter, its headers and wake rules),
  `crates/integrations/src/phone/routes.rs` (`GET /api/phone/v1/items/new` → `items_new`);
- desktop: `apps/desktop/src-tauri/src/commands/items.rs` (`items_next_sku`), bindings generation;
- window: `apps/desktop/src/features/sessions/NewSessionDialog.tsx` (the SKU box, `nextSku()`, the Manager pick at
  `onManagerHit`-like code near "MG8 (card 5)", the type select), `apps/desktop/src/services/items.ts`;
- phone: `apps/desktop/src/phone/components/SessionsScreen.tsx` (`fresh`, `skuOf`, `canStart`, the "New item ·
  <SKU>" heading shown only when a proposal exists), `NewItemSheet.tsx`, `ManagerGroup.tsx`, `phone/api.ts`
  (`NewItem`, `newItem`), `phone/state.ts` (texts);
- tests: `crates/testkit/` (TestApp, fake commerce, `fake_manager.rs`), suites `p07_shell_sessions_ui.rs`
  (`c5e_next_sku_…`), `p13_publish_runs.rs` (`c9g_next_sku_…`), `cr24_phone_start.rs` (`cr24_c4a_…`),
  `manager/mg6_pick.rs`; window tests under `features/sessions/__tests__/` and `phone/__tests__/`
  (`cr24_start_session`, `mg8_phone_manager`, `mgca_phone_cards`).

Grounding already found by the orchestrator (verify, do not trust blindly):
- The phone greys every Manager hit because `ManagerGroup`'s `canStart` needs `fresh !== null && skuOf(hit) !== null`,
  and `fresh.sku` is `null` when the setting `sku_prefix` is empty (the owner's case). The "New item" heading is also
  hidden then.
- `items_next_sku` and `GET /items/new` take no item type today; the house SKU depends on the type, so both need one
  (a type parameter, or a separate call: your choice, registered).
- Manager's suggestion route (`/api/v1/items/sku-suggestion`) is JWT-only; the app's key cannot call it. Manager's
  repository is never edited. `ItemSupplier::search(text)` sends `q`, which Manager matches as a case-insensitive
  prefix of `sku` or `articleNumber` (10 hits max): enough for "does Manager hold exactly this SKU" (an exact,
  case-insensitive compare on the answer's `sku`), or add an `sku=` lookup to the adapter if cleaner (contract v2 §5.1
  allows `sku`).

## Owner constraints
- **Milestones** (flow §10): one runner phase each, units ≤ 8 criteria, a `CHECKPOINT (not approved):` commit per unit,
  one review and one fix budget, one narrative each; strictly sequential. Expected: one backend milestone (the house
  SKU rule in core as pure data + function with the 27-row table, the "free elsewhere" probe of shop and Manager, the
  type-aware command and phone route, bindings) and one screen milestone with `implementer: fable` (the Mac dialog's
  SKU box follows the type until typed over; the phone's New item sheet gets an editable, required SKU box that follows
  the type the same way; Manager hits and "New item" always tappable). Ids continue the track: `MGCc_<slug>`,
  `MGCd_<slug>` — choose and register them.
- **The rule** is the book's, verbatim: prefix table (27 rows, type trimmed, ignoring case), local day `DDMMYY`,
  `N` = 1 + largest of `^<prefix>(\d+)-?<DDMMYY>$` ignoring case among this Mac's items, skip candidates the shop or
  Manager hold (≤ 50), fallback `<sku_prefix>-<NNNN>` when no house prefix and `sku_prefix` is set, else none. A source
  that is unconfigured, unreachable, asleep or failing is skipped for that proposal; never waits for a wake; never makes
  the proposal fail. No Manager word or id in core (H7): the table is "house SKU prefixes by item type". The day comes
  from the app's clock port, so tests fix it.
- **Mac and phone use one shared action** for the proposal (as the Manager pick already does).
- **UI:** no Claude Design; minimal; reuse the existing SKU box and sheet styles; no new colour. Texts in the track's
  texts registry.
- **Tests (flow §4):** one behaviour test per criterion row at its boundary (service call with a fixed clock and fake
  shop/Manager; command; phone route; window/phone DOM with mocked services). Existing suites stay green except
  declared re-derivations: list each with its old and new outcome (expected: `c5e_next_sku_…` and `cr24_c4a_…` if
  their inputs now hit a house prefix; phone tests that assert a disabled Manager row or a hidden "New item" heading).
  No test calls production Manager or Shopify. A live row against the local Manager (`tools/manager_local/`) only if it
  fits in one unit, else a delegated note.
- **Guide:** update `docs/guide/` (01 product workflow row for the SKU, 04 change impact) for what changes.
- **Manual try-out** per milestone in plain steps for the owner (Mac: new session, pick a Manager hit → `Ch<N>-<today>`;
  change the type → the SKU follows; type over it → kept; phone: the same, and a hit is tappable).

## Write
- `docs/implementation/master_plan_manager.md`: append a section "13. Correction MGC5 — the house SKU" (milestones,
  registry additions, contract resolution, delegated choices, declared re-derivations, sequencing). Do not rewrite
  earlier sections.
- `docs/implementation/phases_manager_corrections.txt`: append the new ids (and a header comment line for MGC5).
- One plan per milestone in `docs/implementation/plans/` in the MGCa/MGCb format (frontmatter `phase`, `title`,
  `difficulty`, `projection: no`, `depends_on` (the first depends on `MGCb_relaunch_and_hit_shape`, APPROVED),
  `blocked_on: none`, `implementer: fable` where it applies; Tracker line NOT_STARTED; units with criteria tables; Core
  mechanisms; Files expected to change; Delegated choices; Manual try-out; empty Review log).
- One narrative draft per milestone in `docs/implementation/narratives/`.
- `docs/implementation/STATUS_manager.md`: add the new milestones to the tracker table (NOT_STARTED).
- Handoff `docs/implementation/handoffs/reviewer/handoff_manager_sku_plan_r1.md` (frontmatter `plan`, `role`,
  `round`, `state`, `date`, `actor`): files written, the phase map in plain lines, `⚠ OWNER DECISIONS REQUIRED (n)`
  (expected 0).

Every path or symbol you cite must exist or be marked new; every count is derived. Commit nothing. Change no code. Do
not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_manager_sku_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
