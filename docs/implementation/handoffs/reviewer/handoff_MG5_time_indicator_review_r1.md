---
plan: MG5_time_indicator
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-12
actor: opus
---
# MG5 — the header time indicator: review r1

**Gate.** The tracker said `IMPLEMENTED`. The checkpoints U1 `bf896754`, U2 `f274422b` and close `ad74de8b` are in
`git log`. Passed.

**Verdict: CHANGES_REQUESTED.** One B1: plan row C5(c)'s ellipsis does not happen in the real (WebKit) layout. The fix
is one CSS rule in `manager.css`. Everything else holds.

## Verified correct
- **Perimeter.** `git diff --stat bf896754^ f274422b` lists exactly the 9 declared paths: `TimeIndicator.tsx`,
  `texts.ts`, `manager.css`, `StatusPill.tsx`, `Header.tsx`, the two test files, and guide `02`/`04`. The close commit
  `ad74de8b` holds only the plan and the handoff. The two files outside the plan's list are declared, minimal and
  justified: one `aria-live` attribute and three layout rules with no colour.
- **Checks (the plan's Review mode, run once on the clean tree at `231c79a2`).**
  `npx vitest run src/features/manager src/features/shell src/lib/query` passed 24 files / 144 tests.
  `npx vitest run src/components/settings-kit` passed 50 tests (the kit pill's new attribute). `npm run typecheck`
  passed. The implementer's closing stamp stands (build green; `npm test` 2172/2173, with the known `p33_split_grid`
  flake green alone).
- **Every `TrackerState` kind has a branch.** `stateView` covers all 13 kinds in `WorkStateDto.state`'s doc list.
  `idle` and any unknown state map to nothing.
- **Words, tones, actions.** Every text equals `master_plan_manager.md` §4.9 and 09D §6.4 and §6.7. The wake phases
  map database / server / application / health_check / none → the five §4.9 lines. Tones follow the plan's Goal.
  Continue and Track here call `workContinue` (D3). Try again calls `workWakeRetry`. Settings and the `Time tracking
  off` link call `openSettingsSection('manager')` (D4). A refused off reason, `wake_refused`, and an unknown off reason
  show `Time tracking unavailable` + Settings. `disabled`, `not_configured` and no reason show `Time tracking off`.
- **No time computed (09D §6.4, §11).** There is no `Date`, no `setInterval` and no duration in the indicator. The only
  `Date.now()` in `features/manager/` is MG3's input throttle in `useWorkInput.ts`, which shows nothing. The one timer
  is the 4 s `setTimeout` for `Tracking resumed` (D5). It is not restarted by a second `resumed` inside the 4 s and is
  cleared on unmount.
- **Tests (by reading).** Rows C1(a)–C5(b) and C6–C8 each observe their row's outcome at the rendered `<TimeIndicator
  />` or `<Header />`. They assert exact text, tone, the exact button list and the exact call list (`[[]]`,
  `openSettingsSection` call arrays). Each would fail on a wrong word, tone, button or call. C2(a) checks 3 999 ms
  still resumed and 4 000 ms the next state, across a real `work_changed` through the bridge. C5(a) uses the real
  bridge with Tauri `listen` mocked. C5(b) covers 16 inputs over 5 minutes of fake timers, checks the timer count is 0
  and that `setInterval` was never called. C6(a) checks the document order picker → indicator → camera dot in both
  variants. C7(b) is a native enabled `<button>` in the tab order; jsdom does not turn Enter into a click (declared),
  which is acceptable. C8(a) checks the class `sk-status-pill` and that no element carries `style`. No test is
  implementation-coupled.
- **Hard constraints H1–H8 hold.** The window only displays the state and calls existing commands. Continue and Track
  here are the photographer's explicit presses. There is no business logic in the window (`stateView` is a
  presentation mapping) and no Rust or bindings change.
- **Assumptions 1–9** are consistent with 09D and D3–D5. None is B1. Each goes into the narrative at approval.
- **Guide.** `02_architecture.md` (indicator paragraph) and `04_change_impact.md` (`TrackerState ↔` row) are current.

## Findings

### MG5-R1-F1 — B1 · route: production · a long text is not cut with an ellipsis; it spills over the header
- **What is wrong.** Row C5(c) asks for "one line, ellipsis, the full text as the element's `title`" for a 60-character
  SKU. `title` is right, but the ellipsis never happens in WebKit. `.sk-status` is a column flex with `align-items:
  flex-start`, so it sizes `.sk-status-line` (and the pill in it) to the full one-line text width. The 340 px limit on
  `.mg-indicator` therefore never reaches `.sk-status-text`, whose `text-overflow: ellipsis` has nothing to cut.
- **Evidence (reviewer measurement).** I built a static page in `/tmp/mg5probe` (outside the repo) from the app's
  `kit.css` and `manager.css`, the indicator's exact DOM, the app's global `* { box-sizing: border-box }` and a flex
  header row with a 10 px "camera dot" after the indicator. I measured it with Playwright's WebKit build (the engine
  Tauri uses on macOS).

  | Text | Indicator right edge | Pill right edge | Camera dot left | Ellipsis |
  |---|---|---|---|---|
  | `Tracking · PSMT-` + 55 × `X` (60-char SKU) | 469 | **704** | 477 | **no** |
  | `Starting Manager… time tracking starts when it is ready` | 469 | **471** | 477 | **no** |
  | `Tracking · PSMT-02 · Manager can't tell which item` | 447 | 447 | 455 | not needed |

  With the correction below, both long texts end at 469 with an ellipsis, and the short texts are unchanged.
- **Authority.** Plan row MG5·C5(c) (card 7: compact, one line). The C5(c) test can't see it because jsdom does no
  layout, and the handoff reported that row only "partly" tested.
- **Correction.** Add to `apps/desktop/src/features/manager/manager.css`:
  `.mg-indicator .sk-status, .mg-indicator .sk-status-line { max-width: 100%; }`. A different rule is fine if it gives
  the same measured result: the pill stays inside the indicator and the text ends in the kit's ellipsis. Record a
  WebKit measurement like the one above in the fix handoff. Do not add a suite test for layout.
- **Files the fix may touch.** `apps/desktop/src/features/manager/manager.css` (and the fix's own handoff, tracker
  line and Review log entry).

## Notes written to backlog
`docs/implementation/backlog_manager/MG5_time_indicator.md` (pointer line in `docs/implementation/backlog.md`):
1. **Development builds (StrictMode) can keep "Tracking resumed" forever** when the indicator mounts while the kept
   state is already `resumed`. The unmount cleanup clears the timeout but not `timer.current`. A temporary probe test,
   since deleted, confirmed it: with StrictMode the text was still "Tracking resumed" 10 s later; without it the text
   followed after 4 s. Release builds are unaffected. Route: production, small. It is not in F1's perimeter.
2. **Carried from MG4:** a passing Test connection still does not lift "Manager couldn't start". MG5 shows the latch
   faithfully. Route: plan/owner (MG9 or an MG4 fold).
3. **Plan lesson:** layout rows need WebKit evidence (jsdom can't lay out). The C3 rows named a DTO field `off` that
   is really `note`.

### Carry-forward dispositions
| Note | Destination |
|---|---|
| StrictMode stuck "Tracking resumed" | coordinator: optional fold into MG5's fix perimeter (`TimeIndicator.tsx`), else MG8 (same feature folder, fable) |
| Test connection vs the FAILED bar | MG9 live check / owner via coordinator |
| Plan lesson (layout evidence, `note` field) | coordinator, plan template |

## Review probes and side effects (declaration)
- **Temporary test file:** `apps/desktop/src/features/manager/__tests__/zz_review_probe_strict.test.tsx`. Created,
  run and deleted three times (the StrictMode probe). `git status` was clean afterwards. No production file was
  touched.
- **Scratch outside the repo:** `/tmp/mg5probe/` (copies of `kit.css` and `manager.css`, `page.html`, `probe.cjs`).
  The candidate CSS rule was applied only to the `/tmp` copy. The repo's `manager.css` is unchanged.
- No database, settings or Manager state touched. No cargo command run (no Rust in the diff).

## Lessons for the plans
- A row whose outcome is layout (ellipsis, one line, max width, "before X" visually) should name its evidence as a
  WebKit measurement or a manual try-out step. A jsdom test can only cover the DOM half.
- The plan's C3 rows used `off:`. The DTO field is `note`, as master plan §4.6 says.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

Files written by this review: this handoff;
`docs/implementation/plans/MG5_time_indicator.md` (Tracker line, Review log entry);
`docs/implementation/backlog_manager/MG5_time_indicator.md` (new); `docs/implementation/backlog.md` (one line).
