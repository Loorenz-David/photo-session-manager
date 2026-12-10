# Backlog: VA5a_drawing_by_example (reviewer notes; none of them blocks)

- **VA5a reviewer r1 (note): a card can show a raw code such as `no_key` as its sentence.**
  - **What it is:** `LineCard` now shows `draft.reason` for every `unplaced` draft that has one (carried VA4b item 1).
    `setup_begin` stores the assistant status's raw reason (`no_key`, `day_limit`, `offline`, `no_research`) as the
    draft's reason when the assistant is off at the moment of the ask. The page asks only when its kept status says
    the assistant is on, so this happens only when the status changed after the page read it (the day limit reached by
    another call, the Wi-Fi dropped, the key removed).
  - **Why it matters:** the owner would read "day_limit" in the card instead of words.
  - **Route:** the next touch of `LineCard.tsx` (VA5b). Show the AV hint's words for those codes, as the drawing's hint
    already does.
- **VA5a reviewer r1 (note): a line the example call did not find is asked again at every edit of its view.**
  - **What it is:** `redraw_lines` counts an `example` line without accepted ends as unanswered and queues a `place`
    run, which makes a new paid example call. A line answered `found: false` (or off the outline) has no accepted ends,
    so every later edit of any line of that view asks again for every unpublished piece where it was not found. The
    legacy `spots` lines behave the same way (GS.7), so this is consistent with the contract.
  - **Why it matters:** about ½¢ per piece per edit. With many pieces of a type, a few Settings edits can cost more than
    expected.
  - **Route:** owner/planner, if it shows up in AI spending. Re-ask only when the line's spec changed (XC.4's first
    half), not because an earlier answer was "not found".
- **VA5a reviewer r1 (note): Try on names a line by its attribute key when the measurement has no own name.**
  - **What it is:** `try_on`'s `TryLine.name` falls back to `attribute_key` (for example `ill.leg_gap`). The example
    call and the piece's card fall back to the shop field's label ("Leg gap").
  - **Why it matters:** VA5b's grid would show the key.
  - **Route:** VA5b. Use the same fallback as `example::lines_for` (label, else the field's label, else the key).
- **VA5a reviewer r1 (note, test): C2(b) checks the two drawings' count and size, not which is which.**
  - **What it is:** `va5a_c2b_recorded_request_shape` asserts two drawings, each with a long edge of 1024. Swapping
    them, or sending the example without its lines drawn, would still pass. By reading, `run.rs` sends the annotated
    example first and the new drawing second.
  - **Why it matters:** the instruction says "The first image is an EXAMPLE". The order carries meaning.
  - **Route:** plan lesson. For a row about images in a request, assert something that tells them apart (for example
    the aspect ratio of `drawings[1]` equals the new drawing's).
- **VA5a reviewer r1 (note): "guide order" for several example drawings is file order.**
  - **What it is:** the handoff's assumption says several ready view examples are stacked "in guide order".
    `example::annotated` groups them in a `BTreeMap<PathBuf, _>`, so the panels are stacked by file path (content
    hash). The `Example lines:` text stays in guide order.
  - **Why it matters:** nothing today. The model gets each line's name drawn on its panel. Only a photo that is the
    source of two views with example lines makes more than one panel.
  - **Route:** none, unless a later recording shows the order matters.
- **VA5a reviewer r1 (note, process): the closing `cargo test --workspace` stopped before the research and testkit
  suites.**
  - **What it is:** the three `psm-illustrate` Vision tests failed in the implementer's environment (ANE model load).
    Cargo stops at the first failing test program, so `psm-research` (lib and engine) and `psm-testkit`'s suite never
    ran in the closing gate. The reviewer ran them: research 311 + 621 + 1, testkit 2313, desktop lib 147, all green.
    The three Vision tests pass on this host (master plan v6).
  - **Why it matters:** a closing stamp that stops at an environmental failure says nothing about the crates after it.
  - **Route:** process. The closing gate should run `cargo test --workspace --no-fail-fast`, as VA4a fix r2 did, and
    the handoff should list each program's result.
