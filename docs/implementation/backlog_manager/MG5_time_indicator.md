# Backlog: MG5_time_indicator (reviewer notes; none of them blocks)

- **MG5 reviewer r1 (note): in a development build "Tracking resumed" can stay forever.**
  - `TimeIndicator`'s unmount cleanup clears the 4 s timeout but leaves `timer.current` set. React's StrictMode (on in
    `main.tsx`; development builds only) runs a new component's effects, cleanups, effects: when the indicator mounts
    while the kept state is already `resumed` (a page change inside those 4 s), the second run sees `timer.current` set
    and starts no timer, so `resumed` stays `true` and every later state shows as `Tracking resumed` until the header
    remounts. Reviewer probe (a temporary test, deleted): without StrictMode the state follows after 4 s, with
    StrictMode it is still `Tracking resumed` after 10 s. Release builds do not double-run effects, so the shipped app
    is unaffected.
  - Why it matters: the owner's try-outs run `npm run tauri -- dev`; a stuck indicator there reads as a tracking bug.
    Route: production, small (reset `timer.current = null` in the cleanup, or let one effect own and clear the timer).
- **MG5 reviewer r1 (note, carried from MG4): a passing Test connection still does not lift "Manager couldn't start".**
  - The MG4 note routed this question "with MG5"; MG5 is window-only and the indicator now shows the latch faithfully
    (`Manager couldn't start` + Try again while Settings may say Connected). Still open. Route: plan/owner (MG9's live
    checks, or a fold into MG4's behaviour).
- **MG5 reviewer r1 (note, plan lesson): layout rows cannot be proven in jsdom, and the rows named a DTO field that
  does not exist.**
  - C5(c)'s ellipsis was "partly" tested (jsdom does no layout), and the real WebKit layout was wrong (finding F1). A
    plan row whose outcome is layout (ellipsis, one line, width) should name a WebKit measurement (Playwright WebKit on
    the kit CSS, or the manual try-out) as its evidence. The C3 rows wrote `off: '<reason>'`; `WorkStateDto` carries the
    reason in `note` (implementer Assumption 1). Route: coordinator, plan wording.
- **MG5 reviewer r2 (note): the waking sentence is always cut by its last few letters.**
  - `Starting Manager… time tracking starts when it is ready` needs about 346 px with the spinner and the pill's
    padding (system font, WebKit 27.2); the indicator is at most 340 px (implementer Assumption 8), so after fix 1 it
    reads `…when it is rea…` with the whole sentence as the `title`. This is the measured outcome F1 asked for, and
    C5(c) allows an ellipsis. Archivo (the app's font) will move it by a few pixels either way. Route: owner look
    question at the try-out (a slightly wider limit, e.g. 352 px, or shorter words in master plan §4.9), else nothing.
- **MG5 reviewer r2 (note): when the header squeezes the indicator, an action button runs past it.**
  - Reviewer WebKit probe (scratch page linking the repo's `kit.css` + `manager.css`, a 260 px flex row): the pill
    shrinks to the indicator's edge with an ellipsis, but `Continue`, `Try again` and `Settings` end 72–77 px past the
    indicator and over the camera dot's stand-in. At the normal width (1 000 px row) every action state fits with room
    to spare. Not made worse by fix 1 (before it, the whole line was sized to its text). Not shown reachable: the
    window's minimum width is 1 100 px and the real session header was not measured. The fix session saw the same
    shape with a long text plus a button (its observation 2). Route: MG8 (same feature folder) or the kit
    (`.sk-status-line` could let the pill shrink before the button, e.g. `flex: 0 1 auto` on the pill, `flex: none` on
    the button), only if the try-out shows it.
