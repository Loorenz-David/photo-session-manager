---
plan: SC9_cleanup_in_editor_and_shooting
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---
# SC9 — Clean-up in the editor and the shooting view · review r1

Gate: plan Tracker read IMPLEMENTED; checkpoint `64316a6d` exists in `git log`. Passed.

## Verified correct
- **Perimeter.** `git show --stat 64316a6d` (26 paths) = the plan's Files list plus the two disclosed deviations
  (`workspace/PhotoPanel.tsx`: one import + one mount line; `compose/__tests__/p37_editor_chrome.test.tsx`: the toolbar
  list gains "Show clean-up"). `machine.ts` unchanged, as disclosed. No Rust, bindings or registry change. Working tree
  clean before review; `64316a6d..HEAD` holds only the runner's handoff and prompt files.
- **Checks** (master plan §3 screen-phase gate; the implementer's full `npm test` stamp, 381 files / 2588, stands):
  `npx vitest run` on the six SC9 test files + `p37_editor_chrome` + `src/features/publish` + `src/features/sessions` →
  37 files, 205 tests passed; `npm run typecheck` clean.
- **C1** `summaryText` (core mechanism, six unit tests): exact sentences; the removed count takes only regions with a
  method, "Background evened" only when `status == applied`, Condition and Capture One win over everything.
- **C2(a)** one `cleanupSetEnabled(1, false)`. **C2(b)** Even background shows off + "studio setting" with no override;
  click → `cleanupSetEvening(1, true)`; "Use the studio setting" rendered only while `even_override !== null` → `(1, null)`.
  **C2(c)** Condition and Capture One: switch, Show changes, Mark roller disabled; "Clean-up needs native development".
- **C3(a)** in the real editor: H → three `.cleanup-region` inside `.compose-image` (the picture's own transform, so turns
  and flips carry), positioned at 30/70/5/10, 60/72/4/8, 10/80/6/5 %, labels "Surrounding floor" ×2, "Marked by you";
  toolbar button `aria-pressed` true; H again removes them. Show changes is the same toggle. **C3(b)** `check` +
  `similar_colour` → "Roller near a part of similar colour".
- **C4(a)** Mark roller draws the un-turned source picture (`frameBox` of the source aspect), so the dragged box is in
  source-frame fractions by construction; tested at quarter turns 0 and 1, ±0.005. **C4(b)** remove button →
  `cleanupUnmark(1, 0)`; Escape is routed through the editor's placing key path, closes the mode with no call, Compose stays.
- **C5(a)** tile mark only for `status == check`, title "Roller near a part of similar colour · Set outline unknown";
  `applied` and `null` none. **C5(b)** the split marker equals `publish.rs`'s `" · Check clean-up: "` exactly; line shown,
  summary without it, Publish enabled; no line without a check photo.
- **C6(a)** Take/Retake from `wide_plate.state` (`missing` | `present`), no entry for a Capture One session. **C6(b)** one
  `plateArm(12)`, line with Cancel only when `armed_session_id == sessionId`, one `plateArmCancel()`. **C6(c)** the
  template grid holds no plate text, button or class in the missing/present/armed cases. **C6(d)** `studio_changed`
  re-reads: the line goes, the menu reads "Retake wide plate".
- Every row's test observes its boundary and fails on a wrong outcome (exact strings, exact arguments, exact counts).
- **Assumptions** (handoff 1–7): none contradicts 10L / 10M. (1) and (2) are true gaps of the reads (`CleanupViewDto`
  has no outside count and no marks), recorded as notes; (3) reuses NE15's `sessionSourceOf`; (5)–(7) within delegated
  choices / smallest option.
- **H1–H8 / master plan §3:** UI only; no engine symbols; no on-screen "retouch"; new symbols are `Cleanup…`-prefixed
  components the plan names, not a bare `cleanup`; no live service in tests. Guide `01_product.md` and
  `02_architecture.md` updated.

## Findings
None blocking.

## Notes written to backlog
Under "SC9_cleanup_in_editor_and_shooting reviewer r1" in `docs/implementation/backlog.md`:
1. Marks from an earlier app run cannot be removed (no read carries marks) → a `marks` field on `cleanup_get`.
2. The summary's "things outside the set replaced" part is never fed (no count in the read) → SC12.
3. The publish line is found by splitting the summary string; a wording change in `publish.rs` would hide it.
4. Show clean-up (H) persists when stepping photos.

### Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 marks read | orchestrator: a small Rust follow-up or the next clean-up phase |
| 2 outside count | SC12 |
| 3 structured check list | with the SC6 structured-list note |
| 4 H persists | owner try-out; no action unless disliked |

## Lessons for the plans
- A screen row that needs a value no read carries (C1's outside count, Task 3's "existing marks") should be caught when
  the plan is written: either the phase adds the read or the row says "when known".

## Probe declaration
No production file was touched. Files written: this handoff, the narrative, the plan's Tracker line and Review log,
the backlog. No state changed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
