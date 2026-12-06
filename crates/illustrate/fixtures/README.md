# Dimension illustrator fixtures (08D, recorded 2026-12-06)

Owner photos (15 views of 7 pieces, owner 2026-12-06) and the live answers of the style and check calls, for the
engine's behaviour tests (milestone ID1). Recorded once from real calls; never edited by hand.

- `photos/<name>.jpg` — the owner's photo, screenshot border trimmed, 1024 px. `table_extended` is the two halves of a
  split photo joined (the whole frame, 08D §6.2).
- `drawings/<name>.png` — the style call's answer (`gpt-image-2`, medium, white background; prompt in
  `tools/spikes/dimension_illustrator/prompt_v2.txt`), colour-quantized to 8 colours to keep the repo small.
- `responses/<name>.style.json` — the style call's response with the image stripped (usage kept for the price check).
- `responses/checks.json` — the drawing-check answers, including a tampered drawing with one leg erased
  (`sideboard_front_TAMPERED`; the tampered image is made by the test: white box over the right front leg,
  x 75.5–80 % and y 58.5–71 % of the drawing).
- `expected.json` — independent reference geometry per drawing (extent and outermost gap at 10 %), tolerance 1 %.
