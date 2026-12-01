---
plan: corrections
role: plan
round: 9
date: 2026-12-01
---
# Plan the shutter first, framing on the quick picture, the shop's values, the instant review page and the publisher's rules (changelog D28) — two or three milestones

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR14 are APPROVED (`docs/implementation/STATUS_corrections.md`). CR12–CR14 built fewer trips, instant phone actions
(pending layer, request ids, contracts SY, RQ, PL) and the quick picture (QP1–QP8) — `plans/CR12_…`, `CR13_…`,
`CR14_quick_picture.md`, their backlogs in `backlog_corrections/`. The owner tried the CR14 build in real work. Read the
book entries written from the owner's words, they are the contract: `docs/intention/book/10J_live_preview.md` row
**LV-D24**, `10G_shooting_templates.md` **§13**, `08A_research_agent.md` **§7 amendment 2026-12-01**,
`08C_publication_writer.md` **§6 and §7 amendments 2026-12-01**, `09_integrations.md` Shopify adapter **amendment
2026-12-01**, changelog **D28**. Process: `docs/process/flow.md` §10, §4, §7A.

## Causes found by the orchestrator (verify each before writing rows)
1. **Mac does not show the quick picture.** Quick files live at `paths.quick()` = `<root>/quick`
   (`crates/infra/src/paths.rs:65`); the Mac's asset protocol allows only `previews` and `templates`
   (`apps/desktop/src-tauri/src/lib.rs` ~:3591–3595). `StageImage.tsx`, `PhotoTile.tsx`, `ContainerGrid.tsx` (CR14) load
   `previewUrl(quick_preview_path)` → blocked silently. Also check the Mac's `incoming` view is refreshed after
   `quick.kept` (events are held and emitted after keeping in `camera_ledger.rs` ~:596–633; confirm the Mac's template
   view re-reads on one of them).
2. **No framing until the file arrives.** CR14 opened framing only once the photo row exists. LV-D24 (4): framing opens on
   the quick picture at once on phone and Mac; the framing set there becomes the photo's when it arrives (≈10 s later in
   the log, 90 % within 12 s). Design how a composition is held before the photo row exists (on the exposure / bound
   shot, additive schema only) and carried to the photo on arrival, including a late match, a retake, a file that never
   comes (QP bounds), and the phone's pending layer (PL; prediction parity `prediction_cases.json`).
3. **Shutter late.** Log (camera side): request → exposed ≈0.55–0.65 s, of which the capture's own autofocus half-press
   ≈0.33 s (1.04 s once, `af_result=not_focused`). Phone side: `PhoneApp.tsx` ~:226–240 sends a pending action only when
   none is in flight, so a capture waits behind any action awaiting its answer; on the Mac every action holds the
   pairing's turn (`routes.rs` `action()` ~:268–330, `shared.requests.turn`) and its answer runs `with_session` (the full
   session view). `/api/phone/v1/session` took 0.6 s on average, >1 s 134 times out of 565, max 3.1 s; one capture POST
   1.2 s. Decided (LV-D24 (1), (2), (5), (6)): the shutter is sent at once (not queued behind other pending actions,
   still idempotent by request id, still shown in the pending layer), does not wait for the pairing's turn, the camera
   command is issued before any session is built, and the answer does not wait for a session; no capture autofocus when
   a tap-to-focus succeeded in the last 10 s (`focus.result outcome=Focused`; the capture's `af` flag; also the Mac's
   own shutter if it shares the path — say); make the session answer fast (measure where the 0.6 s goes first — store
   reads, effective template, rules, file checks — and fix that cause; a cache keyed by the session revision is one
   option; keep SY's contract); add the phone's tap time to the capture request and log `tap_to_mac_ms` (state the
   clock rule: the phone clock offset if one exists in `phone/clock.rs`, else the phone-side wait measured on the phone).
   Fold the CR14 backlog item "the shutter waits behind an action already on its way".
4. **Template editor arrow keys** (10G §13): reuse the session reframe's key handling (find it in the workspace
   reframe/crop editor) on `TemplatesSection.tsx` / `TemplateExample.tsx` cards; same keys, steps and limits; saved like
   a drag (mind CR7's `useZoomDraft` timing).
5. **A picked product brings its values** (09 amendment; Explore findings, verify): `ItemsService::adopt`
   (`crates/core/src/services/items.rs` ~:191–224) stores only sku/barcode/type/title; `refresh` (~:294–312) only the type;
   shop values are read only by `readShopValues` in `FormDialog.tsx` ~:206 → `read_integration_values`/`apply_remote`
   (`crates/core/src/services/attributes.rs` ~:1340–1453). `NewSessionDialog.tsx` `proceed()` ~:170–181 then reads local
   `form_get` → empty fields; set conditions (`template_rules.rs`) see the same. `apply_remote` skips Human/non-live
   and **Ai-provenance** rows (~:1415–1417), so a field with an AI proposal never gets the shop's value. Decide the
   precedence rule carefully (owner decisions in review stay final, HW3; an undecided AI proposal must not hide a shop
   value; a value the person typed in the session step wins) and state it in a contract.
   Research (08A §7 amendment (b)): `ai_prior` comes from local rows (`crates/research/src/writes.rs` ~:232–236,
   `rules/write_table.rs` ~:61–62); re-read the linked item's shop values once before a run, best-effort; a shop value
   arriving while a proposal is open becomes its "before". **Barcode:** shop search `item_search`/`search_query`
   (`crates/integrations/src/commerce/shopify/adapter.rs` ~:822–825, ~:951–987, exact-SKU filter ~:963) — verify
   `productVariants` query syntax for `barcode:` against `docs/reference` or the pinned schema notes without network;
   local `search_local` (`items.rs` ~:54–56).
6. **Instant AI review page** (08A §7 amendment (a)): find the review page's action buttons (Mac,
   `apps/desktop/src/features/…` review / research panel) and their services; apply the phone's principle on the Mac:
   result shown at the tap, work in order in the background, refusal undone quietly with a reason; nothing waits on a
   full reload. Reuse what exists (Mac has no pending layer yet — keep it small and local to the page, or a shared
   hook; say which).
7. **Publisher rules** (08C §6 and §7 amendments). Postcheck `crates/research/src/writer/postcheck.rs`: `damage_terms`
   (~:433–473) takes words from the label (American spelling) → add near words and British spellings per field kind in
   both languages; the `Damage` hit (~:686–705) goes back to the writer once (like the length hits, `run.rs`
   regeneration), then a `note` finding, never a question; default mode of `missing_in_text` → `note`
   (`writer/config.rs` ~:104, ~:503; settings stored by the owner: check whether a stored default copy keeps "ask" — the
   owner never changed settings or the instruction: an unchanged stored default must follow the new default; state how).
   "One question per thing": a question whose keys overlap an answered question's keys is not asked (filter in
   `run.rs` near the question cap ~:1046, plus the instruction). Instruction `writer/defaults.rs` EN and SV: the four
   company rules of the §7 amendment, short, in the guide's style; same "unchanged default follows" rule.
   Bump the instruction version if one exists.

## Constraints
- **Two or three milestones**, ordered by the owner's priority: e.g. CR15 = shutter first + no second focus + Mac quick
  picture + framing on the quick picture + faster answers + tap-time log; CR16 = shop values at pick + research re-read
  + barcode + instant review page + publisher rules + template arrow keys (or split CR17 if CR16 is too big). Ids
  `CR15_…` (`depends_on: [CR14_quick_picture]`), then `CR16_…`(, `CR17_…`). Projection off; ordered units; ≤ 8 criteria
  per unit. Implementer: Claude (`PSM_IMPLEMENTER=claude`).
- Additive schema only (`crates/infra/src/sqlite/ensure.rs`, no numbered migration; older zips must still open the data).
- Behaviour tests at boundaries: testkit suite (framing before arrival carried to the photo, late match, retake, no
  file; capture without autofocus after a recent focus; session answer cost bounded — a test that counts the reads or
  asserts the cache is used, not wall time; adopt reads shop values with a fake shop adapter; apply_remote precedence
  rows; research run sees fresh shop values; postcheck words and the regenerate-then-note path; answered-question
  filter; an old database), the phone server's test client (shutter not waiting for the turn; answer without session),
  vitest for the phone (shutter overtakes a pending action; framing on a quick picture) and the Mac (quick picture shown
  through an allowed URL — assert the scope list includes the quick folder in a Rust test of the scope setup; framing on
  a quick picture; template arrow keys; instant review buttons and a refusal undone; barcode in New session). No camera,
  phone, Capture One, Shopify, OpenAI or network in the suite.
- Keep it simple, the owner's style; no design prototype.
- Format as `plans/CR14_quick_picture.md`. Manual try-out in owner words per milestone (a real wireless session: tap to
  focus then shutter right after a shot change; crop on the quick picture on phone and Mac before the real picture
  lands; a table whose extension quantity is filled in Shopify; search by a barcode; AI review buttons; a writer run on
  a reupholstered chair and a cane chair).
- Guide updates (flow §7A): `02_architecture.md` (shutter lane; composition before arrival; shop read at pick),
  `03_rules_and_principles.md` if a rule changes (value precedence shop vs AI vs person), `04_change_impact.md` (asset
  scope ↔ new file folders; capture AF ↔ focus; apply_remote precedence ↔ research priors; writer instruction ↔
  postcheck words), `05_working.md` (new/changed log lines: tap time, capture `af` skip, shop read at pick, writer
  regenerate on damage). Amend master plan contracts (dated, citing LV-D24 / D28): QP (framing before arrival), PL
  (capture lane), SY (answers), a short contract for shop values at pick and their precedence, and the writer's
  safeguard change.
- Planner lessons from earlier reviews: search every component that renders a changed element (quick picture readers
  on the Mac: stage, tile, container grid, compare, any other); count fixtures by type; write rules a predictor
  depends on into the contract before the rows that use them; the asset scope is not visible to vitest — require a
  Rust-side test.

## Write
- `docs/implementation/plans/CR15_….md`, `CR16_….md` (and `CR17_….md` if split); append to
  `docs/implementation/phases_corrections.txt`; amend `docs/implementation/master_plan_corrections.md` (names,
  contracts, tracker, sequencing).
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r9.md` (as r8), the milestones in plain
  words, `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap the book entries leave open.
Commit nothing. Change no code. Do not edit the book.
