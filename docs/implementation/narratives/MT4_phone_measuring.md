# Phase MT4_phone_measuring: Measure from the phone

(Draft written at planning, 2026-12-12. The reviewer rewrites it from the built result when the milestone is approved.)

## What you can do now
On the phone, **Fill item properties** (in the item drawer) now opens the page you designed: Properties first, then
**Continue to measure** shows the drawing at the top, the current measurement as a card, and the list below. Tap the
card's value to type it on the phone's number keypad, or tap a row to redo it. A tape press shows on the phone and on
the Mac at the same time. The ⋯ button opens the **Measuring tape** drawer with the status, the battery and
**Reconnect tape**. **Done** takes you back to the session's photos, and tells you how many measurements are still
empty.

## Try it yourself
On this Mac and your phone:
1. `cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop`
2. `PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`
3. Pair your phone in Settings › Phone and open its page.
4. Open a session of a type with measurements; on the phone, open the item drawer and tap **Fill item properties**.
5. Set a property, **Continue to measure**.
6. On the Mac, open the popup (**Measure**) and press the dashed **Press tape** button: the phone shows the value.
7. On the phone, tap the value, type `45,5`, press Go: the Mac shows it.
8. Tap **Done**: the phone shows the session's photos; the Mac popup closes.

## Choices made for you
- Typing on the phone uses the phone's own number keypad (tap the value). Nothing to change here.
- The list's count question works as on the Mac (sent after Enter, or when you stop tapping − / +). Nothing to change
  here.

## Not yet
- The real tape (next and last milestone).

## Needs you
Nothing.
