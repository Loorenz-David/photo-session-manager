# Backlog: VA5b_try_on_pieces (reviewer notes; none of them blocks)

- **VA5b reviewer r1 (note): Esc does nothing while one of Try on's tick boxes has focus.**
  - **What it is:** `ViewsPage`'s key handler ignores every key whose target is inside `input, textarea, select, …`
    (`inField`). A tick box is an `input`. In WebKit a click on the card's label moves focus to its checkbox, so after
    ticking a piece, Esc reaches the handler with the checkbox as its target and the panel stays open. The test presses
    Esc on `document.body`.
  - **Why it matters:** VA-D18 says Esc lets go of the topmost thing. Right after ticking, which is the common moment,
    Esc seems to do nothing until the owner clicks elsewhere.
  - **Route:** the next touch of `ViewsPage.tsx`. Treat `input[type=checkbox]` (and radio) as not a field for Esc,
    since Esc has no meaning of its own in a tick box.
- **VA5b reviewer r1 (note): a line's name near a result's right edge can push the panel sideways.**
  - **What it is:** `.sk-try-name` is `position: absolute; white-space: nowrap`, centred on the line's midpoint inside
    `.sk-try-box`, and `.sk-try-card` does not clip. `.sk-try` has `overflow-y: auto`, so its `overflow-x` computes
    to `auto` as well. Take a short line near the drawing's right edge (midpoint at x ≈ 0.95) with a long name: on the
    406 px column at 924 px, half the label passes the card's 12 px padding, and the panel gets a horizontal scrollbar.
  - **Why it matters:** LY says nothing scrolls sideways at 924 px. This is cosmetic and only happens with that line
    shape.
  - **Route:** the next touch of `kit.css` (`overflow: hidden` or `clip` on `.sk-try-box`/`.sk-try-card`, or
    `overflow-x: hidden` on `.sk-try`). The owner's try-out step 8 checks it at the smallest window.
- **VA5b reviewer r1 (note, from the implementer's observation): a redrawn piece names its waiting line by the field
  key.**
  - **What it is:** when `redraw_lines` leaves an `example` line unplaced, the reason reads
    `Show where "ill.leg_gap" goes`. The first draw of the piece says `Show where Leg gap goes`. The carried-2 test
    asserts no ends rather than this wording.
  - **Why it matters:** after a Settings edit, the owner reads a field key on a piece's card.
  - **Route:** the next touch of `actions.rs`. Use the same name fallback as `example::lines_for` and `try_on`
    (measurement label, else field label, else key).
- **VA5b reviewer r1 (note, plan lesson): say which picture carries a result's click targets.**
  - **What it is:** C2(a) and task 3 asked for "the renders with the lines as hit targets". TO.2 answers `a`/`b` as
    shares of the piece's drawing, while `path` is the framed render (margin, export frame). A hit layer over the
    render would be misplaced. The implementer drew the results on the drawing and put the render behind "As
    published" (a sound deviation).
  - **Why it matters:** a row whose two halves use different frames cannot be met as written. It cost a deviation here.
  - **Route:** planner. When a row puts click targets on a picture, name the frame its coordinates are in. If marking
    on the published picture is ever wanted, `try_on` must answer each line's stroke in the render's frame.
