# Live test: drawing lines by example (2026-12-09, orchestrator, owner-approved)

Question: can the points model find, on a NEW drawing, the measured ends of the lines the owner drew on an EXAMPLE
drawing of the same kind of piece? (Basis for the view-setup assistant, chapter 08E draft; today the spots call gets
text names per end, 08D MC-DI4.)

Set-up (`tools/spikes/view_assistant/`): four target drawings made with the app's house style (`STYLE_INSTRUCTION`,
gpt-image-2, quality low) from owner photos (sheet crops of 08D_live_sheet_1/2: an extended table side-on, a table at
3/4, a sideboard, a cabinet). Examples: the owner's "Flat front" table drawing with its lines (Width 126.8, Leg gap
109, Height 75.5; screenshot 2026-12-09 15.58.39) for the two tables; the chest front drawing (Width 90, Leg gap 71,
Height 81) for the sideboard and the cabinet (another item type: does it carry over?). One Responses call per target,
gpt-6.1-terra, strict schema `{lines:[{name, found, a{x,y}, b{x,y}}]}`, the two images + the line names; efforts low and
medium. Sheet: `design/08E_example_transfer_sheet.png`.

Result: 24 of 24 lines found. By eye:
- Width: right ends on all eight (at 3/4 it follows the front edge). Low effort put the cabinet's width at mid-height
  (still the sides of the body; the number is the field's, position only matters for layout).
- Height: right top and floor on all eight.
- Leg gap: plausible on all eight but the height and the pair of legs vary (apron level vs. feet; front vs. back legs
  on the table). This is exactly the ambiguity the assistant must settle by asking or by the owner's drawn line.
- Medium is a little steadier than low (cabinet width at the top; table gap at the feet). ≈ 2.3–2.5k input and
  190–350 output tokens per drawing (≈ $0.003–0.005).
Not tested: the assistant's set-up conversation; Across placement; the owner's own example picture (the template's
black-and-white example photo) as the example instead of a drawing.
