---
plan: UCb_illustrator_status_screens
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-16
actor: opus (pipeline-reviewer, Claude Opus 5.5)
---
# Review: UCb illustrator status screens, round 1

**Gate:** the plan's Tracker line was `IMPLEMENTED`. Checkpoint `d45d9669` is in `git log`. Passed.

## Verified correct
- **Perimeter.** `git show --stat d45d9669` lists the 20 paths the implementer handoff declares and nothing else: 11
  production files (`drawingWords.ts` is new), 4 new test files, the re-derived `id3_strip.test.tsx`,
  `docs/guide/{01_product,04_change_impact}.md` and the plan file (Tracker line and Review log). No Rust, bindings or
  `workspace.css` change, which matches "window only".
- **Checks (reviewer run on the checkpoint tree):**
  - `cd apps/desktop && npx vitest run src/features/workspace src/features/sessions src/features/settings src/features/shell src/features/labels src/lib/query`: 161 files, 1025 tests passed. This includes `cr30_read_guard` and the re-derived `id3_strip`.
  - `npm run typecheck`: clean.
  - The implementer's full-suite stamp stands for `npm test` (334 / 2370), clippy, fmt and the other crates.
- **The one red test in the stamp, `cr18_smooth_updates::cr18_c7c_an_app_that_does_not_quit_is_ended`.** I re-ran it
  alone and it is still red (9.6 s against its < 6 s limit). I do not treat it as B4 for this phase:
  - `git diff --stat 7686a755 d45d9669 -- crates tools apps/desktop/src-tauri` is empty, so the test runs exactly the
    same script and fixture that UCa's review passed earlier today.
  - The installer scans `ps` twice and runs three command substitutions per line. About 930 processes are running on
    this Mac now, so its run time grows with how busy the Mac is.
  - This is recorded as a backlog note for the release track.
- **Rows.** For each row I read the production code that makes it true, then its test:
  - **C1(a, b):** `IllustratorSection` adds a `Switch` row with the §4.1 words, `checked={settings.local_fallback === true}`, and saves through the shared `save`, which takes the engine's answer. The test asserts the switch is unchecked when the field is missing, and that `illustratorSettingsSave` is called exactly once with `{local_fallback: true}`. It then makes the engine answer `true` to an "off" tap and expects the switch to stay on, so it shows the answer and not the tap. A rejection shows its text in that row's `role="alert"`.
  - **C2(a–c):** `wordsOf` maps `queued` to `queuedWords(queue_before)` and `drawing` to "Drawing…". `cardWords` turns the dots on only for `drawing`, `actionsOf` gives `queued` [Cancel], and `DimensionStage` reads the same `cardWords`. The tests render the real `PhotoPanel` strip with mocked services. They assert the exact text, that there are no dots, the action list, the change from queued to drawing on an `illustrations_changed`, and the same words in the large view.
  - **C3(a–c):** `useDrawingNotes.queue` publishes `{kind:'refused', state}` on an `illustration_busy` rejection. The note ends on the next successful answer for `qk.drawings(s)` (a query-cache subscription) or after `REFUSAL_MS` = 4000. `SendBackPopover` and the tap's alert use `busyWords`. The tests check:
    - "Already drawing" / "Already waiting" on the card, with the pill and `data-state` unchanged and Redraw enabled;
    - `illustrationDraw` called with `(7, 1)`;
    - the popover alert;
    - the words gone after an `illustrations_changed`;
    - with fake timers, the words still present at 3.9 s and gone at 4.1 s.
  - **C4(a–c):** while a Redraw is pending, the card and the open large view both say "Waiting…", and Redraw has been called once with 21. When the list then answers `queued`/0, "Waiting · next" replaces it. A busy rejection removes "Waiting…", shows "Already drawing", and brings back the stored "To check" pill and its five actions.
  - **C5(a–e):** `IllustratorPill` sits after `WriterPill` in `SessionRow`, `LabelRow` and `Header`. The tests assert:
    - the exact ordered pill texts;
    - the dot while drawing;
    - the waiting, needs-you, failed (1 and n) and done words, and no pill for done;
    - the header pill on a research-`none` session, read through the real `useResearchOverview`;
    - the label row's pill.
    - `illustratorLabel` has a word table, as the plan's core mechanism.
  - **C6(a, b):** `IllustratorToasts` mounts on the real overview hook. Each change message answers a new overview. The tests assert exactly one toast for drawing → needs_you → needs_you, none on the first read, none for drawing → failed, and one when the row goes after waiting.
  - **C7:** `bridge.ts` calls `overview.offer()` on `illustrations_changed`. The test asserts the overview is read again, with `null`, and `illustrationsList(5)`. Three messages during an open read produce exactly one more read.
  - Every assertion is an exact outcome at the row's boundary, and each would fail on a wrong word, a wrong state or a missing pill. None of these tests fails the over-engineering test.
- **Assumptions (1–9).** I checked each against book 08D §27.4–§27.6 and master plan §6 RT/QS. None contradicts them:
  - Assumption 5 (queuing buttons are no longer disabled while their command is out) follows RT.4's "never blocks the strip" and §27.4's "never looks like nothing happened".
  - Assumption 6 ("Waiting…" also ends on the accepted action's own reload) is a narrow reading of RT.4 and is safe.
  - All of them are reported in plain words in the narrative.
- **Guide.** `01_product.md` gains an "Illustrator status" row. `04_change_impact.md` gets an appended section, as the
  plan names.
- **H1–H8:** the change is window only. It writes nothing external, does not touch RAW files or pixels, automates no
  other app and changes no core. All hold.

## Findings
None blocking (B1–B4).

## Notes written to backlog
In `docs/implementation/backlog_uc_illustrator/UCb_illustrator_status_screens.md` (the plan's reviewer-notes home):
1. `cr18_c7c` installer timing is red on this Mac, and UCb did not cause it. The likely cause is the per-line
   subshells in the installer's `ps` scans with about 930 processes running. Release track: make the scan cheaper or
   loosen the bound.
2. "Drawings ready" also appears after the owner cancels the only waiting drawing. This follows QS.6 literally and is
   flagged to the owner in the narrative.
3. An empty overview answer (research briefly unavailable) would count as "not listed" and raise "Drawings ready" for
   every session that was drawing or waiting. Not observed.

## Write perimeter (this session)
- `docs/implementation/plans/UCb_illustrator_status_screens.md`: Tracker line set to APPROVED, plus the Review log
  entry.
- `docs/implementation/narratives/UCb_illustrator_status_screens.md`: replaced the planner's draft.
- `docs/implementation/backlog_uc_illustrator/UCb_illustrator_status_screens.md`: new.
- This handoff.
- No production code, no probes and no commits. One cargo test was re-run, which wrote only build artefacts.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
