---
plan: manager_sku
role: plan
round: 1
state: DONE
date: 2026-12-14
actor: claude-opus-5.5 (pipeline-planner)
---
# Handoff — planning of correction MGC5 (the house SKU)

Planned correction **MGC5** (`corrections_manager.md`; book `05B` §"MC-22 amended — the house SKU", `09D` §5, §15 entry
13, changelog E38) as **2 milestones, 4 units, 19 criteria, 72 rows** (counts derived from the plan files with
`grep -cE '^\| MGC[cd]·C[0-9]+\([a-z]\)'` and distinct `MGC…·C<n>`). Gate passed: `docs/intention/intention.md` reads
**Status: RATIFIED**; 09D is RATIFIED with §15 entry 13 and E38 present; 05B carries the amended section verbatim. No
code changed; nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. Every open point is a delegated choice (master plan §13.4, D25–D39) or a fold-back note for
the orchestrator (§13.7).

## Phase map
- `MGCc_house_sku` — backend, runner default implementer, difficulty normal, depends on `MGCb_relaunch_and_hit_shape`
  (APPROVED). U1: the rule in core (27-row table, day code, number pattern, proposal over this Mac's items and the
  shop, fallback) — 6 criteria, 24 rows. U2: Manager's `sku=` lookup that never wakes, the shared action, the Mac
  command `items_next_sku(item_type)`, the phone route `GET /api/phone/v1/items/sku`, bindings, the live row, guide —
  5 criteria, 18 rows.
- `MGCd_sku_box_follows_type` — screens, `implementer: fable`, difficulty normal, depends on `MGCc_house_sku`. U1: the
  Mac's SKU box follows the settled type, typed text kept, stale answers dropped, Manager hits — 5 criteria, 16 rows.
  U2: the phone's `proposeSku`, "New item" and Manager hits always startable, the sheet's editable required SKU box
  following the type, guide — 3 criteria, 14 rows.
- Run order: `phases_manager_corrections.txt` (appended, with a header comment). Start each with
  `tools/pipeline/run_phase.sh phase <id>`.

## Files written (full write perimeter)
- New: `docs/implementation/plans/MGCc_house_sku.md`, `docs/implementation/plans/MGCd_sku_box_follows_type.md`,
  `docs/implementation/narratives/MGCc_house_sku.md` (draft), `docs/implementation/narratives/
  MGCd_sku_box_follows_type.md` (draft), this handoff.
- Edited (appends only): `docs/implementation/master_plan_manager.md` (§13, 182 lines; §1–§12 untouched),
  `docs/implementation/phases_manager_corrections.txt` (1 comment line + 2 ids), `docs/implementation/STATUS_manager.md`
  (2 tracker rows, NOT_STARTED).
- No code, no book text, no guide file, no other role's prompt or handoff, no archgraph state (none in this repo).

## Grounding (the orchestrator's claims, verified against HEAD `d8271ba6`)
- **Phone greys hits** — true, slightly narrower than stated: `ManagerGroup`'s `canStart` is `fresh !== null &&
  skuOf(hit) !== null` (`SessionsScreen.tsx` ~283), so a hit **without a SKU** is greyed when `sku_prefix` is empty, and
  **every** hit is greyed while the New item facts are unread or refused (`fresh` stays null after a failed
  `GET /items/new`). A hit with its own SKU was tappable. The "New item · <SKU>" heading needs `freshSku !== null` —
  true. MGCd·C6 covers all three.
- **No type on `items_next_sku` / `GET /items/new`** — true. Resolution (D25): the command gains `item_type`; the phone
  gets a separate `GET /items/sku?item_type=` so a type change does not re-read the shop's types (`item_types` is a
  paginated Shopify read with no cache, `commerce/shopify/adapter.rs` ~1203); `GET /items/new` keeps its shape
  (`cr24_c4a` stays green).
- **Manager's search** — `q` is a case-insensitive prefix of `sku` or `articleNumber`, ≤ 10, exact and case-insensitive
  ranked first: true (contract §5.1; Manager `search_items.py` ~70, ~119; the fake ~643). Chosen: an `sku=` lookup
  (HS-4; the book says "Manager's item search by `sku`"), exact compare ignoring case. The JWT-only suggestion route was
  not re-verified (not needed: the app computes the value).
- **Found beyond the prompt:** the dialog's Manager search keeps one answer in `WorkService` memory and joins the wake
  flow on "asleep"; a probe through `search` would clobber the kept answer and wake Manager. Hence a separate port
  method `ItemSupplier::find_sku` and `WorkService::holds_sku` that never joins, lifts or touches the kept search (HS-5;
  rows MGCc·C7(d), C9). `ItemSupplier` has two implementers (`ManagerAdapter`, `AwakeWatch`); both gain it.
- `Clock` has only UTC `now_ms`; core already uses `chrono::Local` for local days (`sessions.rs` ~651). Tests fix
  noon UTC (`DAY_MS = 1_797_249_600_000` → `141226`), the same local day from UTC−11 to UTC+11.
- Manager's own prefix lookup is case-sensitive after `strip()` and its count strips the stored SKU
  (`domain/items/sku_prefixes.py`); the book says "ignoring case" — book wins (D39); trimming follows Manager (D34).
- The local Manager's five seed items all have a SKU, so the try-outs show the house SKU through Create and the type;
  a no-SKU hit is covered by MGCd·C4(a), C8(e). Adding one to the seed would change MG9's live expectations, so it is
  not planned.

## Declared re-derivations
- MGCc: `mg6_pick.rs` `mg6_c9c_no_sku_in_manager` — the call gains `""` (outcome unchanged). Explicitly unchanged:
  `p07 c5e_next_sku_…`, `p13 c9g_next_sku_…`, `cr24_c4a`, `cr24_c4b`, `cr32_query_plans` (no new SQL).
- MGCd: `mg8_c4b` (second `nextSku` call is `('Chair')` after the 250 ms settle); `mgca_c11b` (no-SKU hit enabled,
  renamed) and `mgca_c11c`; `cr24_c10a`; `mg8_c12a`, `mg8_c12b` (SKU read from the box). Posted bodies unchanged.

## Notes for the orchestrator
- **Implementer for MGCd:** the prompt asks for `implementer: fable`; `flow.md` log v1.9 (2026-12-12, tape track)
  allows `implementer: opus` for UI milestones because Fable uses the owner's allowance. Planned as the prompt says;
  switching is a one-word frontmatter change if wanted.
- **Live row:** MGCc·C11 runs through `tools/manager_local/run.sh live`; if the implementer's sandbox cannot start the
  local Manager, run it before review (as MG9, MGCb).
- **Fold-backs** (§13.7): MC-MG16's table lacks the SKU lookup row (`user`, may wake: no); D28 reads "asleep" as
  including "a wake flow is running"; §11's phone routes gain `GET /items/sku`.
- **Trace:** every row cites a 05B/09D rule or a §13 choice; every 05B House SKU point (1–5), "Where it shows" (Mac,
  phone) and the M29 addendum has rows (§13.6 table).
