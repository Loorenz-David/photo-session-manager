# Phase UCa_illustrator_runtime: the illustrator stops making rough drawings by itself, says when it is busy, and follows the photo in each shot

**What you can do now**
When the AI drawing cannot be made (no key, no credit left, offline, the day's limit reached), the app no longer
puts a rough local drawing on the card. The drawing is marked failed with the reason in plain words, for example
"No AI credit left", and waits until you press Redraw. Nothing retries by itself. An old rough drawing no longer
counts as drawn: Draw on it makes a real AI drawing. When you re-order photos so another photo fills a drawing's
shot, Redraw draws the new photo, and the app also starts that drawing by itself after a moment. The old drawing
stays on the card, marked out of date, until the new one arrives. A second tap on Draw, Redraw, Send back, Tap the
piece or Use other while that drawing is already waiting or running is now refused clearly instead of silently. The
words on the card come in the next phase. Behind the scenes the app now knows each drawing's place in the queue and
each session's drawing state. The next phase shows both on screen. Every delivered drawing writes one log line
with its size and position.

**Try it yourself**
1. Start the app on the dev data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-illustrator/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Settings › Research › keys: remove the OpenAI key. Open a session with a Dimensions view and press **Redraw** on
   a drawing. After a moment the card says **Failed**, "No AI key is set", and no rough drawing appears. Wait or
   switch sessions: it does not try again.
3. Put the key back and press **Redraw**. A real drawing comes (this makes a paid call).
4. In a chair session, move another photo into the shot a drawing was made from. The old drawing is marked out of
   date. About a second later a new drawing of the new photo starts by itself, and it replaces the old one when it
   arrives.
5. Press **Draw** twice quickly. The second press is refused. For now this shows only in the log
   (`illustrator.queue_refused`). The card shows the words in the next phase.
6. Look at the log in `~/Library/Application Support/com.loorenz.sessionmanager/logs/`. Each delivered drawing has
   one `illustrator.drawing …` line. A failed one has an `illustrator.failed … reason=…` line.

**Choices made for you**
- The rough local drawing is now **off**. A setting to turn it back on exists, and a missing setting counts as off.
  The switch in Settings comes next phase. Say "keep the local drawing on by default" to change this.
- Any provider message that mentions credit or quota reads "No AI credit left". Other failures read "The AI drawing
  failed: …" with the provider's text. Say which words you want to change them.
- A refused tap answers with an error that says whether the drawing is "waiting" or "drawing". It is not a silent
  success. Say "treat a second tap as accepted" if you prefer that.
- A card shows waiting or drawing only for the photo its drawing came from. While a new photo's drawing waits on an
  out-of-date card, that card still says out of date. If you press Redraw there, the card does not show "waiting"
  until the next phase handles it. Say "show the new photo's progress on the out-of-date card" to change this.
- When a session already has several out-of-date drawings for the same shot, the automatic new drawing is decided
  by the latest change.
- A photo whose last drawing failed is never drawn again automatically, even when it moves to another shot. Press
  Redraw. Say "retry a failed photo when it moves" to change this.
- A value you measure while the app is placing that photo's lines triggers one more placing run straight away. This
  happens only when automatic drawing is on and the session is not published.
- A refused Tap the piece still saves your tap, as before.
- The two parts of this phase were saved in one step instead of two, because the first session stopped partway
  through. This changes nothing in what was built.

**Not yet**
- The screens: the Settings switch, the "Waiting · n before it" and "Already drawing" words on the cards, the
  illustrator status in the sessions list, and the "Drawings ready" notice. All come in the next phase. Until then a
  waiting card shows no words and no Cancel button.
- Matching furniture parts, measured values, centred drawings and cropping (later phase), drawings in the AI review,
  and framing a drawing.
- When OpenAI says you have no credit, the app still tries three times before it shows "No AI credit left". This
  costs nothing but takes a few seconds.

**Needs you**
Nothing.
