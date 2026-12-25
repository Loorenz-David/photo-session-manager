---
plan: DS7_product_plan
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: claude-opus (pipeline-reviewer)
---
# Review — DS7_product_plan, round 1

**Gate.** Tracker read `IMPLEMENTED`; checkpoint `ada49b35` exists. Passed. The only commit after it adds this review's prompt, so the reviewed
code tree is `ada49b35`.

## ⚠ OWNER DECISIONS REQUIRED (0)
none

## Verified correct
- **Perimeter.** The 32 committed paths equal the handoff's list. `store.rs`, in the plan, is declared unchanged. `1885f784` (the earlier
  stopped run) holds only a handoff, since replaced.
- **Checks** (reviewer run, one cargo command at a time, no code changed):

| Command | Result |
|---|---|
| `cargo test -p psm-research` | 365 + 832 + 1 passed |
| `cargo test -p psm-illustrate` | 19 + 192 passed |
| `cargo test -p psm-testkit --test suite -- sheet:: illustrator:: cr28_kept_views:: tape::` | 412/412 |
| same program, the 15 modules that failed in the implementer's full run, together | 196/196 |
| `cargo clippy --workspace --all-targets -- -D warnings`; `cargo fmt --all -- --check`; `npm run typecheck` | ok |

  The full suite and `npm test` were not repeated (no UI file changed); they rest on the implementer's stamp. Its 106 failures are in modules that
  pass here on their own, so they are not B4. `p42` and `p43` are not in master plan §7's list (note 5).
- **Production against MC-DI7…DI12 and A1–A19.** The scan, hand actions and run results go through one `recompose`. Inputs are read, sheets composed outside
  the store's lock, and rows written in one transaction that first checks `total_changes()`; changed inputs mean a new plan, and thrown-away files are
  removed. The key covers version, position, scale text, size, drawing, framing, lines without `distance`, marks, numbers and stored
  geometry. `s0` is asked of the engine's `find_scale`, so there is no second size or scale rule. A view with too many lines is set aside and keyed
  `too_many:`. The exception for old published files covers sent files only.

| Row | Judgement |
|---|---|
| C1 | boxes, feet and centres read from the delivered PNGs' pixels, both products, extended group included |
| C2 | front row equal in full; side and top at the new size; approval, zero calls, no run |
| C3 | a trigger fails the last row's write: all rows and the files on disk unchanged; then all change; a second scan writes nothing, one view straightened; a placed end lands on its mark; a hand action under an open run is kept and shown later |
| C4 | unit tables on the real `sheet_key` and `SheetPlan`: every named change gives a distinct key; `distance`, field order and an unused field do not |
| C5 | the height written between compose and store is the one delivered; no file of the first result is left |
| C6 | (a) both views at one smaller scale, one `shrink` line, same write time; (b) card state and words, no file, the other at its own scale, comes back when lines go |
| C7 | relaunch: unpublished moves with no call and approval kept; published keeps sha, NULL key and `change_seq`, also after a line and a Drawn at change |
| C8 | (a) shown value, (b) size-only value, (c) under way then Done or Cancelled through the app's events, (d) nothing sizable: files stay, cards wait, composed once confirmed |

  C6(a)'s "same transaction" rests on equal write times plus the shared write path that C3's trigger proves. C8(c) has no Failed case; the observer arm was read.
- **Re-derived older tests** match the book sentences cited; none is loosened. `ds6_ready` C8 and `cr40` C5 keep their outcome with an old-layout stand-in.
- **Assumptions.** None contradicts the intention. No. 1 has no visible effect; 2, 3 and 4 are told to the owner.
- **H1–H8** hold: nothing is published without confirmation; the write is atomic and repeatable; nothing platform-specific enters core. No live service in the
  suite; no owner data in fixtures.
- **Guide files** updated in the same change.
- The implementer's refused compound command is disclosed; the `rm` was dropped and the directed checkpoint commit made on its own. No finding.

## Findings
None blocking.

## Notes written to backlog
| Note | Destination |
|---|---|
| 1. Pointing a dimension at another field does not re-key the `size:` entries, so a size-only value change on a published session can be missed | DS9 |
| 2. A published session with a view still asked for follows guide changes on its other drawings (from A2) | DS9 |
| 3. A queued run waiting for a size holds the whole session (from A7) | DS9 |
| 4. A drawing asked for can be published with its old file | DS9 |
| 5. `p42`, `p43` missing from the known-module list | orchestrator |
| 6. Comment in `ensure.rs` names the removed `redraw_shape` | DS8 |

Notes 1–3 were found by reading; no test was run for them.

**Lesson for the plans.** A2 and A7 say when a session is asked or held, but not for how long: a view that stays unsized keeps both states open. DS9's
`bring_up_to_date` needs a row for it.

## Write perimeter
This handoff; the plan's Tracker line and Review log; `backlog.md`; `narratives/DS7_product_plan.md`. No code or test changed, no probes, no archgraph
delta. Scratch logs and one script in `/tmp/ds7rev_*`. Nothing committed.
