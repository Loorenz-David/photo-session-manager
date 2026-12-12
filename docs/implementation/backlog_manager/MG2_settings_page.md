# Backlog: MG2_settings_page (reviewer notes; none of them blocks)

- **MG2 reviewer r1 (note): the page keeps its own copy of the last Test connection answer and prefers it over the Mac's status.**
  - `ManagerPage.tsx` holds `tested` (set by `workTest`, cleared only by a key change or leaving the page) and shows it
    instead of `settings.status.connection`. `WorkService::test` already stores the answer and emits `work_changed`, so
    the copy is redundant today. Once MG3 lets the Mac change the connection by itself (a 401 while tracking →
    `key_refused`), the pill would keep saying `Connected` while the line under it says `Manager refused the key`.
  - Why it matters: a contradictory pill on the one page meant to explain why tracking stopped. Route: MG3 or MG5
    (drop the local copy, or clear it on `work_changed`); MG1's note on `tested` being lost on an App rebuild is the
    other half (keep it in `WorkRuntime`).
- **MG2 reviewer r1 (note): the switch's hint does not say what is missing when only "who's shooting" is.**
  - The switch needs `current` (a photographer picked in the header), mirroring `WorkService::save`. With photographers
    listed but nobody picked, the page still says `Needs a key, a photographer and a pause reason`, and nothing on the
    page points to the header. The plan's own try-out (steps 4 → 5) ran into exactly this.
  - Why it matters: the first-time setup stalls with every field visibly filled. Route: orchestrator / owner (either a
    hint that names the header pick, or the first photographer added becomes the one shooting; card 1 allows both).
- **MG2 reviewer r1 (note): a refused address or idle value is sent twice (Enter, then leaving the field).**
  - `SavedField` clears its in-flight marker when a save is refused, so the blur that follows Enter sends the same
    refused text again (two identical refusals, `Not saved` twice). Why it matters: small, one wasted call and a
    flicker. Route: a later touch of `features/manager/` (remember the last refused text as well).
- **MG2 reviewer r1 (note): the photographer rows are buttons that do nothing.** `ItemList` is given
  `selected={null} onSelect={() => undefined}`, so each name is a focusable button with no effect (only `Remove`
  acts). Why it matters: a keyboard or screen-reader user meets dead buttons. Route: an `ItemList` option for
  non-selectable rows when another page needs it.
- **MG2 reviewer r1 (note, plan lesson): the declared re-derivations missed `features/settings/__tests__/t1_settings_drawer.test.tsx`.**
  `t1_c5a` pins the Level 1 list too; the implementer added `'Manager'` after `'Pricing'` (same assertion, one more
  name) and disclosed it. Why it matters: the next plan that adds a Settings category should declare both files
  (`04_change_impact.md` now names both).
- **MG2 reviewer r1 (note): choosing "Nobody" in the header now switches time tracking off in one click.** MG1's
  note (`WorkService::save` saves `enabled = false` when `current` goes away) is reachable from the header since MG2:
  Nobody → a photographer leaves tracking off until the Settings switch is turned on again. Route: orchestrator before
  MG3 (as MG1's note says); the MG2 narrative tells the owner.
- **MG2 reviewer r1 (note): the page and the picker were never seen in the running app.** jsdom has no layout: the
  pill beside the title, the 148 px label column at 924 × 640 and the picker's place in both headers are unchecked.
  Route: the owner's try-out (narrative), or MG5 when the indicator joins the header.
