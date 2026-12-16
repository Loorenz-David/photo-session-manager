# Phase UCd_drawings_in_review: Drawings that need you are in the AI review

## What you can do now
The product form's **AI review** tab now ends with a **Drawings** section. It lists the session's drawings that need
you: ones that need points, ones that need a check and are not approved yet, ones that failed, and, while "Approve
drawings before they are published" is on, the ones waiting for your approval. Each is the same card with the same
buttons as in the Dimensions strip, so Approve, Place points, Send back, Redraw and Remove do exactly what they do there.
The tab's number and the "to review" chip count these drawings too, and the form opens on AI review when one is
waiting. "All checked ✓" and the writer still start as soon as your suggestions are checked: drawings never hold them
back. The large drawing and Place points open over the photos on the left of the form, and closing them (or Esc) leaves
you in the form.

## Try it yourself
1. Start the app on the test data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-uc-illustrator/apps/desktop
   PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev
   ```
2. Open a session whose Dimensions strip shows a drawing that **needs points** or **failed**, then open its product
   form (Details, or the D key). It opens on **AI review**, with **Drawings** at the bottom. The tab's number and
   "n to review" include that drawing.
3. Press **Place points** on that card. The large drawing opens over the photos on the left. Place the points and
   close it (or press Esc). The form stays open, the card leaves the list and the number goes down by one.
4. Check every suggestion. "All checked ✓" shows at once, with the Drawings section below it.

## Choices made for you
- Needs points and failed drawings are always listed. The "not approved" condition only applies to the "needs check"
  and "to check" drawings. Say so if an approved failed drawing should stay hidden.
- The large view counts the drawing among all the session's drawings ("Front · 1 of 4", as in the strip) and stays
  open after its card leaves the list, until you close it. Say so if it should close by itself once the drawing no
  longer needs you.
- The large view fills the photo column on the left of the form. Without it open, the form looks the same as before.
- Esc in the large view closes only the large view, not the whole form.
- The section's heading is just "Drawings", with no count beside it.
- The section and the strip behind the form each keep their own short "Waiting…" note after a button press, so for a
  moment one may show it and the other not. This is harmless and not worth extra machinery for now.

## Not yet
- The **Frame** button arrives in the next phase and will show in this section's large view too.
- If you open a form before the app has read that session's drawings at all (rare: the photo panel normally reads
  them first), the form opens on the first step instead of AI review. The drawings still show and count once they
  arrive. This is written down for a later fix.

## Needs you
Nothing.
