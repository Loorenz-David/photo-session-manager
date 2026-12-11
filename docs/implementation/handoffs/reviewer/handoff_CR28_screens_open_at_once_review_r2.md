---
plan: CR28_screens_open_at_once
role: review
round: 2
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-08
actor: claude opus 5.5 (pipeline-reviewer)
---
# CR28 — Screens open at once: re-review r2 (after fix 1)

**Verdict: APPROVED_WITH_NOTES.** Fix 1 resolves review r1's three blocking findings (B1-1, B2-1, B2-2) as their
corrections asked. Its one divergence is declared and sound. Every check is green. One new note was seen in passing and
written to the backlog. Tracker → `APPROVED`; Review log entry "re-review r2"; narrative written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Review history
r1 settled ML (U1), OW (U2) and KV's serving, revision and generation rules, the 28 template writes, KV6, H1–H8 and
Assumptions 1–8, and left three findings. This round covers only the fix's seam: the item-write announcements, C10(f),
C4(a) and C6(c).

## Gate
The Tracker line showed `IMPLEMENTED` with the fix 1 note. Checkpoint `1a2d4ad4` exists (parent `b31376cc`).

## Perimeter check
`git show --stat 1a2d4ad4` lists:
- `crates/integrations/src/kept.rs`, `session_actions.rs`, `item_pick.rs`;
- `apps/desktop/src-tauri/src/commands/items.rs`, `attributes.rs`, `search.rs`;
- `crates/testkit/tests/suite/cr28_kept_views.rs`, `cr28_open_never_waits.rs`;
- `docs/guide/04_change_impact.md`;
- the plan file (Tracker line and Review log only).

Every path is in r1's allowed files for B1-1, B2-1 or B2-2. `phone/routes.rs` was allowed but needed no edit (declared).
The commits after `1a2d4ad4` touch only `docs/implementation/handoffs/` and `docs/implementation/prompts/`. No
undeclared path.

**Checks**, run once each, one command at a time, on tree `f3231cea` (clean; its code equals `1a2d4ad4`):

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- cr28_open_never_waits:: cr28_kept_views::` | 27 passed |
| `cargo test -p psm-integrations --lib` | 165 passed |
| `cargo test -p psm-desktop --lib` | 142 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |

The fix's full-suite stamp stands: 2208 passed, workspace rest green, vitest 1833.

## Findings resolved

### B1-1: resolved
`KeptViews::item_changed(item_id)` covers every entry whose kept session view shows the item. Entries whose session
view is not built yet cannot be matched to an item, so they are included too. For each entry it:
- marks all four parts stale;
- queues the session for a rebuild;
- marks the pages stale.

`Part::stale` raises the part's generation, and `Part::offer` refuses a build whose ticket predates the write. So a
rebuild already running when the write lands cannot store the old answer. The marking happens synchronously, before
the command returns. A read right after the write therefore falls back to the store, even though the revision did not
change.

**Call sites.** I grepped for `set_type`, `update_identity`, `read_integration_values`, `set_value`, `clear`,
`fill_defaults` and `keep_link` across integrations, research and the desktop commands. Every site on r1's list
announces after its write succeeded:
- `session_actions::set_type`, which is now `item_type_set`'s body;
- `item_update_identity`;
- `item_pick::read_values` (adopt, refresh, start);
- `form_read_integration`, `attribute_values_set`, `attribute_fill_defaults`;
- the `decision` helper (accept, accept all, clear, conflict resolve);
- `session_actions::set_field` (Mac and phone);
- `search` `put`, `search_put_back`, `search_keep_link`.

The only uncovered site is research's own shop read, which was outside r1's file list (note 1). None of these calls is
made while the store connection is held (`with_service` opens no transaction). So the kept state lock is never taken
under the store lock by these paths, and there is no lock-order hazard.

**Divergence.** `item_type_set`'s body moved to `session_actions::set_type`: same `ItemsService::set_type`, with the
App's clock. The divergence is declared, keeps behaviour, and lets the suite reach the announcement. Sound.

**Row C10(f).** The test runs `set_type(I, "Tables")`, then `set_field(S, Extensions, 2)`. After each, it checks that
`instant::session_view` and `instant::template_view` equal the store's builds, then checks `Some(Tables)` and then the
set's `rule_id`. That is the row r1 asked for, at its boundary. The type half reddens without the announcement: the
kept view stays `Chair` at an unchanged revision, so the part would still be served. The set-field half is also
announced by RU6's `SessionChanged`, as declared. It still observes the outcome the row names.

Guide 04 has a row for the new coupling.

### B2-1: resolved
`cr28_c4a_session_view_one_acquisition` now builds the row's S under `with_camera_and_shop()`:
- 24 Main photos: 22 plain plus 2 shot through the camera;
- one framed, one split and one with an `uploaded` gallery link;
- two exposures, one with a quick picture file;
- 3 Condition and 3 unreviewed.

It asserts:
- `upload_states`, `quick_previews` and `exposures` element by element, against per-photo expectations in the view's
  order;
- compositions equal to `compositions_in_session` in view order;
- the framed rect and the split kind;
- `locks=1`.

All-`None` vectors, or a fact on the wrong photo, now fail. One detail: the exposed photo has no quick picture while
the quick one does, so the test tells the two reads apart.

### B2-2: resolved
`switched_to(folder)` waits until the fake records `set_current_collection:…/<folder>` after open S, open T and leave.
That is the last Capture One call of `activate` and `deactivate` in camera-independent mode; after it come only
`collection_switched` (a time note) and `editor_follows`. `slow_step` counts at the funnel's entry, before the op is
recorded, so any held-across step of the switch has already been counted. No `TestApp` set-up records an `_Unassigned`
collection beforehand, so the last wait really waits for the leave. No open is overtaken now, so both `activate` and
`deactivate` run under the detector.

## Triage
No blocking item remains, so there is nothing to classify as MUST or DROP. Nothing goes to `backlog.md` as a dropped
item.

## Remaining findings
None blocking. Two notes, seen in passing, were written to `docs/implementation/backlog_corrections/CR28_screens_open_at_once.md`
under "Re-review r2 notes". That is the plan's named notes file for this track.

1. **Research's writes do not tell the kept set.** `ResearchRuns::shop_read` (`crates/research/src/runs.rs` :530) runs
   `read_integration_values` without `item_changed`. The research service announces only `ResearchChanged`, which
   `KeptViews::heard` ignores. If the shop's type or title changed after adoption, or a research result changes a
   value a property set tests, the kept views lag until the session's next change message. This is not reproduced in a
   flow. It is the same family as B1-1 and was outside its file list. Note, not blocking: it is speculative and rare.
   The fix is one call in the research wiring, or `heard` treating `ResearchChanged` as a session change.
2. **`item_changed` also runs on a failed shop read** (`item_pick::read_values`, `form_read_integration`). This is
   harmless (one extra rebuild). It is recorded so nobody "fixes" it into a missed mark.

## Lessons for the plans
- The inverse table that r1 asked for ("every write that changes a kept part → its announcement") still has one
  unlisted writer: the research engine. CR29's plan (the window's query cache, invalidated by change messages) should
  list research's writes explicitly. The likely answer there is to treat `ResearchChanged` as a session change.

## Write perimeter (this session)
- `docs/implementation/plans/CR28_screens_open_at_once.md`: the Tracker line (→ APPROVED) and the Review log entry
  "re-review r2".
- `docs/implementation/backlog_corrections/CR28_screens_open_at_once.md`: the section "Re-review r2 notes".
- `docs/implementation/narratives/CR28_screens_open_at_once.md`: new.
- This handoff.
- **Probe declaration:** none. No production or test file was touched or created; the only changes are build outputs
  under `target/`.
- No commits (the runner commits).
