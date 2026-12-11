---
phase: CR38_set_view_examples
title: A set's own view gets its example drawing — a view a set adds is resolved like an Original view everywhere the Settings Views page and its assistant read it (its guide is its set's, its shot's photo is the one that set shows: the set's own photo of a type shot, else the Original's, or the photo of a shot the set added); making, using and offering example drawings, the lines on the example, As published, Try on, a drawn line's confirmation and the assistant work in a set; a shot with no photo says so in words; nothing changes for an Original view on an Original shot
difficulty: medium
projection: no
depends_on: [CR37_nothing_to_draw]
blocked_on: none
---
# CR38 — A set's own view gets its example drawing (a defect; no book change)

**Tracker:** APPROVED (2026-12-10, opus: review r1 APPROVED_WITH_NOTES; perimeter = the 14 declared paths (`e96d83e8`) + the orchestrator's unused-import line (`e2254659`); Review-mode commands all green (engine cr38_/va3a_ 54, core `services::dimension_guide` 0 matching, UI cr38 + va3b_new_view 8), `cargo fmt --check` clean; all 20 rows have a boundary test that fails on a wrong outcome; Review-mode reading checks hold; H1–H8 hold; 4 notes in `backlog_corrections/CR38_set_view_examples.md`.)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/CR37_nothing_to_draw.md`: APPROVED on branch `feature/settings-kit`.)

## Goal
`master_plan_corrections.md` §5 **VS** (VS1–VS5): one way from a view (an Original view or a set's own) to its guide
(VS1) and to its shot's photo (VS2); every Settings reader of a view goes through them (VS3); the free sources and "Use
a drawing" work on a set's view (VS4); a shot with no photo says so in words (VS5); the guide.
**Not here:** the example call, its prices and its log line (unchanged; a set's view writes the same `view_setup.example`
line); the piece's drawings in sessions (they already read the session's effective guide, GS.6); the guide's storage
and the shooting templates (no schema change); the reference drawing's render (`reference_render`, not used by the
window); an Original view whose shot a set changed to its own photo keeps today's sources (VS4 (d)).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 1 unit. After the unit, run its **Unit test commands**, then make a `CHECKPOINT (not approved):`
commit of the unit's paths.
- **Row ids** are `CR38·C<n>(<row>)`. Tests are named after their row (`cr38_c1a_<slug>`).
- **Open details:** `master_plan_corrections.md` §5 **VS**, §4.33, §6 v24, §8 v24; `master_plan_settings.md` §5 EX
  (EX.2, EX.4), TO, DR, SC; `master_plan_illustrator.md` §5 GS (GS.2–GS.4); §5 **OP** (CR20); then the smallest option.
  Record each under **Assumptions** in the Review log.
- §3's Perimeter rule applies. Existing suites stay green unchanged, except these **declared additions** (each listed
  in the handoff): every `impl Store` test double (if any outside `crates/infra`) gains `dimension_guide_set_of_view`;
  an existing test that pinned the private name `draft_guide` (none found by planning) is renamed with it. Any other
  re-derived test is named in the handoff with the reason.
- **CR32's plan check judges every new statement** (`cr32_query_plans`): `set_of_view` reads `dimension_guide_set_views`
  by its primary key; `example_sources`' queries read the two view tables by `container_id` as today's does. Nothing is
  added to its lists.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR38_set_view_examples.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key: the
  unit is Rust (one store read, one service function, the research lookups) with one refusal's words in the window.
  **`difficulty: medium`:** the change is one lookup used in a dozen places; each place fails loudly today (`not_found`,
  "no example photo"); the silent risk is the wrong photo (a set's view drawn from the Original's photo, or the
  reverse), which C1 (c)–(d) pin by deleting the photo that must not be used.
- **Never in the suite:** the network, Capture One, the shop, a real model. The research harness's fakes
  (`crates/research/tests/engine/harness.rs`; `id2_runs.rs` `ill()`, `style`, `check`).
- **The fixtures** (research rows, `s = ill()` of `id2_runs.rs`; `TYPE` = `id2_runs::TYPE`):
  - **`photo(path, colour)`** = an RGB PNG of 640×480 in one colour written at `path` (as `va3a_example.rs`
    `with_photo_of` writes it); **the Original's photo** = `with_photo_of`'s (copied into the new file):
    `TemplatesService::container_example_set(s.containers[0], <photo>)`.
  - **`set`** = `TemplateRulesService::new(store, clock, &ImageOpsImpl, <root>/templates, Some("shopify")).rule_add(<the
    TYPE template id>)[0].id` (as `va3a_setup_reads.rs` `va3b_carried5`); **`other`** = a second `rule_add`.
  - **`set_view(shot)`** = `DimensionGuideService::set_view_add(set, "flat front", Some(shot), None)`'s guide view named
    `flat front` (its id ≥ 2^40).
  - **`added(photo)`** = `TemplateRulesService::rule_shot_add(set, photo)`'s new added shot id (≥ 2^40); `added(None)`
    has no file.
  - **`own photo`** = `TemplateRulesService::rule_type_example_set(set, s.containers[0], <photo>)` (OP: the set's own
    photo of the type shot).
  - **`ready(view, shot)`** = `s.style(drawing("sideboard_front"))`, `s.check("check:1", "sideboard_front")`,
    `example_begin(view, shot)` then `example_finish(view, shot)` (as `va3a_example.rs` `ready`, with the view and shot
    as arguments).
  - **`file of(shot)`** = the file the template rows name for that shot: `template_containers.example_file`,
    `template_rule_changes.example_file` or `template_rule_shots.example_file`, under `<root>/templates/<template id>/`.
  - **the log** = `va3a_example.rs` `logged` (copied).
  - **"no call"** = `SELECT COUNT(*) FROM research_calls` unchanged and no new `trigger='setup'` run.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The view's guide and the shot's photo for a set's view (VS1–VS2), every reader on them (VS3), the sources and Use (VS4), the words for a shot with no photo (VS5); the guide | 6 | 20 | yes (core service and port, infra read, research setup, desktop command, window Views page, guide) |
| **Total** | | **6** | **20** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §5 **VS**, §4.33, §6 v24, §8 v24, the v24 notes; §5 **OP** (a set's own photo).
- `master_plan_settings.md` §5 EX (EX.2–EX.5), TO, DR (DR.4–DR.5), SC; `master_plan_illustrator.md` §5 GS (GS.2–GS.4).
- Code: `crates/research/src/illustrator/setup.rs` (`example_guide` ~547, `example_view_mask` ~570, `lines_on_example`
  ~600, `rule_for` ~704, `line_move` ~719, `published` ~792, `example_render` ~916, `setup_render` ~947, `example_photo`
  ~1017, `example_begin` ~1039, `example_finish` ~1150, `example_sources` ~1250, `example_use` ~1285,
  `setup_finish_inner` ~1422, `setup_fix` ~1649, `try_candidates` ~1743, `try_on` ~1771);
  `crates/core/src/services/dimension_guide.rs` (`draft_guide` ~25, `owner` ~423, `valid_source` ~429, `set_context`
  ~454, `set_get` ~490, `set_valid_source` ~529, `set_view_add` ~643); `crates/core/src/ports/store.rs`
  (`dimension_guide_owner` ~374); `crates/infra/src/sqlite/guide.rs` (`owner` ~262) and `store.rs` (its impl ~3116);
  `crates/core/src/mechanisms/template.rs` (`effective` ~276, `entry_container`); `crates/core/src/services/
  template_rules.rs` (`file_path` ~260, `rule_type_example_set` ~676, `rule_shot_add` ~742);
  `apps/desktop/src-tauri/src/commands/view_setup.rs` (`view_example_make` ~407, `view_draft_confirm` ~710);
  `apps/desktop/src/features/settings/dimensions/{ViewsPage.tsx (change ~315, makeExample ~352, create ~368), words.ts
  (exampleReason ~139)}`.
- Tests to copy from: `crates/research/tests/engine/va3a_example.rs` (`with_photo_of`, `ready`, `logged`,
  `setup_runs`, `sources_fixture`, `va3a_c7a`, `va3a_c8b`, `va3a_c9a`, `va3a_c9b`), `va3a_setup_reads.rs`
  (`va3b_carried5`: a rule and a set's view update); `crates/testkit/tests/suite/illustrator/ic2_sets.rs`
  (`set_view_add`, `rule_shot_add`); `apps/desktop/src/features/settings/__tests__/{va3b_new_view.test.tsx (va3b_c2c),
  va3b_fixture.tsx, va3b_mocks.ts}`.

## What planning found (verified in code on this branch, 2026-12-10, HEAD 5c2e3585)
- **Why nothing happened.** `example_begin` → `example_photo` (`setup.rs` ~1017) joins `dimension_guide_views` with
  `template_containers`; a set's view lives in `dimension_guide_set_views` (ids from `GUIDE_SET_ID_BASE`), so the join
  finds no row and the begin refuses "the shot has no example photo". The same join misses a shot a set added
  (`template_rule_shots`) for any view, and ignores a set's own photo of a type shot (`template_rule_changes.
  example_file`, OP), so a set's view on a type shot would be drawn from the Original's photo even once found.
- **Every other reader fails too.** `example_guide` (~547) asks `store.dimension_guide_owner(View, id)`, which reads
  `dimension_guide_views` only (`infra/src/sqlite/guide.rs` `owner` ~262; the port's only impl). With `set_id = None`
  a set's view is `NotFound("guide View <id>")`; with `Some(set)` the item type lookup fails first. Callers:
  `lines_on_example`, `rule_for`, `line_move`, `published` (As published), `example_render`, `setup_render`,
  `example_view_mask`, `example_outline`, the assistant (`setup_finish_inner`, `setup_fix`), `try_candidates`, `try_on`.
  The desktop command `view_draft_confirm` (~710) repeats the same owner lookup (~722, ~731) before `draft_confirm`.
- **The core already knows the answer for drafts.** `DimensionGuideService::draft_guide` (~25) returns the set's
  effective guide when it is given the set (`set_context` + `set_get`) and checks the view is in it; it is private, and
  with `None` it uses `owner`. VS1 makes it public as `view_guide` and teaches `None` the view's home set.
- **The shot's photo already has one rule.** `mechanisms::template::effective(template, Some(rule))` merges OP's own
  photo into a type shot (`entry_container`) and lists the rule's added shots with their files; `set_valid_source`
  (~529) uses it to check a set's view's shot. `TemplateRulesService::file_path` (~260) is the folder layout
  (`<templates>/<template id>/<file>`) that `example_photo` already builds by hand.
- **Sources.** `example_sources` (~1250) finds the reference by `dimension_guide_views v ON v.container_id` and the
  pieces by `dimension_guide_views v CROSS JOIN illustrations`; `example_use` (~1285) reads `SELECT item_type FROM
  dimension_guide_views`. A set's view's reference (written by `keep_as_guide` by the illustration's `view_id`,
  `actions.rs` ~1600) and its pieces are not found.
- **The window.** `makeExample` (`ViewsPage.tsx` ~352) runs in its own `change`; a refused `viewExampleMake` goes to
  `fail` (~327) and the alert shows the command's text (`invalid_value: the shot has no example photo`), which is not
  the owner's words. In the create flow the example is made after `at.moveTo` (~376), so an alert set by `makeExample`
  is not cleared by the move's `leave()`.
- **The refusal's text is pinned.** `va3a_c8b` asserts `invalid_value: the shot has no example photo`; VS2 (f) keeps it.

## Unit 1 — A set's own view, everywhere the Views page reads it

**Unit id:** `CR38·U1` · **Rows:** CR38·C1–C6 · **Changes app files:** yes

### Goal
VS1–VS5: `view_guide` and `dimension_guide_set_of_view`; `example_photo` from the guide's template (a set's effective
shots, an Original view's containers then the rules' added shots); `example_guide` and `view_draft_confirm` through
`view_guide`; the sources and Use on a set's view; the words for a shot with no photo.

### Files
New: `crates/research/tests/engine/cr38_set_view_examples.rs` (and `mod cr38_set_view_examples;` in
`crates/research/tests/engine/main.rs`), `apps/desktop/src/features/settings/__tests__/cr38_set_view_example.test.tsx`.
Edited: `crates/core/src/ports/store.rs`, `crates/core/src/services/dimension_guide.rs`,
`crates/infra/src/sqlite/{guide.rs, store.rs}`, `crates/research/src/illustrator/setup.rs`,
`apps/desktop/src-tauri/src/commands/view_setup.rs`, `apps/desktop/src/features/settings/dimensions/{ViewsPage.tsx,
words.ts}`, the guide files below, the declared test lines of "How to work this plan".

### Core mechanisms
- `DimensionGuideService::view_guide` (VS1 (b)) — C5 (input → output on the real service over the harness store).

### Ordered tasks
1. Port and infra (§4.33): `Store::dimension_guide_set_of_view`; `guide::set_of_view` (`SELECT set_id FROM
   dimension_guide_set_views WHERE id=?1`); the `SqliteStore` impl.
2. Core (VS1): `draft_guide` → public `view_guide` with the home set for `None`; its callers renamed.
3. Research (VS1–VS4): `example_guide` = `view_guide`; `example_photo` per VS2 (the set's `Rule` through the store as
   `set_context` reads it, or `set_context` made `pub(crate)`-visible through a public wrapper: a delegated choice;
   `mechanisms::template::effective` for a set's view; the template's containers, then every rule's `added`, for an
   Original view); `example_sources` and `example_use` per VS4.
4. Desktop (VS3): `view_draft_confirm` reads the guide with `service.view_guide(row.view_id, row.set_id)` (no
   `dimension_guide_owner` left in the command).
5. Window (VS5, §6 v24): `NO_SHOT_PHOTO` and its words in `exampleReason`; `makeExample` catches that refusal, sets the
   alert and returns `null`.
6. Tests (C1–C6); the guide.

### Criteria (6 criteria, 20 rows)
Boundary for C1–C5: the research service of the harness (`s.h.service`) and `DimensionGuideService::new(s.h.app.store())`
with the fixtures of "How to work this plan". Boundary for C6: the rendered `ViewsPage` with `@/services/viewSetup`
mocked, as `va3b_new_view.test.tsx` renders it (`va3b_fixture.tsx`, `va3b_mocks.ts`).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR38·C1(a) | a set's view on an Original shot | the Original's photo; `set`; `v = set_view(s.containers[0])`; captured: `ready(v, s.containers[0])` | begin's state `generating`; finish's row `ready`, source `style`; the log has `view_setup.example view=<v> shot=<containers[0]> source=style state=ready calls=2`; `example_get(v, containers[0])` is that row | VS1 (a)–(c), VS2 (b), VS3; the owner's report (2026-12-10) |
| CR38·C1(b) | a set's view on a shot the set added | no Original photo; `set`; `a = added(Some(photo(…, red)))`; `v = set_view(a)`; captured: `ready(v, a)` | `ready`, source `style`; the log has `view_setup.example view=<v> shot=<a> source=style state=ready calls=2` | VS2 (b) (a shot the set added shows its own file), GS.4 |
| CR38·C1(c) | the set's own photo, not the Original's | the Original's photo; `set`; `own photo` (blue); `v = set_view(s.containers[0])`; the Original's `file of(containers[0])` deleted from disk; captured: `ready(v, containers[0])` | `ready` (made from the set's file, the only one on disk) | VS2 (b), OP, Invariant VS2 |
| CR38·C1(d) | the Original keeps its photo | as C1(c) without the set's view, the set's own file deleted from disk instead; captured: `ready(s.front, s.containers[0])` | `ready`; the log has `view_setup.example view=<front> shot=<containers[0]> source=style state=ready calls=2` | VS2 (c), Invariant VS2 ("never the Original's when the set has its own", and the reverse) |
| CR38·C1(e) | an Original view on a shot a set added | `set`; `a = added(Some(photo(…, red)))`; `view_update(s.front, <its name>, Some(a))`; captured: `ready(s.front, a)` | `ready`, source `style` | VS2 (c) ("looked up among every rule's added shots"), GS.4 |
| CR38·C2(a) | a shot with no photo | `set`; `a = added(None)`; `v = set_view(a)`; captured: `example_begin(v, a)` | `Err`, text `invalid_value: the shot has no example photo`; `example_get(v, a)` `None`; no call; no setup run | VS2 (e)–(f), VS5 |
| CR38·C2(b) | an unknown view | captured: `example_begin(2^40 + 999, s.containers[0])` with the Original's photo | `Err`, text `invalid_value: the shot has no example photo`; `example_get` `None`; no call | VS2 (e) (today's refusal, no new error) |
| CR38·C3(a) | the lines on a set's example | C1(a)'s state; `set_line_set(set, v, <Width dimension>, GuideLineSpec::extent(LineSide::Bottom))`; captured: `lines_on_example(v, Some(set))` | one `ExampleLine` for Width, `origin` `rule`, `ends` `Some` (both ends on the example's bottom edge) | VS3, EX (the example's lines) |
| CR38·C3(b) | its renders | C3(a)'s state; `example_render(v, Some(set), None)`; `published_labels(v, Some(set))` | a path that exists; one label pair whose name is the Width dimension's name | VS3 (As published) |
| CR38·C3(c) | a rule from a drawn line, Try on's candidates | C3(a)'s state; `rule_for(v, Some(set), <outer>)` with `outer` = `va3b_carried5`'s draft; `try_candidates(v, Some(set))` | the spec's rule `extent`; `Ok(vec![])` | VS3 (DR.5, TO.1) |
| CR38·C3(d) | the home set by default, never another set | C3(a)'s state; `lines_on_example(v, None)`; `lines_on_example(v, Some(other))` | first equal to C3(a)'s list; second `Err(NotFound)` | VS1 (b) |
| CR38·C4(a) | the free sources of a set's view | C1(a)'s state; three illustrations inserted as `sources_fixture` does (items of `TYPE`, `changed_at` 300, 400, 500): the first two on `v`, the third on `s.front` (both views on `containers[0]`); one `dimension_guide_references` row for `v`; captured: `example_sources(TYPE, Some(v), containers[0])` | 4 options: `Reference` first, then the three pieces newest first (`changed_at` 500, 400, 300) | VS4 (a)–(b), EX.2 (b) |
| CR38·C4(b) | "Use a drawing" in a set | C4(a)'s state; captured: `example_use(v, containers[0], <the piece of changed_at 400>)` | `ready`, source `piece`, `drawing_sha` = that illustration's drawing's; the log has `view_setup.example view=<v> shot=<containers[0]> source=piece state=ready calls=0`; no call; no setup run | VS4 (c), the planning prompt ("Use a drawing works in a set") |
| CR38·C4(c) | a reference of another view is not offered | C4(a)'s state with the reference row's `view_id` = `s.front` instead; `example_sources(TYPE, Some(v), containers[0])` | 3 options, all `Piece` | VS4 (a) (by `view_id`) |
| CR38·C5(a) | the guide of a set's view | `set`; `v = set_view(s.containers[0])`; `view_guide(v, Some(set))`; `view_guide(v, None)` | both `Ok`, equal, and equal to `set_get(TYPE, set).guide`; its views contain `v` | VS1 (a)–(b) |
| CR38·C5(b) | asked with another set | C5(a)'s state; `view_guide(v, Some(other))` | `Err(NotFound)`, text `not_found: view` | VS1 (b) |
| CR38·C5(c) | an Original view | `view_guide(s.front, None)`; `view_guide(s.front, Some(set))` | the first equals `get(TYPE)`; the second equals `set_get(TYPE, set).guide` (the set keeps the Original's views) | VS1 (b), unchanged |
| CR38·C5(d) | a drawn line confirmed on a set's view | C1(a)'s state; `draft_add(NewDraft{view_id: v, set_id: Some(set), dimension_id: Some(<Width>), kind: "single", placement: Outside, side: Bottom, a: (0.1, 0.9), b: (0.9, 0.9), …})`; then, as `view_draft_confirm` does: `g = view_guide(v, Some(set))`, `spec = rule_for(v, Some(set), <the draft's RuleDraft>)`, `draft_confirm(<draft>, spec)` | `Ok`; the confirmed guide is the set's; it has one line on `v` for Width; `set_get(TYPE, set).guide` has it; `get(TYPE)` has no line on `v` | VS1 (c), VS3 (`view_draft_confirm`); Review mode reads the command |
| CR38·C6(a) | the words, from the Make button | `va3b_c1b`'s world (set `7` "2 ext" adds the view `Extended`, id 6, on Shot 2), set `7` chosen, `Extended` opened with no example; `viewExampleMake` rejects with `{code: 'invalid_value', message: 'invalid_value: the shot has no example photo'}`; click `Make the example drawing` | the page alert's text is `The example drawing could not be made: this shot has no photo yet; add it in Shooting templates` | VS5 (a)–(b), §6 v24 |
| CR38·C6(b) | the words survive the create flow's move | `va3b_c1b`'s world, set `7` chosen; as `va3b_c2c` (New view `Side` on `Shot 2 · Side`, Create view) with `viewExampleMake` rejecting as C6(a) | `dimensionGuideSetViewAdd` called once, before `viewExampleMake`; after both settle, the title is `Side` and the alert's text is C6(a)'s | VS5 (c), the planning prompt ("a plain sentence that the view move does not clear") |

### Unit test commands
`cargo test -p psm-research --test engine -- cr38_ va3a_ va4a_ va5b_` ·
`cargo test -p psm-core --lib services::dimension_guide` ·
`cargo test -p psm-testkit --test suite -- illustrator::ic2_sets cr32_query_plans::` ·
`cd apps/desktop && npx vitest run src/features/settings` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` (per crate when one command exceeds 10 minutes, each run listed in the handoff;
`master_plan_settings.md` §10 v8, v10) · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. Known: three Vision cut-out tests
(`ic4_c4c`, `ic4_c4d`, `id1_c2b`) fail on a Mac whose Apple model file does not load (CR35 Review log); list them, do not
fix them.

## Guide files (flow §7A)
- `docs/guide/04_change_impact.md` §Dimension illustrator (or the Settings Views rows): a new row — **A view's home and
  its shot's photo (`DimensionGuideService::view_guide`, `Store::dimension_guide_set_of_view`, research
  `example_photo`; CR38) ↔ every Settings reader of a view**: the example's make, finish, use and sources, its lines, As
  published, Try on, Fix a rule, the assistant, `view_draft_confirm` — what breaks: a set's view `not_found` or drawn
  from another set's or the Original's photo; test `cargo test -p psm-research --test engine cr38_`.
- `docs/guide/03_rules_and_principles.md` §Dimension illustrator rules: one line — **A view is read through its home**:
  never look a view up in `dimension_guide_views` alone; a set's view resolves through `view_guide`, its shot's photo
  through the set's effective template (CR38).
- `docs/guide/02_architecture.md` §Dimension illustrator (Settings): the Views page bullet names `view_guide` as the
  one read of a view's guide and the shot's photo as the effective template's.

## Review mode
The reviewer runs, once: `cargo test -p psm-research --test engine -- cr38_ va3a_` ·
`cargo test -p psm-core --lib services::dimension_guide` · `cd apps/desktop && npx vitest run
src/features/settings/__tests__/cr38_set_view_example.test.tsx src/features/settings/__tests__/va3b_new_view.test.tsx`.
The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by reading: no reader in `setup.rs` and no
command in `commands/view_setup.rs` calls `dimension_guide_owner(GuideEntity::View, …)` or joins
`dimension_guide_views` alone for a view id (`reference_render` excepted, VS3); `view_draft_confirm` reads its guide
with `view_guide`; `example_photo`'s path for an Original view on an Original shot is the same as before (VS2 (c)).

## Manual try-out (the narrative is built from this)
On the work Mac, with its real data.
1. Settings → Dimensions → Bedside Tables → set "Quantity is 1" → the view "flat front" on Shot 3 → **Make the example
   drawing**: the drawing appears after a few seconds (one small AI cost in Settings → AI spending).
2. Draw a line on it and confirm it: the line stays on the set's view; the Original's "flat front" (if any) has no new
   line.
3. **As published** and **Try on recent pieces** open on the set's view.
4. In the same set, add a new view on a shot the set added (with a photo): its example drawing is made at create.
5. Add a view on a shot that has no photo yet: the page says "The example drawing could not be made: this shot has no
   photo yet; add it in Shooting templates".
6. An Original view (any type): Make the example drawing works as before.

## Review log

- **2026-12-10, implement r1 (codex, U1 checkpoint `e96d83e8`; blocked close):** Added the set-view home lookup, made every Settings guide read resolve through `view_guide`, selected example photos from the effective template (or Original plus set-added shots), enabled set-view free sources and Use, and gave the missing-photo refusal plain words in both Make and create. Wrote one boundary test per C1–C6 row and updated the guide. Assumptions: a set-added shot id is unique across rules; an Original view uses the first rule whose added-shot id matches; database errors other than unknown views propagate; the harness's Width dimension is named by its field key (`ill.width`) because it has no custom label. The source query keeps view ids outermost so SQLite uses `illustrations_view` (CR32 gate). Deviation: `view_setup.rs` had one unused `Store` import after the checkpoint; removed it in the working tree for the green lint stamp, but the explicit one-checkpoint rule prevents a second commit. The full suite's three known Vision failures recurred. Five `cr18_smooth_updates` process tests failed again because the sandbox refuses `/bin/ps -axww -o pid=,args=` (`operation not permitted: /bin/ps`); one phone socket timing test failed in the full suite and passed alone. No CR38 test failed. The handoff records the blocked command and the post-checkpoint line.
- **2026-12-10, review r1 (opus): APPROVED_WITH_NOTES.** Gate: tracker IMPLEMENTED, checkpoint `e96d83e8` in `git log`.
  Perimeter: `git show --stat e96d83e8` = the handoff's 14 declared paths exactly; `e2254659` (orchestrator) adds only
  the unused `Store` import removal in `view_setup.rs`, the handoff and this plan. Review mode, once each:
  `cargo test -p psm-research --test engine -- cr38_ va3a_` 54 passed; `cargo test -p psm-core --lib
  services::dimension_guide` ok (0 matching; `view_guide` is tested by C5 at the research boundary, as Core mechanisms
  says); `npx vitest run …/cr38_set_view_example.test.tsx …/va3b_new_view.test.tsx` 8 passed; `cargo fmt --all --
  --check` clean on the final tree. The implementer's full-suite stamp stands (the orchestrator's rerun of the
  sandbox-refused `cr18_smooth_updates::` and `lv2_phone_ws::` outside the sandbox, clippy clean). **Verified by
  reading:** `view_guide` = VS1 (a)–(b) (home set for `None`, the view must be in the guide, else `NotFound("view")`);
  `draft_guide`'s five callers renamed; `example_guide` is `view_guide`; no reader in `setup.rs` and no command in
  `commands/view_setup.rs` calls `dimension_guide_owner(View, …)`, and the only `dimension_guide_views` reads left in
  `setup.rs` are `example_sources`' two queries, which read both view tables (VS4 (a)–(b)); `view_draft_confirm` reads
  its guide with `view_guide`; `example_photo` for an Original view on an Original shot takes the template's container
  file under `<data>/templates/<template id>/` as before (`template_get(type_key)` is the same template the old join
  found), a set's view takes `effective(template, Some(rule))`'s container (OP's own photo first), and an Original view
  on a set-added shot takes that rule shot's file (VS2 (b)–(c)); a missing file fails in `example_finish`
  (`image::open`), so C1(c)/(d) catch the wrong photo; the window matches the command's `message`
  (`CommandError::from` = `error.to_string()`) and sets the alert inside the step after `at.moveTo`, so the move's
  `leave()` cannot clear it (VS5). Every row C1–C6 has a test at its boundary that fails on the phase's wrong outcome.
  H1–H8 hold (reads only; the command got thinner, H8). Assumptions (added-shot ids unique across rules; an unknown view
  gets the no-photo refusal; the harness's Width label is its field key; the source query's shape for CR32) contradict
  nothing in the book. **Notes** (4, `backlog_corrections/CR38_set_view_examples.md`): C5(d)'s set-guide assertion is
  satisfied by its fixture line; C4(b)'s pieces share one drawing; unasserted sub-outcomes in C3(a), C2(b); a set's
  view on a shot its set left out gets the "no photo yet" words. The prompt names `backlog.md`; this plan's
  `backlog_corrections/` file was used, as for CR37.
