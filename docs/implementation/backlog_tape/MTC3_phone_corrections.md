# MTC3_phone_corrections — reviewer notes (non-blocking)

Notes never block (flow §5). Each: what, why it matters, where it should land.

## Review r1 (opus, 2026-12-12)

- **N1 · The Mac popup's lane carries no request id (MTC3·C3(c) "with a request id").** `measuring_choose`, `measuring_type`
  and the other measuring commands take no `request_id`, and the plan rules out backend changes, so `sendRunAction`
  (`features/measuring/runAction.ts`) drops the lane's id and `mtc3_c3c_…` asserts the calls without one. Nothing a user
  or integration sees changes today: the Mac never resends a command (IA5 (c)). Why it matters: the plan row and the
  "no backend" rule contradict each other, and the instant standard (`05_working` step 1) expects the Rust command to go
  through `psm_integrations::instant` with an id. Destination: the orchestrator (plan lesson) — a later tidy-up that puts
  the six measuring commands through `instant::act_on` with subject `measuring:<run>`, bindings regenerated, full §7.3 gate.
- **N2 · Two quick phone actions can reach the Mac in the opposite order.** `useRunLane` sends each action at once
  (Assumption 1, forced by C3(a) "exactly one call each" while the first POST never answers). A typed value on the last
  step and an immediate tap on another row are two HTTP requests in flight at once. If the choose is handled first,
  the Mac chooses the row, then the type re-chooses its own step, writes it and moves on from there (to Done when it was
  the last step). The phone predicted the tapped row, so the card jumps when the answer comes. Why it matters: the
  owner's try-out step 2 ("type a value and tap the next row") is exactly this pair. It is rare on a local network, and
  it is not a lost value (the write still lands). Destination: owner/orchestrator, if it is seen in use. Fix: hold a
  `choose`/`done` behind an unanswered `type` of the same run only, or have the Mac order requests by request-id sequence.
- **N3 · The phone's frame can still be blank in MTC2 N3's three cases.** Blank while the drawings read loads, blank when
  the read fails (`views = []`), and blank for a step without a line when no view has a drawing. `drawingTarget` returns
  `null` there, and `PhoneDrawing` draws neither an image nor `NO_DRAWING`. The phone copied the Mac's rule. Why it
  matters: 10I §Corrections 2 says "never an empty square". Destination: the same tidy-up as MTC2 N3 (both screens, plus
  MTC1 N3 in the backend).
- **N4 · Rules written twice.** `anyMeasured` is in `phone/components/PropertiesPage.tsx` and `features/measuring/TapeMenu.tsx`.
  `lib/measuring/drawing.ts` `drawingTarget` copies `StepDrawing`'s private `targetOf` (Assumption 7). `sendRunAction`
  exists on each screen. The old `zoomTo` stays in `zoom.ts`, used only by `mt2_helpers.test.ts` (Assumption 8). Why it
  matters: a rule change made in one copy leaves the other screen behind (the guide's 04 entry names `run.ts` but not
  these). Destination: a tidy-up; have `StepDrawing` and `TapeMenu` import the shared ones, then drop `zoomTo`.
- **N5 · The Mac's Start over entry reads the stored run, not the lane's prediction.** `TapeMenu` sits in the popup header,
  outside `DimensionsStep`'s lane, so after the first predicted value on an empty run "Start over…" stays greyed until the
  Mac answers. Back in the popup header is a direct command, not predicted (Assumption 9). The delay is milliseconds and
  the book's §Corrections 7 does not list Back. Destination: none needed; with the lane, publish the shown run
  (`05_working` rule 7, `publishShown`) if more header parts need it.
- **N6 · `cr30_read_guard.test.ts` cannot "stay green unchanged" (master plan §3 Read guard).** Its phone READ / ON_DEMAND
  lists are literal, so retiring `measuringDrawingUrl` / `measuringLines` (MTC1's routes) had to edit them. The edit is
  correct, and it is declared. Four production files outside U1's Files list (`TapeDrawer.tsx`, `CountQuestion.tsx`,
  `TapeMenu.tsx`, `readGuard.ts`) and `master_plan_tape.md` §4.14 are declared deviations, each minimal. Destination:
  orchestrator (plan lesson: name `readGuard.ts`, the read-guard test and the drawer in a phone plan's Files list).
- **N7 · The C2 test's question already carries a known count.** `mtc3_c2_…` asks with `count: 2` (a step whose count is
  known does not normally ask) and lets the fake Mac's answer place the card. The real case (unknown count, prefilled from
  the stored list) is not in the suite. The reviewer ran it as a scratch variation with the POST held, and it passed.
  Variation 1: OK on a prefilled 2 with two stored entries moved the card to the next step at once. Variation 2: OK on 3
  with an empty list opened "Extensions 1" with rows 2 and 3 at once. Why it matters: little. The row's outcome is
  checked, and the prediction path is shared with C3. Destination: none (recorded so a later reviewer does not redo it).
- **N8 · At the start of a run every phone row says "Not measured"** (MTC2 N2 carried to the phone). The mark follows
  `measured = false`, so a fresh run marks every row but the card. Destination: the owner, via the narrative.
