# Phase VA5b_try_on_pieces: Try a view's lines on recent pieces before trusting it

## What you can do now
A view's page in Settings → Dimensions now has "Try on recent pieces" in its header. Click it and the drawing is replaced by the latest pieces of that type that have a drawing from this view's shot. Tick some and click "Try on 2 drawings" (or however many you ticked). It costs about ½¢ per drawing, and the note beside the button says so. Each piece's drawing then appears with the view's lines placed exactly as a new piece would get them, each line named. Click a line that landed in the wrong place: it turns red and a row appears under the button, "Leg gap landed wrong on Pine farmhouse table". That row's "Fix on the example" takes you back to the drawing with the line selected, and the assistant reads the line again, told where it landed wrong. You then accept or change its new proposal. Nothing is written to the pieces themselves.

Three smaller fixes came along. A line's card no longer shows a short code such as "day_limit": it says in words why the assistant is off. A line the assistant couldn't find on a piece is asked about again only when you change that line itself, not when you edit another line of the view, which saves money. And Try on names lines by their shop field's name ("Leg gap") instead of an internal key.

## Try it yourself
On the work Mac, with its real data. **This costs money:** about ½¢ per drawing tried when the view has a line drawn by example (about 2¢ for four). "Fix on the example" is one assistant turn, about ½¢.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Dimensions → pick a view whose item type has recent pieces with a drawing of it. Click "Try on recent pieces" at the top.
3. Tick two to four pieces, then click "Try on 4 drawings". Each piece's drawing appears with the view's lines and their names.
4. Click a line that landed wrong: it turns red and a row names it. Click it again and the mark goes away. Mark it once more.
5. Turn on "As published" to see each result as a customer would. Turn it off again to mark lines.
6. Click "← Back to the drawing", then "Try on recent pieces" again: your results and marks are still there.
7. Click "Fix on the example": you are back on the drawing with that line selected, and the assistant reads it. Accept or change its proposal.
8. Open one of those pieces' sessions: its own drawing has not changed.
9. Make the window as small as it goes (924 px wide): the results stack in one column and nothing scrolls sideways.

## Choices made for you
- The results are drawn on each piece's own drawing so a click lands exactly on a line. The finished picture is behind the "As published" switch, where you can't mark. Say "let me mark on the published picture" to change it (the Mac would then need to send the lines in that picture's frame).
- The spot you click on a wrong line is what the assistant is told, measured on the piece's drawing. Nothing to change here.
- Marks stay after "Fix on the example". A new "Try on" run clears them, because the lines land again. Say "keep marks across runs" to change it.
- Results, ticks and marks last while you stay on this view. Switching to another view, another set or another page forgets them. Say "keep them per view while Settings is open" to change it.
- While the assistant reads the line after "Fix on the example", the list briefly shows two rows with the line's name: your confirmed line and the assistant's revision. They merge when you accept. Say so if you'd rather the confirmed line be hidden meanwhile.
- A piece without a name is called by its SKU in the results and the marks. Nothing to change here.
- A line the assistant didn't find on a piece is listed under that piece's result ("Not found on this piece: …") and can't be marked. Nothing to change here.
- When the assistant is off, "Try on recent pieces", the run button and "Fix on the example" are greyed out, and hovering shows why. A run the Mac refuses says why in words and keeps your ticks. Nothing to change here.
- "Try on recent pieces" shows on every view, even before its example drawing is ready. Say "hide it until the example is ready" to change it.
- When a line's card says the assistant is off, it also says what to do: "Pick what this line measures, then drag the dots onto its two ends on the piece." Nothing to change here.
- Try on shows the 12 newest drawings of the view. Say "show more" to change it.

## Not yet
- This phase hasn't been tried in the real app, because the try-out is paid. The steps above are its first real run.
- If you tick a piece and then press Esc right away, the panel may stay open until you click elsewhere. This is noted for the next change to the page.
- A line name sitting at the very right edge of a result might make the panel scroll sideways at the smallest window. Step 9 checks for it, and it is noted.
- After you edit a view, a piece whose line is still waiting for points may show the line's internal key in its card ("Show where "ill.leg_gap" goes") instead of its name. This is noted.
- That completes chapter 08E. The other Settings categories get the same redesign one at a time, later.

## Needs you
Nothing.
