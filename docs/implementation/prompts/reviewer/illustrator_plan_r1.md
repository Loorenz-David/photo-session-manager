---
plan: illustrator
role: plan
round: 1
date: 2026-12-06
---
# Plan the dimension illustrator track (book 08D) — engine, guide, runs, screens, publish

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-illustrator` (git worktree, branch
`feature/illustrator`; never touch the `main` checkout, other worktrees, `docs/implementation/STATUS.md` or other
tracks' files). The build runs **unattended overnight** right after you (owner 2026-12-06): every plan must be
executable without a question; anything the book leaves open is a **Delegated choice** or an implementer
**Assumption**, never a card, unless it is a material semantic change.

## Gate and read order
Gate: `docs/intention/book/08D_dimension_illustrator.md` reads **RATIFIED** (owner 2026-12-06, changelog E8). There
is **no separate mechanism-inventory session** for this track: your master plan's contracts section deepens 08D's
MC-DI1…MC-DI5 to contract grade, as `master_plan_writer.md` §5 and `master_plan_live.md` did. Record that as a
process delta.

Read, in order:
1. `docs/process/flow.md` — process authority, wins over your doctrine. **§10 (milestones of units) applies to this
   track.** Also `docs/guide/README.md`, `02_architecture.md` (§Research, §Publish, §Shooting templates, §Storage),
   `03_rules_and_principles.md`, `04_change_impact.md`.
2. `docs/intention/book/08D_dimension_illustrator.md`, **all of it** (HD1–HD7, §5 settings and line rules including
   `spots`, **straight/aligned** direction and flip, detail views, §6 workflow, §7 screens, §8 Keep as guide, §9
   ownership, §10 publish, §11 architecture and dependencies, MC-DI1…MC-DI5, M-DI1…M-DI7, §15, changelog E1–E8).
3. What 08D builds on or amends: `08A_research_agent.md` §4–§5 and §9 (cost caps), `08B_research_contracts.md`
   (MC-A5 research images, MC-A6 run start and queue, MC-A7 units and resume, MC-A8 cost, MC-A9 call record and
   secrets), `08C_publication_writer.md` (a second assistant living inside `crates/research` as `writer/` — the
   precedent for `crates/research/src/illustrator/`), `09A_shopify_credentials_and_condition_field.md` (MC-24 and the
   amended M30), `07A_publish_contracts.md` MC-14 (damage report: the pattern for the drawings' file list),
   `10G_shooting_templates.md` (containers; the E8 note), `10F_storage_and_retention.md` (session retention vs kept
   reference drawings), `05A_mechanism_contracts.md` MC-9 (dimension values `{value, unit}`), `10I_measuring_tape.md`
   (only the note: the measuring order is the guide's order; build no tape UI).
4. Evidence: `docs/intention/evidence/dimension_illustrator_spike.md` (S1–S4, Live test, Detail views, Aligned lines:
   real request shapes, refusals, token counts, prices, what failed).
5. **Screens:** `docs/intention/evidence/design/08D_dimension_illustrator.html` is the design authority for what is
   shown, where, and the words (committed; tokens from `apps/desktop/src/styles/tokens.css`). The jpg sheets beside it
   show the drawings' look.
6. **Starting code, not production:** `tools/spikes/dimension_illustrator/` (README there): Apple Vision cutout through
   `objc2-vision` (`src/vision.rs`), the colour clean-up, extent/gap rules, resvg line layer, lossless WebP, IoU,
   `detail.py` (spots, straight and aligned lines, label halo), `style.sh` / `compare.py` / `points.py` (the three
   provider request shapes, live-verified).
7. **Fixtures (recorded, never hand-edited):** `crates/illustrate/fixtures/` (README there): 15 owner photos, 15 styled
   drawings, `expected.json`, recorded style / check / spots answers (incl. the tampered drawing). Font:
   `crates/illustrate/assets/fonts/` (Inter, OFL). The crates `objc2-vision 0.3.2`, `objc2-core-video 0.3.2`,
   `imageproc 0.27`, `resvg 0.50`, `usvg 0.50`, `tiny-skia 0.12` are already in the local cargo cache (sessions may run
   without network); use exactly these.
8. Code to read before writing a row that touches it: `crates/research/src/{gateway.rs, ports.rs, images.rs,
   config.rs, domain.rs, runs.rs, job.rs, store.rs, schema.rs, adapters/openai/, writer/}`,
   `crates/core/src/domain/{template.rs, photo.rs, attribute.rs}`, `crates/core/src/services/{template_placement.rs,
   publish.rs, attributes.rs}`, `crates/integrations/src/{lib.rs, commerce/shopify/}`,
   `apps/desktop/src-tauri/src/commands/{research.rs, writer.rs, templates.rs, publish.rs, settings.rs}`,
   `apps/desktop/src/features/{workspace, settings, publish}/`.

## Owner constraints for this plan
- **Four milestones** (flow §10: one runner phase each, made of units ≤ 8 criteria, a `CHECKPOINT (not approved):`
  commit per unit, one review and one fix budget per milestone, one narrative each), **sequential**, ordered so a night
  that stops part-way leaves something usable and tryable:
  - **ID1 — the engine** `crates/illustrate` (package `psm-illustrate`, no Session Manager dependency, HD7): cut-out port
    + Apple Vision adapter + fake; clearing a drawing's white background (edge-connected and enclosed pure-white
    regions); line rules `extent`, `gap` (outermost default), `spots` (named spots / floor) with straight and aligned
    direction, flip, rows, label halo; line layer as SVG rendered with resvg and the embedded font; colour reduction
    and lossless WebP; the gross-shape backstop (IoU < 0.5); the three provider-facing **ports and shapes** (style,
    check, spots) with no provider in the crate; a CLI `psm-illustrate` (image + view spec + values → WebP + report).
    Tests only in the crate; app suite not run (flow §10).
  - **ID2 — the guide, runs and a simple strip:** Dimension guide and illustrations in core (domain, tables, store,
    files, retention, kept reference drawings), the assistant `crates/research/src/illustrator/` (trigger on a view
    source's preview ready + quiet period, MC-DI5 run life on the research runner, style → clear → check → one retry
    with findings → spots → lines → WebP, the correction run for Send back, line-layer redraw on value change with
    zero calls, out of date on source change), the OpenAI adapter's image-edit call and the check and spots calls
    through `CallGateway` (record, cost with a price-table row for the image model from the evidence, day cap,
    export), the `illustrator` settings slot, commands and `AppEvent`, and a **simple Dimensions strip** (cards with
    state, the drawing, Approve / Remove / Redraw) so the owner can try it in the morning. Fakes replay the recorded
    fixtures; no live call in any test.
  - **ID3 — the screens** (`implementer: fable`, owner 2026-12-06): Settings → Dimensions (guide per item type,
    dimensions list = measuring order, views incl. detail views, line editor on the example with rule, side,
    direction straight/aligned, flip, rows), Settings → Illustrator (and the drawings field beside the condition-photos
    field in Shop), the full strip with every state and action of 08D §7.1, Place points **on the drawing** with the
    photo one tap away, Send back popover with the daily counter, Keep as guide with the replace dialog. Backend
    missing for a screen is added here only if ID2 did not provide it.
  - **ID4 — publish:** `integration.dimension_illustrations_key`, schema mapping to `media_list` group `dimensions`
    (M30 amended), the publish `update` step writing approved drawings in view order (role
    `attribute:<key>`, idempotent, resumable), unapproved / needs-check drawings left out with the confirmation line,
    health messages for a missing or wrong field, details-only publish of remote items, changed-after-publish marking.
    The test fields in the owner's store are `custom.test_illustration_*` (08D §15 item 4); tests use the fake commerce
    adapter only.
- Implementers: Codex by default (runner); `implementer: fable` on ID3 only. Projection off. `difficulty: high` where
  the milestone wires several crates (ID2, ID4) or carries a silent-failure mechanism.
- **Tests (flow §4):** one behaviour test per criterion row at its boundary; unit tests only for the core mechanisms
  you name (line rules, white clearing, MC-DI1 conversion, run-life rules, publish partition of drawings). Geometry
  rows assert against `fixtures/expected.json` within 1 %; check rows replay `responses/checks.json` including the
  tampered drawing; no test calls OpenAI, Shopify or Capture One. Apple Vision may run in the engine's adapter test on
  this Mac; every other test uses the fake cut-out.
- **Guide:** each milestone updates `docs/guide/` for what it changes (02 architecture rows for the new crate, module,
  tables, commands, events; 04 change impact; 03 if a hard rule is added), in the same milestone.
- **Manual try-out** per milestone in plain steps on this Mac, for the owner in the morning. ID2's try-out may use the
  real key (Settings → Research holds it) and costs about $0.07 per drawing; say so.

## Write
- `docs/implementation/master_plan_illustrator.md` (thin: goal, sources of truth, standing rules by reference to flow
  §10 with the deltas above, naming registry, **contracts section deepening MC-DI1…MC-DI5** and any further mechanism
  you find load-bearing, environment topology verified by running the commands, tracker, sequencing).
- `docs/implementation/phases_illustrator.txt` (the four milestone ids in order, e.g. `ID1_engine`).
- One plan per milestone `docs/implementation/plans/ID<n>_*.md` with frontmatter `phase`, `title`, `difficulty`,
  `projection: no`, `depends_on`, and `implementer: fable` on ID3; units with their criteria tables (row id,
  boundary, input, exact outcome, trace to M-DI* or MC-DI*), Core mechanisms, Files expected to change, Delegated
  choices, Manual try-out, empty Review log.
- The handoff at `docs/implementation/handoffs/reviewer/handoff_illustrator_plan_r1.md` (frontmatter `plan:
  illustrator`, `role: plan`, `round: 1`, `state`, `date`, `actor`): files written, the phase map in five plain lines
  per milestone (what it builds, what the owner can try after it), estimated size, process deltas,
  `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).

Every path or symbol you cite must exist or be marked new; every count is derived. Do not restate product semantics;
cite 08D sections. Commit nothing.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_illustrator_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
