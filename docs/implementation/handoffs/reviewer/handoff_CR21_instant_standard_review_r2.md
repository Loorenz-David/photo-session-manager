---
plan: CR21_instant_standard
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-06
actor: opus
---
# CR21 — The instant standard — re-review r2 (after fix 1)

**Verdict: APPROVED_WITH_NOTES.** The single blocking finding of r1 (F1) is resolved as its correction's first option
said: `RevisionedRead.read` follows IA8 rule 3 exactly again. The perimeter is exact, every check is green, and nothing
new blocks. The two r1 notes (N1, N2) stay open in the backlog, routed to CR22. No triage was needed (no blocking item
remains).

**Review history.** r1 verified all 41 rows, the phone's wire, IA3, IA4, IA7, IA6 parity, the IA8 listener check and
H1–H8, and raised one B1 (F1, the no-progress guard in `RevisionedRead.read`) plus notes N1, N2. That ground is settled
and was not re-verified; this round covers the fix's seam only.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- Tracker line read `IMPLEMENTED (2026-12-06, opus) — fix 1: F1 resolved …`.
- Fix checkpoint `8ce7c331` ("CHECKPOINT (not approved): CR21 fix 1 — IA8 rule 3 restored (F1)") is in `git log`;
  HEAD `5eb1ffd5` adds only runner commits (fix handoff, plan file, re-review prompt). `git status --porcelain` clean at
  entry.

## Perimeter check
`git show --stat 8ce7c331` — 7 files, every one inside F1's allowed list:

| File | Allowed by F1 as |
|---|---|
| `apps/desktop/src/lib/instant/revisioned.ts` | the production file |
| `apps/desktop/src/lib/instant/__tests__/cr21_revisioned_read.test.ts` (new) | "one added case in a `lib/instant/__tests__/` test" (declared divergence: new file, see below) |
| `apps/desktop/src/features/workspace/__tests__/t2_template_containers.test.tsx` | test fakes that relied on the guard |
| `apps/desktop/src/features/workspace/__tests__/p08_workspace_ui.test.tsx` | the same |
| `apps/desktop/src/features/compose/__tests__/harness.tsx` | the same |
| `apps/desktop/src/features/compose/__tests__/cr16_quick_framing.test.tsx` | the same |
| `docs/guide/02_architecture.md` | the guide line (~:1374) |

- `git diff --name-only 3281c48a HEAD`, non-doc paths = exactly the six code/test files above. No Rust file, nothing
  under `src/phone/__tests__/`, `prediction_cases.json` untouched.
- The fix's handoff Files changed equals the commit. Nothing extra, nothing missing.
- **Divergence (declared, sound):** the one core-mechanism case went into a new file rather than an existing one,
  because the only test in `lib/instant/__tests__/` covers prediction parity, not the reader. It is one case, in the
  allowed folder, on a listed core mechanism (`RevisionedRead`). Not a finding.

## Checks (once each, one command at a time)

| Command | Tree | Result |
|---|---|---|
| `cd apps/desktop && npx vitest run src/lib/instant src/features src/phone` (F1's re-run set) | `5eb1ffd5`, clean | 215 files / 1569 tests ✓ |
| `cd apps/desktop && npm run typecheck` | same | ✓ |
| `cargo fmt --all -- --check` | same | ✓ |
| `cargo clippy --workspace --all-targets -- -D warnings` | same | ✓ (no Rust changed since `3281c48a`; run because the prompt lists it) |

No cargo test was run: F1 named no Rust test and the fix touched no crate (flow §4A, the implementer's stamp stands for
Rust). The fix's own stamp (`npm test` 218 / 1584 on `8ce7c331`) is consistent with the re-run set above.

## Findings resolved

### CR21·R1·F1 — resolved (correction option 1, "restore rule 3 exactly")
- **Production.** The guard
  `if (view.rev !== undefined && before !== null && view.rev <= before) this.wanted = Math.min(this.wanted, before);`
  and its `before` capture are gone. `read()` is now: offer (rule 1), then `follow()` → one more read iff `again` or
  `wanted > held()`.
- **Phone unchanged (v12 PL note).** I compared `RevisionedRead` with the pre-CR21 `phone/sync.ts` (`3e6c5452^`):
  `offer`, `follow`, `read`, `refresh`, `message`, `opened` and `act` are identical line for line; the only addition is
  the Mac-only `actRevision` (r1-settled, used by `useWorkspaceState`'s lane, not by the phone). So the phone's reader is
  again exactly SY3.
- **No loop in production (the reason the guard existed).** Checked every `RevisionedRead` owner:
  - the workspace's session and template readers read `getSessionView` / `getTemplateView`, whose `rev` is
    `instant::session_view` / `template_view` → `revisions().of(session_id)` read before building; every `session_rev`
    signal for that session carries a value `bump(session)` returned, so `of(session)` ≥ every signal sent before the
    read starts;
  - `revisionedLoad` (the lists, the header's row, the remote item) answers `seen` captured at read start, which is
    ≥ every offered revision; a load that throws ends in `failed` with no follow;
  - action answers (`actRevision`) want `rev` = `of(session)` read after the act (`instant::act`), reachable by the next
    read;
  - a view without `rev` (untemplated template view → `null`) goes to `covered = wantedAtStart`, so the chase ends.
  Hence rule 3 can request at most one extra read per burst, as IA8 says.
- **Test.** `cr21_ia8_a_signal_during_a_read_that_brings_nothing_newer_is_still_read` asserts the outcome at the
  reader's boundary (reads started, `shownRev`, applied revisions). Traced by hand against the old code: read 2 answers
  10, the guard lowers `wanted` 11 → 10, `follow` reads nothing → `readsStarted` stays 2 and `shownRev` 10, so the test
  fails on the bug and passes on rule 3 (3 reads, shows 11, no fourth). Its fake answers at the revision current when a
  read starts, as the Mac does. Traces to IA8 / core mechanism `RevisionedRead`; not an orphan.
- **Construction fakes.** The four edited test files made their fake Mac answer at the current signalled revision
  (`delivered.rev` getter, `signals.at`) instead of a fixed `0`/`10` below their own signals. No assertion changed (read
  in the diff). This is exactly the fixture rule r1's lessons named.
- **Guide.** `02_architecture.md` ~:1371–1376 now states rule 3 (one more read whenever a newer signal arrived, even
  after a read that brought nothing newer), why it cannot loop, and the fixture rule for fakes.

## Triage
No blocking item remains, so no MUST/DROP classification is needed.

| Item | Class | Disposition |
|---|---|---|
| — | — | — |

## Remaining findings
None blocking. Open notes carried from r1 (already in `docs/implementation/backlog_corrections/CR21_instant_standard.md`;
nothing new added this round):

| Note | Destination |
|---|---|
| N1 — the lane's undo record does not notice a history step made elsewhere (IA11) | CR22 (the phone joins the shared lane) |
| N2 — answers outside the instant commands carry `rev: 0` | CR22 (reorder, move, template drop through `instant::act`) |

Seen in passing, not a finding: the compose harness and `p08` fakes expose `rev` as a getter, so a view object built
earlier reports the current revision when read. This only makes the fakes answer "as the Mac would now"; no test relies
on an older view being refused. Over-engineering test: not worth a note.

## Lessons for the plans
- Already recorded in r1 and confirmed by this fix: a fake Mac in an IA8 row answers every read at a `rev` ≥ every
  signal it sent. CR22's fixture lines should say so, since CR22 moves more views and the phone onto the shared lane.

## Probe declaration
No probe files, no production edits, no database or state touched. `git status` after the checks showed only this
review's own files.

## Files written by this review
- `docs/implementation/plans/CR21_instant_standard.md`: the Tracker line (→ APPROVED) and a Review log entry.
- `docs/implementation/narratives/CR21_instant_standard.md`: new (the owner narrative).
- This handoff.

Nothing committed (the runner commits).
