# Backlog: VA4b_assistant_on_views (reviewer notes; none of them blocks)

- **VA4b reviewer r1 (note): a failed or interrupted assistant turn never says what happened.**
  - **What it is:** `setup_failed` and the new ensure step set a draft to `unplaced` with a `reason`, for example
    "The app closed while the assistant was reading this line." or a network error. They add no history turn. The card
    never shows `draft.reason`.
  - **First ask fails:** the history is empty, so the owner sees the plain by-hand card ("Pick what this line
    measures…"). The line does not count in the badge, and nothing says the assistant failed.
  - **An answer's turn fails:** the last turn is the owner's `answer`. `assistantTurn` counts any turn other than
    `by_hand` as the assistant's, despite its doc comment ("The assistant spoke last"). So the card says "I can't tell
    what this line measures". The pill says "can't tell what it is", though the assistant said nothing.
  - **Why it matters:** with a weak connection, the owner reads a failure as the assistant's judgement and never
    learns to retry.
  - **Route:** VA5a or VA5b, which touch the card next. The smallest fix: show `draft.reason` on an unplaced line
    whose last turn is not the assistant's own proposal or question, and count only `proposal` / `question` turns as
    "can't tell".
- **VA4b reviewer r1 (note): a `thinking` line can be stuck until the next start.**
  - **What it is:** the card of a `thinking` line offers nothing, and ⌫ is ignored (assumption 2, SC.6). This is
    right while a turn runs.
  - **When it sticks:** the command's spawned `setup_finish` can return `Err` (a store error, see VA4a's note). It
    then drops the error without an event, and the line stays `thinking` until the app restarts. Only then does the
    ensure step free it.
  - **Why it matters:** this is rare, but the line cannot be deleted or set by hand in the meantime.
  - **Route:** backend, at the next touch of `commands/view_setup.rs`. Fix: on `Err`, set the draft `unplaced` with
    the error as its reason and emit `GuideDraftsChanged`.
- **VA4b reviewer r1 (note): try-out step 4's order.**
  - **What it is:** drawing selects the new line, which opens the card (the design's "creating one opens the card").
    So "fold, then draw two lines" reopens it. Fold after drawing, as the implementer's handoff says.
  - **Why it matters:** the owner would think the card "opened by itself".
  - **Route:** done in the narrative. Plans should word try-outs this way.
- **VA4b reviewer r1 (note, process): the closing gate's `cargo test --workspace` does not fit one 10-minute command
  after a rebuild on the dev Mac.**
  - **What it is:** the implementer split it into three commands with the same test programs: `--no-run`, then
    `--workspace --exclude psm-testkit --no-fail-fast`, then `-p psm-testkit --no-fail-fast`.
  - **Why it matters:** plans that name the single command invite a session to background it or cut it, which flow
    §4A forbids.
  - **Route:** orchestrator (master_plan_settings §3 / flow §4A wording).
