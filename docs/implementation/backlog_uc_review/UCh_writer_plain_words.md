# UCh_writer_plain_words — reviewer notes (r1, 2026-12-16, opus)

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

- **N1 — UCh·C6(c) is not met as written: the Santos rosewood example (C) has one post-check hit.** The owner's
  description, kept verbatim for C6(a), holds ", adding 52 cm" and ", bringing out", which the post-check's `, <-ing>`
  pattern flags. `uch_c6c_every_shipped_example_passes_its_own_post_check` asserts that one hit for example C instead of
  "no hit", and its comment cites "handoff card 1", which no handoff carries (the first implement session ended before
  its handoff; the resumed handoff says "Each example passes its own check" and lists 0 cards). The two plan rows cannot
  both hold. → owner card 1 in the review handoff; a one-line follow-up whichever way he answers.
- **N2 — the title formula still types "at most 70 characters" / "högst 70 tecken"** (`TITLE_FORMULA_EN/SV`, sent when
  the "send the title formula" switch is on, off by default). WL keeps lengths out of the instruction only; with the
  switch on and the title length changed in Settings, the request states two different title limits (the post-check
  uses the Settings one). → next writer phase: build the formula's number from `title_max` too.
- **N3 — N3 has an exception NA does not name:** a key this run wrote (`written`) is never treated as a research value.
  Sound (a text the writer just wrote is not research's value, and 08C §7A.3 says "research value"), but it is not
  recorded under Assumptions. → fold into NA's wording.
- **N4 — measurement keys come from the item type's base guide** (`DimensionGuideService::get(item_type)`), as the plan
  says, not the session's effective guide (`for_session`, which applies a line-set rule). A dimension that only a
  session's rule set adds is not a measurement key, so a question on it can still be asked. → D-R11 wording, if the
  owner uses rule sets that add dimensions.
- **N5 — "Notes for the publisher" is now in the photo-note stage's `note_fields` and the measuring rule-field list**
  (Assumption, outside the perimeter). Only key and label are sent, never the note's text, and research can never write
  it; but the photo-note model may tag observations to it. → exclude `local.*` keys from `note_fields` in a research
  phase if such tags show up in the writer's photo note.
