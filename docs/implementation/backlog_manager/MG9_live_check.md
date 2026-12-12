# Backlog: MG9_live_check (reviewer notes; none of them blocks)

- **MG9 reviewer r1 (note): the correction cannot be reached in the app for a never-worked, unpublished item.**
  - The app stores Manager's `photographyRef` only from accepted task work, a completion answer, a correction answer
    and the outbox's status read at delivery (`services/work/{tracker,outbox,correction}.rs`). `work_item` offers the
    correction only when a reference is stored. So for 09D §14.1's `PSMT-05` before its publish, the menu item is not
    there. The live run checked that row by storing the reference itself from an `open` status read (MC-MG13 §2 lists
    that read as a source). After that, it used the app's own correction path.
  - Why it matters: the scenario "PSMT-05 correction → `NO_RECORDED_TIME`" proves Manager's answer and our mapping,
    but not a path a photographer can take. This is not a book contradiction: §8 corrects with the *stored* reference,
    and nothing requires a status read before the menu opens. Route: none unless the owner wants the correction offered
    for every item Manager knows (a status read when the ⋯ menu opens; a book fold-back to §8 first).
- **MG9 reviewer r1 (note, run): the scripted day is not first.**
  - `manager_live.rs` runs C2(a), C5(b) and C3(c) before C1. So C3(c)'s pause in Manager happens on `PSMT-01` before
    the scripted day, and C1(b)'s `PSMT-01` working records include that earlier time. The row's outcome holds: done,
    credited to `psm-test`, time > 0, task `ready`.
  - Why it matters: the evidence reads as if the day started clean. Route: none; say it in the evidence's "How the run
    acts" if the run is touched again.
- **MG9 reviewer r1 (note, run): two lenient checks.**
  - C5(b) cross-checks the linked `itemId` against Manager's status read only when that read answers
    (`status_id.is_none() || …`). C4(b) does not confirm that `PSMT-03`'s step is `paused` before the second instance
    publishes. The main outcomes are still exact: the link equals the hit's `itemId`, and C4(b) gets
    `markTimeInaccurate: false` with the step not marked.
  - Why it matters: a broken status read, or a step left `working`, would pass unseen. `working` gives the same
    unmarked outcome, so this is low risk. Route: tighten if the run is edited for another reason.
- **MG9 reviewer r1 (note, process): the implement record is split.**
  - The handoff's Stamp table still says BLOCKED / closing gate not run. The orchestrator's completion (29/29, the full
    gate, `cargo fmt --all`) sits in a section added below it. The plan's Review log has only the BLOCKED implement
    entry. The review r1 entry records the completion.
  - Why it matters: a reader of the Review log alone would think the closing gate never ran. Route: none; when the
    orchestrator completes a sandbox-blocked unit, it adds a dated Review log line.
