---
plan: intention-09D
role: inventory
round: 1
state: OWNER_DECISIONS_PENDING
owner_cards: 1
date: 2026-12-11
actor: pipeline-inventory (Claude Opus 5.5)
---
# Mechanism inventory of 09D — handoff, round 1

**Summary.** Gate passed (book map RATIFIED; 09D row and chapter header RATIFIED). Inventoried 09D against contract v2,
the wake addendum, our code and Manager's code; ran four probes on an isolated local Manager. Wrote §10A into 09D:
contracts MC-MG8…MC-MG16 (deepening MC-MG1…MC-MG7), ledger rows M-MG8…M-MG12, rewordings of M-MG1/2/3/5/7 so a
test can decide them, resolutions R-MG1…R-MG8 for ratification. Two silent defects were found and confirmed live:
(1) Manager applies a late `takeOver` retry from a superseded instance (contract says `stale_ignored`) → mitigated by
contract (R-MG4); (2) a republish without a reference marks a tracked step inaccurate → owner card I1. No material
semantic change: 09D stays RATIFIED. Nothing committed (the orchestrator commits).

## ⚠ OWNER DECISIONS REQUIRED (1)

**Card I1 — When a piece is republished, may Session Manager mark Manager's photo time as wrong?**
*Story.* You shoot the armchair on the studio Mac; Manager books 40 real minutes, and the first publish closes the
step. Weeks later the work Mac fixes a typo and republishes. That Mac never tracked the armchair, so today's rule
sends "time inaccurate", and Manager marks your 40 minutes as wrong; the armchair's cost falls back to the typical
time. We made this happen on a local Manager.
*Branches.* (a) Keep the rule: a publish from a Mac that did not track the piece always marks the time. (b) Mark only
a step that this publish actually closes: send the completion, and only when Manager says it just closed a step this
Mac never tracked, mark that step.
*Recommendation.* (b): untracked new work is still marked, and real minutes recorded earlier are never undone.
*On silence.* The gate holds for the completion sender; the rest can be planned.
*Trace.* 09D §7, §10A MC-MG13, M-MG2.

(Technical note for the planner if (b) is chosen: the outbox row sends `complete` with `markTimeInaccurate: false`;
on `result: completed` for an item with no accepted task work it then sends `POST mark-time-inaccurate` with the
answer's `photographyRef` (`background`), the row staying `pending` until that answer is final; M-MG2's last clause
becomes "a step is marked exactly when this completion closed it and no task work on the item was accepted".)

## Inventory (ranked by silent-failure risk)

| # | Mechanism | Risk | Contract status |
|---|---|---|---|
| 1 | Which session is tracked (the "active session" input) | **Silent, high**: the backend's `active_session_id` does not move for archived/shop-only items (10H MC-H3.4) and is restored at launch → time on the wrong item, card 4 unreachable | **Defined** MC-MG8 (R-MG1, R-MG2) |
| 2 | `takeOver` on retries across Macs | **Silent, high** (probe P1): a late retry pulls time back from the Mac the photographer moved to | **Defined** MC-MG11 §4–§5 (R-MG4) |
| 3 | `markTimeInaccurate` + `photographyRef` | **Silent, high** (probe P2): republish marks real time; ref freshness undefined | **Defined** MC-MG13; product choice → **card I1** |
| 4 | Published? derivation | **Silent, high**: "shop product already had photos when the session took it" was stored nowhere durable (`archived_images` is rewritten by clearing/Refresh; remote state flips to Local after bring back) → READY tasks reopened | **Defined** MC-MG10 (new write-once fact + backfill; R-MG3) |
| 5 | Completion outbox transaction seam | Silent, high: lost/extra completions | **Defined** MC-MG12 §1–§2 (grounded: `Store::complete_publish_item`, `crates/infra/src/sqlite/store.rs:4502`, the single success commit called from `crates/core/src/services/publish.rs:1235` for every publish kind) |
| 6 | Desired-activity derivation, change detection, coalescing | Silent, medium-high: duplicate/missing sets, flip-flop | **Defined** MC-MG11 §1–§3 |
| 7 | Idle signals (timer, lock, sleep, phone, new photo) | Silent, medium: lunch booked or time lost | **Defined** MC-MG9 (macOS sources named; plan picks the binding) |
| 8 | Latches (`changed_in_manager`, `INSTANCE_SUPERSEDED`) vs idle resume | Silent, medium: a nudged forgotten Mac resumes or steals | **Defined** MC-MG11 §8 (R-MG7) |
| 9 | Outbox ordering, held rows, retention, asleep wait, Stockholm hours | Silent, medium: stalled queue, night knocking | **Defined** MC-MG12 §4–§10 (chrono-tz, DST) |
| 10 | Worker named in a completion | Silent, medium: time credited to the wrong person | **Defined** MC-MG12 §2 (frozen at confirmation; R-MG8) |
| 11 | Item reference construction | Silent, medium: 422 on long/empty values, wrong item | **Defined** MC-MG14 §1 (grounded in Manager `resolve_item_ref.py`) |
| 12 | Fold of Manager hits into Mac/shop rows | Silent, medium: duplicate items, wrong link | **Defined** MC-MG14 §2–§3 |
| 13 | Wake flow joiners, "nobody waiting", re-wake after failure | Silent, medium: wake storms (night alerts) | **Defined** MC-MG15 (R-MG6) |
| 14 | Sequence ownership across heartbeat / set / wake retries | Medium: out-of-order sequences → `stale_ignored` swallowing real sets | **Defined** MC-MG11 §2, §6–§7 |
| 15 | `X-Beyo-Activity` per call, who may wake | Silent, medium: Manager sleeps mid-session or stays awake | **Defined** MC-MG16 table |
| 16 | Key handling, redaction, redirects | Silent, medium: leaked key (a custom header follows a redirect) | **Defined** MC-MG16 |
| 17 | Preview photo never on disk | Silent, low-medium: WebKit disk cache if the window loads the URL | **Defined** MC-MG14 §4 |
| 18 | Quit within 2 s | Crashy-visible (hang) | **Defined** MC-MG11 §10 |
| 19 | Photographer change | Medium | **Defined** MC-MG11 §9 |
| 20 | `ended` with `ended: null` | Low | **Defined** MC-MG11 §7 (probe P3) |

## Probes

| Probe | Command / source | Result |
|---|---|---|
| P1 late takeover retry | `python /tmp/psm_probe_09d/probe_09d.py --only p1_late_takeover_retry …` from Manager `app/` with its venv (simulator machinery, isolated DB dropped after) | Late same-sequence retry from the superseded instance: 200 `switched`, owner back to it (contract says `stale_ignored`) |
| P2 republish mark | same script, `p2_republish_mark_tracked` | `complete` without ref + mark → `already_completed`, `timeMarkedInaccurate: true` on the tracked step |
| P3 heartbeat after leave | same script, `p3_heartbeat_after_leave` | 200 `ended`, `ended` null |
| P4 launch set vs another owner | same script, `p4_launch_nothing_vs_owner` | 409 `INSTANCE_SUPERSEDED`; other instance unaffected |
| Wake flow | — | **UNPROBED** (no local wake service; production cannot be put to sleep). Stubbed in our suite per wake §5. |
| Sweeper | `python -m scripts.session_manager_simulator --crash --with-workers` | **UNPROBED** this round (~5 min; in Manager's own scenario list; not needed to settle a contract) |

Production was not called. Manager's repo: `git status` clean after the run. Recorded in
`docs/intention/evidence/manager_api.md` §Inventory probes (outcomes only, no ids).

## What I added to the book

- 09D header status line; **§10A Inventory additions** (MC-MG8…MC-MG16, inventory ledger rows M-MG8…M-MG12,
  resolutions R-MG1…R-MG8); §12 rows M-MG1, M-MG2, M-MG3, M-MG5, M-MG7 reworded (marked "Reworded, E32"); §15 entry 6;
  §16 card I1.
- Chapter 14: the same five rewordings; heading line; new table "Manager mechanism-contract invariants" M-MG8…M-MG12.
- Chapter 15: open owner card I1. Chapter 16: E32. Map (`intention.md`) 09D row note.
- Evidence `manager_api.md`: §Inventory probes.

## Resolved contradictions (for owner ratification)

- **R-MG1** — card 4 (archived/shop-only open = published-item work) vs §2/§6.1 ("the active session", which never
  moves for those items): tracker follows the window's capture target (MC-MG8).
- **R-MG2** — §6.5 "launch set normally nothing" vs the app reopening the last session at launch: launch starts idle;
  time starts at the first input.
- **R-MG3** — published? undecidable while the shop read is pending/failed: nothing while pending, published-item work
  if failed, recomputed on success.
- **R-MG4** — "a retry re-sends the identical body" vs "a forgotten Mac never pulls time back" (P1): a `takeOver: true`
  `set` unanswered for 60 s is replaced by a `takeOver: false` `set`.
- **R-MG5** — M-MG7 "zero calls for an hour" vs §7 outbox backoff: due outbox deliveries excluded.
- **R-MG6** — §6.4 retry loop after a failed wake vs wake §4 night alerts: no automatic re-wake after a failed/timed-out
  flow.
- **R-MG7** — card 3 "resume by the next action" vs §6.4 latches: leaving idle never clears "stopped in Manager" or
  "superseded".
- **R-MG8** — §7 "the photographer chosen when the publish was confirmed" is stored nowhere (confirmation and success are
  different transactions): frozen into the publish item at confirmation; none → no row.

## Contract-vs-Manager-code disagreements (notes for Manager's owner)

1. **`stale_ignored` only for the owner.** Contract §6.2: "`sequence` ≤ the last one seen from this instance". Code
   (`set_worker_activity.py` `_apply`): checked only when the caller is the owner; a non-owner's late duplicate with
   `takeOver: true` is applied (P1). Our side is protected by R-MG4; Manager could keep a per-instance last sequence.
2. **`ended` with `ended: null`.** A heartbeat from the owner after its own `set` null answers `applied: "ended"` with
   no `ended` object (P3); contract §6.5 describes `ended` only with a reason. Handled in MC-MG11 §7.
3. **Contract header** still says "Manager has NOT built this yet… every path returns 404"; Manager is live (already
   noted in 09D §14).
4. Not a disagreement but worth Manager's owner knowing: `markTimeInaccurate` without a reference marks the latest
   completed step (P2); it matches contract §7's wording and is the reason for card I1.

## Notes for the planner (not decisions)

- The window needs one new thin command reporting its own capture-target changes (MC-MG8 §3); follows are not
  reported. The plan chooses the macOS binding for lock/sleep notifications (MC-MG9 §2).
- New storage: the shop-pictures fact (+ backfill migration), accepted task work / stored `photographyRef` per item,
  the completion outbox table, the frozen worker on `publish_items`. Migrations are follow-ups, never rewrites.
- `Store::complete_publish_item` must carry the optional outbox row so the insert is in its transaction.
- The phone's item search (10J SX8) is not given the "In Manager" group by 09D; unchanged unless the owner asks.

## Write perimeter

Documents (uncommitted): `docs/intention/book/09D_manager_items_and_time.md`, `docs/intention/book/14_measurement_ledger.md`,
`docs/intention/book/15_decisions.md`, `docs/intention/book/16_changelog.md`, `docs/intention/intention.md`,
`docs/intention/evidence/manager_api.md`, this handoff. Code: none. Tool-recorded state: none (no archgraph in this
repo used). Outside the repo: `/tmp/psm_probe_09d/probe_09d.py` (throwaway probe script); Manager's local simulator
database created and dropped by the run; Manager's repo untouched.
