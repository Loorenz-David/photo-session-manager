---
plan: settings
role: plan
round: 1
date: 2026-12-09
---
# Plan the Settings kit and view assistant track (book 08E) — kit, shell, assistant, Measurements, Views, drawing by example

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager` (the main checkout, branch
`feature/corrections-e13` now; the build will run on a new branch `feature/settings-kit` cut from it after
CR36_lines_across_and_sums is approved — the orchestrator cuts it; you only write documents). CR36 may be building in
this tree while you plan: read code, never edit it. The build runs unattended after you: every plan must be executable
without a question; anything the book leaves open is a **Delegated choice** or an implementer **Assumption**, never a
card, unless it is a material semantic change.

## Gate and read order
Gate: `docs/intention/book/08E_view_assistant_and_settings_kit.md` reads **RATIFIED** (owner 2026-12-09, changelog
E20–E21). No separate mechanism-inventory session: your master plan's contracts section deepens MC-VA1…MC-VA6 to
contract grade, as `master_plan_illustrator.md` did for 08D. Record that as a process delta.

Read, in order:
1. `docs/process/flow.md` (process authority; **§10 milestones of units** applies), `docs/guide/README.md`,
   `02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md`.
2. `docs/intention/book/08E_view_assistant_and_settings_kit.md`, **all of it** (VA-D1…VA-D20, MC-VA1…MC-VA6, the
   scope ladder §5, M-VA1…M-VA3).
3. What 08E builds on: `08D_dimension_illustrator.md` (§4–§9, MC-DI1…MC-DI5, §16–§21: guide sets, Place points,
   decimal lengths and lists, repeated parts, export shape, Across/Outside, sum lines), `08A_research_agent.md` §9
   (calls, cost caps, spending), `08B_research_contracts.md` (MC-A8 cost, MC-A9 call record and secrets),
   `10G_shooting_templates.md` (shots, example photos, sets), `11_architecture_and_packaging.md` (E14 rule 7: every
   window read through the one TanStack Query client; E15 query plans).
4. **The design (authority for what is shown, where, the words, tokens, motion):**
   `claude_design/settings_views/design_handoff_settings_dimensions_views/` — `README.md` (all of it), `SETTINGS_KIT.md`,
   `View Setup.dc.html` + `support.js` (behaviour: `propose()`, `dimEl()`, `eff()`; read, do not port line for line),
   `reference/`; a render at `claude_design/settings_views/prototype_render_1320x771.png`. The folder is local (the
   repo ignores `claude_design/`): cite paths, never copy it into tracked files. 08E VA-D8 lists the owner's
   adaptations (shot pickers show the photo; Drawing / Shot switch on the canvas) — they win over the design.
   Also `claude_design/COMPONENTS.md`, `claude_design/NOTES.md`, `claude_design/tokens/tokens.css` (and the app's
   `apps/desktop/src/styles/tokens.css`).
5. Evidence: `docs/intention/evidence/view_assistant_transfer_test.md` (+ `design/08E_example_transfer_sheet.png`):
   the example call's request shape, schema, efforts, tokens; scripts in `tools/spikes/view_assistant/`.
   `docs/intention/evidence/design/08E_view_assistant_functional_brief.md`.
6. Code to read before writing a row that touches it: `apps/desktop/src/features/settings/` (all sections,
   `SettingsPage.tsx`, `SettingsNav.tsx`, `DimensionsSection.tsx`, `DimensionLineEditor.tsx`, `GuideSetBar.tsx`,
   `IllustratorSection.tsx`, `TemplatesSection.tsx`), `apps/desktop/src/lib/query/` (the one query client, keys,
   reads), `apps/desktop/src/components/ui/` (shadcn), the app shell and routing (`apps/desktop/src/App.tsx` or
   equivalent), `crates/research/src/illustrator/` (run, place, actions, trigger, config, files, images), 
   `crates/illustrate/src/` (lines, layer, compose, spots, ports), `crates/core/src/domain/dimension_guide.rs`,
   `crates/core/src/mechanisms/dimension_guide.rs`, `crates/core/src/services/dimension_guide.rs`,
   `crates/infra/src/sqlite/guide.rs`, `apps/desktop/src-tauri/src/commands/` (guide, illustrator, templates, settings).

## Owner constraints for this plan
- **Milestones** follow 08E §5 (VA1 kit and shell → VA2 Measurements → VA3 Views by hand → VA4 the setup agent → VA5
  drawing by example), strictly sequential, each one runner phase made of units ≤ 8 criteria, a `CHECKPOINT (not
  approved):` commit per unit, one review and one fix budget per milestone, one narrative each; ordered so a run that
  stops part-way leaves something usable. You may split a milestone that is too big (say why); keep the order.
- **Implementers (owner 2026-12-09: "fable is good at building ui so we might want to use it for this"):**
  `implementer: fable` on the UI milestones (VA1, VA2, VA3, and the screen part of VA4); the runner's default (Codex)
  on backend milestones (VA5, and the agent call of VA4). If VA4 mixes both, split it into a backend milestone and a
  screen milestone. Backend a screen milestone needs and an earlier milestone did not provide is added there.
- **Projection off. `difficulty: high`** where a milestone wires several crates or carries a silent-failure mechanism
  (the rule choice of VA-D12, the example call, autosave/undo over the guide store).
- **Tests (flow §4):** one behaviour test per criterion row at its boundary (vitest + Testing Library for screens;
  Rust suites for calls, storage and the `example` rule); fakes replay recorded answers (record the live-test answers
  as fixtures under the illustrator fixtures; never hand-edit them); no test calls OpenAI or Shopify. Layout rows at
  924×640 (no horizontal overflow, nothing clipped) are checked by a test that measures the rendered layout or by the
  reviewer's run of the app — say which.
- **Kit rules** (design README "Read this first", `SETTINGS_KIT.md`): shared components, no page-local variants, one
  primary per context, no Save buttons, the assistant mounted once at the shell. Every window read goes through the
  one query client (11 E14). The old Dimensions section and line editor are removed in the milestone that replaces
  them (VA-D19), with their tests re-derived or retired (name them).
- **Guide:** each milestone updates `docs/guide/` for what it changes (02, 04, 03 if a rule is added).
- **Manual try-out** per milestone in plain steps on the work Mac, for the owner. Paid actions name their cost.

## Write
- `docs/implementation/master_plan_settings.md` (thin: goal, sources of truth, standing rules by reference to flow §10
  with the deltas above, naming registry (kit component names exactly as the design), **contracts section deepening
  MC-VA1…MC-VA6** and any further load-bearing mechanism you find (e.g. the rule-choice tolerance of VA-D12, the
  sample-values read of VA-D14, the undo stack over the guide store), environment topology verified by running the
  commands, tracker, sequencing).
- `docs/implementation/phases_settings.txt` (header comments in the style of `phases_illustrator.txt`, then the
  milestone ids in order, e.g. `VA1_kit_and_shell`).
- One plan per milestone `docs/implementation/plans/VA<n>_*.md` with frontmatter `phase`, `title`, `difficulty`,
  `projection: no`, `depends_on` (VA1 depends on `CR36_lines_across_and_sums`), `implementer: fable` where it
  applies; units with criteria tables (row id, boundary, input, exact outcome, trace to VA-D*/MC-VA*/M-VA*), Core
  mechanisms, Files expected to change, Delegated choices, Manual try-out, empty Review log.
- One narrative draft per milestone in `docs/implementation/narratives/` in the style of
  `narratives/CR35_export_shape.md`.
- The handoff `docs/implementation/handoffs/reviewer/handoff_settings_plan_r1.md` (frontmatter `plan: settings`,
  `role: plan`, `round: 1`, `state`, `date`, `actor`): files written, the phase map in five plain lines per milestone
  (what it builds, what the owner can try after it), estimated size, process deltas, `⚠ OWNER DECISIONS REQUIRED (n)`
  (expected 0).

Every path or symbol you cite must exist or be marked new; every count is derived. Do not restate product semantics;
cite 08E sections. Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_settings_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
