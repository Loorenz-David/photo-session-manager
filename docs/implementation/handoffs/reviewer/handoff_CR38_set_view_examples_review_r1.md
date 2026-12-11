---
plan: CR38_set_view_examples
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---
# Handoff — CR38 A set's own view gets its example drawing (review r1)

Verdict **APPROVED_WITH_NOTES**. Nothing blocks under flow.md §5 (B1–B4). Four notes are in the backlog.

**Gate.** The plan's tracker read `IMPLEMENTED`. Checkpoint `e96d83e88ef48bcb210d627f5fc6f6e9aef6ea45` is in `git log`
on `feature/settings-kit`.

## Verified correct
- **Perimeter.** `git show --stat e96d83e8` lists exactly the handoff's 14 declared paths. The orchestrator's `e2254659`
  adds only the disclosed unused-import removal in `view_setup.rs`, the implementer handoff and the plan's tracker and
  log.
- **Checks (Review mode, once each, in the foreground):**
  `cargo test -p psm-research --test engine -- cr38_ va3a_`: 54 passed.
  `cargo test -p psm-core --lib services::dimension_guide`: ok, 0 matching. `view_guide` is covered by C5 at the
  research boundary, which is where the plan's Core mechanisms puts it.
  `npx vitest run src/features/settings/__tests__/cr38_set_view_example.test.tsx src/features/settings/__tests__/va3b_new_view.test.tsx`:
  8 passed. `cargo fmt --all -- --check`: clean on the final tree.
  The implementer's full-suite stamp stands. The failures in it were three known Vision tests plus sandbox refusals,
  and the orchestrator reran `cr18_smooth_updates::` (19/19) and `lv2_phone_ws::` (10/10) outside the sandbox with
  clippy clean.
- **VS1.** `DimensionGuideService::view_guide` uses the home set (`dimension_guide_set_of_view`, a primary-key read)
  when it is given `None`, otherwise the given set, otherwise the Original guide of `owner`. In every case the view must
  be in the guide, else `NotFound("view")`. `drafts`, `draft_add`, `draft_update`, `draft_confirm` and `line_confirm`
  call it. The research `example_guide` is `view_guide`.
- **VS2.** `example_photo` gets the item type from `view_guide(view, None)` and the template from
  `template_get(type_key)`, the same template the old `item_type` join found.
  - A set's view reads the shot from `effective(template, Some(rule))`. That is OP's own photo first, then the
    Original's, and a shot the set added uses its own file.
  - An Original view reads the template's container file first, then every rule's added shots.
  - The path is `<data>/templates/<template id>/<file>`, the same as before for an Original view on an Original shot.
  - A missing file fails in `example_finish` (`image::open`), so C1(c) and C1(d) catch a wrong photo choice.
  - An unknown view or shot becomes `None`, which is today's refusal.
- **VS3 (the reading checks in Review mode).** No reader in `setup.rs` and no command in `commands/view_setup.rs` calls
  `dimension_guide_owner(View, …)`. The only `dimension_guide_views` reads left in `setup.rs` are the two
  `example_sources` queries, and both also read `dimension_guide_set_views`. `view_draft_confirm` reads its guide with
  `service.view_guide(row.view_id, row.set_id)`.
- **VS4.** The reference is offered by `view_id` when the view's shot in its home table matches. The pieces come from
  either view table on that shot. `example_use` reads the item type through `view_guide`.
- **VS5.** `CommandError::from` sets `message = error.to_string()`, the exact string `NO_SHOT_PHOTO` matches.
  `makeExample` sets the alert and returns `null`, so there is no undo entry and no failed save. In `create`, the
  example step runs after `at.moveTo`, so the move's `leave()` does not clear the alert.
- **Rows.** All 20 rows (C1(a)–C6(b)) have a test at the row's boundary, and each test fails on this phase's wrong
  outcome: a `NotFound` or refusal for a set's view, the wrong photo, a missing source, silent window words. Weaker
  sub-assertions are listed in the notes; none of them leaves a row without a failing test.
- **Assumptions.** None contradicts the book:
  - added-shot ids are unique across rules (they are `template_rule_shots` keys ≥ 2^40);
  - an unknown view gets the existing no-photo refusal (VS2 (e));
  - the harness's Width label is its field key;
  - the source query is shaped for CR32's plan check.
- **H1–H8.** The change only reads, so nothing is written to the shop (H1) and no RAW file is touched (H2). There is no
  new pixel work (H3) and no UI automation (H5). Nothing platform-specific enters core (H7). The Tauri command got
  thinner (H8).
- **Guide.** `02_architecture.md`, `03_rules_and_principles.md` and `04_change_impact.md` each have the planned line.

## Findings
None blocking.

## Notes written to backlog
All four are in `docs/implementation/backlog_corrections/CR38_set_view_examples.md`, which is the place this plan
names. The prompt says `backlog.md`; CR37 also used the `backlog_corrections/` file.
1. C5(d) starts from a fixture that already has the Width line on the set's view and revises it, so "the set's guide
   has the line" is true before the confirm. The test still fails if the chain refuses a set's view or if the line
   lands in the Original.
2. In C4(b) all three pieces share one drawing, so `drawing_sha` cannot show which piece was used.
3. Some sub-outcomes are not asserted: in C3(a), the ends on the bottom edge and the count of one line; in C2(b), that
   no call was made.
4. A set's view on a shot its set later left out gets the "this shot has no photo yet" words, although the shot has a
   photo (`effective` drops left-out shots).

## Files written by this session
- `docs/implementation/plans/CR38_set_view_examples.md` (the tracker line and the Review log entry)
- `docs/implementation/narratives/CR38_set_view_examples.md` (rewritten from the planning draft)
- `docs/implementation/backlog_corrections/CR38_set_view_examples.md` (new)
- this handoff

No production or test code was edited, no probes were run, and nothing was committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
