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
