# Dimension illustrator spike (2026-12-06)

Throw-away spike code for chapter 08D (`docs/intention/book/08D_dimension_illustrator.md`); findings in
`docs/intention/evidence/dimension_illustrator_spike.md`. Standalone cargo project (its own `[workspace]`), never
built by the app. Starting point for milestone ID1 (`crates/illustrate`), not production code.

- `src/vision.rs` — Apple Vision foreground cutout through `objc2-vision` (no Swift).
- `src/refine.rs` — colour clean-up of the cutout (wall/floor regions touching the frame edge).
- `src/main.rs` — outline, `extent` / `gap` line rules, resvg line layer with text, lossless WebP, IoU + row-profile
  check. `dimspike run|iou|cutout …`.
- `s4_style_request.sh`, `style.sh`, `run_all.sh`, `prompt_v1.txt` — the image-edit style call. The key is read only
  from `OPENAI_API_KEY` (run_all.sh reads it from the app's Keychain entry); never printed or saved. Responses are
  saved with the image stripped.

Paths inside the scripts point at the session scratchpad where the spike ran; adjust before reuse. The font file
(Inter, OFL) is not committed; download Inter 4.1 and point the code at it.
