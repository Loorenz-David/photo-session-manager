---
plan: CR16_framing_on_the_quick_picture
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-01
actor: opus
---
# CR16 — Framing on the quick picture — review r1: APPROVED_WITH_NOTES

All 29 rows are true in the production code and each has a boundary test that fails on a wrong outcome. H1–H8 hold. No
assumption contradicts book 10J LV-D24 (4). No blocking finding. There are 4 notes. The first is a real but narrow Mac
glitch, routed as a production follow-up and a contract lesson.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
The plan's Tracker line read `IMPLEMENTED`. Checkpoints U1 `b2ca9d21`, U2 `34a39c00`, U3 `1cfe3621` and close `56fa906e`
are in `git log`. The reviewed tree was `bc0d9449`, clean (`git status --porcelain` empty).

## Verified correct
- **Perimeter.** `git show --stat` of each unit's commit equals the handoff's declared list for that unit. The paths
  outside the plan's lists are the disclosed ones (compiler-required types, shared helpers, construction-only test
  fixtures, `remotePhotos.ts`). Close is docs only.
- **Checks (Review mode, once each, one at a time):**
  - `cargo test -p psm-testkit --test suite -- cr16_quick_framing:: cr13_prediction_cases::`: 15/15.
  - `npx vitest run src/phone src/features/compose src/features/workspace`: 83 files, 733/733.
  - `npm run typecheck`: clean.
  - The implementer's closing-gate stamp on `1cfe3621` stands: suite 1883, clippy, fmt, sidecar, Vitest 1534. Only docs
    changed after it.
- **QF2: one function for the start and for arrival.**
  - `arrival_framing` is `frame_plan` completed by `first_rect`. `apply_frame` now uses `frame_plan`, and `adopt_frame_tx`
    uses `first_rect` in its frameless branch. Both refactors keep the old kind, shape, origin, zoom, position and
    `turned_frame` exactly.
  - A new photo's stored shape is `default_shape`, and `split` implies `has_presets`. So the start equals what arrival
    computes. C1(a) and C1(b) bite on this.
- **QF3.** The framing is given only for holds, only while the quick row exists. The phone drops it with its file, and
  the Mac gives it only while `quick_path` is a file. `exposure_id` comes from the latest filed, non-duplicate delivery,
  and `final_path` is indexed.
- **QF4 (a)–(d), in order (`QuickFraming::write`):**
  - 404 unless the exposure is in the active session with a quick row or a held row.
  - `validate` on the quick frame.
  - (c) The held revision is checked; on success the revision goes up by one, with `SessionChanged` and the log line.
  - (d) `set_at_revision` / `reset_at_revision` run at the row's `photo_revision`. A photo save by anyone after arrival
    raises the photo's revision, so the exposure save gets 409. Frame adoption (P58, Capture One's preview) never raises
    a composition revision, so the preview alone never refuses a save.
  - The routes are action POSTs and the commands are thin (H8).
- **QF5.**
  - `carry` runs after `adopt_quick_frame` succeeds, and for each late-matched photo.
  - It saves the held values (origin user) and marks the frame by hand only (`photo_place_mark(…, false, true, None)`),
    so the placement is untouched. It writes one `quick.framing_carried` line.
  - It always records `photo_id` and `photo_revision`.
- **QF6.** `remove` deletes the held row for `never_came` and `expired`, never for `preview`. `sweep` also deletes rows
  older than 24 h by `updated_at`. There is no other delete path.
- **QF7 (phone).**
  - A tap on a shot tile or an `incoming` tile with a `composition` opens Reframe on the quick route's URL.
  - `compose_quick[_reset]` is posted to the exposure route with the revision the editor opened with.
  - `predict` aims at the image with that `exposure_id`, else at the `QuickRef`, else refuses `not_found`.
  - C9(b) proves the re-aim (photo 9 is then at revision 5) and that the route is unchanged. Parity covers 30 cases.
- **QF8 (Mac).**
  - The picture order is adjusted → quick (shown unturned) → embedded. The quick picture is used only on a camera frame.
  - The stand-in is outside every list.
  - Saves go to `exposureCompositionSet` until `state.photos` holds that exposure's photo, then to `setComposition`.
- **Earlier tests.** Only new fields were stripped or added. No assertion was weakened.
- **Assumptions 1–11.** None contradicts the intention. Assumption 1 follows plan row C10(a), which calls
  `resetValues(frame, default_shape)` "the start values". All 11 are told to the owner in the narrative.
- **H1–H8.** No external write. No RAW touched. No pixel work. "Exposure" is an existing core concept. Logic stays in
  core services.

## Findings
None blocking (flow.md §5 B1–B4).

## Notes written to backlog
All four are in `docs/implementation/backlog_corrections/CR16_framing_on_the_quick_picture.md`.

1. **The Mac's stand-in sends the wrong revision on its next exposure save.**
   - After an exposure save, the Mac stores the answer's revision for the next save. Under QF4 (d) that is the photo's
     revision, but the next save is checked against the held revision.
   - In a session whose container has presets, a second save between the arrival and the workspace's switch to the
     photo gets 409. The editor shows "Not saved" and steps back once.
   - Why it is not blocking: the implementation follows the contract as written (QF4 (d) answers the photo's revision;
     QF8 leaves the revision unspecified). The window is the workspace's refetch.
   - Route: production follow-up. In `ComposeMode.tsx`, take the next revision as "sent revision + 1" after every
     successful exposure save. Also a plan lesson.
2. **The carry-over runs in its own transaction after the arrival's.** A crash between them loses the carry, and later
   exposure saves stay on the held row. This is H4-adjacent and has the same shape as CR14's quick-frame adoption.
3. **Earlier tests changed beyond the plan's "none".** All are declared and construction only. Plan lesson.
4. **QF4 (b)'s "(a reset uses the start)" can be read two ways.** QF7 and plan row C10(a) use the default framing.
   Plan lesson.

## Lessons for the plans
- A contract that raises two revisions (held and photo) must say which one the caller sends back next. QF4 (d) answers
  one and checks the other.
- Give each framing one name. "The start" means the shot's preset framing in QF2 but the default framing in C10(a).
- When a view or DTO gains a field, list the tests that compare it whole (also CR15's lesson).

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 Mac stand-in revision | next phase touching Compose (or a small corrections follow-up); coordinator folds the QF4 (d) lesson |
| 2 carry-over transaction | next phase touching arrival's quick-picture steps |
| 3 changed earlier tests | planner lesson (no code) |
| 4 reset wording | planner lesson; owner may ask for the other Reset (narrative) |

## Write perimeter (this session)
- `docs/implementation/plans/CR16_framing_on_the_quick_picture.md`: the Tracker line and a Review log entry.
- `docs/implementation/backlog_corrections/CR16_framing_on_the_quick_picture.md` (new).
- `docs/implementation/narratives/CR16_framing_on_the_quick_picture.md` (new).
- This handoff.
- No production or test file was touched. No probes, no database state, no commits.
