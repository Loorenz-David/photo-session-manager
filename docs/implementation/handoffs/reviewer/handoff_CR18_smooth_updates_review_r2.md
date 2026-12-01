---
plan: CR18_smooth_updates
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-01
actor: opus
---
# CR18 — Installing a new version just works — re-review r2

**Verdict: APPROVED_WITH_NOTES.** Fix 1 resolved R1-B1 exactly as corrected. No blocking item remains, so triage is
empty. r1's six notes carry forward in `docs/implementation/backlog_corrections/CR18_smooth_updates.md`. Tracker →
`APPROVED`. The narrative is written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
r1 settled everything except R1-B1: the perimeter of U1–U3 and close, all 21 rows at their boundary, QT/HE/LO/IN/RS/SG
by reading, assumptions 1–9, and H1–H8. This round covers only the fix delta and the seam it changed.

## Gate
The Tracker line read `IMPLEMENTED (2026-12-01, claude-opus) — fix 1: R1-B1 resolved …`. The fix checkpoint `413f8795`
("CHECKPOINT (not approved): CR18 fix r2 — R1-B1 codesign -dv --verbose=2") is in `git log`. Gate passed.

## Perimeter check
- `git show --stat 413f8795`: `tools/release/release.sh` (+1 −1), `docs/implementation/plans/CR18_smooth_updates.md`
  (the Tracker line and the appended "fix r2" Review log entry, checked by diff), and the fix handoff. R1-B1 allowed
  `tools/release/release.sh` only. The other two files are the fix role's own bookkeeping. **Nothing outside the
  perimeter.**
- `git diff 413f8795 HEAD`, with `docs/implementation/prompts/` excluded, is empty. The only later commit, `18216d81`, is
  this round's prompt. `git status --porcelain` was clean at the start.

## Findings resolved
### R1-B1 — a release signed with the local identity always stopped at step 3 → **resolved as corrected**
- `tools/release/release.sh:144` is now `details="$(codesign -dv --verbose=2 "$app" 2>&1)"`. The ad hoc grep
  (`^Signature=adhoc`) and the identity grep (`grep -F -q "Authority=$identity"`) are unchanged, which is what the
  correction asked for.
- **New evidence, read-only, on this Mac:** `/Applications/Claude.app` gives 0 `Authority=` lines at `-dv`. At
  `-dv --verbose=2` it gives three (`Authority=Developer ID Application: …`, `…Certification Authority`, `Apple Root CA`).
  The fixed line therefore emits the leaf `Authority=<name>` that the identity grep matches. The installed ad hoc
  `/Applications/Session Manager.app` gives `Signature=adhoc` at `-dv --verbose=2`, so the ad hoc branch still passes.
  Under `set -euo pipefail` this cannot fail on its own: `codesign -d` exits 0 on a signed bundle, and `--verify` has
  already run on the line before.
- **Test coverage of the changed line:** no suite test reaches line 144. C8(a)/(c) run `--dry-run`, which exits before
  step 3. C8(d) runs `--package`, which is step 5 only. That is the r1 position: real build and signing stay outside the
  suite by the plan's rule. The owner's try-out step 2 is the live check. It is not a B2, because RS3's rows are tested
  at their dry-run boundary and none of them claims step 3's live output.

## Checks run (each once, one at a time, flow.md §4A; tree `18216d81`, clean)
These runs follow the prompt's instruction. The code tree equals the fix stamp's tree (`413f8795`), so they confirm that
stamp. They are not variation.
- `bash -n tools/release/release.sh`: ok.
- `cargo test -p psm-testkit --test suite cr18_smooth_updates::`: **19 passed**, 0 failed.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo fmt --all -- --check`: clean.
- `npm run typecheck` (apps/desktop): ok.
- No crate was touched by the fix (one shell script), so no crate tests or full suite were run. The r1 / implementer L4
  stamp stands for the Rust and UI code, which this round did not change.

## Changed seam, read adversarially
- Step 3 as a whole: `codesign --verify --deep --strict` comes first and fails hard under `set -e`. Then the details are
  read and one of the two greps applies, chosen by `signed_by`, which step 2 decided from `security find-identity`. On
  failure, both branches print the details to stderr and `exit 1` before step 4, so no zip is written. That matches RS3/RS4.
- Seen in passing, **not a note** (the over-engineering test rejects it): `grep -F "Authority=$identity"` is a substring
  match, so an identity named "X" would also accept "X 2". The identity name is the script's own default or the owner's
  `PSM_SIGNING_IDENTITY`, so no real case reaches this.
- The header comment (line 13) still reads "Authority=<identity> or Signature=adhoc". That is accurate.

## Triage (flow.md §5)
| Item | Class | Why |
|---|---|---|
| (none) | — | No blocking item remains after fix 1. |

## Remaining findings
None blocking. Notes, unchanged from r1, carry forward in `docs/implementation/backlog_corrections/CR18_smooth_updates.md`.
One status line was added this round: note 1's code half is fixed, but its contract text (`master_plan_corrections.md`
§5 RS3 and the plan's "What planning found") still says `codesign -dv`.

### Carry-forward dispositions
| Note (r1) | Route | Destination |
|---|---|---|
| 1 RS3 contract says `codesign -dv` | plan | orchestrator: amend `master_plan_corrections.md` §5 RS3 text |
| 2 deadline line lost after a clean quit's flush | production | backlog_corrections, next quit/logging phase |
| 3 dry-run tests call `security find-identity` | verification | backlog_corrections, no action unless a locked keychain shows up |
| 4 three plan facts the implementer corrected | plan | orchestrator: planner lessons ("grep the suite for restarts on one data folder") |
| 5 installer's "Nothing was changed." after signalling | book wording | owner, with the next book 11 §6 revision |
| 6 tracker actor `codex` under `PSM_IMPLEMENTER=claude` | process | orchestrator: run_phase prompt template |

## Lessons for the plans
- A command whose output a script greps for (here `Authority=`) should have its exact output checked on the build Mac
  when the contract is written. RS3 named `codesign -dv` from memory, and the implementer followed it word for word.

## Files this review wrote
- `docs/implementation/plans/CR18_smooth_updates.md`: the Tracker line (→ APPROVED), and a Review log entry "re-review
  r2" appended.
- `docs/implementation/backlog_corrections/CR18_smooth_updates.md`: one r2 status line appended.
- `docs/implementation/narratives/CR18_smooth_updates.md` (new).
- This handoff.
- No production or test file was edited. No probe was made. The `codesign -d` reads are read-only. The cargo and npm runs
  wrote only to their build folders. Nothing was committed.
