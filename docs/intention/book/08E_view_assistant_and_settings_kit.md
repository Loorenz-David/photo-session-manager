# 08E — The view assistant and the Settings kit (ratified 2026-12-09, changelog E20–E21)

**Status: RATIFIED 2026-12-09** (owner answered the three cards: "1: yes . 2: yes", 3: "option a"; changelog E21).
Amends 08D (§5.1 Settings → Dimensions, §5.3 line rules, §6 drawing new pieces, §8 reference drawings) and the
Settings part of the design handoff (`evidence/design_handoff.md`). Builds on 08D §19–§21 (decimal lengths, repeated
parts, Across/Outside, sum lines: CR34–CR36).

## 1. Outcome (the owner's words, condensed)

"Instead of adding complex settings we simplify things and make an intelligent mask, like photo apps: the creation
of a view has an agent that helps to build that dimension view. The user cares for using lines on the example picture
to place where it needs it; the agent reads the intention, asks questions if some clarification is needed and builds a
state object that can be used by the agent that will eventually draw the lines. That way we remove a lot of
complexity on the view editor and we start implementing smart settings that are easy to use with specialized agents
behind." (2026-12-09)

The owner's design (`claude_design/settings_views/design_handoff_settings_dimensions_views/`, Claude Design,
2026-12-09) makes this the **first page of a Settings redesign**: full-window layouts, things hidden until the user
shows intent, show-don't-configure with an assistant behind, one shared kit of containers and controls, and an
**app-wide assistant**. The owner: "a strong design that will finally place things together for how the settings page
should look and behave for friendly and understandable ui … it is the idea and we can adapt it to fit other choices we
have made previously".

## 2. Grounding

- **Design:** README (layout, kit, page behaviour, states, tokens), `SETTINGS_KIT.md` (rules for every later page),
  `View Setup.dc.html` + `support.js` (interactive prototype; scripted assistant), `reference/` (current Settings, two
  real house-style drawings). Render at 1320×771: `claude_design/settings_views/prototype_render_1320x771.png`.
  High fidelity for layout, spacing, type, colour and behaviour; the table drawing, the assistant's answers, sample
  pieces and shot thumbnails are stand-ins.
- **Live test (2026-12-09, `evidence/view_assistant_transfer_test.md`, sheet `design/08E_example_transfer_sheet.png`):**
  given an example drawing with lines and a new drawing of the same kind of piece, the points model found 24 of 24
  lines with the right ends for Width and Height on all eight, and a plausible Leg gap whose pair of legs and height
  varied (exactly what the setup questions settle); a chest's lines carried over to a sideboard and a cabinet; medium
  effort steadier than low; ≈ $0.003–0.005 per drawing.
- **Functional brief** the owner designed from: `evidence/design/08E_view_assistant_functional_brief.md`.
- **Code today:** Settings is one centred column (`apps/desktop/src/features/settings/SettingsPage.tsx`,
  `SettingsNav.tsx`, one section per category); Dimensions = `DimensionsSection.tsx` (guide dimensions, views, sets
  bar) + `DimensionLineEditor.tsx` (rules, sides, rows, spots, parts, Across/Outside, sums after CR36). Line rules
  `extent`, `gap`, `spots`, `parts` (08D §5.3, §19); the spots call names spots in text (MC-DI4).

## 3. Decisions

| # | Decision |
|---|---|
| VA-D1 | **The Settings kit.** The design's kit is built as shared components in the app's component layer (shadcn/ui, `claude_design/tokens/tokens.css`), named as in the design: `SettingsShell`, `SettingsNav` (two-level drill-down, data-driven per category), `PageHeader` (inline-editable title, quiet source select, text actions, scope selects, divider, `UndoButton`, `SaveStatus`), `QuietButton`, `PrimaryButton`, `DangerTextButton`, `QuietSelect`, `FieldSelect`, `Segmented`, `Switch`, `Menu`, `Disclosure`, `FormGrid`, `ItemList`, `CanvasStage`, `Dialog`, and the app-wide `Assistant`. No page-local variants (design README rules 1–4; `SETTINGS_KIT.md` is the checklist for every later page). |
| VA-D2 | **All of Settings moves into the shell now** (card 1 = yes, owner 2026-12-09): every category is reached through `SettingsNav`; categories not yet redesigned render their current content unchanged in the page slot, full width, and are redesigned one by one later. Dimensions is the pilot and the only category redesigned here. |
| VA-D3 | **Always saved.** On the redesigned pages every change autosaves; ⌘Z undoes the last change (undo stack ≥ 40 per page); `SaveStatus` shows Saving… / Saved / Undone. No Save or Cancel buttons. Old pages keep their behaviour until redesigned. |
| VA-D4 | **The Assistant is app-wide**, mounted once in the app shell (fixed bottom-right): folded circle with badge and notification pill; open card with sticky header, context label, subject row and page-supplied body. Each page **registers** `{contextLabel, emptyText, pending, renderSubject, renderBody}`. Only pages that register show it (card 2 = yes, owner 2026-12-09). It never forces itself open; a finished job that needs the owner raises the badge and pill. Colour rule: slate-blue `--ai*` only for what the agent did or asks; red only for failure. |
| VA-D5 | **Dimensions in the nav:** Level 2 has the item-type scope picker, **Measurements** (with its count) and the **Views** group (one rich row per view: name + "Shot n · shot name", then "+ New view"). |
| VA-D6 | **Measurements page:** the item type's guide dimensions in the kit (ItemList + FormGrid): add from the shop's fields through "+ Add" (Dimension, decimal, list of decimals, 08D §19), name, hint, required, order, change field (keeps lines, CR34), remove (asks when lines use it). The assistant's "suggest shop fields this type is missing" (the design's empty text) is **not** in this chapter; the page does not register an assistant body until it is. |
| VA-D7 | **Views page** as designed: page header (editable view name; the source shot; Try on recent pieces; Set; undo; save status), the canvas (`CanvasStage`) with the example drawing and its lines, the side panel (`ItemList` "Lines · n", "+ Add line"), the Assistant card for the selected line. Window ≥ 924×640, nothing overflows at 924 px, the drawing always fully visible. |
| VA-D8 | **Owner adaptations to the design** (2026-12-09): (a) **every shot picker shows the shot's example photo** — the page header's source select (selected value and options) and the New view dialog — never a bare name; (b) the canvas can show the **selected shot's example photo** in place of the drawing (a quiet Drawing / Shot switch in the canvas's top-right slot, beside "As published"); lines are drawn and edited on the drawing only, and while the shot is shown the lines are hidden. |
| VA-D9 | **The example drawing** (MC-VA1). Choosing a view's shot (New view, or changing the source) makes the example drawing from the shot's black-and-white example photo in the house style (one style call, cost shown where it starts: "about 3¢"), with generating / ready / failed + Try again states. When a drawing of that shot already exists the dialog offers it instead, free: the view's kept reference drawing (08D §8) or a delivered drawing of a recent piece of this type from that shot. "Redraw example" makes it again; changing the shot's example photo never remakes it by itself. A shot may feed several views (the dialog says so). |
| VA-D10 | **Drawing a line.** Drag on the example drawing (crosshair); rough is fine; ends snap (MC-VA4). A new line is `thinking` until the setup agent answers (VA-D11). "+ Add line" opens a menu of the type's measurements not yet on the view; picking one arms it ("Drawing Depth… (Esc to cancel)") and the next drawn line gets that field. |
| VA-D11 | **The setup agent** (MC-VA2). For each drawn line it returns, in plain words, a **proposal** (which measurement or sum; between which ends; Across or Outside; one line / one per part / sum) or **one question** with two or three choices plus a free answer, or **can't tell** (the line becomes `unplaced`: red, dashed; the owner picks the measurement). It may offer to add a missing shop field ("No Floor clearance in this type's measurements. Add the shop field Floor clearance?"). Accept confirms; every part of a proposal can be changed by hand (Measures, Between by dragging ends, Drawn, Kind, Fine placement in a Disclosure, Delete). Line states: thinking, proposed, question, confirmed, unplaced, with the design's colours. |
| VA-D12 | **The view's setup is the state object** the owner asked for: per line `{field or sum of fields, kind single|repeat|sum, mode across|outside, side, distance, number side, drawn-at height, ends a/b on the example (normalised), the agent's words for the ends, state}`. It is stored as the guide's lines (08D §9), so sets (IC2) and everything that reads the guide keep working. The **rule** used on new pieces (MC-VA3) is chosen when a line is confirmed: `extent`, `gap` or `parts` when that rule, run on the example, lands on the drawn ends within tolerance; otherwise the new rule **`example`**. |
| VA-D13 | **Drawing new pieces** (08D §6 unchanged otherwise): `extent`, `gap`, `parts` lines as today; **`example` lines** are placed by one **example call** per drawing (MC-VA3: the example drawing with its lines + the agent's words for each end + the new drawing → the ends on the new drawing), which replaces the spots call for those lines. Existing `spots` lines keep working until their view is edited. Numbers always come from the piece's values (HD1), never from the model. Place points in the session stays the correction. |
| VA-D14 | **As published** switch: the lines drawn by the real engine (the same composition as a delivered drawing, no call), numbers from **sample values** — the values of the most recent piece of this type that has them (card 3 = a, owner 2026-12-09), the measurement's name when none; repeated lines show one number per part. |
| VA-D15 | **Try on recent pieces** (page-header text action ↔ "← Back to the drawing"): pick recent pieces of this type that have a drawing from the view's shot; "Try on N drawings" ("Uses the assistant · about ½¢ per drawing") places the view's lines on each exactly as a new piece would be (MC-VA3); results in a grid; clicking a line that landed wrong marks it; each mark gives "Fix on the example", which returns to the drawing with that line selected and tells the setup agent where it landed wrong. Nothing is written to the pieces' own drawings. Marks are kept while the page is open. |
| VA-D16 | **Sets** as designed: the Set select in the header; a banner while a set is active (its name, rule, counts of added / left out / changed on this view, "Sets are made in Shooting templates"); rows marked Added / Changed / Left out of this set; left-out lines ghosted and restorable; deleting a line in a set = leave it out of this set. |
| VA-D17 | **Assistant unavailable** (offline, no key, daily cap reached, 08A spending): everything works by hand — drawn lines go straight to "pick a measurement"; the reason shows in the canvas hint and in the assistant card; Try on recent pieces and Redraw example are disabled with the reason. |
| VA-D18 | **Keyboard:** ⌘Z undo; ⌫/Delete removes the selected line; Esc closes the topmost layer (menu, armed field, selection, dialog). |
| VA-D19 | **The old Dimensions section and line editor are removed** when the new pages land (their functions are all on Measurements and Views). Existing views open on the new page with their lines; a view with no example drawing shows the shot's example photo and offers "Make the example drawing (about 3¢)" or "Use a drawing from a recent piece" — never made by itself. |
| VA-D20 | **Who builds it** (owner 2026-12-09: "fable is good at building ui so we might want to use it for this"): the UI milestones (kit, shell, assistant container, the two pages) are implemented by **Claude Fable** (`implementer: fable`); the backend milestones (agent calls, the `example` rule, storage) by the runner's default. |

## 4. Mechanism contracts (to be deepened by the mechanism inventory)

### MC-VA1 — Example drawing
Input: the shot's example photo (template container's example, black and white). One style call exactly as a piece's
drawing (08D §6.3: house style, check, colour reduction, white cleared), stored as the view's example drawing (a file
by sha, like illustrations), with its alpha outline. Reuse: copy the chosen existing drawing's file and outline; no
call. Counted in AI spending like any style call. Failure → `failed` with the reason; no automatic retry.

### MC-VA2 — Setup call
One call per line turn through the gateway (08A §9 pattern), points model at **medium** effort. Input: the example
drawing (1024 px) with every confirmed line drawn and the line in question highlighted; the type's name; the type's
measurements (name, hint, single or list, sample value); the view's other lines (field, ends in words); the line's
history (earlier proposals, questions, answers). Strict output: `{state: proposed|question|unplaced, field | sum[],
kind, mode, ends: {a: {x, y, words}, b: {x, y, words}}, sentence, question?: {text, choices[2..3]}, add_field?}`.
Points snap (MC-VA4) after the answer. Cost shown nowhere per turn (≈ ½¢), counted in AI spending. Unavailable →
VA-D17.

### MC-VA3 — Example call (new pieces and Try on)
One call per drawing for all its `example` lines: input the view's example drawing with those lines drawn and named,
each end's words, and the new drawing; strict output per line `{name, found, a{x,y}, b{x,y}}` (the live test's schema).
Precedence unchanged: human > model > rule (MC-DI2). Not found → the line is unplaced and the card asks for points, as
today. Measured: M-VA2.

### MC-VA4 — Snapping
Deterministic, on the example drawing's alpha outline: an end within ~9 display px of an outline feature snaps to it —
the outline's top and bottom edges at that column, left and right edges at that row, the inner edges of solid parts
around an empty span (legs), the underside of a part above an opening (apron), the floor line (the outline's
bottom), and the joins of a `parts` answer when present. Holding ⌥ while dragging does not snap.

### MC-VA5 — The assistant container contract
`registerAssistant(page, {contextLabel, emptyText, pending: Item[], renderSubject(selection), renderBody(selection)})`;
the shell renders the folded or open state, the badge (count of pending items over all registered pages) and the pill
(the newest pending item); opening on a pill selects its item on its page. Pages unregister when left.

### MC-VA6 — Autosave and undo
Every mutation on a redesigned page is saved through the existing commands (guide store, settings file) and pushes a
snapshot on the page's undo stack; ⌘Z restores the previous snapshot through the same commands. A failed save shows in
`SaveStatus` and leaves the edit on screen for a retry.

## 5. Scope ladder (proposal for planning)
1. **VA1 kit and shell** (Fable): the kit components, `SettingsShell` + `SettingsNav` with every category (old pages
   inside), the Assistant container (no page registered yet), autosave/undo helpers.
2. **VA2 Measurements** (Fable): the page on the kit; the old Dimensions list removed.
3. **VA3 Views by hand** (Fable + default): example drawing (MC-VA1, reuse, states), drawing lines with snapping,
   fields, ends, Across/Outside, kinds, Fine placement, As published, sets, undo, unavailable mode, shot pickers with
   photos and the Drawing/Shot switch; the old line editor removed.
4. **VA4 The setup agent** (default + Fable): MC-VA2, the assistant registration of the Views page, questions, can't
   tell, add-field offer, the rule choice of VA-D12.
5. **VA5 Drawing by example** (default): the `example` rule and MC-VA3 for new pieces; Try on recent pieces.

## 6. Measurement ledger entries (proposed; enter chapter 14 on ratification)
- **M-VA1** Setup proposals accepted without change (target ≥ 70 % over the first 30 lines).
- **M-VA2** `example` lines landing right on new pieces (target ≥ 90 % without Place points over the first 50
  drawings; baseline: the live test).
- **M-VA3** Time to set up a new view, from New view to all lines confirmed (owner's sense: minutes, not a session).

## Changelog (this chapter; mirrored in chapter 16)
- **E20 (2026-12-09, draft).** From the owner's idea of a view-setup agent, the live test of drawing by example, the
  functional brief and the owner's Claude Design "View Setup" (Settings redesign part 1, Dimensions › Views, with the
  shared Settings kit). Owner adaptations: shot pickers show the shot's photo; the canvas can show the selected shot.
  UI by Fable.
- **E21 (2026-12-09, owner).** RATIFIED: cards 1 = yes, 2 = yes, 3 = a (VA-D2, VA-D4, VA-D14).
- **E23 (2026-12-10, owner).** A line's side can be "Beside the part" (08D §23): offered with the other sides on the
  Views page and proposed by the setup agent (VA-D11) for a line drawn on one part; Try on and As published show where it lands.

## ⚠ OWNER DECISIONS REQUIRED (0)
None open. Card 1 (the new shell for all of Settings now, old pages inside) = yes; card 2 (the assistant only on pages
that use it) = yes; card 3 (As published numbers from the most recent piece of the type, names when none) = a. Owner
2026-12-09, changelog E21.
