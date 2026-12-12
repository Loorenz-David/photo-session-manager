---
plan: MG5_time_indicator
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# MG5 — the header time indicator: re-review r2 (after fix 1)

**Gate.** The tracker said `IMPLEMENTED` with the fix-1 note. The fix checkpoint `617f1bfd` ("CHECKPOINT (not approved):
MG5 fix 1 …") is in `git log`, and its parent is the fix prompt `60812352`. HEAD `6c454f1a` adds only this round's
prompt. The tree was clean at entry. Passed.

**Review history.** In r1, 19 of 20 rows held, along with every word, tone and action, no time computed, H1–H8,
assumptions 1–9 and the guide. One B1 was open: MG5-R1-F1, where C5(c)'s ellipsis did not happen in WebKit. This round
re-checks only F1's seam (`manager.css`) and what it reaches (every indicator state's layout).

**Verdict: APPROVED_WITH_NOTES.** F1 is resolved as its correction said. Nothing blocking remains. There are 2 new
notes for the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Perimeter check
- `git show --stat 617f1bfd` lists `apps/desktop/src/features/manager/manager.css` (+2), `handoffs/implementer/handoff_MG5_time_indicator_fix_r2.md`
  (new) and `plans/MG5_time_indicator.md` (Tracker line + one Review log entry). These are exactly the files F1
  allowed. No other file changed.
- `git diff 617f1bfd HEAD -- apps/ crates/` is empty. The code tree I reviewed is the fix's stamped tree.
- The fix handoff declares the same three paths, plus scratch in `/tmp/mg5fix.mmKw8e/` and a git-ignored `dist/`
  rebuild. There are no divergences. The record matches the tree.

## Findings resolved
| Finding | Correction asked | What the fix did | Verdict |
|---|---|---|---|
| **MG5-R1-F1** (B1, production): a long text is not cut with an ellipsis; it spills over the header | Add `.mg-indicator .sk-status, .mg-indicator .sk-status-line { max-width: 100%; }` to `manager.css` (or an equivalent rule with the same measured result); record a WebKit measurement; no suite layout test | The rule verbatim, plus one comment line. A 10-row WebKit 27.2 table: before → after. No test added. | **Resolved** |

**Reviewer's own evidence (variation, not a re-run).** I used Playwright 1.65.1 and WebKit 27.2 (build 2336) on a
scratch page in `/tmp/mg5r2.vISZ/`. The page links the repo's own `kit.css` and `manager.css` at `617f1bfd`, has the
global `border-box`, and puts a 10 px camera-dot stand-in after the indicator.
- **At 1 000 px (the fix's condition):** rows A–I reproduce the fix's "after" column exactly. The 60-character SKU,
  the SKU + note and the waking sentence each have pill right = indicator right = 469, an ellipsis, and the dot at 477.
  The short and action states are unchanged (269, 447, 349/425, 288/365, 255, 303/375). Every row is one line (23 px).
- **New condition, a 260 px row (not measured by the fix):** the waking sentence (with detail), `Time tracking off`
  (the link) and the plain states each end at the indicator's edge (242) with an ellipsis. The fix's rule works when
  the indicator is squeezed as well as at its 340 px limit.
- **Same 260 px row, the action states:** the pill clamps, but the `Continue` / `Try again` / `Settings` button ends
  72–77 px past the indicator (319 vs 242). See note N2.

**Checks.** I ran `npx vitest run src/features/manager`: 6 files / 41 tests green. I ran `npm run typecheck`: green.
Both were run once, as the prompt directs. Authorisation recorded before the run: the code tree is identical to the
fix's stamp, so this run is the prompt's directive, not variation. The fix's closing stamp stands on the same code
tree: `npm run build` green, `npm test` 303 files / 2 173 tests. No Rust or bindings changed, so no cargo, clippy or
fmt command applies.

**Seam read adversarially.** The rule only adds `max-width: 100%` to two kit containers, and only under
`.mg-indicator`. It cannot reach any other `StatusPill` user, such as Settings → Manager or the kit pages: the selector
is scoped and `manager.css` adds no unscoped kit rule. The link variant (`.mg-indicator-link` → `.sk-status`) is
covered by the same descendant selector (row H, both widths). No colour, spacing or inline style was introduced. C8
(kit classes only) still holds.

## Triage
No blocking item remains after fix 1, so there is nothing to triage as MUST or DROP.

| Item | Class | Why |
|---|---|---|
| (none blocking) | — | F1 resolved; both new observations are notes under flow §5 (no row, no H1–H8, suite green) |

## Remaining findings
None blocking. Notes, written to `docs/implementation/backlog_manager/MG5_time_indicator.md` with a pointer line in
`docs/implementation/backlog.md`:
- **N1 (note, owner look question): the waking sentence is always cut by its last few letters.** It needs about 346 px
  at the 340 px limit (implementer Assumption 8), so it shows `…when it is rea…` and the full text is in the `title`.
  This is the outcome F1 asked for, and C5(c) allows an ellipsis. The fix session saw it too (its observation 1). Route:
  owner at the try-out (it is in the narrative's "Choices made for you": a slightly wider limit or shorter words).
- **N2 (note, speculative layout robustness): when the header squeezes the indicator, an action button runs past it.**
  Measured only in a 260 px row. The window's minimum width is 1 100 px (`tauri.conf.json`), and the real session
  header was not measured, so it is not shown reachable. The fix did not make it worse: before the fix the whole line
  was content-sized. It matches the fix's observation 2. Route: MG8 or the kit, only if try-out step 8 shows it.
- The r1 notes are still open and were untouched: StrictMode "Tracking resumed", MG4's Test-connection latch, and the
  plan lesson.

### Carry-forward dispositions
| Note | Destination |
|---|---|
| N1 waking sentence cut at 340 px | owner via the narrative ("Choices made for you"); master plan §4.9 words or the 340 px limit if the owner asks |
| N2 action button past a squeezed indicator | MG8 (same feature folder) or the settings kit, if the try-out shows it |
| r1: StrictMode stuck "Tracking resumed" | MG8 (unchanged from r1) |
| r1: Test connection vs the "couldn't start" latch | MG9 live check / owner via coordinator (unchanged) |
| r1: plan lesson (layout evidence, `note` field) | coordinator, plan template (unchanged) |

## Lessons for the plans
- A layout correction should name the conditions its measurement must cover: the limit width **and** a squeezed width.
  F1's correction named only the limit. The squeezed width is where N2 appears.

## Probes and side effects (declaration)
- No production or test file was touched. Per flow §4, no mutation probes were run.
- Scratch outside the repo: `/tmp/mg5r2.vISZ/` (`page.html` derived from the fix's page with narrow rows added, and
  `probe.cjs` copied). It links the repo's CSS by path and does not modify it.
- One stray `find /` from my side was killed. It wrote nothing.
- No database, settings or Manager state was touched.

## Files written by this review (full write perimeter)
- `docs/implementation/handoffs/reviewer/handoff_MG5_time_indicator_review_r2.md` (this file)
- `docs/implementation/plans/MG5_time_indicator.md` (Tracker line → APPROVED; Review log entry "re-review r2")
- `docs/implementation/narratives/MG5_time_indicator.md` (the planning draft rewritten for approval)
- `docs/implementation/backlog_manager/MG5_time_indicator.md` (N1, N2 appended)
- `docs/implementation/backlog.md` (one pointer line)

Nothing committed. No archgraph in this repo.
