---
plan: ID1_engine
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-07
actor: opus
---

# ID1 engine — review r1

**Gate.** The tracker showed `IMPLEMENTED`. Checkpoints `df880723`, `bc52d63e`, `acf6c85c` (units 1–3) and the handoff
commit `38500913` are in `git log`. Passed.

**Perimeter.** `git diff --stat df880723^ acf6c85c` shows 30 files: root `Cargo.toml`, `Cargo.lock`, the crate's
manifest, 18 `src` files, 6 test files and 3 guide files. That equals the handoff's declared list. The handoff commit
adds only the handoff and the plan's tracker and log lines. No extra or missing paths.

**Checks run once (Review mode), tree `8eff89dd`:**
| Command | Result |
|---|---|
| `cargo test -p psm-illustrate` | 52 passed, 0 failed (9.2 s) |
| `cargo clippy -p psm-illustrate --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | exit 0 |

## Verified correct
- **HD7:** the manifest has no `psm-*` dependency, and the crate has no `use psm_` or `psm-` reference outside its own name.
- **Ports are byte-equal to the spike.** I parsed `compare.py` and `detail.py` with Python `ast` and compared their
  `instr` and `schema` with `CHECK_INSTRUCTION`, `check_schema()`, `SPOTS_INSTRUCTION` and `spots_schema()`. I also
  compared `prompt_v2.txt` (trimmed) with `STYLE_INSTRUCTION`. All five are equal. `CheckAnswer::findings` follows
  DI3.2's order and fallback text.
- **CL:** `clear_white` floods 4-connected regions of pure white (min channel ≥ 245). A region touching the frame edge
  gets alpha 0 and stays out of the silhouette. An enclosed region of at least `ENCLOSED_MIN_SHARE` gets alpha 0 and
  stays in the silhouette. Every other pixel keeps alpha 255. The silhouette, not the alpha, feeds `place`, `accept`
  and the CLI (`cli.rs` lines 104 and 110).
- **DI1.4:** `cm_label` uses only `i128` with checked arithmetic and rounds half away from zero (`+ denom/2`, where
  `denom` is always even). It rejects exponents, empty strings and unit 0. No float anywhere in `label.rs`.
- **DI2.3–DI2.7:** extent ends, the gap row `y1 − round(at·(y1−y0))`, the outermost, widest (leftmost on a tie) and
  nth picks, spots with `floor` = (other x, y1), and the precedence human > model (spots lines only) > rule.
  **DI2.6/DI2.8 in `layout`:** given the true outline box, it is correct: aligned lines run parallel, the outward
  normal follows the dot-product rule, flip works, the label angle stays in (−90°, 90°], and rows step outward.
- **DI4:** `accept` checks `found`, a finite in-range position, and a silhouette pixel within
  `0.02 × max(w, h)`. `spot_names` deduplicates, sorts in byte order and excludes `floor`.
- **DI3.3:** `iou_by_box` crops each mask to its own box, maps the photo mask to the drawing box by nearest
  neighbour, and returns 0.0 when either mask is empty. **DI3.5:** `code_drawing` uses a white canvas, a `#F1EEE9`
  fill and a `#262626` outline scaled from 2 px at 1024.
- **Tests:** each of the 52 rows has a test at its boundary that asserts the row's outcome. None asserts the fixture
  or accepts several outcomes. C14(c) proves "no path" neatly: its bytes equal an empty-view render. No test couples
  to internals.
- **Apple Vision works on this Mac outside the Codex sandbox.** The spike binary's `vision-twice` ran in 188 ms with
  one instance. The CLI `cutout` mask covers 22 % of the sideboard photo, and it agrees with the fallback's guess on
  only 41 % of pixels, so C2(b) ran real Vision here.
- **Guide:** `02_architecture.md`, `03_rules_and_principles.md` and `04_change_impact.md` gained the engine section,
  the HD7 rule and the change-impact rows.

## Findings

### F1 · B1 · route: production — colour reduction erases the dimension lines and numbers
**What is wrong.** `encode::reduce_colours` keeps the 16 most frequent RGBA colours of the composed image. It then
maps each pixel to the nearest kept colour by squared RGBA distance. A drawing's lines are few pixels, so if none of
its own colours is dark and opaque, the line ink `#262626` (alpha 255) and the label text map to a near-transparent
entry such as `(6,6,6,7)`. The lines and numbers vanish from the delivered WebP.
**Evidence.** I ran the CLI over all 15 recorded drawings with bottom 120 cm and right 45.5 cm. The darkest pixel
across the bottom dimension line had alpha 4 on `chest_front`, 8 on `cabinet_front` and 0 on `cabinet_open`, and was
partly lost on `cabinet_side`. A `dchairA_side` view with only a seat-height line drew that line at alpha 7. I
confirmed this visually on `chest_front`: the lines and "120 cm" are ghosts. `sideboard_front`, the only drawing
C12(b) uses, happens to keep `(46,46,46,255)`, so the suite stays green.
**Authority.** 08D §5.4 (the drawing carries the field values as numbers) and §6.3 stage 4 (line layer composed with
the drawing, then reduced to ≤ 16 colours). Master plan §6 (output ≤ 16 colours, line style ink `#262626`).
**Correction.** The line layer's colours must survive reduction. Always keep `LineStyle::INK`, `HIGHLIGHT`, `HALO`
and transparent in the palette (within `max`), and never map an opaque pixel to a mostly transparent entry (match
alpha first). Alternatively, follow 08D's order and reduce the drawing before the layer, as long as C12(b) still
holds. Prove it with one test at the `compose` → `reduce_colours` → `webp_lossless` boundary on `chest_front`: the
decoded pixels on the bottom dimension line are the ink colour at alpha 255.
**Files the fix may touch.** `crates/illustrate/src/encode.rs`, `src/compose.rs`, `src/layer.rs` (only to share the
style colours), `tests/engine/id1_render.rs`.

### F2 · B1 · route: production — the Vision adapter invents a cut-out when Vision fails
**What is wrong.** `VisionCutout::cut` catches the error "failed to load ANE model file" and returns
`local_fallback`. That function thresholds every pixel against the average of the four corner colours, with no Vision
call and no `refine`. On the sideboard photo it marks 81 % of the frame as the piece. The caller cannot tell this
guess from a real cut-out. It would crop the style input to almost the whole frame, run the shape check against the
blob, and draw a "plain drawing" of it. The contract says a failed cut-out is a failure.
**Evidence.** The implementer's handoff (Assumptions, first item) says this fallback ran in their session. Outside
the Codex sandbox, Vision works on this Mac (see Verified correct). The fallback therefore only hid a sandbox limit,
and it made C2(b), the one row meant to exercise Vision, pass without Vision.
**Authority.** 08D §6.3 stage 1 (cut-out = Apple Vision, then the colour clean-up). Master plan §4.1 (`vision.rs` =
Vision + `refine`). §5 DI3.3 ("No cut-out (adapter failed) → backstop skipped"). DI3.5 ("No cut-out and no style →
failed, 'The piece could not be cut out of the photo'"). flow §6: a task that cannot be done as written is recorded,
not faked.
**Correction.** Delete `local_fallback` and its error-string match. Every Vision error returns
`Err(IllustrateError::Cutout(text))`. If the fix session's sandbox cannot load the ANE model, C2(b) fails there.
Record that in the fix handoff as an environment limit; the re-review runs C2(b) outside the sandbox.
**Files the fix may touch.** `crates/illustrate/src/vision.rs`.

### F3 · B1 · route: production — lines are offset from the frame, not from the piece, when a view lacks extent lines
**What is wrong.** `line_svg` builds the outline box from the ends of the placed `extent` lines, or uses the whole
drawing frame when there are none, and passes that box to `layout`. A view without extent lines therefore puts its
straight lines `base + row × step` outside the frame edge, not the silhouette's edge. A view with only a bottom
extent gets a zero-height box, so aligned lines judge "away from the centre" from the bottom edge.
**Evidence.** A `dchairA_side` view with only the seat-height line (spots + floor, side right) draws the line at
x = 1283 (frame edge 1253 + 30). The contract position is x = 991 (silhouette x1 961 + 30), so the line floats about
290 px right of the chair, with extension lines bridging the gap. Detail views (08D E6) are exactly these views.
**Authority.** Master plan §5 DI2.2 (outline box = the silhouette's bounding box), DI2.6 (aligned offset away from
the outline box's centre), DI2.8 (offset from the outline box edge on its side). Plan U2 task 1 (`layout(…, outline)`)
and U3 task 1. 08D §5.3 Placement.
**Correction.** Give the line layer the silhouette's box. `compose` can derive it from the cleared drawing's alpha
(the box of pixels with alpha > 0 equals the silhouette's box), or take it as an argument. `line_svg` takes it as an
`outline: PxBox` argument instead of guessing. Record the signature change as a registry delta in the fix handoff,
for ID2. Prove it with one test at the `line_svg` boundary: the seat-height-only view on `dchairA_side` draws its
line at silhouette x1 + base offset.
**Files the fix may touch.** `crates/illustrate/src/layer.rs`, `src/compose.rs`, `src/cli.rs`,
`tests/engine/id1_render.rs`, `tests/engine/id1_cli.rs` (call sites only).

## Assumptions (flow §6)
- *Vision ANE fallback:* contradicts 08D and DI3.3/DI3.5, so it is finding **F2**.
- *Line style constants* (30 px base offset, 24 px row step, 2 px ink, 28 px Inter label, 5 px white halo, 16 %
  margin, highlight `#B26B39`): delegated (master plan §6). Accepted.
- *Colour reduction method* (the 16 most frequent colours, nearest match, transparent kept): delegated, but it breaks
  the lines on some drawings, so it is finding **F1**.
- *Outline box from extent lines or the frame:* contradicts DI2.2/DI2.8, so it is finding **F3**.

## Notes written to backlog
`docs/implementation/backlog_illustrator/ID1_engine.md`. This is the track's reviewer-notes file named by master plan
§3 and the plan's Review mode; the prompt's generic `backlog.md` is the main track's. Notes: vertical labels straddle
their line; `cabinet_open` gives 192 KB (over the 150 KB target, not gated); C14(d) misses `[dependencies.psm-x]`
headers; the CLI accepts aligned with a `floor` end; thin assertions in C1(b) and C4(b). Lessons for the plans: C2(b)
cannot tell Vision from a guess; 08D's reduction order versus C12(b); `line_svg` has no outline argument; U3's
two-filter cargo command is invalid; the Codex sandbox cannot run Vision.

## Probe declaration
No production or test file was edited. I built the spike crate `tools/spikes/dimension_illustrator` into
`/tmp/psm-spike-target` (outside the repo) and ran it read-only. CLI runs, scripts and outputs live in `/tmp/id1rev/`.
Repo files written: this handoff, the plan's Tracker line and Review log entry, and
`docs/implementation/backlog_illustrator/ID1_engine.md` (new).

## Lessons for the plans
See the four "lesson" lines in the backlog file. The weightiest: a row that must exercise a real adapter needs an
outcome a heuristic cannot meet, and a render row must assert that the drawn ink survives encoding on more than one
drawing.

## ⚠ OWNER DECISIONS REQUIRED (0)
none
