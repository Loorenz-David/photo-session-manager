# Phase IC3_simple_colours: simpler house colours for the drawings

## What you can do now
New drawings use only two fill colours. Every part of the piece is cream, including handles, knobs and metal
fittings; only upholstery, cushions and fabric are a light greige. Handles are shown by their dark outline only, so
nothing is filled dark grey any more. The style text also asks the drawing model to count the drawers, doors and legs
and draw exactly that many. If you never edited the style text, it now reads as the new text by itself; the quality
you chose stays as it is.

## Try it yourself
On the work Mac, with the signed build. A Redraw costs about $0.02 (low quality) plus $0.003 for the check.
1. Open the sideboard session and press **Redraw** on its card. The handles are cream with a dark outline, like the
   doors, and nothing is filled dark grey. Count the drawers: the drawing should have as many as the photo.
2. Redraw an armchair or a dining chair with fabric. The seat and back are a light greige; the wooden frame is cream.
3. Open Settings → Illustrator. The style text mentions "two flat fill colours", unless you had edited it. Quality is
   what you last chose.

To see the new look without spending anything, draw the two test pictures that ship with the app's code:
```
cd ~/Desktop/Developer/Photo-Session-Manager-illustrator
echo '{"lines":[]}' > /tmp/view.json
cargo run -q -p psm-illustrate --bin psm-illustrate -- draw --drawing crates/illustrate/fixtures/drawings_full/sideboard_front.v4.webp --view /tmp/view.json --out /tmp/sideboard.webp
cargo run -q -p psm-illustrate --bin psm-illustrate -- draw --drawing crates/illustrate/fixtures/drawings_full/easychair_main.v4.webp --view /tmp/view.json --out /tmp/easychair.webp
open /tmp/sideboard.webp /tmp/easychair.webp
```

## Choices made for you
- Handles, knobs and metal fittings are cream with an outline, like the wood. Say "give the handles their own colour
  again" to change it.
- Upholstery is a lighter greige than before, so it still reads as fabric next to the wood without looking heavy. Say
  "make the fabric darker (or lighter)" to change it.
- A style text you never edited moves to the new text, whether it was the original one or the one from the last
  change. A text you edited stays as you wrote it. Say "always keep my saved text" to change it.
- A quality you saved since the last change (for example medium) stays. Say "reset everyone to low" to change it.
- Older drawings change colour only when they are drawn again. A full **Redraw** gives the new look. Changing a
  line or a value re-colours the stored drawing for free, but its handles then turn a mid grey rather than cream,
  because the old picture had them filled. Say "re-colour old handles as cream" if you want that instead.

## Not yet
- Asking the model to count drawers, doors and legs is a request, not a guarantee. Nothing has shown yet that it fixes
  the sideboard that came back with four drawers instead of five. Try step 1 and tell me what you see.
- Lines, labels, the drawing check, approval and publishing are unchanged.

## Needs you
Nothing.
