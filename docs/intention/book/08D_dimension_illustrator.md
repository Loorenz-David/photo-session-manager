# 08D — Dimension illustrator and the Dimension guide

**Status: RATIFIED** (owner David Loorenz, 2026-12-06: "the intention is ratified"; changelog E8). Amended after first use 2026-12-07 (§16, E9; simpler colours E10). Shaped 2026-12-06 with owner answers, spike, live style test, detail views and aligned lines (E1–E7).
Shaper Claude. Branch `feature/illustrator` (from `origin/main` at `3428c78`). Owner: David Loorenz.
Evidence: `evidence/dimension_illustrator_spike.md` (spike 2026-12-06). The fourth assistant beside research (08A),
the writer (08C) and the mechanical shooting templates (10G). Amends 09A MC-24 (one more file-list field), 10G
(a container can be a view's source) and 10I (its measuring order is the Dimension guide's order).

## 1. Outcome (the owner's words, condensed)

The shop now shows, beside the photos, a **simple illustration of the piece with lines on its sides and the
dimensions**. Session Manager makes those illustrations. For each item type the owner records, once, **which
dimensions matter** (not only height, width, depth: a dining table's clearance between the legs, a chair's seat
height) and **on which shot and which side each line goes**. When the photographer takes that shot and its preview
is ready, the illustrator draws the piece from the photo in one minimalist house style, places the lines where
the guide says, writes the field values on them in centimetres, and delivers a **transparent WebP**. It appears in
the open session in its own strip, **Dimensions** (not Main, not Condition). The photographer can **remove** it,
**point** at the right spots on the picture when a line is in the wrong place, or **send it back** with a note
("the left armrest is missing"). One item can have several (front, side). The owner approves an illustration
before it is published (a setting turns that off). Settings choose the shop field the illustrations go to, as for
condition photos. An illustration can be **kept as the guide's reference drawing** for its item type, so the
measuring tape's help page (10I, parked) can later show which dimension is being measured.

Goals the owner set: cheap, reliable, industrialised (every product drawn the same way), trust at purchase, and a
package reusable in other apps.

## 2. Hard constraints (same standing as H1–H8, HA1–HA6, HW1–HW7)

| # | Constraint | Why |
|---|---|---|
| HD1 | **No number and no dimension line is ever drawn by a model.** Lines, ticks and numbers are drawn by code from the item's field values at render time. | A wrong number on a dimension drawing is a false claim to a buyer; image models invent text. |
| HD2 | **The drawing is checked against the photo.** Every styled drawing gets one **drawing check**: a model compares it with the photo and lists missing parts, invented parts and shape differences (MC-DI3). A drawing with any finding is marked **needs check** with the findings as the reason and is never published until the photographer approves it, **even when approval is turned off**. *(Amended by §25, E25: confirming the publish is that approval.)* | Hallucinated parts (an extra leg, an invented handle) destroy the trust the drawing is for. Live test: the check caught an erased leg and an invented handle; the cutout-based checks flagged 12 of 15 correct drawings. |
| HD3 | **Points the photographer set are never moved by an automatic run.** Only the photographer (Reset points) removes them. | A checked placement must stay checked (HA1's spirit). |
| HD4 | Images leave the Mac only through the research call gateway: recorded, counted toward the same day cap, exported, never a RAW or a `deleted` photo (HA3, HA6, MC-A5, MC-A9). | One budget, one record. |
| HD5 | With no key, no network or no integration, everything else works; the illustrator says why it does not run. A code-drawn illustration needs no key and no network. | H6, HA4. |
| HD6 | Provider, model and style words never enter core modules or core tables (HA5, H7). | Swappable providers. |
| HD7 | The reusable engine (`crates/illustrate`) depends on no Session Manager crate. | The owner may take the package to other apps. |

## 3. Grounding (on `origin/main` at `3428c78`)

- **Templates:** `crates/core/src/domain/template.rs` (`Template`, `Container {id, final_no, shoot_no, example_*,
  presets, name, description}`), placement in `services/template_placement.rs`, editor
  `features/settings/TemplatesSection.tsx`. A photo is bound to the container it filled (`PlaceRow.shot`).
- **Photo classes:** `Classification {Unreviewed, Main, Condition, Deleted}` (`domain/photo.rs`). Illustrations are
  **not** photos and get no class (§6).
- **Dimension values:** core type `Dimension` stores `{"value": decimal string, "unit": unit code}` (05A MC-9);
  unit codes are the adapter's, listed in `Definition.validations.units` (`domain/attribute.rs`). Core cannot know
  what a unit code means (H7). Research never suggests a measured value from our photos (08A §5).
- **Research engine:** `crates/research`: `CallGateway::call` (record, cost, day cap, redaction, before-send
  commit), `ModelProvider` port with the OpenAI adapter (Responses API), `ResearchImages::render` (adjusted
  preview → research copy), the `jobs` runner, the export, `writer/` as the precedent for a second assistant
  living in the same crate.
- **Condition photos field:** 09A MC-24, `integration.condition_photos_key`, publish role
  `attribute:<key>` through `file_create_many` (07A MC-14). Invariant M30 allows one `media_list` definition.
- **Tape (10I, parked, COLLABORATING):** proposes per-item-type **measuring orders** (steps → attribute) and
  MC-MT3 (unit lengths declared by the adapter). Not built.
- **Image code in the repo:** `image` 0.25 (`crates/infra`), `objc2` 0.6 / `objc2-foundation` 0.3.
- **Not existing:** any dimension guide, illustration table, image-edit provider call, vector rendering.

## 4. Vocabulary

| Term | Meaning |
|---|---|
| **Dimension guide** | Per item type (`items.item_type`, the key templates and presets use): the ordered **dimensions**, the **views**, and the **reference drawings**. Local data of this Mac, like templates. The single home of "which dimensions this kind of piece has and where they are". |
| **Dimension** | One guide entry: the attribute it shows (a field key), its label (defaults to the field's label), a short measuring hint, required/optional. The guide's order is the measuring order (10I). |
| **View** | One way the piece is drawn: a name ("Front", "Side", "Front · details"), its **source container** in the item type's shooting template, and its **lines**. A view without a template container has no source and is never drawn. Several views may share a source: a **detail view** (e.g. backrest and seat lines of a chair) keeps the main view uncluttered and reuses the same drawing, so it costs no style call (owner 2026-12-06). Each view is its own illustration (own lines, own approval, own WebP). |
| **Line** | In a view: which dimension, **how** it is placed (rule, §5.3), on which **side** (top, bottom, left, right), and its **row** (0 next to the piece, 1 further out…). |
| **Illustration** | One drawing of one item from one view: the **drawing layer** (the styled piece) and the **line layer** (lines, ticks, numbers), composed into the delivered WebP. |
| **Points** | The two ends of a line on a given illustration. Placed by rule, by the model (named spots), or by the photographer (§7.2). |
| **Reference drawing** | An illustration kept for the guide of its item type, one per view (§8). |
| **Illustrator run** | One bounded pass that produces or corrects one illustration. Not a free-running agent (08A §5). |

## 5. Settings

### 5.1 Dimensions section (new section of the Settings drawer)
Per item type (same list as Shooting templates):
- **Dimensions list:** add a dimension by picking a field — only fields of the shop's **Dimension** type (Shopify `dimension`, core type `Dimension`; owner card 2 = a, 2026-12-06; *E17 §19: also decimal fields and lists of decimals, read as centimetres, and a dimension's field can be changed*), edit label and hint,
  required/optional, drag to order. Removing one that a view's line uses asks first and removes those lines.
  The list's order is also the tape's measuring order (10I card MT10). A list dimension (§19) has a **count field**:
  a whole-number field of the item type holding its number of entries (Extensions → Extensions Quantity; none by
  default; it may be empty, then the tape's list step asks for the number); a set may change it (10I cards MT7, MT8; amended by 10I's ratification, D38).
- **Views:** add a view, name it, pick its source container from the item type's template (shows the container's
  black-and-white example). A container may be the source of several views (a main view and its detail views); the drawing is made once per source photo and shared.
- **Line editor** on the view's example picture (the template's example photo, black and white): choose a
  dimension, a rule (§5.3) and a side; the line appears on the example; drag to change the side or row. A
  dimension appears at most once per view and may appear in several views.
- **Reference drawings:** per view, the kept drawing (or "none yet"), with Remove.
- Every change saves immediately (10G §3 pattern).

### 5.2 Illustrator settings (`illustrator` slot of `settings.json`, read live like `research` and `writer`)
- `auto` (default on): draw when the source shot arrives (§6). Off: only the card's **Draw** starts a run.
- `needs_approval` (default **on**, owner 2026-12-06): an illustration is published only after **Approve**. Off:
  every delivered illustration is published as it is.
- `style.instruction` (text) and `style.examples` (up to 3 example drawings the owner uploads, stored in the data
  folder): the house style. Shipped default: a minimalist line drawing, uniform dark stroke, no shading, no
  texture, no background. **The style will be retouched by the owner in use** (owner 2026-12-06); changing it
  never redraws existing illustrations by itself.
- Model, quality and price for the style call, model and effort for the points call (08A §9 pattern; shipped
  default for style: the provider's image-edit model at medium quality, about $0.06 per drawing, evidence S4),
  model and effort of the drawing check (shipped default: the research Compare stage's model at low effort, about
  $0.003 per check, 2 660 input tokens in the live test), `max_corrections` per illustration per day (default 5).
  Live test cost per drawing ≈ $0.06 (style, ~2 060 output image tokens) + $0.003 (check).
- Number format (owner 2026-12-06): **centimetres, plain number** (§5.4).
- Shop field: `integration.dimension_illustrations_key` (`namespace.key`; no default; set in Settings → Shop
  beside the condition-photos key). §10.

### 5.3 Line rules (resolved on each illustration's own outline)
| Rule | Ends of the line |
|---|---|
| `extent` | the outline's outermost points along the line's axis (bottom/top side → left-most and right-most; left/right side → top-most and bottom-most). Overall width, height, depth. |
| `gap` (`at` = height above the floor as a share of the piece's height, default 0.10; `pick` = **outermost** (default: the span between the first and last solid part's inner edges), widest, or nth) | the inner edges of the two solid parts around the chosen empty span on that row. Clearance between legs. |

| `spots` (two ends, each a **named spot** such as "top left corner of the backrest", or **floor** = the outline's bottom below the other end) | spots that cannot be found from the outline alone: backrest width and height, seat width, seat height, seat depth, armrest height. The spots call (MC-DI4) proposes them on the drawing; when it cannot, the illustration waits for the photographer's points. Live test 2026-12-06: 21 of 21 spots found on six chair drawings, by eye on target. |

*E17 (§19 rule 4): a fourth rule, `parts`, for a list dimension: one segment per entry, the ends of each part found by
the spots call along the side's axis, all on one row, with an optional total.*

**Direction (owner 2026-12-06: "why can't that line be rotated to match that angle?").** Each line has a direction:
- **straight** — horizontal on the top or bottom side, vertical on the left or right side (extent and gap lines; heights);
- **aligned** — parallel to the segment between its two ends, offset perpendicular to it on the **outer side** (away
  from the drawing's centre; a per-line **flip** puts it on the inner side), extension lines perpendicular, the label
  rotated to the line and kept upright (never upside down). Only `spots` lines can be aligned, since only they have two
  free ends. It follows a perspective edge on a 3/4 view: backrest width, seat width, a table's length and width
  along the tabletop's edges (live test `08D_aligned_sheet.jpg`).
Defaults in the line editor: heights (an end on the floor, or two spots one above the other) **straight**; widths,
depths and lengths between two spots **aligned**. The owner changes it per line.

**Placement.** A line sits outside the outline on its side when the side allows (extent lines always). An aligned
line's outer side can still cross part of the drawing (a seat width whose outer side is the seat), so every label gets
a thin background-coloured halo to stay readable over strokes, and the flip exists for that case. Two lines on the
same side take rows 0, 1… outward.

**Views and angles.** A view may use any template shot, straight on or 3/4 (owner photos 2026-12-06: the chairs'
and the table's main shots are 3/4). The style keeps the photo's angle. On a 3/4 view, extent lines span the projected width;
lines that follow an edge use `spots` with **aligned** direction. `gap` is meaningful only on a straight front view: on side and 3/4 views it
measures from a front to a back leg, so a new view starts with **width (bottom) and height (right) only**, and the
owner adds a `gap` line where it makes sense. The template description of a view's source shot carries the hint
"Dimension view — straight on gives the clearest lines".

A straight `spots` line measures along its side's axis (a seat height is vertical: floor to the named spot).

### 5.4 Numbers on the drawing
The number is the dimension field's value converted to centimetres and written as a plain number followed by
`cm` (`120 cm`, `45.5 cm`): no thousands separator, at most one decimal, trailing `.0` dropped. Conversion uses
the unit lengths the commerce adapter declares for its unit codes (MC-DI1). A field with **no value** draws no
line (the other lines are drawn); publishing is not blocked (owner 2026-12-06: "we will not guard yet").

## 6. Workflow

1. **Trigger (auto).** A photo fills a container that is a view's source (10G placement, 10J current shot, or a
   drop/retake), and its **adjusted preview** is ready (the research wait for Capture One, `WaitingForEditor`).
   After `research.quiet_seconds` with no change to that photo, an illustrator run for (item, view) is queued.
   Sessions whose item type has no guide view never queue anything.
2. **Input.** The adjusted preview of the whole frame (no composition crop, no split), longest side 2048,
   metadata removed, made by `ResearchImages::render` (MC-A5: never a RAW, never a master, never `deleted`).
   Recomposing the photo therefore does not redraw.
3. **Stages of a run** (each bounded, its own trace step):
   1. **Cut out** — foreground mask of the piece: Apple Vision, then a colour clean-up that removes regions
      matching the wall/floor and touching the frame edge (Vision counts the space between legs as the piece;
      evidence S1–S2). No network, no cost. The cutout is used **only to check** the drawing and to crop the
      photo; a poor cutout (light upholstery on a light wall) can at worst cause a false "needs check", never a
      wrong line.
   2. **Style** — one image-edit call with the **photo** (cropped to the cutout's box plus a margin, not masked)
      and the house style → a drawing on a **plain white background** (the shipped image-edit model refuses
      transparent output, live test 2026-12-06). Code clears the background: every pure-white region (min channel
      ≥ 245), the one touching the frame edge **and** enclosed ones such as the space between a chair's legs and
      stretchers (30 % of one chair's drawing was enclosed white in the live test); the house fill is never pure
      white. **Check** it with the drawing check (MC-DI3). Findings → **one automatic retry** with the findings
      sent as a correction note ("the far rear leg is missing"); still findings → delivered as **needs check** with
      the findings as the reason, both attempts kept for the photographer to choose. No key, offline, day cap reached or the call failed → the **code drawing**
      (smoothed cutout, flat fill, uniform outline, long straight interior edges) with that reason.
   3. **Place lines** — rule lines on the **drawing's own outline** (§5.3): the drawing is what the buyer sees, and
      its background is clean, so gaps between legs are found there reliably. `points` lines: the photographer's
      points if any, else one points call (MC-DI4).
   4. **Draw** — line layer (SVG, from the field values, §5.4) composed with the drawing → transparent lossless
      WebP. The styled drawing is colour-reduced first (≤ 16 colours; its anti-aliasing noise made 250–800 KB files
      in the live test against 15–59 KB for clean code drawings); target ≤ 150 KB at 1600 px (delegated detail).
4. **Delivered.** The card appears in the **Dimensions** strip with its state (§7.1). If `needs_approval` is on,
   it waits for Approve, or for the publish confirmation, which approves it (§25).
5. **Values change.** Any change of a dimension field shown on an illustration (typed, accepted suggestion, tape,
   undo) redraws **only the line layer**, with no model call, within a second. An approved illustration stays
   approved (its drawing did not change).
6. **Source changes.** The source photo is replaced, retaken, denied or moved out of its container → the
   illustration is marked **out of date** and (with `auto`) redrawn. The photographer's points are kept only
   while the source photo is the same photo; a new photo starts without them. A redrawn illustration needs
   approval again.
7. **Several views** produce several illustrations, ordered by the guide's view order.

## 7. In the session

### 7.1 The Dimensions strip
Below Condition, only in sessions whose item type has a view (or an existing illustration). One card per view:

| State | Shown | Actions |
|---|---|---|
| waiting | the view name, "waiting for shot n" | — |
| drawing | progress dots | Cancel |
| needs points | the drawing, the unplaced line highlighted, "Show where …" | Place points, Remove |
| needs check | the drawing with the check's reason; the earlier attempt one click away | Approve, Use other attempt, Send back, Redraw, Remove |
| to check | the drawing | Approve, Place points, Send back, Redraw, Remove, Keep as guide |
| approved | the drawing, a check mark | Unapprove, Place points, Send back, Redraw, Remove, Keep as guide |
| out of date | the old drawing faded | Redraw, Remove |
| failed | the reason in one sentence | Redraw, Remove |

Clicking a card opens it large (the photo beside it, switchable). **Remove** deletes it (asks first); with `auto`
on it is not redrawn until **Draw** is pressed on the empty card. **Redraw** runs the whole pass again (keeps
points while the photo is the same).

### 7.2 Place points (the photographer points at the picture)
Opens the large view **on the drawing**, with the photo beside it (or one tap away) for reference, the line's two
ends as handles, the line drawn live. Points live on the drawing because the line is drawn there, so no photo →
drawing mapping can shift them (shaper, E6; the live test located spots on the drawing directly). The photographer
drags or clicks the ends; **Done** stores them as the photographer's points (HD3) and redraws the line layer only.
**Reset points** returns the line to its rule.

### 7.3 Send back
A note field ("the left armrest is missing", "remove the shadow under the seat"). Starts a **correction run**:
the style stage again with the note added to the instruction, the same overlap check and fallback, then place and
draw. At most `max_corrections` per illustration per day; the record keeps every note. The note never changes a
number (HD1).

## 8. Keep as guide (the tape's help page, 10I)
**Superseded for measuring by 10I D46 (owner 2026-12-12):** the tape's measuring panel shows the view's example
drawing (08E MC-VA1) and Keep as guide is removed; kept reference drawings remain and are still offered on Views (VA-D9).
**Keep as guide** copies the illustration's drawing layer and its resolved line geometry (no numbers) into the
guide of its item type as that view's **reference drawing**, in the guide's own folder outside the session, so
session retention (10F) and session deletion never remove it. When the view already has one, the app warns and
asks "Replace the reference drawing for Front?" (owner 2026-12-06). The illustrator offers one render for any
reader: *drawing + lines, with dimension X highlighted, numbers on or off*. The tape's measuring panel (10I, when
it resumes) shows the item's own illustration of the view that holds the current dimension if it exists, else the
guide's reference drawing, with that dimension's line highlighted. 08D builds the guide, the reference drawings
and the render; it builds no tape UI.

## 9. Domain model and ownership

| Data | Where | Written by | Never overwritten by |
|---|---|---|---|
| Dimension guide (dimensions, views, lines, reference drawings) | app database, new tables, local to this Mac | the owner in Settings; **Keep as guide** | any run |
| Illustration (item, view, source photo id, state, approved, drawing file, line geometry, values snapshot used for the last line layer, style source `styled`/`code`, overlap, run ids) | app database; files under `<data>/illustrations/<sha[0..2]>/<sha>.webp` | the illustrator; the photographer's actions | — |
| Points | on the illustration, per line, with origin `rule` / `model` / `human` | rule and model: runs; human: Place points | `human` points: by any run (HD3) |
| Dimension values | `attribute_values` as today | form, research, tape | the illustrator never writes a value |
| Illustrator calls | research call record (`research_calls`, outbound rows) through the gateway | the gateway | — |

**Facts vs derived:** the line layer and the delivered WebP are derived (from drawing + geometry + values) and are
rebuilt on demand; the drawing layer and human points are facts of the illustration. Retention: an illustration
lives and dies with its session (10F); reference drawings belong to the guide.

## 10. Publishing (amends 09A MC-24 and 07A MC-14)
- New setting `integration.dimension_illustrations_key`; the definition must be `list.file_reference` accepting
  images. The schema refresh maps it to core type `media_list`, group `dimensions`. **M30 is amended:** at most one
  `media_list` definition per role (condition, dimensions), each equal to its key.
- The publish confirmation lists the illustrations that will be sent. Sent: approved ones (or all delivered ones
  when `needs_approval` is off), in view order, as WebP files via `file_create_many`, written to that metafield in
  the `update` step like the damage report (role `attribute:<dimension_illustrations_key>`), idempotent and
  resumable (H4). An illustration still waiting for approval (or `needs check`) is **left out**: the publish goes on and the confirmation says "n drawings not checked, not sent"; it follows on a later publish once approved (owner card 1 = a, 2026-12-06).
- Key missing or wrong type: health says so, illustrations are not published, everything else publishes, the run's
  notification says so (MC-24 pattern).
- Details-only publish of a remote item (10H): illustrations of the session are published like any attribute; an
  item without illustrations leaves the metafield untouched (never cleared by an empty list).
- A later redraw or a value change after publish marks the item changed after publish (A10 pattern); the next
  publish replaces the files.

## 11. Architecture

| Part | Where | Knows |
|---|---|---|
| **Engine** `crates/illustrate` (new, no PSM dependency, HD7) | cut-out port + Apple Vision adapter (macOS) + fake; outline and simplification; line rules and points mapping; line layer and composition (SVG → pixels, embedded open-licence font); overlap check; WebP encode; style **port** (input: images + instruction → drawing) with no provider in it | geometry, drawing, files. Not items, sessions, Shopify, OpenAI |
| **Assistant** `crates/research/src/illustrator/` (beside `writer/`) | runs, triggers, stage order, style and points calls through `CallGateway` with the OpenAI adapter, record, cost, export, retention | the guide, illustrations, research images |
| **Core** `psm-core` | `domain/dimension_guide.rs`, illustration domain types, the store traits, `AppEvent::IllustrationsChanged` | no provider, no style |
| **Commands / UI** | thin commands (`illustrations_*`, `dimension_guide_*`), the Dimensions strip, Place points, Settings section | no rule |

**Dependencies (spike-verified, evidence S1–S3):** `objc2-vision` 0.3 and `objc2-core-video` 0.3 (fit the repo's
`objc2` 0.6 / `objc2-foundation` 0.3; no Swift), `imageproc` 0.27, `resvg` 0.50, one embedded OFL font (Inter), and
`image` 0.25 (already in the repo; lossless WebP). The style call uses the existing OpenAI adapter, extended with the
image-edit endpoint. Nothing else.

The engine also builds a small CLI (`psm-illustrate`: image + view spec + values → WebP + report) used by the tests
and the benchmark; an MCP server over the same functions is deferred (§13).

## 12. Mechanism contracts (to be deepened by the mechanism inventory)

### MC-DI1 — Length in centimetres
The commerce adapter declares in each length definition's `validations` the length of each unit code in tenths of
a millimetre (Shopify: `mm` 10, `cm` 100, `m` 10000, `in` 254, `ft` 3048, `yd` 9144; 10I MC-MT3 uses the same
declaration). `cm(value, unit) = decimal(value) × unit_dmm ÷ 100`, exact decimal arithmetic, rounded half away
from zero to one decimal, written per §5.4. A unit code without a declaration → the line is drawn without a number
and the card says "unknown unit". Text fields are never read (owner card 2 = a). *E17 (§19 rule 1): a decimal field (or a list of decimals) is read as centimetres, `cm(value) = value`, rounded
and written the same way; no unit is looked up for it.*
*Note 2026-12-24 (E50): the printed tenths are also the view's size on the sheet, and a list whose count is a
valid 0 counts as 0 cm (MC-DI6).*

### MC-DI2 — Line placement
Input: the drawing's alpha outline (binary, threshold 50 %), the line spec, the points. Output per line: two end
points in drawing pixels, the side, the row, or `unplaced`. `extent` and `gap` are pure functions of the outline
(§5.3), deterministic, unit-tested on fixtures with expected ends (tolerance: 1 % of the outline's size along the
axis). A `gap` row with no empty span → `unplaced` (the card asks for points). Precedence of points: human >
model > rule.
*Note 2026-12-24 (E50): on the sheet the piece is alpha > 127, `extent` ends are the target box's edges, every other end goes
through the fit (MC-DI8), and rows follow MC-DI9.*

### MC-DI3 — Drawing check and alignment
**Check.** One model call per styled drawing (and per retry) through the gateway: the photo (research copy, 1024 px)
and the drawing on white (1024 px), the check instruction (simplification is expected; report only structural
differences a buyer would care about), strict schema `{faithful: bool, missing_parts: [string], extra_parts:
[string], shape_differences: [string]}`. `faithful = false` or any non-empty list → findings. No findings → `to check`
(or delivered approved-ready when approval is off). Findings after the one retry → `needs check` (HD2), the findings
shown as the reason. The check cannot run (offline, cap, call failed) → `needs check` with that reason.
**Backstop (no call).** The drawing's mask is aligned to the photo's cutout by bounding box (scale + translation);
IoU < 0.5 means a grossly different shape → `needs check` without a retry. The cutout-based overlap and row checks
are not gates: in the live test they flagged 12 of 15 drawings the owner's eye and the drawing check found faithful.
The code drawing is made from the cutout and is not checked.
*Note 2026-12-24 (E50): no check compares proportions with the values; the drawing is fitted to them (MC-DI8).*

### MC-DI4 — Spots call
One model call per drawing for all unplaced named spots of all its views: the drawing on white (1024 px) and the
names; answer per name `{found, x, y}` in normalised drawing coordinates, strict schema (live test: ≈ 1 400 input /
120–260 output tokens ≈ $0.003). A spot farther than 2 % of the drawing's size from the drawing's opaque pixels is
treated as not found. **floor** is computed, never asked. Not found → state **needs points** for the lines that use it.
*Note 2026-12-24 (E50): a view that cannot be sized or waits for measurements starts no call (MC-DI12).*

### MC-DI5 — Run life
At most one illustrator run per (item, source photo) queued or running; one run styles and checks the drawing once and then places the lines of every view of that source; runs use the research runner's queue after any
running research unit (one call at a time app-wide); a run's stages commit like research units (resume after crash
without repeating a committed call, MA14's spirit); the cost stop rule and day cap of 08A §9 apply; a line-layer
redraw is not a run and makes no call.
*Note 2026-12-24 (E50): a run starts only when at least one view of its photo can be drawn now (MC-DI12). A finished run can
recompose the product's other drawings in the same transaction, with no call (MC-DI11).*

## 13. Scope ladder

**Ships (08D):** Dimension guide (dimensions, views, lines, reference drawings) and its Settings section; the
illustrator (cut-out, style with check and code fallback, rule and points lines, line layer, WebP); the Dimensions
strip with every action of §7; detail views sharing a drawing; Place points; Send back; Keep as guide with replace warning; the illustrator
settings; publish to the configured metafield; MC-DI1–5; the engine crate with its CLI; the 10I amendment (measuring
order = guide order).

**Only if cheap:** the "highlight one dimension" render exposed to the UI (needed by 10I later; cheap since the line
layer is code).

**Deferred / non-goals:** the tape's measuring panel (10I); an MCP server over the engine; a non-Mac cut-out
adapter (BiRefNet/ONNX) — the port allows it; illustrations from more than one photo per view; perspective
correction; inches on the drawing; text inside the drawing other than the numbers; illustrations of items with no
shooting template; editing the drawing's strokes by hand.

## 14. Measurement ledger entries (proposed; enter chapter 14 on ratification)

| ID | Contract | Observable outcome | Defect family guarded |
|---|---|---|---|
| **M-DI1** | HD1, MC-DI1 | Every number on every delivered illustration equals its field's value at render time converted to cm per §5.4; a field change produces a new line layer with **zero** provider calls; a field without a value draws no line. | false or stale numbers in front of a buyer |
| **M-DI2** | HD2, MC-DI3 | Every styled drawing with a drawing-check finding, or whose check could not run, is `needs check` and is never published without an approval, whatever the approval setting; replaying the recorded check answers, the drawing with one leg erased and the drawing with an invented handle are `needs check` and the faithful ones are not; when the style call cannot run, a code drawing is delivered with the reason. | hallucinated parts reaching the shop; nothing delivered when the model fails |
| **M-DI3** | HD3, MC-DI2 | On the fixture set, `extent` and `gap` ends are within tolerance of the expected ends; no automatic run, redraw or correction ever changes a `human` point. | lines on the wrong spot; the photographer's fix undone |
| **M-DI4** | §6, MC-DI5 | A source shot whose preview is ready gets exactly one run, with one style call shared by all views of that source (a detail view adds no style call); a retake or replacement marks the illustration out of date and redraws it, resetting approval; recomposing does not; sessions without a view queue nothing. | missing or duplicate drawings, stale drawings published |
| **M-DI5** | §10, M30 amended | A publish sends exactly the illustrations the approval rule allows, in view order, to the configured key only; condition photos and the damage report are unchanged; a missing key leaves everything else published and says so. | wrong field, unchecked drawings in the shop, condition photos broken |
| **M-DI6** | HD4, HD5 | Every illustrator call is in the research call record and export, counts toward the day cap, and never carries a RAW or a `deleted` photo; with no key everything else works and code drawings are still delivered. | silent spend, privacy leaks, a broken app without a key |
| **M-DI7** | §8 | A kept reference drawing survives the deletion and retention of its session; replacing one asks first. | losing the tape's help drawings |

## 15. Pre-implementation protocol (the build runs unattended overnight)

Before the owner ratifies, all of these are true (owner 2026-12-06 agreed to each):
1. Spike done and written (`evidence/dimension_illustrator_spike.md`): Apple Vision cut-out from Rust, line rules on
   the mask, resvg drawing with text, transparent WebP, the image-edit request ready. — *done 2026-12-06, no key*
1a. **Live style test:** 15 owner photos of 7 pieces styled and checked (≈ $1.00 in total); sheets for the owner's
   judgement; evidence `dimension_illustrator_spike.md` §Live test. — *done 2026-12-06; the owner judges the look*
2. **Fixtures:** `crates/illustrate/fixtures/` (README there): 15 owner photos, the 15 drawings, independent expected
   geometry (`expected.json`). — *done 2026-12-06*
3. **Recorded provider answers:** the 15 style responses (image stripped) and 16 drawing-check answers (one on a
   tampered drawing) in `crates/illustrate/fixtures/responses/`; the points call's answers are recorded the same way. —
   *style and check done 2026-12-06; points: see the evidence*
4. **Shop fields (test):** created 2026-12-06 by the shaper with the owner's permission in the connected store (`68c5b4-6a.myshopify.com`), to be removed once the feature is proven: `custom.test_illustration_drawings` (list.file_reference, images; "TEST illustration · Dimension drawings"), and Dimension-type `custom.test_illustration_leg_clearance`, `custom.test_illustration_seat_height`, `custom.test_illustration_seat_depth`. The store already has Dimension-type `custom.width_dimension`, `custom.height_dimension`, `custom.depth_dimension`, `custom.extension_dimension`. — *done*
5. **Design:** the Dimensions strip and card states, Place points, Send back, the Settings section and line editor,
   in the app's current minimalist style, made by the shaper (owner 2026-12-06), committed beside this chapter so
   unattended sessions can read it. — *shaper*
6. Every owner card below answered; **delegated choices** (stroke width, colours, font, offsets, arrow style,
   strip layout details, thresholds within the spike's evidence) are the implementer's, recorded, never asked.

Milestones (flow §10; ordered so a night that stops part-way still leaves something usable):
**ID1** engine crate (no app files; fastest tests) · **ID2** guide + illustrations in core, trigger, runs through
the gateway, line-layer redraw, simple strip · **ID3** Settings section and line editor, Place points, Send back,
Keep as guide · **ID4** publish role, M30 amendment, metafield setting. ID1 and ID2 may run in parallel worktrees.

## 16. Corrections after first use (owner 2026-12-07, changelog E9)

The owner tried the built illustrator (PR #35, build 9f27a4a1) on sideboards and sent screenshots. Decided:

1. **The house look (owner's example image, sample `evidence/local_illustrator/house_look_sample.jpg`).** On a white
   shop page today's drawings nearly vanish: the shipped style asks for an almost-white fill, and the colour reduction
   (§6.3 stage 4) spends its colours on off-white shades and erases the thin outlines (shaper, reproduced on a live-test
   drawing). From now on:
   - The **shipped style instruction** asks for smooth even outlines in dark warm brown-grey `#3B3430`; flat fills —
     wood, frame and legs light cream `#EFE8DE`, upholstery, cushions and fabric warm greige `#CDC3B6`, metal handles,
     knobs and buttons mid warm grey `#9E968D`; **no ground shadow** (owner: it would make a later local model harder),
     no gradients, texture, grain or reflections; pure white background; same viewpoint and every part as today.
   - The delivered drawing is **snapped to that house palette** (the four colours, white, and the half-way blends of
     the outline with each fill for smooth edges) instead of a free colour reduction, so an outline can never be lost.
     Pure white is cleared as today; the house fills are never near-white.
   - A saved style instruction equal to the old shipped text follows the new one; a text the owner edited is kept
     (Settings → Illustrator → Reset gives the new text).
   - *Amended 2026-12-07 (E10, owner after trying the build: "the handles have very intense colour that makes it
     look cheap … I want something more simple, especially for the local model"; chose option B of
     `evidence/local_illustrator/simple_colours.jpg`):* **two fills only.** Every part — wood, frame, legs, doors,
     drawers, and every handle, knob, pull and metal fitting — is light cream `#EFE8DE`; only upholstery, cushions and
     fabric are a slightly darker warm greige `#DDD5CA`. Handles and other small parts are shown by their outline only,
     never filled darker. The separate metal grey goes. The house palette becomes the outline, the two fills, white and
     the outline's half-way blends with each fill. The style text also asks the model to count drawers, doors and legs
     and draw exactly that many. A saved instruction equal to any earlier shipped text (before E9 or E9's) follows the
     new one; an edited text is kept; a quality the owner chose is kept.
2. **Dimension lines in the catalogue style (owner's example).** Thin light warm-grey dimension and extension lines;
   short **slash ticks** in the outline colour at both ends instead of arrowheads; the number **centred in a gap** of
   the line, mid warm grey, larger than today (about 3 % of the image's long side); vertical numbers read bottom to
   top. The highlight colour for a selected line, the label halo for aligned lines and the rows outward stay.
   Where an extension line crosses another line, it is cut with a plain gap (§24, E24).
3. **Style quality `low` by default** (evidence `dimension_illustrator_spike.md` §Cheaper style call: $0.020 against
   $0.075, half the time, the same judge findings). A saved `medium` from the old default becomes `low`; a quality the
   owner chose stays.
4. **Lines start on the right side (defects against §5.3).** A new view starts with the guide's **width** at the bottom
   and **height** on the right, found by meaning, not by list position: a dimension whose field key or label names a
   height (`height`, `höjd`, `höhe`, `hauteur`, `altura`) is a height; the first other one is the width; a guide with
   neither gets no starting lines. **Add line** puts a height on the right and any other dimension at the bottom, on
   the **next free row** of that side. Two lines never share a side and row: the editor refuses it, and the drawing
   stacks any that do (older guides) outward instead of drawing them on top of each other.
5. **The drawing's large view (defect).** Choosing a photo anywhere in the workspace (a tile, the arrow keys, the
   phone following) closes the large view of a drawing and shows that photo; the large view's buttons are always fully
   visible, whatever the window's height.
6. **The guide follows the template's sets (10G §11–§12, §15).** One guide per item type; a **set** stores only its
   differences, as a template set does:
   - every view's shot can be any shot of the **Original** or of a **set**; the shot picker shows each shot's example
     picture (the set's own photo where it replaced one, 10G §15), grouped by set, so the choice is made by eye;
   - in the Dimensions section, a set switcher like the Shooting templates one (Original first, then the sets): in a
     set the person can **add or leave out a dimension**, **add or leave out a view**, **change a view's shot** to one
     of the set's shots, and **add, change or leave out lines**; everything the set does not change follows the
     Original, including later edits; changed and added items are marked, left-out ones can be brought back;
   - which set applies is the template's choice for the item (10G §11 rule 3: narrowest wins, chosen again when a
     property changes). A session's drawings follow the guide of the set in use; when the set in use changes, a view
     whose lines or shot change is redrawn by the existing rules (§6.5 value change redraws lines only; §6.6 a new
     source photo marks it out of date).
   The Dimension guide is the second user of the shared "choose by item properties" mechanism (10G §11 rule 7).

Unchanged: approval, Send back, Place points, Keep as guide, publishing, the judge (drawing check) and its retry.

## 17. Corrections after the second use (owner 2026-12-08, changelog E13)

The owner used the illustrator on real sessions (export `research-export-20261208-145629`, item T1-051226).

1. **The drawing is of the piece, not of what is largest in the photo (defect).** Today the cut-out runs on the whole,
   unframed photo and keeps the largest foreground object (Apple Vision instance mask), and the style call is cropped
   to that object (`illustrator/images.rs` `style_rect`). On T1's wide shot (photo 3461) a photographer's stool and a
   reflector in the foreground were larger than the table: the model received a picture of the stool only and drew
   it, and the owner's Send back note ("the subject is a table, the object in the centre") could not help because the
   table was no longer in the picture the model saw. From now on:
   - **The framing decides.** The piece is the foreground object that lies most within the shot's framing (the crop
     of 10D the photo is shown with), the one nearest the framing's centre on a tie; objects outside the framing are
     never the piece. Without a framing, the whole photo is the frame.
   - **Tap the piece.** In the drawing's large view (and from Send back) the photographer can show the photo and
     **tap the piece**; the cut-out then keeps the object under the tap (the nearest one when the tap falls between
     objects) and the drawing is made again from it, as a correction run (counts toward `max_corrections`). The tap is
     kept for that photo, so later redraws of the same photo use it, until the photo's framing changes. A note is still
     sent with it when typed.
   - The step "cut out the piece" in the run's trace says which object was kept (by the framing, or by the tap) and how
     many it saw.
   Pointing at **parts** of the piece is the existing Place points (item 3); no new pointing is added for parts.
2. **The drawings open with the session (owner: "after some seconds the illustrations appear").** Opening a session
   shows its drawings together with its photos, not seconds later: the drawings are asked for at the same time as the
   photos, the last drawings of a session already seen are shown at once while they refresh, and the drawing images
   are loaded ahead so the strip does not pop in. A log line records how long the list took (session, ms, cards), so a
   slow opening can be read from the log.
3. **Place points says which dimension is moved.** Place points is the correction tool (the automatic way is the
   guide's **Named spot** lines in Settings → Dimensions, §5.3); today it steps through lines with small arrows only
   when there are several. It now lists **every line of the view by its dimension's name** (unplaced ones marked)
   and the person picks the one to place; the picked line is highlighted on the drawing and is the only one a click or
   drag changes. Done stores every line that changed, as today.

## 18. Published sessions are not drawn on their own (owner 2026-12-09, changelog E16)

Found on the work Mac (log 2026-12-09): the day after the owner set up drawings for tables and chairs, the app's start
(first scan, §6 step 1, DI5.2 "on the first turn every session") ordered eight new drawings for four older sessions of
those types that had never been drawn (T1, T2, T3 of 20 Nov, Ch9 of 1 Dec), three of them already published. Each
delivered drawing marked its published session "changed after publishing" (§10, last bullet), and the session's note
said only "edited in the app", so the owner could not tell what had changed. Decided:

1. **The automatic trigger never starts a drawing for a published session.** A session that has been published (its
   last publish confirmed, whatever changed since) gets no automatic run: not at a photo's arrival, not at the start-up
   scan, not after its quiet time. The automatic line and value redraws of a drawing it already has (no call, §6) go on
   as today. The photographer can still press **Draw**, **Redraw** or **Send back** on a published session; those runs
   are theirs, and their delivered drawing marks the session changed after publishing as today (§10).
2. **The note names the drawing.** A session changed after publishing because of its drawings says so in its own line,
   **"New dimension drawing"** (or "n new dimension drawings"), next to the existing lines for new photos, Capture One
   edits and edits in the app; a drawing no longer counts as "edited in the app". A value change that redraws a
   published drawing says "Dimension drawing redrawn".

Nothing here changes what is published, nor the drawings already delivered: the sessions marked by the start-up of
2026-12-09 keep their mark until they are published again, and their note keeps saying "edited in the app" (those
records do not say they came from a drawing).

## 19. Lengths are decimal fields in centimetres; extensions are a list (owner 2026-12-09, changelog E17)

The owner moved every measurement in the shop from Shopify's Dimension type to plain decimal fields, all in
centimetres ("in real life the value inputed is in cm and that is granted"): the namespace `measurements` (`width`,
`depth`, `height`, `seat_height`, `seat_width`, `seat_depth`, `armrest_height`, `armrest_depth`, `floor_clearance`,
`upper_height`, `upper_width`, `upper_depth`, `shelf_height`, `leg_gap`, `extended_leg_gap`, `end_leg_gap`), each
`number_decimal` with a minimum of 0, and `measurements.extensions`, a **list of decimals** with one entry per
extension in order, because one table's extensions may differ (`["42.0","42.0","50.0"]`). The owner moved every
product's values in the shop; the old `custom.*_dimension` fields are marked deprecated there. Read in the shop on
2026-12-09: 1 294 products have extensions (one entry: 169, two: 1 050, three: 39, four: 35, six: 1); where
`custom.extensions_quantity` (integer) is set it equals the list's length; `custom.extension_type` is "Inside
Extension" (leaves placed in the middle) or "Outside Extension" (pulled out at the ends). Today the app cannot use
them: the Dimensions guide offers only Dimension fields (§5.1, card 2 of E4), and a list of decimals falls to
`reference` (07A type map): shown, never edited or sent, tested in conditions only as text, never drawn. Decided:

1. **A decimal field in a Dimensions guide is a length in centimetres.** Settings → Dimensions offers decimal fields
   and lists of decimals beside Dimension fields (which keep working as before). The number on a line is the field's
   value read as centimetres and written per §5.4 (`120 cm`, `45.5 cm`); no unit is looked up, so "unknown unit" never
   applies to it (amends MC-DI1). On the form, a decimal field that is a length in its item type's guide shows `cm`
   beside its input. A decimal field that no guide uses stays an ordinary number.
2. **A dimension's field can be changed.** In Settings → Dimensions a dimension's field can be changed (Width from
   `custom.width_dimension` to `measurements.width`) and everything else of it stays: its lines in every view and every
   set (§16 item 6), its hint, required and order; its label follows the new field only when it was the old field's
   own name. Changing the field never redraws a delivered drawing by itself (like the style, §5.2): a drawing shows the
   new field's number the next time it is redrawn (a value change, Redraw, a new drawing). The picker offers only
   fields a line can show (Dimension, decimal, list of decimals).
3. **A list of decimals is a field of its own** (Shopify `list.number_decimal`, core type `decimal_list`; amends 05A
   MC-9 and the 07A type map). Other list number types (`list.number_integer`, `list.dimension`…) stay `reference`.
   - **Form:** the entries in order, each a number (a comma or a dot as the decimal sign, 10G); add an entry at the
     end, remove any one; `cm` beside each when the field is a guide length. Duplicates are kept (two leaves of 50 cm
     are two entries). The shop's minimum is checked per entry. Removing every entry clears the field the way
     clearing a tags field does today. Required (in a guide or a template) means at least one entry.
   - **Conditions** (shooting templates and field rules, 10G): the number tests (is, at least, at most, between, more
     than, less than) hold when **any entry** passes; a field with no entries passes none. ("Show the Extended shot
     when Extensions Quantity is more than 0" already works with the integer field.)
   - **Shop:** published as a JSON array of decimal strings, read back the same; a round trip is the identity (M20).
   - **AI:** never filled by research or Lens (08A, like tags in the search window); never a template default value
     (like references); given to the description writer as facts, with `cm` when it is a guide length
     ("Extensions: 50 cm, 50 cm").
   - Everywhere a field's value is shown (the phone's session, the Dimensions strip §7.1), the entries are shown in
     order.
4. **Repeated parts: one line set up once, one segment per entry** (owner 2026-12-09: "something more flexible and
   general so that it can be used for other case scenarios"; the proposal below accepted: "perfect, i like that").
   Many pieces have several parts of one kind, each with its own size: a table's extensions, a chest's drawers, a
   bookcase's shelves, a sofa's modules, a sideboard's compartments. Each is a list-of-decimals field, one entry per
   part in order. A view's line of a list dimension uses the new rule **`parts`** (amends §5.3, and "a dimension
   appears at most once per view" of §5.1 still holds: the one line covers every entry):
   - **What the part is called:** a word the owner types ("extension", "drawer", "shelf", "module"), used by the
     spots call to find each part, and in Place points.
   - **Side and order:** top or bottom → a horizontal row of segments counted **left to right**; left or right → a
     vertical column counted **top to bottom**. The line is always straight.
   - **All segments sit on one row** of their side: parts that touch make a continuous chain (leaves in the middle of
     an Inside extension), parts apart get separate segments on the same row (pull-outs at both ends of an Outside
     extension). Each segment shows its entry's number (§5.4).
   - **Ends:** the spots call (MC-DI4) is asked for the start and the end of each part along the side's axis, in that
     order; entry n's value is drawn on the n-th part found. When the number of parts found differs from the number
     of entries, nothing is guessed: the view waits for points (as an unplaced line does) and the card says "found n
     extensions, the field has m". Place points lists each part's two ends by name ("Extension 2 · start", "Extension
     2 · end", §17 item 3); the photographer's points win (MC-DI2 precedence).
   - **Total (option, off by default):** a further straight line on the next row of the same side, from the first
     part's start to the last part's end, showing the **sum** of the entries.
   - An empty list draws no line (§5.4); a change of any entry redraws the numbers without a call, like any value
     (§6); a change in the number of entries asks the spots call again (the ends are no longer known).
   - The line editor shows the line on the view's example picture as a row of segments; the Dimensions strip (§7.1)
     lists the entries in order.
   The owner shoots tables with extensions **extended** (owner 2026-12-09: "yes i will take a shot of the table with
   the extensions"), as a shot of the Tables template (leaves in for Inside, pulled out for Outside) that the
   photographer skips for tables without; a view takes it as its source like any view. Drawers, shelves or modules
   need their own list fields in the shop when the owner wants them; nothing else is needed in the app.
5. **Research reads a guide length as centimetres.** A decimal field that is a length in a guide is a measurement for
   research (08B, field class "measured", like Dimension and Weight): a size found in inches or millimetres is
   converted to centimetres before it is proposed, never copied as found.

Not tested before the build: whether the spots call finds the parts' edges on a drawing (extensions of an extended
table, drawers, shelves; chairs gave 21 of 21 spots, §5.3). The owner tries it on the first extended shots; where it
misses, Place points is the correction. The measuring tape (10I, parked) reads lengths by the same rule when it is built.

## 20. The exported drawing's shape is a setting, square by default (owner 2026-12-09, changelog E18)

Today the delivered WebP takes the drawing's own shape: the style call answers at `size: auto` (1024×1024,
1536×1024 or 1024×1536, nearest to the crop around the piece), the line layer adds an even border on all four sides
(`canvas_margin`: at least 16 % of the longer side, more with more rows) and the result is scaled to 1600 px on its
long edge, so a table comes out about 1600×1200, a chair 1600×1600, a cabinet about 1200×1600. The owner asked for
one shape in the shop ("we should have the setting to choose an end formating, defaults to 1:1"). Decided:

1. **Setting "Exported shape"** in Settings → Illustrator (`illustrator.export.shape` in `settings.json`, read live
   like the other illustrator settings): **1:1** (shipped default), **4:5**, **2:3**, **3:4**, **4:3**, **3:2**, or
   **As drawn** (today's behaviour). The long edge stays 1600 px (1:1 → 1600×1600, 4:5 → 1280×1600, 3:2 → 1600×1067).
2. **Nothing is cropped.** The composed drawing (the piece, its lines and numbers, its border) is scaled to fit
   inside the chosen frame and centred in it; the space left over is transparent. Lines and numbers keep their size
   relative to the piece.
3. **The card and the large view show the exported shape**, so what is approved is what is published.
4. **Changing the setting recomposes without a call.** The drawings of **unpublished** sessions are recomposed in the
   background (no style, check or spots call; approval kept, as a value change keeps it, §6); drawings of
   **published** sessions keep their shape until they are recomposed for another reason (a value change, Redraw, a
   new drawing), so the setting alone never marks a session "changed after publishing" (§18). The 2026-12-09 drawings
   already in the shop keep their shape until then.
5. Reference drawings kept for the guide (§8) are not exports and are not reshaped.

## 21. Lines across what they measure, extension lines that stop at the piece, sum lines (owner 2026-12-09, changelog E19)

The owner drew a table with the new fields (work Mac, 2026-12-09, views Flat front, Flat side, Flat front extended) and
asked for general fixes, not table ones ("I don't need specific fixes for the table i need general fixes so that when
i move to shoot another type of item i don't run into this issues"):
- the leg gap (109 cm front, 68.5 cm side) is placed under the piece with long extension lines down from the legs,
  crowding the width line: "there is no need of the extended line just the line that cuts across what is being
  measured";
- the floor clearance (62.5 cm, right side) has its upper extension line starting at the apron's bottom in the middle
  of the piece and running across the leg: "the height clearance measurement bottom line is growing too much inside";
- the extended view's total (95 cm) is the sum of the extensions (§19 rule 4), while the owner wants the extended
  length, "a combination between two dimensions" (width + extensions).
The owner's way of setting up the views was right; these are layout rules. Decided ("that sounds great"; "yes let's
continue"):

1. **Extension lines never cross the piece.** An Outside line's extension line starts a small gap outside the
   drawing's outline on the line's side, at its end's position (the last opaque pixel of the outline between the end
   and the line, then the gap), and reaches just past the dimension line. An end already outside the outline starts at
   the end plus the gap. The measured ends do not move; only the drawn extension line is shorter. No setting.
2. **Placement: Outside or Across.** Every line has a placement:
   - **Outside** (as before): on its side and row, with extension lines (rule 1).
   - **Across**: drawn where the measurement is, between its two ends, with no extension lines; the number sits on
     the line with its halo (§5.3). A `gap` line Across is drawn across the opening at a height chosen in the line
     editor, by default the **middle of the opening** (between the outline's bottom and the underside of the part
     above the gap, in the gap's middle), its ends on the solid parts' inner edges at that height. A `spots` line Across
     is drawn between its two ends (a clearance from a spot to the floor stands in the open space below the spot).
     `extent` and `parts` lines are always Outside.
   - **Defaults:** a new `gap` line starts Across; every other new line Outside; the line editor has an
     Outside/Across switch per line and, for an Across gap, a handle to drag its height on the example picture.
   - **Existing lines:** every `gap` line of every guide becomes Across at this update (none was chosen Outside: it
     was the only placement). The drawings of unpublished sessions are recomposed without a call (approval kept, §6);
     published sessions keep their drawing until it is recomposed for another reason (as §20 rule 4).
3. **Sum lines.** A line can show the **sum of several dimensions** instead of one: in the line editor "Sum of…" picks
   two or more of the guide's dimensions (for example Width + Extensions). The number is the sum of their values in
   centimetres (§19 rule 1; a Dimension field is converted first, MC-DI1; a list counts as the sum of its entries),
   written per §5.4; the line's name is the dimensions' names joined by " + ". When any of them has no value the line
   is not drawn and the card says which ("Width + Extensions: Width has no value"); an unknown unit draws no number
   (MC-DI1). A sum line takes any rule and placement (typically `extent`, Outside). It may sit in a view beside the
   lines of the dimensions it adds. Any value change of its dimensions redraws it without a call (§6).
4. **The parts line's "Show the total" is replaced by sum lines.** The switch leaves the line editor. A parts line
   whose total was on gets, at this update, a sum line of that list dimension alone, `extent`, Outside, on the same side
   one row further out (where the total was); the owner adds Width to it once in the guide. Its drawings are recomposed
   as in rule 2.

The view-setup assistant the owner proposed the same day (the owner draws lines on the example picture, an agent
reads the intention, asks when unsure and builds the view's setup; drawing new pieces from that example) is shaped as
its own chapter; placement and sum lines are part of the setup that assistant will write.

## 22. A line with nothing to draw never blocks a drawing (owner 2026-12-10, changelog E22)

Testing the Settings track on side tables (work Mac, 2026-12-10): a stool drawn from the "side flat" view, whose
guide has a **Shelf height** line (a measurement marked not required), stayed **Needs points** with "Show where
"Shelf height" goes": the stool has no shelf, yet the drawing could not be approved without placing points, and the
only other button, **Remove**, removes the whole drawing. The owner: "it is good to have a way to tell not need to
draw … the photographer can also dismiss on the session itself". Today a view's state (DI3.7) counts every guide line
as unplaced when it has no ends, whether or not the piece has a value for it or the measurement is required.
Decided ("yes 1 is correct"; part 2 "yes, not-required only"):

1. **No value, no line.** A line whose measurement has **no value on this piece** (for a sum line: any member without
   a value, as §21 rule 3) is not placed, not drawn and **never makes the drawing Needs points**; no spots or example
   call is made for it. The card lists nothing for it. When the value is filled in later, the line is placed then: a
   rule line at once without a call; a `spots` or `example` line by one place run for that piece (one call), as a new
   line would be; the drawing's approval follows §6 (a value change keeps it; a line that becomes Needs points asks
   again).
2. **"Not on this piece"** — for a line whose measurement is **not required** (§19, the guide's Required switch), the
   Needs points card offers a third button beside Place points and Remove: **Not on this piece**. It leaves that line
   out of this piece's drawing only (not drawn, not counted as unplaced), so the drawing can reach To check and be
   approved. It is kept like points placed by hand: a Redraw, a recompose or a value change keep it; it is reset only
   when the guide line itself changes (as hand points are, §6). The card shows **"Shelf height is left out · Show it
   again"**; Show it again puts the line back (placed by its rule, or Needs points). A required measurement's line
   never offers it: it is placed, or its value is fixed.
3. The shop still receives the measurement's **value** (publishing is unchanged); only the drawing leaves the line
   out. The guide and the example drawing in Settings are unchanged.

## 23. A line can stand beside the part it measures, whichever side that is (owner 2026-12-10, changelog E23)

Testing on seating benches (work Mac, 2026-12-10): the owner put the bench's **Height** line on the right side, then
saw in a published drawing that the bench's cabinet (the tall part the height is read on) stood on the **left**; on
some benches it is on the right. A line's side is fixed today (top, bottom, left, right; §5.3, the Line in §3), so the
line stood beside the low seat, away from what it measures, and nothing in Settings could say "beside the cabinet,
wherever it is". The owner asked for a general fix ("not only tuned for seating benches"). Decided ("yes lets doit"
to the proposal):

1. **"Beside the part" is a side.** Besides Left, Right, Top and Bottom, a line can be set to **Beside the part**: on
   each piece the line is drawn on whichever of its two sides (left or right for an up-down line, top or bottom for
   a left-right line) is **nearer to what it measures on that piece**, judged from the line's measured ends there
   (found by its rule, the example call, the spots call or placed by hand). For a line that measures the whole piece
   (`extent`), what it measures is where the piece reaches furthest: for a height its highest point, for a width its
   widest row. The side the line was drawn on in Settings is its **fallback**: used when the ends sit about the middle
   of the piece (no side clearly nearer) and on the example drawing when they do. No extra call is ever made for it:
   the side is decided by the app from where the ends landed.
2. **Rows follow the side it lands on.** Two lines still never share a side and row (§16): on each piece, a line
   that lands on a side takes that side's next free row there. Extension lines, ticks and the number follow it.
3. **The setup agent proposes it** (08E VA-D11): when a drawn line's ends lie on one part away from the piece's middle,
   or its words name a part ("the cabinet", "the drawer unit"), the proposal says Beside the part and why; the owner
   can change it like any other part of a proposal. The line editor offers it with the other sides.
4. **Existing lines keep their fixed side**; nothing changes until the owner switches a line. Switching a line's side
   (to or from Beside the part) never needs a call: unpublished drawings from that view are recomposed without one,
   published ones are not touched (as §20 rule 4). "Try on recent pieces" and "As published" show where it lands.
5. Sets (IC2) can change a line's side like any other part of the line.

## 24. Where lines cross, the guide line is cut (owner 2026-12-10, changelog E24)

Testing on coffee tables (work Mac, 2026-12-10): on the "front side" view, the Width line at the bottom has a long
guide line (extension line) from the edge of the top down past the legs, and the Shelf height line on the right has
two guide lines from the leg; they cross twice, which reads crowded and confusing. More measurements are coming, so
lines crossing each other must stay readable. The owner saw a sample (today; avoided by putting Width on top; a gap
where a crossing stays; more lines) and decided: avoiding a crossing is the owner's setup of the view (e.g. Width on
top), the app never moves a line for it; where a crossing cannot be avoided the guide line is **cut**, "just the
spacing", **no circle or other mark**.

1. **A guide line is cut where it crosses.** On every drawing (pieces, the example drawing in Settings, Try on, As
   published), where an extension line crosses another line's extension line, its dimension line or its number, the
   extension line is drawn with a small **gap** there: nothing is added, the line simply stops and starts again.
   Dimension lines, their ticks and numbers are never cut. Where two extension lines cross, the **longer** one is cut
   and the shorter one, which leads to its own measurement nearby, stays whole. The gap is small (a delegated choice,
   about twice the line's weight on each side) and the same on every drawing.
2. **The owner places the lines; the app does not move them for a crossing.** Sides and rows stay as set in Settings
   (Beside the part still lands as §23 says). Rule 1 only changes how a crossing that remains is drawn.
3. **Settings shows crossings, shooting never asks.** While the owner sets up or checks a view (the example drawing,
   Try on recent pieces), the page says which lines cross and on how many pieces, with a plain suggestion (e.g. "Width
   and Shelf height cross on 4 of 5 pieces. Put Width on top?"); following it is the owner's choice. Nothing about
   crossings is shown or asked while shooting; no call is made for any of this.
4. Drawings change only in how they are drawn: unpublished drawings are recomposed once without a call; published
   ones are not touched (as §20 rule 4).

## 25. Confirming the publish approves the drawings (owner 2026-12-11, changelog E25)

The owner cannot spend time approving each drawing. Decided (2026-12-11): approval is also derived from an action
the owner already takes, the **publish confirmation**: "i can approve it manually (as today) or if i forget, it will be
approved when i approve the ai publisher step". Asked which step that is: the Publish window (not the writer's
Accept). Asked about drawings the check flagged: **approve them too**, knowing a drawing with a missing or invented
part can then reach the shop without a look.

1. **Approve by hand stays** as today (§7.1), at any time before the publish.
2. **Confirming the publish approves every ready drawing.** When the owner confirms the Publish window of a session,
   each of its drawings that is **to check** or **needs check** is approved (the same approved state as by hand:
   Unapprove still works, a later redraw resets it as §6.6) and is sent in that publish. This **amends HD2 and M-DI2**:
   a needs-check drawing is no longer kept out until the photographer's own Approve; confirming the publish is that
   approval. A details-only publish (10H) approves and sends the same way.
3. **The window says so before the confirmation.** Its drawings line names how many drawings confirming will approve
   and how many of those the check flagged (words delegated, in the spirit of "Dimension drawings: 2 sent, 1 approved
   by this publish (flagged by the check)"); the **Check** button stays, so a look is one click away but never
   required.
4. **Not approved by publishing:** a drawing that is still drawing, waiting, needs points (a line still has no
   place; it cannot be approved by hand either), out of date, failed or removed. It is left out as today and the line
   says how many are not ready.
5. Nothing else changes: approved drawings are sent as today; with `needs_approval` off every delivered drawing is
   sent and needs-check ones now too (rule 2); no call is made; the approval is written when the owner confirms, so a
   publish that stops later and resumes (H4) sends them without asking again.

## 26. Place points with parts, and the crossing note's names (owner 2026-12-11, changelog E26)

The owner placed an extending table's leaves by hand (the spots call found no extensions on that drawing) and it
seemed that nothing happened. Three defects in Place points (§7.2, §17 item 3, §19 rule 4) and one in Settings (§24
rule 3). Decided with the owner (2026-12-11, "yes"):

1. **The points show where they were tapped.** The handles and lines of Place points are drawn on the drawing as it
   is shown, whatever the window's shape (today, when the drawing is letterboxed in its frame, they are drawn too high
   or too far left while the stored points are right).
2. **A part's points are shown once stored.** A part placed by hand is listed and drawn as placed when Place points
   opens again, even while another part of the same line has no points yet (today it reads "not placed" until every
   part is placed). The drawing still waits until every part has a place (§19 rule 4 unchanged).
3. **Done says what is still missing.** When Done stores the points and a line or part of the view still has no
   place, Place points stays open on the first such one and says so (e.g. "Saved. Extension 2 still needs its
   points."); a second Done (or Cancel) closes it. When nothing is missing, Done closes as today.
4. **The crossing note uses the lines' names** (the dimension's label, a sum line's joined labels), never a field key
   (today: "measurements.extensions and measurements.width + measurements.extensions cross …").

## 27. No local fallback, a status everyone sees, taps that answer (owner 2026-12-16, changelog E39)

Owner after a work day (evidence `evidence/usage_2026-12-15.md` §Illustrator): when OpenAI credit ran out the code
drawing was delivered (poor quality); taps on Draw, Redraw and Send back showed no progress, so they were tapped again
and again; after re-ordering photos the drawing did not come right. Decided with the owner (2026-12-16, "yes" to each):

1. **The local (code) drawing is off by default.** A setting **Use the local drawing when the AI drawing cannot be
   made** (Settings › Illustrator, default **off**, stored in the illustrator settings, missing = off, as E12 did for
   web search). Off: when the style call cannot run or fails (no key, day limit, no credit, offline, call failed), no
   drawing is delivered; the view becomes **failed** with the call's reason in plain words (e.g. "No AI credit left")
   and waits for Redraw; nothing retries by itself. On: today's §6 step 2 behaviour. **Amends §6 step 2, M-DI2, M-DI6**
   (the code drawing is no longer the automatic fallback). The setting is kept for when a trained local model exists
   (`psm-local-illustrator-study`).
2. **A code drawing counts as not drawn.** Deciding whether a photo already has a drawing (Draw becoming Place, the
   automatic trigger) ignores `source=code` drawings, so the next Draw makes a real AI drawing. Existing code drawings
   stay visible until replaced.
3. **Draw always draws when the view's drawing is a code drawing or missing**; it re-places an existing AI drawing only
   when that drawing is from the same photo (unchanged rule otherwise).
4. **A refused tap answers.** A tap that cannot queue because a run for the same piece and photo is already waiting or
   running answers at once on the card ("Already drawing" / "Already waiting") and never looks like nothing happened.
   Every action shows its new state on the card the moment it is accepted (waiting), before any run starts.
5. **Waiting and drawing are different states**, and waiting says its place in line ("Waiting · 2 before it"). The
   card's state comes from the same shared, window-wide state the research pill uses (one state object per session,
   updated by change messages, never per component), so the small card, the large view and the session list never
   disagree.
6. **An illustrator pill beside the research and writer pills** in the sessions list and the session header: drawing,
   waiting (with place in line), needs you (points or check), failed (with the count). It updates while the owner is in
   another session; when a session's drawings finish, the same one-time notice the writer gives appears ("Drawings
   ready for <SKU>"). Runs keep going when the owner moves to another session (already true; now visible).
7. **The view follows its current photo.** When the photo in a view's slot changes (re-order, retake, set photo):
   Redraw and Draw on that view use the photo now in the slot, never the old `source_photo_id`; and when the new photo
   has no AI drawing yet it is **queued automatically** (one paid call), like a first drawing. The old drawing stays on
   the card, marked out of date, until the new one arrives.
8. **A value measured while its photo is being placed is placed too.** A placing run that ends with lines whose value
   arrived during the run (the values snapshot at the end differs from the one its questions were asked with) queues
   one more placing run for that photo at once, so such a line never waits for the owner because of timing.
9. **One log line per delivered drawing** with the drawing's size, the silhouette box, fill (silhouette area / canvas),
   the centre offset, the mask box and the crop sent to the style call, so a drawing that looks off-centre can be traced.

## 28. Placing points by themselves, a centred drawing, and framing a drawing (owner 2026-12-16, changelog E40)

Evidence `usage_2026-12-15.md` (table "Placed by the owner"). Goal (owner): "increase the accuracy thus the
independence of the illustrations job". Decided with the owner (2026-12-16): the illustrator may use the measured
values to place or check points ("yes"); framing is the picture framing tool, the same one, on drawings ("the same
picture framing capability I have on pictures").

1. **Parts are matched by name and the side's first word** ("top", "bottom", "left", "right"), whatever the model
   adds after it; the parts call is told how many parts are expected (the count field or stored list length); when one
   span comes back where N adjacent parts are expected, it is split in the proportions of their measured lengths (what
   the owner did by hand).
2. **Measured values check and complete model points.** Within one view, a line already placed whose value is known
   gives the scale (pixels per cm along its direction). With a scale: a model point pair whose length differs from the
   measured value by more than 8 % is corrected by keeping the end the model is surer of (the end the spec names as an
   outline edge, else the front/outer end) and setting the other end at the measured length along the line's direction;
   a line whose model answer is missing but whose one end can be found on the outline (extent or gap rule) is completed
   the same way. Without a scale nothing changes. Points set this way are marked as model-placed (the owner can still
   move them).
3. **The shipped line specs get clearer words** (the Original guide's defaults and the Settings › Views assistant's
   suggestions): chair **width** uses the extent rule (outermost left to outermost right of the silhouette); **seat
   depth** names both ends ("front edge of the seat" → "where the seat meets the backrest"); extension parts name the
   leaves, not the field. Owner data already stored in a guide is never rewritten; the narrative lists the owner's
   guides whose specs differ, with the suggested words, for the owner to accept in Settings › Views.
4. **The drawing is centred and sized by its silhouette.** The cleared drawing is cropped to its silhouette plus a fixed
   border before the lines and the frame are composed (the generated canvas's own white margins never count). When the
   cutout fails, the run stops with "Could not find the piece in the photo" (failed, Redraw), instead of sending the
   whole photo to the style call. The backstop also checks position and fill (a silhouette whose centre is more than
   10 % of the canvas off the drawing's, or whose fill differs by more than 25 %, gives needs check).
5. **Frame a drawing like a picture.** The large view gets **Frame**, which opens the picture framing tool (turn, flip,
   straighten, crop, the same controls and gestures) on the drawing layer without its lines. The frame is stored per
   drawing (`framing` beside `export_shape`; cleared when a new drawing arrives) and applied before lines are composed:
   outline lines (extent, gap) are recomputed on the framed drawing and stored points are moved through the same
   transform, so strokes and numbers stay sharp and level. Shopify, the measuring page and every preview show the framed
   drawing; a framed drawing on a published session counts as changed after publishing (§18). **Amends §20.2** ("Nothing
   is cropped" holds for the automatic composition; a crop the owner makes is kept). Place points keeps working on the
   framed drawing as shown.

## 29. Drawings in the AI review (owner 2026-12-16, changelog E41)

The owner wants one place to confirm everything AI made. The form's **AI review** tab ends with a **Drawings** section
(after the research suggestions and the writer's texts): each of the session's drawings that **needs points**, **needs
check**, is **failed**, or — only while **Approve drawings before they are published** (`needs_approval`) is on — is
**to check**, as the same card as the photo panel's strip (preview with its lines and numbers, its state, its actions:
Approve, Place points, Send back, Redraw, Frame). Place points and the large view open inside the form (over its media
column), not behind it. These drawings count in the tab's badge and make the form open on the AI review tab like
research suggestions do; they never hold back "All checked" or the writer. With nothing to show the section is absent.

## 30. A person in the shot, shots already in place, and choosing the shot (owner 2026-12-17, changelog E44)

Evidence `evidence/usage_2026-12-17.md` §1–2. The owner: many drawings "end up with drawings failed, I try tapping draw
but still says drawing fails" ("could not find the piece in the photo", often on the second view); "there should be the
possibility of telling the illustrator use this shot instead for rare cases where I want to manually override the
automatic behaviour"; "I have just created the template and place the pictures I already took and it says waiting for
shot x but I already took it and placed it on the container."

1. **A second look on the framed area.** When the cut-out finds no object inside the photo's framing (the owner standing
   at the side of the frame is taken as the only object; 8 of 8 failed photos), the cut-out looks again at the **framed
   area alone** (the photo cropped to its framing box) and chooses there by the same rule (inside the framing, nearest its
   centre; a valid tap wins); the mask is placed back on the whole photo. Only when the second look also finds nothing
   does the run fail with "Could not find the piece in the photo" (§28.4, CS.1 unchanged otherwise). The run's step says
   which look found the piece ("…found on the framed area"). No paid call is added.
2. **Every view with a photo in its container gets a card that says so; none stays "waiting".** The decision is per view,
   not per photo. A view without a drawing whose container (or chosen shot, 4.) holds a ready photo:
   - the photo already has an AI drawing in this session (another view, an earlier guide or set) → the view gets that
     drawing, its own lines placed (a placing run, no new style call);
   - the photo's latest run failed → the view shows **Failed** with that reason (Redraw and Use another shot offered);
   - otherwise the photo is queued as today (quiet time, auto setting, published sessions untouched, §18).
   This holds after a guide or set save that adds or replaces a view, after a session takes a template (or another rule)
   when photos are already there, and after photos are dropped into containers. A template edit (its shots, presets or
   order) notes the sessions of that item type, as a guide save does (LN2). Views left waiting by the 12-17 set edit come
   right on the first scan after the update, with no step by the owner.
3. **Waiting says what it waits for.** "Preparing shot N…" while the container holds a photo whose preview is not ready
   yet; "Waiting for shot N" only when the container is empty. A waiting card offers **Use another shot**.
4. **Use another shot** (the owner's override, rare). On every drawing card (the strip, the large view, the AI review's
   Drawings section, §29), in every state but drawing: **Use another shot** opens the session's photos (Main first, then
   condition and unreviewed; deleted never) with the photo in use marked; the one picked becomes the view's photo and is
   drawn at once (Draw's rule: an AI drawing of that photo in this session is re-placed for this view, else a new drawing).
   The choice is kept per view (session, view) and wins over the container: re-ordering or retaking the container's shot
   does not change it. While it is in force the card says "Shot chosen by you" and offers **Back to shot N**, which drops
   the choice and follows the container again (§27.7). A chosen photo that is deleted or classified out drops the choice
   by itself. Mac only; the phone shows the view's drawing as before.

## 31. A missing line is always placeable; the size check ignores the canvas (owner 2026-12-17, changelog E46)

Evidence `usage_2026-12-17.md` §5 (an X-legged table: every drawing right, every one flagged; floor clearance not placed
and not placeable). Defects of §28.4 and DI3.7:

1. **A drawing with an unplaced line always offers Place points** and says which lines are missing, whatever its check
   says: a needs-check card with unplaced lines lists both ("…differs from the photo · Floor clearance to place") and its
   actions include Place points. Approving it is still possible; the publish confirmation's count of drawings approved
   with lines missing is shown (§25 wording).
2. **The size check compares the piece, not the canvas.** Fill is measured inside each silhouette's own box after both
   are brought to the same box shape (so the AI canvas's margins and shape do not count), and its tolerance allows thin
   open pieces (legs drawn slightly thicker); position stays as §28.4. A drawing flagged only by this check before the fix
   is not redrawn; its warning is re-evaluated on the next check of that drawing (Redraw, Send back).

## 32. One drawing sheet for every product: fixed canvas, one scale, fixed positions (owner 2026-12-24, changelog E48)

**Why.** The shop asked for drawings that look even side by side (request received 2026-12-24, condensed): the files
have different sizes and the piece sits differently in each one. Example: a teak sideboard with a front view
of 1600 × 1250 px and a side view of 1084 × 1600 px: both are marked 71 cm high, but the side view is drawn about 1.5×
larger. Cause: each view is composed on its own (§20). The longer side of every piece fills about 1210 px whatever its
size in cm, because of a border of at least 16 % of the drawing and a 1600 px long edge. Text and strokes are sized
relative to the drawing (font 4 %, stroke 0.25 %), so they differ per file as well. The house look (§16, E10) is kept.

Decided (owner 2026-12-24: "simple and reliable, no needs checking, 100 % correct every time"; views keep their
free-text names, no view type):

1. **The sheet.** Every exported drawing, meaning the shop file, the card and the large view, is **1600 × 1600 px PNG,
   sRGB, transparent background**. The canvas is never cropped to the piece. Lossless WebP export ends. §20's "Exported
   shape" setting is removed: a stored value is ignored and the field is dropped from `settings.json` on the next save.
   §20.5 stands (reference drawings for the guide are not exports).
2. **A view's size in centimetres comes from its own lines.**
   - **Horizontal size:** the value of the view's line that spans the whole outline left to right. That is an
     `extent` line on the top or bottom, or the total of a `parts` or sum line that spans the outline.
   - **Vertical size:** the same, top to bottom, on the left or right.
   - If several lines qualify on one axis, the largest value counts.
   - So a sideboard's front is width × height, its side depth × height and its top width × depth, whatever the views
     are named. Values are the fields' values in cm (§19, MC-DI1), exactly as the numbers on the lines.
3. **Views that cannot be sized are refused up front.**
   - An exported view without both lines from point 2 is not drawn. Settings › Views marks it "Needs a full-width and a
     full-height line to be drawn to scale". The card says "Set up this view in Settings › Views" with a link.
   - No style call is made for such a view, and it never produces a wrongly sized file.
4. **The illustrator waits for the values.**
   - A view whose two size values (point 2) are empty is **Waiting for measurements: <names>**. It is neither failed
     nor needs check, and no call is made.
   - It starts by itself when the values arrive. Dimensions are taken when the session is created (10I §Dimensions
     when the session is created, E49), so in the normal flow nothing waits.
5. **One scale per product.**
   - `px_per_cm = min(1020 / widest view in cm, 1060 / tallest view in cm)` over the product's exported views, using
     each view's sizes from point 2. A view seen from above (point 7) counts its vertical size (the depth) as its height.
   - A view whose horizontal size comes from a `parts` total or a sum line (the extended table) forms **its own scale
     group** with the same formula, so the other views do not shrink.
   - The scale is computed again whenever a size value of the product changes. That is a recomposition, with no model
     call (§6).
6. **The drawing is fitted exactly to its numbers.**
   - The silhouette box of the cleared drawing, framed first if the owner framed it (§28.5), is resized to exactly
     `round(W·px_per_cm) × round(H·px_per_cm)`. Width and height are scaled separately.
   - A drawing whose proportions are slightly off is corrected to the measurements instead of being flagged. This
     replaces the proportion part of the backstop (§28.4) for exported views. The position and fill checks are
     unchanged.
   - Placed points and model points move through the same transform, so lines stay on their spots.
7. **Positions.**
   - The silhouette box is centred at **x = 800**.
   - **Standing views:** the bottom of the box (the feet) is on **y = 1360**, 240 px from the bottom.
   - **A view seen from above** is centred at **(800, 800)**. A view is seen from above when the field giving its
     vertical size is the field giving the horizontal size of another exported view of the same product. Example: the
     top view's vertical depth is the side view's horizontal depth, and a round table's diameter works the same way.
     The rule needs no name or type.
8. **Lines and numbers, fixed on the sheet.**
   - Sizes are on the 1600 px sheet, never relative to the drawing: **numbers 68 px** (Inter Medium, the house
     colours), **dimension lines 4 px**, ticks and gaps unchanged in style.
   - **Outside lines, first row:** bottom lines 80 px below the floor line, top lines 80 px above the box, right lines
     60 px to the right of the box, left lines 60 px to the left. **Each further row 90 px further out.**
   - Where a second width line is needed, it goes above the piece (the guide's side `top`). The view assistant and
     the Original guide suggest top for a second width line and right for a second height line.
   - Numbers stay in the line's gap (catalogue style, §16).
9. **Numbers never overlap the piece or each other.**
   - **Outside lines:** guaranteed by point 8, because rows are 90 px apart and numbers are 68 px tall.
   - **Across lines** (inside the outline, §21): the number takes the first position on its line, from the middle
     outwards, where its box plus 8 px clears the silhouette mask and every other number.
   - If no position on the line is clear, the number goes just past the end of the line nearer the canvas edge, on
     the line's axis.
   - This is a computed rule, not a check: every drawing has one placement.
10. **Safe area.**
    - After layout, the box of everything drawn (piece, lines, ticks, numbers and their halos) must keep **100 px**
      from every edge.
    - If it does not, `px_per_cm` of the whole scale group is lowered to the largest value that fits. The value is
      found by search to whole 0.01 px/cm, and every view of the group is laid out again at that value.
    - Every view keeps one scale. The shrink is logged (`illustrator.sheet.shrink` with product, group, the formula's
      value and the final one).
11. **Order and files.**
    - Each exported view is one file, sent in the guide's view order. The owner orders the views front, side, top,
      extended in Settings › Views, as the shop asked.
    - **Detail views (E6) are not sent to the shop.** In the app they use the same sheet and fixed sizes, with their
      own scale from their own lines (point 2), centred.
    - The shop field stays the configured setting (§10). The owner sets it to `custom.illustration_dimension_drawings`.
12. **Drawings already made** are recomposed with no model call: no style, check or spots call, and approval is
    kept as for a value change (§6).
    - Unpublished sessions are recomposed in the background, as §20.4 does.
    - Published sessions are recomposed by one action in Settings › Illustrator, **Redo published drawings**. It marks
      those sessions "changed after publishing" (§18), so their next publish sends the new files.
13. **Acceptance** (proposed ledger entries; they enter chapter 14 on ratification):
    - **M-DI8:** the two views of one product with the same height in cm have a silhouette height within 1 px of each
      other (the sideboard example).
    - **M-DI9:** every standing view's silhouette bottom is at y = 1360 ± 1 and its centre at x = 800 ± 1, and a view
      seen from above is centred within 1 px.
    - **M-DI10:** nothing non-transparent lies within 100 px of an edge.
    - **M-DI11:** numbers are 68 px, strokes 4 px, the file is 1600 × 1600 PNG, sRGB, with alpha.
    - **M-DI12:** no number box overlaps the silhouette mask or another number box.
    - The shop's template (positions, with red guide lines that never appear in output) is checked against M-DI8 to
      M-DI12 once it is in `evidence/`.

**Amends** §20 (removed except 20.5), §28.4 (proportion check for exported views), §5.4 (no change to the numbers'
values), `layer.rs` Metrics and `compose.rs` per-drawing fitting (the implementation detail is the plan's).

## 32A. Mechanism contracts for the drawing sheet (mechanism inventory 2026-12-24, changelog E50)

These make §32 exact. Where a contract is more exact than a sentence of §32 or of §12, the contract wins. Points marked
**(inventory decision)** are listed for ratification at the end of this section. Coordinates are sheet pixels: x to the
right, y down, (0, 0) the sheet's top-left corner; "y = 1360" is the edge between pixel rows 1359 and 1360.

**Words used here.** *Effective guide*: `DimensionGuideService::for_session` (the Original with the differences of the
set in use). *Exported view*: a view of the effective guide with a shot (`container_id` set) and no `detail_of`.
*Detail view*: `detail_of` set. *Round*: half away from zero.

### MC-DI6 — A view's size in centimetres
> **Amended by §32B (E51, 2026-12-24):** sizes come from the view's confirmed "Drawn at" fields, not from its lines; the line-qualifying rules below are superseded, "The number" and "Missing" apply to the Drawn at fields.
- **Input.** The view's lines in the effective guide (specs as the set changes them), the values as `values_now` returns
  them (a canonical decimal string, a non-empty array of decimals, or a legacy `{value, unit}`; cleared and invalid rows
  are absent), the units each definition declares, and the values of the list dimensions' count fields (new input).
- **Which lines qualify.** Only `rule = extent`. The axis is that of `side`: top or bottom gives the horizontal size, left
  or right the vertical one; `beside` does not change the axis. A plain line and a sum line (`sum_of`) both qualify.
  `gap`, `spots`, `example`, `parts`, aligned and Across lines never qualify, wherever their ends lie. What spans the
  outline is decided by the rule, never by measuring a drawing, so the answer is the same before the first shot.
- **A `parts` total** qualifies only as the sum line that replaced it (§21 rule 4). A `parts` line alone, and an old spec
  that still says `total: true`, do not.
- **The number.** A line's size is **the number printed on it**, in whole tenths of a centimetre (MC-DI1, §5.4), so the
  drawing and its numbers cannot disagree. Legacy Dimension fields are converted with their declared unit, as
  `label_for` and `sum_value` do; `line_cm` and `entries_cm`, which answer nothing for them, are not used here.
- **A list counted as 0.** A list dimension whose count field holds a valid 0 counts as 0 cm and as filled, in the size
  and in the sum line's number. Without this a table with no extensions would wait for ever **(inventory decision)**.
- **Missing.** A qualifying line has no size when any of its fields has no value, its unit is unknown, or its number is
  0 or less. The view then waits (MC-DI12), even when another line of the same axis has a size: an extended view with
  Width filled and Extensions empty must not be drawn as the closed table **(inventory decision)**.
- **Several lines on one axis.** The largest number is the size. Equal numbers: a plain line before a sum line, then the
  guide's line order. The chosen line is the axis's **size source**.
- `not_on_piece` marks and human points never change a size.
- **Cannot be sized.** An exported view without at least one qualifying line per axis. It is a property of the guide, so
  Settings and the illustrator use the same function, for the Original and for each set.
- **Saying so in Settings.** The guide's owner must be able to fix it there. Today `extent` is only given when a line's
  drawn ends match the outline's corners within 2 % (`rule_for`), so a hand-drawn overall depth can stay `example`. The
  line's card therefore gets a switch **"Spans the whole piece"** on Outside, straight, non-`parts` lines: on sets
  `rule = extent`, off gives back the rule its stored ends imply. The rest of the spec stays **(inventory decision)**.
- **Proves it:** a table of guides and values with the expected (width, height, sources) or the named refusal, on the
  function that both Settings and the illustrator call.

### MC-DI7 — Scale groups and views seen from above
- **Groups of a product.** `extended`: the exported views whose horizontal size source is a sum line, all together.
  `main`: the other exported views. Each detail view is a group of its own.
- **Formula.** Over the group's views that have both sizes: `s0 = min(1020 / widest, 1060 / tallest)`, in f64 from the
  tenths. Views that cannot be sized or are waiting do not count. **Whether a view has been shot does not matter**, so a
  later shot does not change `s0`; only a value, the guide or the set does **(inventory decision)**.
- **Seen from above.** Let `V` be the set of fields of this view's vertical size source (one field, or a sum line's
  members). The view is seen from above when `V` equals the set of fields of any qualifying horizontal line of **another**
  exported view of the effective guide. The other view need not be sized, filled or shot.
  - Fields are compared by key, never by value: two different fields of 80 cm do not match.
  - One view with the same field on both axes is not enough by itself; a round table's top view matches through its
    front view.
  - Height shared by front and side does not match: it is vertical in both.
  - When a set leaves the other view out, the answer can change; the view is then recomposed (MC-DI11).
- **Detail views** are centred at (800, 800). With both sizes: exact fit at their own `s0`. Without: the silhouette box is
  scaled with its proportions kept to fit 1020 × 1060. They are never refused and never wait for a size
  **(inventory decision)**: most show one part and have no full-width or full-height line.
- **Proves it:** the sideboard, dining table (closed, extended, top) and round table as fixtures: group, `s0`, position kind.

### MC-DI8 — The exact fit and the path of a point
- **Order.** Cleared drawing layer → the owner's framing (§28.5) → the silhouette box → resize → house palette → sheet.
- **Silhouette.** One threshold everywhere: a pixel belongs to the piece when alpha > 127. (Today `Mask::from_alpha` uses
  > 0 and `snap_house` > 127, which can differ by a pixel row at a soft edge.) Loose specks, connected parts smaller than
  0.05 % of the silhouette's pixels, are removed before the box is taken: one speck beside the piece would otherwise
  make the piece itself too small, with nothing to show it **(inventory decision)**.
- **Target.** `W' = max(1, round(W · s))`, `H' = max(1, round(H · s))`, each axis on its own. The crop inside the box is
  resized to exactly `W' × H'`. Placed at `x0 = 800 − floor(W'/2)`; standing `y0 = 1360 − H'`; seen from above and detail
  `y0 = 800 − floor(H'/2)`.
- **Two views with the same printed height in one group get the same `H'`**, because both come from the same tenths and `s`.
- **Points.** Stored geometry stays as today: normalised on the unframed drawing; nothing stored is rewritten. A point goes
  through the framing (`map_point`), then `x0 + (px − box.x) · W'/box.width` and the same for y. A point outside the box is
  carried on by the same formula. A point the owner's crop removed leaves its line unplaced, as today. Place points shows
  the sheet and uses the exact inverse, so a placed point comes back to where it was put.
- **`extent` ends** are the target box's edges, not measured again on the resized pixels.
- **Backstop.** No check compares a drawing's proportions with its values, and none is added. `iou_by_box` already compares
  box to box, whatever the proportions. IoU, position and fill stay as they are, on the drawing before the fit.
- **8 % rule (§28.2).** `measured.rs` keeps one scale per axis and runs before the fit, as today.
- **Log** `illustrator.sheet.fit` with the x and y factors. A ratio between them beyond 1.15 either way is a warning in the
  log only: a photo not taken straight on is stretched to its numbers, as decided in §32 point 6.
- **Proves it:** fixtures 5 % too wide, 5 % too tall, with a soft edge, a speck and a crop: final box, and a marked pixel
  under its placed point within 1 px.

### MC-DI9 — Layout on the sheet
- **Fixed metrics** (`Metrics` no longer takes the drawing's size on the sheet): number 68, weight 500 (Inter Medium must
  be asked for: today's SVG gives no weight and draws Regular); line 4; tick reach 12; first row 80 (top, bottom) or 60
  (left, right); row step 90; number halo and gaps keep their formulas with these values.
- **Rows.** The guide's `row` gives the order; on the sheet the drawn Outside lines of a side take rows 0, 1, 2… without
  holes. The parts of one `parts` line share a row. `beside` is settled first, then rows are given. The guide's
  `distance` is ignored on the sheet, and stays stored: positions are fixed **(inventory decision)**. Straight lines stand
  at `80 or 60 + 90 · row`; aligned lines at `80 + 90 · row` along their normal.
- **Bottom of a standing view: one row only.** Row 1 would be at y = 1530, outside the safe area at every scale, because
  the feet are fixed at 1360. The bottom line that comes first keeps the place; the others go to the top side, after the
  top's own rows **(inventory decision; follows §32 point 8 "a second width line goes above")**. Views seen from above and
  detail views may have more bottom rows.
- **Number box.** The real extent of the text as the renderer shapes it with the bundled font, plus the halo, turned with
  its line. The estimates (0.42, 0.55 and 0.70 of the font size per letter) in `compose.rs`, `cross.rs` and `layer.rs` are
  not used on the sheet.
- **Clear** means: the box grown by 8 px on all sides touches no silhouette pixel and no number box placed before it.
- **Order of placing** (total): Outside lines by side (bottom, top, left, right), row, guide line order, part; then Across
  lines in guide line order.
- **Where a number goes.** Its centre starts at the middle of its line (shifted by `number_side` when the owner chose one)
  and moves in 1 px steps along the line: 0, +1, −1, +2, −2 … up to the ends, + being towards the right, or down on a
  vertical line. The first clear position wins. This also applies to Outside lines: 90 px between rows keeps rows apart,
  but not two short parts side by side in one row.
- **No clear position on an Across line:** the axis is followed past the end nearer the sheet's edge (measured along the
  axis; equal: the right or lower end) to the first clear position. It may have to pass a leg. If that position is outside
  the safe area, the other end is used. If both are outside, the first is kept and the scale search decides.
- **No clear position on an Outside line:** the number moves straight outwards in steps of 90 px to the first clear place.
- **Crossings** (§24) are cut as today, on the final positions, with the sheet's metrics and real number boxes.
- **Proves it:** M-DI11, M-DI12 on: four short extensions in one row, an opening narrower than its number, a floor
  clearance, two bottom lines, an aligned line.

### MC-DI10 — The safe area and the scale search
- **Fits** means: every non-transparent pixel of the view, halos included, has x and y from 100 to 1499.
- **Search.** Try `s0`. If any view of the group **that has a drawing** does not fit, try whole hundredths downwards from the
  largest one below `s0`. The first value at which every one fits is `s`. It must go downwards one by one: a smaller scale
  can move a number and stop fitting, so halving the interval could miss the answer.
- **Limit.** The search stops at a quarter of `s0`. A view that does not fit there on its own has too many rows: it is
  treated as cannot be sized, with the words "Too many lines to fit the sheet", and the group is computed without it
  **(inventory decision)**. No file is ever delivered that breaks the margin.
- Because only drawn views take part, a new drawing can lower `s` for its group. The others are then recomposed in the
  same transaction (MC-DI11).
- **Log** `illustrator.sheet.shrink` {item, group, s0, s} when `s < s0`.
- **Proves it:** M-DI10, and a group of two where only the second view needs the shrink: both end at the same `s`.

### MC-DI11 — One plan per product, and when a drawing is recomposed
- **The defect this guards.** Today a row is recomposed when its own lines or values change (`redraw_lines`,
  `redraw_values`). On the sheet a front view also depends on the side view's depth and on every line of the group.
- **Sheet plan.** A pure function of (effective guide, values and count values, each view's drawing, geometry, framing and
  marks) gives per view: state, group, `s`, position kind, box, rows, number positions.
- **Sheet key.** Stored on each illustration: SHA-256 over a canonical text (fixed field order, integers in tenths and
  hundredths, no floats printed from memory) of `LAYOUT_VERSION`, position kind, `s`, W, H, the drawing's sha, framing,
  the view's line specs in order with their numbers, geometry and marks.
- **Rule.** A delivered drawing is recomposed **exactly when its key in the present plan differs from its stored key**. It
  replaces the separate comparisons for composition. The present callers (value, guide, set, framing, points, a new
  drawing, start-up) all ask the same question for the whole session. No model call; approval is kept, except where §28 or
  §7 already reset it.
- **All together.** The files are written first; the rows of one session change in one transaction. No reader, and no
  publish, sees two scales of one product. If a value changed while composing, the result is thrown away and planned again.
- **Version.** `LAYOUT_VERSION` becomes 4 and `layout_outdated` compares with the constant (today `3` is written in both).
- **Unpublished sessions** are brought up to date in the background, at start-up too.
- **Published sessions.** A guide, setting or version change does nothing to them (§18, §20 rule 4). A value, point,
  framing or drawing change recomposes them as today, and then **the whole product goes onto the sheet**, never one view
  of it **(inventory decision)**. A session with a publish under way is left until that publish ends.
- **Redo published drawings** covers every published session with a drawing whose key differs. It makes no call, keeps
  approval, and is safe to press twice or to interrupt. A session with a view that cannot be sized or is waiting for
  measurements is skipped whole and listed with what it needs, so a shop never loses a drawing by it
  **(inventory decision)**. It ends with "<n> redone, <m> need attention".
- **Proves it:** M-DI13.

### MC-DI12 — Cannot be sized, waiting for measurements, and the automatic start
- **Per exported view, first match:** not sizable → "Set up this view in Settings › Views" · its container has no photo →
  "Waiting for shot N" · a size missing → "Waiting for measurements: <names>" · today's states. The names are the
  dimensions' names in guide order, each once.
- These three are **derived at read time**, not stored: a stored state would outlive the value that ends it.
- **A drawing already delivered** whose view becomes not sizable or waiting keeps its files, points and approval, but shows
  that state and is **not ready** for a publish. When the value or the line is back, it is recomposed if its key differs,
  with no call.
- **Exception: a published session still on the old layout** (no drawing has a sheet key). Its files stay ready and are sent
  as they are, whatever the guide now says, until Redo, or a value, point, framing or drawing change, moves the product
  onto the sheet. Otherwise publishing a changed price would take the drawings out of the shop. When such a change comes
  and one view cannot be sized, that view alone becomes not ready, and the publish confirmation counts it as today
  **(inventory decision)**.
- **No call.** The check comes before a photo becomes a candidate in `scan_views`. A photo is a candidate when at least one
  exported view of it can be drawn now, or when it carries only detail views. The one-place-run-per-service-life marker
  (`placed_views`) is set only when a run is really queued: set while waiting, it would stop the drawing for good.
- **Start.** A change of any attribute value, count field, guide or set of the session scans it again. No timer, no button.
- **By hand.** Draw, Redraw, Send back and Use another shot on such a view answer with its sentence and queue nothing.
- **In flight.** When a size is cleared during a run, the run ends normally: the drawing is stored and the view waits.
- **Proves it:** M-DI14.

### MC-DI13 — The file, its name and the shop
- **Bytes.** PNG, 8-bit RGBA, 1600 × 1600, not interlaced, with an `sRGB` chunk (perceptual) and no text, time or
  physical-size chunk; compression and filter fixed in code. `image`'s encoder does not write the `sRGB` chunk, so the
  `png` crate is used directly. Only the bundled fonts are loaded. Same inputs and same build → same bytes. A library
  update may change bytes; it does not cause a recomposition by itself, because the key decides.
- **`webp_sha`** keeps its name and means "SHA-256 of the delivered file". A new column gives the file's format, default
  `webp` for existing rows. Path, ending, media type and upload ending follow the **row's format**, never a constant:
  published drawings not redone stay WebP and must still be sent as WebP.
- **Frozen publish items** carry the format with the sha; an item frozen before the update has none and means `webp`.
- **Upload.** `UploadFormat` gets PNG (`png`, `image/png`); the finding of a file after a crash (`matches_as` and the
  adapter's comparison of the alt text) accepts `<stem>.png`. The stem is unchanged. That the shop keeps a PNG's
  transparency was not tried (UNPROBED; WebP was, SV-8): try it once on the test store in the publish phase.
- **Files on disk.** A delivered PNG lies in the same folder and has the same ending as a drawing layer. `forget_files`
  may remove a `.png` only when its sha is used neither as a delivered file nor as a drawing or style layer.
- **What is sent.** Exported views only, in guide order. Detail views are neither sent nor counted as not ready.
  *(DS9 projection, 2026-12-25, orchestrator; for the owner's glance)* A published session still on the old layout keeps
  sending the files a publish already sent, detail views included, until Redo or a change moves it onto the sheet; from then on
  detail views are no longer sent. A view without a container drawn from a chosen shot is not sent and counts as not ready.
  **Known exception:** a held item's drawings are frozen at confirmation; if its conflict is settled with a new value after that,
  the shop gets the new value and the old drawing for that publish. The session is recomposed when the publish ends and says
  "changed after publishing"; the next publish corrects it.
- **Before freezing**, the illustrator is asked whether the session's drawings match the present plan; those that do not are
  recomposed first (not on a published session still on the old layout, MC-DI12). Otherwise a publish pressed right after a value change would send the old number.
- **Exported shape.** `export.shape` is ignored whatever it holds, is no longer refused, and is dropped at the next save.
- Reference drawings, examples and the measuring page's drawings are not exports: they keep today's composition. "As
  published" in Settings uses the sheet.
- **Proves it:** M-DI11, M-DI15.

### Resolved here, for the owner's ratification (E50)
- **R-1** *(withdrawn by E51, §32B: sizes come from "Drawn at")* "Full-width / full-height line" = a line with the outer-edges rule. A line drawn by hand near the edges is not
  one until "Spans the whole piece" is switched on (MC-DI6).
- **R-2** Every full-width (full-height) line of a view needs its value, not only the largest; a list counted 0 is 0 cm.
- **R-3** A standing view has one line under it; a second goes above. §32 point 8's row at 170 px below the feet cannot
  fit the 100 px margin of point 10.
- **R-4** Outside numbers may slide along their line. §32 point 9 called them guaranteed by the row distance, which does
  not cover short parts side by side.
- **R-5** The guide's line distance is not used on the sheet.
- **R-6** Several extended views of a product share one scale.
- **R-7** A detail view without full lines keeps its proportions.
- **R-8** More lines than the sheet can hold → the view asks to be set up again; no file.
- **R-9** On a published product, one changed value brings all its drawings onto the sheet together.
- **R-10** Redo published drawings skips, and lists, a session with a view that is not set up or measured.
- **R-11** A published product keeps sending its old drawings until it is redone or one of its values changes.
- **R-17** §32 "Amends §28.4 (proportion check)": there is no such check in the code; nothing is removed.

## 32B. A view's size is set once per view: "Drawn at" (owner 2026-12-24, changelog E51; supersedes the sentences named)

**Why.** The work PC's guides (package read 2026-12-24, 22 views of 11 types) show that the owner's drawing style
puts each overall size on one view only:
- side views never repeat the height;
- top views show seat width and seat depth, never the overall width and depth;
- most overall lines were set up by example, not with the outer-edges rule.

Under MC-DI6 as written, 4 of 22 views could be drawn. Making the rest drawable would mean extra numbers on the shop
drawings, only to tell the app the size.

**Owner's picture (2026-12-24), kept.** The sheet has a container of 1020 × 1060 px. The largest view of the product
fills it, width first or height first, whichever reaches the edge first. Lines and numbers go outside it. The other
views share that view's scale, so equal centimetres look equal: that is the formula of §32 point 5. To know how big each
view is compared with the largest one, the app reads each view's size from two fields the owner sets once.

Decided (owner, "yes, write it that way"):

1. **"Drawn at" per view.** Each view in Settings › Views has a size setting, **Drawn at: [horizontal] × [vertical]**.
   - Each side is one measurement field of the item type, or a **sum** of fields. The extended table uses
     Width + Extensions, and a list field counts as the sum of its entries.
   - Examples: front Width × Height, side Depth × Height, top Width × Depth, extended (Width + Extensions) × Height.
   - These fields are **never drawn** as lines. The lines the owner set up stay exactly as they are.
   - Sets may change a view's Drawn at, stored as a difference like everything a set changes (10G §11, 08D §16 item 6).
2. **Suggested, confirmed once.** Settings pre-fills each view's Drawn at, and the owner confirms it with one press.
   - Suggestion per axis, first match: that axis's `extent` line; then the outside, straight line on that axis whose field
     has the largest value in the current item (or, with no item, the first in guide order); then the field another view
     of the type uses on the same axis for height. The suggestion is only a pre-fill.
   - A view whose Drawn at is not confirmed **cannot be sized** (§32 point 3): Settings says "Confirm this view's size"
     and the card says "Set up this view in Settings › Views".
3. **Supersedes:**
   - §32 point 2 and MC-DI6's "Which lines qualify", "A parts total", "Several lines on one axis" and "size source": a
     view's sizes are the values of its Drawn at fields, in whole tenths of a centimetre, converted as MC-DI6 "The number"
     says (legacy units, a list counted 0 is 0 cm). "Missing" applies to the Drawn at fields.
   - **R-1 is withdrawn**, and the "Spans the whole piece" switch is not built.
   - **R-2:** every field of a view's Drawn at needs its value.
4. **Scale groups (MC-DI7):** `extended` = the views whose horizontal Drawn at is a sum, or contains a list field.
   **Seen from above:** the set of the view's vertical Drawn at fields equals the horizontal Drawn at fields of another
   exported view. Everything else in MC-DI7 is unchanged.
5. **Detail views** may have a Drawn at. Without one they keep their proportions (R-7) and are never refused.
6. **Required values (10I rule 21, MC-MT19):** "every dimension giving a size of an exported view" = the fields of the
   exported views' Drawn at in the effective guide. The other dimensions keep the guide's meaning.
7. **The work PC's guides:** after the build, the owner opens each type in Settings › Views once and confirms the
   suggested sizes, about 22 presses. Nothing is migrated without that confirmation.

## Changelog (this chapter; mirrored in chapter 16)
- **E51 (2026-12-24, owner after the work PC's guides were read).** §32B: each view's size comes from its own
  "Drawn at" fields (horizontal × vertical, sums allowed), suggested and confirmed once in Settings › Views, never
  drawn; R-1 and its switch withdrawn; the largest view fills the 1020 × 1060 container, the others share its scale.
- **E50 (2026-12-24, mechanism inventory of E48).** §32A: MC-DI6…MC-DI13 (size from lines, scale groups and views from
  above, exact fit and points, layout, safe-area search, one plan and key per product, waiting states, file and shop);
  dated notes on MC-DI1…MC-DI5; M-DI8…M-DI15 in chapter 14; readings R-1…R-11 and R-17 listed for ratification.
- **E48 (2026-12-24, shop request via the owner: even drawings side by side).** §32: every export is a 1600 × 1600
  PNG sheet; a view's size in cm comes from its full-width and full-height lines (no view type); one `px_per_cm` per
  product (extended table its own group); the drawing is fitted exactly to its numbers; feet on y = 1360, centre
  x = 800, views from above centred; numbers 68 px, lines 4 px, rows 80/60 + 90 px; 100 px safe area kept by lowering
  the group's scale; numbers placed by rule, never overlapping; detail views not sent; Exported shape setting removed.
- **E46 (2026-12-17, owner: a right drawing flagged, a line not placeable).** §31: Place points offered whenever a
  line is unplaced, even with a check warning; the fill comparison made independent of the AI canvas's shape and margins.
- **E44 (2026-12-17, owner after the second work day).** §30: a second look on the framed area when the cut-out finds no
  object in the framing (a person at the side of the shot); a view with a photo in its container is never left waiting
  (per view: reuse the photo's drawing, show its failure, or queue); "Preparing shot N…" vs "Waiting for shot N"; template
  edits note sessions; **Use another shot** per view with **Back to shot N**.
- **E41 (2026-12-16, owner: one place to confirm all AI content).** §29: a Drawings section at the end of AI review
  (needs points, needs check, failed, and to check while approval is on), same card and actions, large view inside the
  form; counts in the badge, never holds back the writer.
- **E40 (2026-12-16, owner: more independent drawings).** §28: parts matched by the side's first word, told how many,
  one span split by measured lengths; measured values check and complete model points (8 %); clearer shipped specs
  (chair width extent, seat depth both ends); drawing cropped to its silhouette and centred; a failed cutout stops the
  run; backstop checks position and fill; Frame a drawing with the picture framing tool (amends §20.2).
- **E39 (2026-12-16, owner after a work day).** §27: local (code) drawing off by default (amends §6 step 2, M-DI2,
  M-DI6); code drawings count as not drawn; refused taps answer; waiting vs drawing with place in line from the shared
  state; an illustrator pill and a ready notice; a view follows its current photo (redraw uses it, a new photo is
  queued); a value measured during a placing run is placed by a follow-up run; one log line per drawing.
- **E26 (2026-12-11, owner placing an extending table's leaves).** §26 (defects): Place points draws the handles where
  they were tapped whatever the window's shape; a part placed by hand shows as placed before the other parts are;
  Done stays open on what is still missing and says so; the crossing note names lines by their names.
- **E25 (2026-12-11, owner: no time to approve each drawing).** §25: confirming the Publish window approves every
  drawing that is to check or needs check and sends it (amends HD2, M-DI2); approving by hand stays; the window says how
  many it will approve and how many the check flagged; drawings that need points or are not ready are left out.
- **E24 (2026-12-10, owner testing coffee tables).** §24: where a guide line crosses another line it is cut with a small
  gap (no mark); the longer of two crossing guide lines is cut; dimension lines and numbers never; the owner places
  the lines (no automatic move); Settings points out crossings, shooting never asks.
- **E23 (2026-12-10, owner testing seating benches).** §23: a line's side can be "Beside the part": on each piece it
  stands on the side nearer to what it measures (the bench's cabinet, left or right), decided from its ends with no
  call; the drawn side is the fallback; the setup agent proposes it for lines on one part; existing lines unchanged.
- **E22 (2026-12-10, owner testing side tables).** §22: a line whose measurement has no value on the piece is not
  placed or drawn and never makes the drawing Needs points (placed when the value comes, one call for spots/example
  lines); a not-required measurement's line can be left out of one piece's drawing with "Not on this piece" (kept like
  hand points, undone with "Show it again").
- **E19 (2026-12-09, owner after drawing a table with the new fields).** §21: extension lines stop at the piece's
  outline; a line is placed Outside or Across (gap lines Across by default, at the middle of the opening, existing gap
  lines too); sum lines (e.g. Width + Extensions) replace the parts line's total.
- **E18 (2026-12-09, owner: "we should have the setting to choose an end formating, defaults to 1:1").** §20: the
  exported drawing's shape is a setting (1:1 default, 4:5, 2:3, 3:4, 4:3, 3:2, As drawn), long edge 1600 px, fitted
  and centred with transparent space, never cropped; a change recomposes unpublished sessions' drawings without a call
  and never marks a published session changed.
- **E17 (2026-12-09, owner moved the shop's measurements to decimal fields in cm).** §19: a decimal field in a
  Dimensions guide is a length in cm; a guide dimension's field can be changed keeping its lines; a list of decimals
  (`list.number_decimal`) becomes an editable field (form, any-entry number tests, publish, writer facts; not filled by
  AI); a list dimension is drawn by one `parts` line set up once (part name, side, order), one segment per entry on
  one row, with an optional total, on a view made from the new extended-table shot (also drawers, shelves, modules);
  research converts a guide length found in other units to cm. Supersedes card 2's "Dimension fields only".
- **E16 (2026-12-09, owner after a start-up drew published sessions).** §18: the automatic trigger never starts a
  drawing for a published session (Draw, Redraw and Send back still do); a session changed after publishing by its
  drawings says "New dimension drawing" in its own line instead of "edited in the app".
- **E13 (2026-12-08, owner after the second use).** §17: the piece is chosen by the shot's framing (nearest its centre),
  and the photographer can tap the piece on the photo to redraw from it (defect: a larger foreground stool was drawn
  instead of the table); drawings open together with the session's photos; Place points lists the view's lines by
  dimension name and moves only the one picked.
- **E9 (2026-12-07, owner after first use).** §16: the house look from the owner's example (dark warm outlines,
  cream wood, greige upholstery, grey metal, no ground shadow; the drawing snapped to that palette so outlines are never
  lost); catalogue dimension lines (slash ticks, number in a gap, light lines); style quality low by default; new
  views start with width at the bottom and height on the right by meaning, Add line uses the next free row, no two
  lines share a side and row (defects against §5.3); choosing a photo closes a drawing's large view and its buttons
  always show (defect); one guide per item type whose sets store differences only, with a shot picker by picture
  grouped by set (10G §11–§12, §15). The local drawing study and model training are parked by the owner.
- **E1 (2026-12-06, shaper).** First draft from the owner's description and the shaper's proposal the owner accepted
  ("I like the approach … specially on the correction where the photographer points on the image"). Shaper
  decisions: code draws every line and number (HD1); one Dimension guide per item type is the single home for
  dimensions, shared with the tape (§4, §8); illustrations are not photos (no new class); lines meet the drawing's
  own outline, not the photo's (§6.3); whole-frame input so recomposing does not redraw (§6.2); a value change keeps
  approval, a redraw resets it (§6.5–6).
- **E2 (2026-12-06, owner answers).** Outline from the photo alone will not look minimal: a style step is required
  and the style will be retouched in use (§5.2, §6.3). A missing dimension does not block publishing. Approval
  before publish, with a setting to turn it off. Centimetres, plain number. Keep as guide warns and asks before
  replacing. The shaper designs the screens in the app's current style. Prerequisites 2–4 and 6 accepted.
- **E8 (2026-12-06, owner).** RATIFIED ("the intention is ratified"), on the surface: outcome, ledger M-DI1…M-DI7,
  scope, no open cards, plus the detail views (E6) and aligned lines (E7). Owner for the build: the shaper acts as
  orchestrator overnight; Codex implements; if Codex runs out, continue on Claude Opus; the UI milestone is implemented
  by Fable. Amended with it: 09A M30 (one file-list field per role), 10G (a container may be a view's source), 10I
  (measuring order = the guide's order, note already in place), chapter 14 (M-DI1…M-DI7).
- **E7 (2026-12-06, owner question + shaper test).** Aligned dimension lines: a `spots` line may run parallel to its
  two ends (perspective edges on 3/4 views), offset to the outer side, label rotated and upright, flip per line;
  heights default straight, widths/depths/lengths between spots default aligned. Tested on three chairs and the table
  (`08D_aligned_sheet.jpg`): backrest widths, seat widths and the table's length and width follow their edges.
- **E6 (2026-12-06, owner request + shaper test).** Detail views: several views per source shot sharing one drawing
  (owner: backrest width and height and seat for dining chairs and easy chairs, "separate detail illustration to not
  clutter the main"). Rule `points` becomes `spots` (two named spots, or a spot and the floor). Spots are located and
  placed **on the drawing** (Place points too, photo beside it), removing the photo→drawing mapping. Labels get a
  halo. Live test: six chair views, 21/21 spots found, ≈ $0.003 per detail view (`08D_detail_sheet.jpg`).
- **E5 (2026-12-06, shaper, live style test).** The image-edit model refuses transparent output: white background,
  cleared by code including enclosed regions (§6.3). The drawing check becomes a model comparison of photo and
  drawing (MC-DI3, HD2, M-DI2): it caught an erased leg and an invented handle, while the cutout-based checks flagged
  12 of 15 faithful drawings, so those are no longer gates (gross-shape backstop only). One automatic retry with the
  findings as the correction note. Views may be 3/4 (the owner's chair and table shots); new views start with width
  and height only (§5.3). Styled drawings are colour-reduced before WebP. Cost ≈ $0.063 per drawing.
- **E4 (2026-12-06, owner).** Card 1 = (a): an unapproved or needs-check drawing is left out of a publish and the
  confirmation says so. Card 2 = (a): only Shopify Dimension-type fields. Owner photos given (16: sideboard, chest,
  cabinet closed/open/side, easy chair, two dining chairs, extending table closed and extended as a split photo).
  Test metafields created in the store (§15 item 4).
- **E3 (2026-12-06, shaper, from the spike).** Vision counts the space between legs as the piece and the colour
  clean-up fails on light upholstery against a light wall, so the cutout is demoted to a **check** and a crop: the
  style call gets the photo, and lines are placed on the drawing's own clean outline (§6.3). Overlap alone missed an
  erased leg (0.986), so a row-profile check is added and a failed check gives **needs check**, never published
  without approval, instead of falling back to the code drawing (HD2, MC-DI3, M-DI2; the code drawing loses doors
  and handles, so it is kept only for when the style call cannot run). Gap default "outermost"; dimension views
  shot straight on (§5.3). Dependencies fixed (§11). Live style test added before ratification (§15 item 1a).

## ⚠ OWNER DECISIONS REQUIRED (0)

None open. Card 1 (an unapproved drawing at publish) → (a) left out, confirmation says so. Card 2 (field kinds) → (a)
Shopify Dimension fields only. Both owner 2026-12-06, changelog E4. Card 2 is widened by E17 (§19, owner 2026-12-09): decimal fields
and lists of decimals, in centimetres, too.
