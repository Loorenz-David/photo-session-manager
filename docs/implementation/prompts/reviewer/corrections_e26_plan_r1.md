---
plan: corrections_e26
role: plan
round: 1
date: 2026-12-11
---
# Plan CR43: Place points with parts, and the crossing note's names (changelog E26, defects)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager`, branch `feature/settings-kit` (the
Settings track VA1–VA5b and CR37–CR42 are approved on it; PR #40 to main is open, nothing else is being built in this
tree). The build runs unattended after you. One phase: **CR43_place_points_parts**.

Authority: book `08D_dimension_illustrator.md` **§26 rules 1–4** (RATIFIED with the owner's "yes" 2026-12-11, E26 in
`16_changelog.md`), read with §7.2 (Place points), §17 item 3 (the list of lines by name, PP1–PP4), §19 rule 4 (parts
lines: Place points lists each part; the view waits until every part has a place — unchanged) and §24 rule 3 (the
crossing note).

## What the owner saw (2026-12-11, log `psm.2026-12-11.log`, illustration 102, session 260)
An extending table, view "flat front extended", lines "Width + Extensions" (sum) and "Extensions" (parts, 2 entries).
The spots call returned no extensions → card "Show where each extension starts and ends". The owner opened Place
points, picked Extension 1, tapped where the leaf starts and ends on the tabletop: the handles appeared well above
the taps (the grey Width + Extensions line too). Done → the log shows `illustrator.redrawn illustration=102
reason=points calls=0` four times, but the card stayed Needs points and on reopening Extension 1 read "not placed".

## What the orchestrator found (verify, do not trust)
1. **Overlay misaligned (rule 1).** `apps/desktop/src/features/workspace/PlacePoints.tsx`: `toNormalised` maps a
   click to the drawing correctly, letterboxing inside the surface's box. But `.place-surface`
   (`workspace.css` ~245: `max-width:100%; max-height:100%; height:100%` + inline `aspect-ratio`) does not keep the
   drawing's ratio when the stage is narrower than height×ratio; the `<img>` is `object-fit: contain` (letterboxed,
   centred) while the `<svg viewBox="0 0 1 1" preserveAspectRatio="none">` and the handles (`left/top` in % of the
   surface) fill the whole surface. So stored points are right; what is drawn is shifted toward the top (or left).
   Fix so the overlay and the image share one box (e.g. the surface is exactly the drawn image's box, or the overlay
   is placed in the letterboxed rect); the click mapping and the drawing must agree for every window shape. Test with
   a surface whose box is taller and one wider than the drawing (jsdom: stub `getBoundingClientRect`) — a click lands
   where the handle is drawn.
2. **A stored part reads "not placed" (rule 2).** `crates/research/src/illustrator/actions.rs` points view (~1470–1540,
   `PlaceView`): for a parts line it lists each part's ends only from `PartsPlacement::Placed(segments)`; while one
   part has no human points `place_parts` (`crates/illustrate/src/lines.rs` ~429) returns `Unplaced(NotFound/Count)`,
   so a part with stored human points is listed with no ends. List each part's human points (origin human) whenever
   stored (`place::part_humans`), and the model's/placed ends as today otherwise; `place_parts` and the drawing's
   waiting (Needs points until every part is placed) stay as they are. Reset points on such a part works (origin
   human). Test: a 2-part line with human points for part 1 only → the view lists part 1 placed (human), part 2
   unplaced; the illustration is still Needs points.
3. **Done says nothing (rule 3).** `PlacePoints.done()` stores every changed line/part and calls `onDone()`
   (closes). After storing, if any line or part of the view still has no ends (from the refreshed points view, not
   from the draft alone), stay open on the first such one with a status line (words in the spirit of "Saved.
   Extension 2 still needs its points."); a second Done with nothing changed closes; Cancel closes; when nothing is
   missing Done closes as today. Decide how the view is re-read after the save (the points key `qk.points(id)`, CR30
   QC2/QC7) and keep the drafts of parts not yet stored. Tests at the component boundary with the bridge faked.
4. **Crossing note shows field keys (rule 4).** The Views page note (`apps/desktop/src/features/settings/dimensions/
   words.ts` ~177–182) prints `first_name` / `second_name` from `ResearchService::example_crossings`
   (`crates/research/src/illustrator/setup.rs` ~943) via `lines_on_example` (~591) `ExampleLine.name`, which is a
   field key ("measurements.extensions", "measurements.width + measurements.extensions"). Use the line's name as the
   Lines list shows it (the dimension's label; a sum line's labels joined " + "; the same helper the points view uses,
   `line_name(&guide, line, &labels)` in actions.rs, or the Views page's own naming — one helper, not a third). Check
   Try on's crossing note (CR40 XG9) and every other user of `ExampleLine.name` for the same defect, and fix them the
   same way without changing what any other caller relies on. Test: a sum line and a parts line crossing on a ready
   example → the note reads "Extensions and Width + Extensions cross …".

## Deliver
1. `docs/implementation/master_plan_corrections.md`: a **v28** section (CR43; contract first, a free §5 prefix),
   rows where the master plan lists milestones.
2. `docs/implementation/plans/CR43_place_points_parts.md` (the corrections plan format; enumerated criteria rows with
   boundary tests; `implementer:` the runner default) and its planning-draft narrative under
   `docs/implementation/narratives/`.
3. Append `CR43_place_points_parts` to `docs/implementation/phases_corrections.txt` with a comment line like CR42's
   (needs CR42 approved; difficulty medium; aim 1–2 units).
4. The guide files (`docs/guide/…`) only if a rule or coupling changes.
5. Your handoff: `docs/implementation/handoffs/reviewer/handoff_corrections_e26_plan_r1.md` with STATE.

Constraints: no live/paid call in tests; placement precedence (MC-DI2), the parts rule (§19 rule 4) and the drawing's
states unchanged; no change to how points are stored; Place points for single lines behaves as today except rule 1's
alignment and rule 3's message.
