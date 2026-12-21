---
plan: SC10_plates_on_phone
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: claude-opus (pipeline-reviewer)
---
# SC10_plates_on_phone — review r1

**Verdict: APPROVED_WITH_NOTES.** Gate: tracker read IMPLEMENTED; checkpoints `20c7157b` and `048ba6e4` are in `git log`.

## Verified correct
- **Perimeter.** `git diff --stat 20c7157b^ 048ba6e4` = the plan's files + the orchestrator note's widened perimeter
  (`phone_view.rs`, `sc1_plates.rs`, `api.ts`, `prediction_cases.json`) + the disclosed deviations (`PhoneApp.tsx`,
  `predict.ts`, `core/ports/store.rs`, `infra/sqlite/{store.rs, develop.rs}`), plus the runner's handoff/state files.
  Nothing undeclared. Working tree clean before and after the review.
- **Checks (each run once, sequentially).** `cargo fmt --check` 0; `cargo clippy --workspace --all-targets -- -D warnings`
  0; `cargo test -p psm-testkit --test suite native::sc1_plates` 21/21; `cr13_prediction_cases::` 1/1;
  `npm run typecheck` 0; `npx vitest run src/phone src/lib/query/__tests__/cr30_read_guard.test.ts` 61 files / 562 tests.
  The implementer's full `npm test` stamp stands (its one red test is the known `p33_split_grid` C4(d) flake, backlog
  "P35 → P33"; not in this phase's area).
- **C1.** `WidePlateRow` + `state.ts` `widePlateLine`: armed → "Next shot is the wide plate…"/Cancel; present →
  "Wide plate · HH:MM"/Retake; missing → "No wide plate yet"/Take. `plateTime` is byte-identical to the Mac's
  `useStudio.plateTime`. Tests pin exact text and the exact button list.
- **C2(a).** `plateAction` sends one request via `SessionSync.act`, no local state change; test holds the Mac, asserts
  one `POST /plates/arm {session_id: 7}` and the unchanged row, then after `{ok}` + re-read still unchanged.
- **C2(b).** Armed only once the feed says so; Cancel → exactly one `/plates/cancel` (path and body pinned).
- **C2(c).** `predict.ts` `taking` and `apply(capture)` return the view as is while `wide_plate.armed` (MC-SR7 §3). The
  test fires the phone shutter while armed and pins drawer facts ("Current shot 01/03", "Images 2 main · 1 condition"),
  the current dock shot and the dock tiles through the press, the exposure report and the Mac's new view; it would fail
  if the phone predicted a shot.
- **C3(a).** Three states; nothing plate-like (text, class, testid, aria-label) anywhere outside the drawer.
- **C4(a).** No `plates` feature → no row, no `/plates` request. Feed without `wide_plate` → no row.
- **C4(b).** `phone_view_build` fills `wide_plate` only when `StoreTx::session_development_source(session_id) == Native`,
  inside the view's transaction; `session_source_in` is a verbatim extraction of the old `DevelopStore::session_source`
  body (absent/unparseable → Capture One), so the Mac's existing reader is unchanged. The HTTP test asserts no key for a
  Capture One session and the exact object after `set_session_source(Native)`. `set_session_source` emits
  `SessionChanged`, so a paired phone re-reads and the row appears without a reconnect.
- **C5(a).** `plateArm`, `plateCancel` are ACTION in `readGuard.ts`; `cr30_read_guard` green.
- **C5(b).** A `session` message → exactly one `GET /session`; the row follows; no plate request.
- **H1–H8.** No external write (H1), no RAW touched (H2), no pixel work (H3), feed read is idempotent (H4), no UI
  automation (H5), commerce untouched (H6), H7 grep of `crates/{core,infra,integrations}/src` and `src-tauri/src` clean
  (the `DevelopSource` label already lives in core, MC-ND14), the rule sits in the core service and routes stay thin (H8).
- **Guide.** `02_architecture.md` §Studio clean-up describes the phone row and the native-only feed accurately.
- **Assumptions** read: none contradicts the intention. The "native = stored column" assumption was chosen by the
  orchestrator's binding note; its divergence from the Mac's rule is reported to the owner and backlogged.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
1. The phone's "native" (stored `development_source`) and the Mac's ⋯ menu (`useNativeSession`) can disagree.
2. A Capture One session's open arm still shortens the feed's `holds_until` while the phone shows no row.
3. Plan lesson: the Files list missed `PhoneApp.tsx` and `predict.ts`, and the C4(a) Capture One half needed a feed change.

Carry-forward: notes 1–2 → the native/studio clean-up backlog (candidate: SC12 or a corrections pass); note 3 → the
orchestrator's planning lessons.

## Lessons for the plans
Phone rows that depend on session properties should first check what `PhoneSession` actually carries; list the file
that wires the drawer's props (`PhoneApp.tsx`) whenever the drawer gains a section.

## Files written by this review
`docs/implementation/plans/SC10_plates_on_phone.md` (Tracker line, Review log entry), `docs/implementation/backlog.md`
(one entry), `docs/implementation/narratives/SC10_plates_on_phone.md` (new), this handoff. No production code touched, no
probes, no state side effects. Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
