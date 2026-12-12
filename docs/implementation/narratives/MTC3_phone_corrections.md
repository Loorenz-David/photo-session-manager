# Phase MTC3_phone_corrections: The phone saves what you type, reacts at once, and shows the view's drawing

## What you can do now
- **Typed values are saved without Return.** On the phone's Fill item properties page, a value you type is saved when
  you leave the field or tap another row. The phone's number keypad has no Return key. A text that is not a number
  stays in the field, and the card says "Type a number of 0 or more".
- **"How many extensions?" has an OK.** It sends the number shown, even when you leave it unchanged. After that the
  step does not ask again during the run.
- **Taps show at once on both screens.** On the phone and in the Mac popup, a chosen row becomes the card at the tap.
  A typed value shows in its row and the card moves on. A count opens the first entry. If the Mac turns an action
  down, the phone goes back and says why.
- **The phone shows the Mac's drawing.** It is the view's example drawing, loaded once and zoomed onto the line the
  same way as the Mac. Rows not measured are marked, and "Start over…" is in the phone's ⋯ menu.

## Try it yourself
1. Start the dev app with the development tape, and pair the phone as usual:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-tape/apps/desktop
   PSM_DEV_TAPE=1 PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. On the phone, open the item drawer, then Fill item properties, then Continue to measure. The view's drawing shows
   at once, zoomed onto the current line. The line is drawn over the drawing.
3. Tap a row. It becomes the card at once.
4. Tap the card's value and type `45,5` on the keypad. Then tap another row without pressing anything else. The value
   stays in its row, the tapped row opens, and the Mac popup shows 45.5 too.
5. Type a value and tap outside the field: it is saved. Type `12,5x`: the card says "Type a number of 0 or more" and
   keeps the text.
6. On a list step without a stored list ("How many extensions?"), set a number and tap **OK**. The first entry opens.
   Leave the step and come back: it does not ask again.
7. A step not measured shows a small dot and "Not measured" on its row.
8. Open ⋯, choose **Start over…**, then **Start over**. Every row empties and the first step becomes the card at
   once. ⌘Z on the Mac brings the values back. With nothing measured, "Start over…" is greyed out.
9. In the Mac popup, type a value and press Enter. The row fills and the card moves on at once.
10. Press the real tape: both screens fill and move together.

## Choices made for you
- **Your taps are sent at once, one after another, and none waits for the previous answer.** This way a phone
  request the Mac never answers cannot freeze later taps. In rare cases two quick taps reach the Mac in the opposite
  order. Example: you type the last value and tap another row at once. The card can then jump to Done when the Mac
  answers, and your value is still saved. Say "make the phone wait for each typed value" to change it.
- **Continue and Done are not shown ahead of the Mac.** Continue reads the guide again and Done closes the page, so
  both wait for the answer. Say "show Done at once" to change it.
- **After a typed value the card stays on the next step.** The Mac shows the typed step for half a second before
  moving on, and the phone does not jump back to it. Nothing to change.
- **The phone checks a typed number itself, by the Mac's rule.** It accepts digits with an optional comma or dot, and
  no minus sign. A wrong text is never sent. Say "let the Mac judge typed numbers" to change it.
- **A row tap does nothing while the card holds a wrong number.** The text stays and the card says why, so a tap
  never throws away what you typed. Say "let a tap discard a wrong number" to change it.
- **The OK is a black round button beside − and +,** the phone's usual main button. Say "make the OK look different" to
  change it.
- **"Not measured" shows on every row without a value except the current one.** At the very start of a run, every row
  except the first says it. This is the Mac's rule. Say "mark only measurements I have passed" to change it on both
  screens.
- **Back in the Mac popup's header waits for the Mac**, and so does the greyed-out state of the Mac's "Start over…".
  Say "show Back at once on the Mac" to change it.
- **The Mac's measuring commands carry no repeat guard.** The Mac never sends a command twice, so this cannot cause
  a double write today. Adding the guard needs a backend change, which this phase was not allowed to make. Say "add
  the repeat guard to the Mac's measuring commands" to schedule it.

## Not yet
- **The drawing square can still be empty in three cases:**
  - for a moment the first time the page opens, while the drawings load;
  - when one view's example file is missing or damaged, which blanks every view;
  - when no view of the guide has a drawing yet.

  The same holds on the Mac.
- A few rules are still written once per screen and should be shared. Today they give the same results.

## Needs you
Nothing.
