# Phase MT4_phone_measuring: Measure from the phone

## What you can do now
On the phone, **Fill item properties** in the item drawer now opens the page you designed. Properties come first:
dropdowns, Yes / No, whole numbers with − / +, and lengths in cm. Each change is saved as you make it.
**Continue to measure** shows the square drawing zoomed to the line, the current measurement as a large card, and the
other measurements as rows below. Tap a row to measure it again. Tap the card's value to type it on the phone's
number keypad (`45,5` works). A tape press types into the card on the phone and on the Mac at the same moment.
The ⋯ button opens the **Measuring tape** drawer with the status, the battery and **Reconnect tape**. **Done** ends the
measuring, closes the Mac popup, and takes the phone back to the session's photos. The note under Done says how many
are still empty.

## Try it yourself
On this Mac and your phone, about 10 minutes:
1. Start the development app with the development tape:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop
   PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. In Settings › Phone, pair your phone and open the phone page. In Settings › Tape, choose **Use this tape** on
   "Development tape".
3. On the Mac, open a session of a type that has measurements. On the phone, open the item drawer and tap
   **Fill item properties**. You should see the type and SKU at the top, then the Properties fields.
4. Change a property, then tap **Continue to measure**. The drawing zooms to the first line.
5. On the Mac, open the popup with **Measure** in the product form and press the dashed **Press tape** button. The phone's
   card types the value in, and both screens show the same step.
6. On the phone, tap the card's value, type `45,5` and press Go. The Mac shows it.
7. Tap ⋯ to see the tape's status and battery. Try **Reconnect tape**.
8. Close the phone's page with the back arrow (twice from the measurements), then reopen it. You should see the same
   step and the same values.
9. Tap **Done** on the phone. It returns to the session's photos and the Mac popup closes.
10. Put the phone away without leaving the page. A minute later, the Mac's ⋯ menu no longer says "also open on the phone".

## Choices made for you
- **What the page follows.** The page shows only the measuring it joined. If that measuring ends elsewhere, the page
  closes: to the photos after Done, to the item drawer otherwise. Say "keep the page open after it ends" to change it.
- **Back from Properties.** The back arrow on Properties leaves the page at once. The values already taken stay. Say
  "ask before leaving" to change it.
- **Failed taps.** A tap that fails on a bad connection shows a short "failed" message, and you tap again. It is not
  retried by itself. Say "retry measuring taps by themselves" to change it.
- **When the page reads again.** The page asks the Mac for the current measuring and tape state each time it opens and
  each time the phone reconnects. It re-reads Properties when the Mac changes the item.
- **Changes show at once.** A Properties change shows on the phone at once and is then replaced by what the Mac saved.
- **When "cm" shows in Properties.** A decimal field in Properties shows "cm" when it is one of the measurements of
  this item's guide. Yes / No fields use the same picker as other choices.
- **Typing a value.** Tapping the value opens the number keypad, and Go sends it. Leaving an empty box closes it; a box
  with text stays open so nothing is lost. A number the Mac refuses stays in the box with a short reason under it.
- **The count question.** "How many …?" works as on the Mac. The number is sent 0.8 seconds after your last − / +, or
  on Go, or when you leave the box after a change. It goes from 0 to 99.
- **The drawing.** It is the Mac's own picture of the view. The phone zooms to the line and writes the value over it,
  and does not redraw the lines itself. Without a drawing you see a plain square with the view's name.
- **No vibration on a reading.** Say "buzz on each reading" to add it.
- **Reconnect tape.** It closes the ⋯ drawer. The status shows the result there next time; there is no pop-up message.
- **Numbering.** Measurements are numbered among the ones that can be taken. A list such as extensions shows one row
  per entry (Extensions 1, Extensions 2).

## Not yet
- The real REEKON tape (the next and last milestone, with your hardware check).
- The rest of the item form on the phone.
- A few small rough edges are written down for later:
  - When you open the page in the middle of measuring, an old message (for example "Continue to measure first") can
    flash once.
  - Text you are typing on the card is lost if a tape press moves to the next measurement at that moment.
  - On a view whose drawing you removed, the value can sit off the line (a Mac-side fix).

## Needs you
Nothing.
