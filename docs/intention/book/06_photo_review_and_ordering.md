# 06 — Photo review and ordering

## Arrival
A capture reaches us two ways; both write `capture_events`, and the photo row is created once per
(session, raw_path) (M1):
1. the editing provider's capture-done hook hands the RAW path to the app (primary; delivery
   channel is VERIFY-8 in the evidence);
2. the folder watcher sees the file (fallback, and reconciler at startup).
The photo joins the **active session** as `unreviewed` at the end of Main; with no active session
it joins Unassigned. The original preview (embedded camera JPEG) is written immediately; the
provider is asked for the adjusted preview; `adjusted_preview_path` arrives via the
processing-done hook or the watcher. Until then the photo is "Processing".

## Classification (one state, owned by the photographer)
`unreviewed` → `main` (A, swipe right) · → `condition` (C, swipe up) · → `deleted` (⌫, swipe left).
A condition photo's middle action is "Move to Main". After an action the next unreviewed photo
opens. `deleted` hides the photo; the RAW stays (H2). Every classification is undoable (⌘Z, ⌘⇧Z
redoes; up to 25 steps per session, 05A MC-30); deleting shows a toast for 4.5 s; undo restores the
original position and makes the photo active.

*Amended 2026-12-06 (owner; changelog D31, chapter 11 "Instant actions, one standard"):* on the Mac a classification
shows at the key or tap: the photo takes its new place, the next unreviewed photo opens and the delete toast shows at
once, while the Mac stores it in the background; several quick classifications in a row never wait for each other; a
refused one puts that photo back where it was with a short reason.

**Mirror to the editing provider (D2, resolved R17):** when the photographer classifies in the
app, the provider's variant gets the mapped color tag: `main` → green, `condition` → blue,
`deleted` → red, `unreviewed` → none; ratings ignored (M2). Reading tags back from Capture One
(poll every 3 s for the active session, last writer wins) is an optional capability, off by
default, in the only-if-cheap rung (chapter 13): the owner expects to sort only in the app.

## Order
Main and Condition are separately ordered, 1-based, contiguous. Main 01 is the cover. Reorder by
drag in the grid or the folded strip; a photo moving between groups goes to the end of the target.
Provider sort order is never used.

## Page view (owner 2026-12-08, changelog E13)
"I need a type of view where the containers are not separated nor have statuses … like it will be shown on the page,
side by side 2 cols infinite rows grid … is it correctly aligned to one another, does it look good?" Beside today's
photo panel (the default), a **page view** of the session:
- only what the shop page will show: the **Main photos that will be published**, in publish order (Main 01 first),
  each as it will be published (its framing), in a **grid of two columns** and as many rows as needed, with no
  container headings, statuses, badges or buttons; condition photos (they go to the damage report) and photos that
  will not be published are left out;
- the right panel is **twice as wide** while the page view shows;
- a toggle button on the panel and the shortcut **G** switch between the views (the button shows the key on hover,
  10D "every shortcut has a control"); the choice is **remembered** across sessions and restarts;
- it is a view only: clicking a photo shows it on the stage as today; reordering stays in the normal view.

## Original / Adjusted
One toggle per session view (pill or Space): camera original or provider-adjusted. Crossfade
700 ms. While processing, the pill shows a spinner and the original is shown; adjusted fades in
when it arrives. The adjusted preview is **live**: an edit in Capture One marks the photo stale,
and it is re-rendered 15 s after the last edit, or immediately when the app window comes back to
the front, then swapped with the same crossfade (rule in chapter 10).

## Unassigned, move, copy
Unassigned is a built-in session with no item. Its workspace opens the sessions panel; dragging
photos onto a session **moves** them (re-parents the row). The ⋯ menu offers Move to session…
(same) and Copy to session… (creates a second photo row on the same RAW; both sessions may
publish it). "Assign product" assigns the whole Unassigned set to an item's session (creating the
session if needed). Published sessions are not move targets.

## Import
Photos may be added from files (drag onto the workspace or a picker). They follow the same path
as captures, with `source = import` and no provider hook; the provider is asked to import them
into the document so adjustment and export work identically.
