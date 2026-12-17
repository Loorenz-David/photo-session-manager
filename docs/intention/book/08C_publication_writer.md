# 08C — Publication writer (titles, descriptions, condition report, search texts)

**Status: RATIFIED** (owner David Loorenz, 2026-11-19: "we can implement it"; chapter 16 entry A22).
Shaper Claude. Branch `feature/agentic`.
This is the "publication assistant" that 08A §12 deferred to its own chapter. Evidence for the
writing rules: `docs/intention/evidence/publication_writer_research.md` (research 2026-11-18,
sources cited there).

## 1. Outcome

When the photographer has confirmed a session's photos and form and moves on to the next session,
Session Manager writes the item's texts in the background:
- the **title**
- the **description**
- the **condition report description**
- Shopify's **search title** and **search description**

Each text arrives in the AI review tab as a suggestion with its reasoning and the facts it used,
to Accept, Keep previous or Edit, like every research suggestion. The texts read like a careful
dealer's catalogue entry, not like AI. They contain only facts the form and the photos support,
and they follow search rules for this kind of product.

The writer **does not look at the photos**. Research already looks at them once, and from this
chapter on it also writes down what it saw (§4). The writer reads that note, so photos are
analysed once per item.

## 2. Hard constraints (added to H1–H8 and HA1–HA6, same standing)

| # | Constraint | Why |
|---|---|---|
| HW1 | The writer never overwrites a text that holds a `human` value or an accepted `ai` value, and never re-suggests a text the photographer cleared. The rules are 08B MC-A1's write table, applied to the writer's fields. **A24 (owner 2026-11-19):** on a deliberate request ("Write texts", an answer) the writer offers a new suggestion over such a text; the checked text is kept whole as its previous value until the photographer chooses (Accept, or Keep previous, which restores it exactly; §5, A24 amendment). | A checked text must stay checked. |
| HW2 | Every claim in a written text comes from a field the writer may see (§8) or from the product note (§4). A designer, model, maker, year or material absent from both is never written. | A false claim to a buyer. |
| HW3 | What the photographer decided in the research review is final. The writer and its safeguard never question it again (§6). | Owner 2026-11-18: "otherwise the user is denying twice". |
| HW4 | The writer sends no image to any provider by default. | Photos are analysed once (owner 2026-11-18). |
| HW5 | Texts never mention AI, the writing process or the shop's values. | Evidence §4: saying "AI" lowers purchase intent. |
| HW6 | Writer calls count toward the same day cap as research and are recorded in the same call record and export. | One budget, one record (08A §9, §10A). |
| HW7 | With no key, no network or no integration, everything else works as before. The writer does not run and says why. | H6, HA4. |

## 3. Grounding (what exists on `feature/agentic` at `9aed4c8`)

- **Research stages** (`crates/research/src/stages.rs`): stage 1 Observe looks at up to
  `observe_max_photos` Main photos and answers per field. Stage 6 Condition reads the condition
  photos per condition field. Neither keeps a free-text description of what it saw.
- **Matching listings:** stages 2–4 find, read and compare listing pages. Each read page is
  stored as a step with its URL and title, and stage 4 gives a Match / Similar / Different
  verdict. These titles are the "words buyers use" the writer recycles (§7).
- **Write rules:** 08B MC-A1 write table (`crates/research/src/rules/write_table.rs`). Product-group
  fields, rich text and the built-in title are never written by research. They are the writer's
  fields.
- **Review:** the AI review tab (A11, A18): Accept / Keep previous / Dismiss / Edit, reasoning,
  sources, Accept all. The review queue and "Next to review" (A19).
- **Settings pattern:** per-stage model and effort, language (English), cost caps, the price table
  (`crates/research/src/config.rs`). The provider adapter is OpenAI.
- **Shop fields on the work Mac:** `product.title`, `product.description`,
  `custom.condition_report_description` (the only condition text in use, owner 2026-11-18), and the
  condition choice fields (scratches, veneer damage, stability…) research fills in.
- **Not existing:** a product note, any writer code, Shopify SEO title/description support (the
  Shopify adapter writes no `seo` input today), an editable instruction.

## 4. The product note (research change)

Research's two photo looks each also return a short factual note:

- **Stage 1 (Main photos):** what the piece is, its form, construction, materials and visible
  details. Each observation is tagged with the field keys it bears on (e.g. "frame in a reddish
  wood with straight grain" → `custom.color_furniture`, material).
- **Stage 6 (condition photos):** per photo, the wear it shows and where, tagged with the condition
  field it bears on and the photo number.

The note is stored with the run's stage outputs. Its identity is the same photo identity the
stages already use (photo id and revision), so it is reused, not redone, when nothing changed.
Cost: a paragraph of extra output on calls that already happen, well under a cent per item.

**The photographer's review updates the note.** Each tagged observation is overridden by the
photographer's decision on its field: accepted, corrected, kept previous, dismissed or typed. The
writer sees the decision, marked as the owner's, not the original observation. Example: research
saw "oak", the photographer set Teak, so the note now says teak (owner's decision).

**Stale note:** if photos change after research looked (another Main photo, a recompose, other
condition photos), the writer shows "photos changed since they were looked at" and offers
"Look again" for stages 1 and 6 only. This is manual, consistent with A19.

## 5. Workflow

1. **Trigger (owner 2026-11-18):** the photographer finishes reviewing a session and presses
   "Next to review" (or leaves the session with AI review "All checked"). The writer queues for
   that session. A manual "Write texts" button in the Product tab also queues it. Nothing writes
   while research still runs on the session.
2. **Inputs:**
   - the fields the writer may see (§8), with their values and provenance
   - the product note with the owner's overrides
   - the titles of matching listings (stage 4 Match or Similar)
   - the writing guide (§7), the style examples, and the language
   - the photographer's answers to earlier questions, if any
3. **One call** returns, as structured output:
   - the five texts
   - per text, the facts used (field keys and note references) and a short reason
   - the safeguard findings (§6)
   - at most `writer.max_questions` questions
4. **Post-check** (deterministic, no model):
   - banned words and patterns
   - lengths
   - every damage field set must appear in the condition report
   - every designer, model, maker and year in a text must match a field

   On a hit, the writer regenerates once, naming the hits. On a second hit, the texts arrive
   flagged with what failed.
5. **Output:** suggestions in the AI review tab, written through the HW1 rules, each with its
   reasoning, facts used and the previous text. Questions and safeguard findings appear above
   them.
6. **Answers:** answering a question or a finding re-runs the write (text only, no photos), and the
   answer is kept as an owner decision on the item.

> **Amended 2026-11-19 (A24, owner: "perfect, we can build that"):** a **deliberate** request
> ("Write texts", or an answer) offers a new suggestion for every text it writes, even over a text the
> photographer accepted, typed or cleared. An accepted or typed text becomes the suggestion's
> previous value, kept whole, so **Keep previous** restores it exactly (still accepted, same reason
> and sources). A cleared field has no value to keep: the new text is a plain suggestion and
> **Clear** empties the field again. The same text as the current one is not offered, and the texts
> dismissed before are not consulted (the photographer is asking again). **Automatic** requests
> (step 1's "Next to review" and "All checked") keep HW1's refusals unchanged. A deliberate request
> that finds an automatic run still queued makes that run deliberate.

## 6. The safeguard (contradiction checker)

A guard against tired or hurried approvals. The checks are split by type from the start, each type
with its own setting **off / note / ask**. A note shows on the item; an ask is a question
that waits for an answer. Every finding records whether it was answered or dismissed, so a type
that annoys shows up in the counts.

| Type | Checks | Default |
|---|---|---|
| Field vs photos | an undecided field contradicts the product note | ask |
| Field vs field | e.g. seat height above total height; an era that cannot fit the designer | note |
| Field vs listings | a Match listing credits another designer or maker | note |
| Missing in text | a condition field marks damage but the condition text omits it (also the post-check) | ask |
| Text vs facts | a sentence claims what no field or note supports (also the post-check) | ask |

**Never re-raised (HW3):** a field the photographer accepted, corrected, kept or dismissed in
research review, or a question already answered. The safeguard looks only at undecided things:
- values typed by hand that research never looked at
- shop defaults
- imported values
- the writer's own sentences

The default modes are a starting point for the owner's experiments.

> **Amended 2026-12-01 (owner, changelog D28): fewer repeated questions.** Owner: "some times I get really good
> questions that prevent issues but some other times I get repetitive questions". The day's research export (19 runs,
> six chairs, nine questions): four of the answers were "it is" to "Condition.Dents/Chips (or Stains/Discoloration) is
> not in the condition report" while the report said "a small nick" and "discolouration"; the check matched only the
> field's own words in American spelling. Decided: (1) **Missing in text is the writer's job first:** a condition
> field the report seems to omit sends the report back to the writer once (like a length miss); only if it is still
> missing does it become a finding, and then a **note**, never a question (the default for Missing in text becomes
> note). (2) The check counts the field's usual words and their British spellings and near words (dent, chip, nick,
> ding; stain, discolouration, discoloration, colour change, fading; scratch, scuff, mark; crack, split; …) in both
> languages. (3) **One question per thing:** a field the owner already answered about is never asked again in a
> follow-up question, even when the answer was short or unclear; the writer uses the answer as given, in the cautious
> reading.

## 7. The writing guide (default, editable)

> **Amended 2026-11-19 (A23, owner):** the grade word, the stability sentence, the title formula and
> the dimensions line below are now **switches** in Settings → Writer, all **off** by default. With
> the grade switch off the writer never writes the grade words; Detailed condition only shapes the
> tone (owner: "yes we follow that for now", the company rule). The shipped instruction no longer asks
> for short paragraphs. Restoration: Damage details and the Restoration notes are the normal source;
> the "Restoration done" ticks stay as an optional extra (owner: "for now we use the damage details").

> **Amended 2026-11-20 (A29, owner correction brief of the 20 Nov test run):** the shipped guide
> now follows the owner's listing rules where they are not company-specific. **Title:** always singular
> (also for sets), designer or manufacturer + wood + type + one distinguishing detail; never a count,
> "set" or "pair", a country, years or measurements; names in normal name case even when a field stores
> them in capitals. **Description:** one single paragraph (the call returns it as one string, no longer
> as paragraphs), 40–100 words: a provenance sentence ("Designed by X for Y in Z during the W.", unknown
> parts left out, else "Made in Z during the W."), then materials with veneer and solid parts, the
> upholstery's type and colour for seating, and the restoration in natural words (never the field
> pasted; "completely restored", "fully restored", "full restoration" and "the whole piece" are banned
> words of the post-check); sets end with "Sold as a set of N."; no shapes, measurements rarely, at most
> one use sentence. **Condition report:** one or two customer sentences, at most 35 words, positives
> first, then the remaining marks in plain words; no photo numbers, sizes or internal notes; None and
> N/A fields left out. **Search title:** singular, unique, lowercase except names, never the shop's
> name. **Questions:** a field that looks wrong, contradicts another or is unclear is asked about
> rather than written around. The shipped examples are rewritten to match. The company's own wording
> (category keywords, price tiers, "price per set") stays in its importable settings file.
> **A title that is only the item's SKU** is a placeholder: the writer offers a title over it, also
> from an automatic request, and adopting a shop product records its title as the shop's.

The default guide (before A29) was the evidence file's §7, adapted. In short:
- **Instruction:** about 330 words. Plain catalogue register, only facts from fields and note,
  exact names, a fixed order, and what to write rather than what not to write. Evidence: few-shot
  examples and structure are the reliable levers; a ban list in the prompt alone is unproven.
- **Title formula** (≤70 characters): designer known, designer unknown, attributed, and Swedish
  variants, e.g. "Børge Mogensen J39 Chair in Beech for FDB Møbler, 1960s".
- **Description:** 60–120 words, in this order:
  1. identity
  2. form and materials
  3. what the workshop did
  4. at most one use sentence (owner 2026-11-19; may be removed later in the instruction)
  5. the dimensions line with seat height
- **Condition report:**
  - at most 45 words
  - opens with the grade word of the item's **Detailed condition** (`custom.detailed_condition`:
    Excellent / Very Good / Good / Worn; Swedish Utmärkt / Mycket gott / Gott / Slitet skick).
    Research already derives this field from the condition fields (08A, `rules/derived_condition.rs`)
    and the photographer confirms it in review, so no new field is needed. Then the restoration
  - each flaw with location, size and photo number
  - always states stability
- **Search title** ≤60 characters. **Search description** 120–155 characters.
- **Banned words and patterns** (English and Swedish) run as the post-check (§5.4), not only in the
  prompt.
- **Words from matching listings:** nouns only (canonical maker, model number, type words), once in
  the title and once in the description. Spelling variants are never written into visible text.
- **Style examples:** 3–5 per language, shown to the model as examples, never copied. They start
  from the evidence file's examples and the owner's own published texts edited to the guide (§12).

> **Amended 2026-12-01 (owner answers, changelog D28): the company's rules the writer follows without asking.**
> (1) **The photos show the piece as sold:** photos are always taken after restoration, so damage seen in the photos
> remains in the piece unless a field says it was repaired; the writer writes it as remaining and never asks whether
> it was repaired. (2) **New upholstery has no marks:** when Damage details says Reupholstered and Condition.Upholstery
> is None, the fabric is new; shading, texture, specks or fibres in the photos are the fabric's look, never a mark,
> and never asked about. (3) **"Completely restored" means the usual work was done:** small marks in the Condition
> fields or visible in the photos may remain; it is never a contradiction and never asked about (the text still
> never says "completely restored", §7 A29). (4) **Upholstery material:** until the owner adds a shop field for it, the
> writer decides the material from the photos and the product note itself (a smooth leather-like surface is
> leather, a woven one fabric, bouclé when it looks like bouclé) and does not ask (owner: "you can let him answer for
> now, in the future I will add the metafield for this"); when the field exists, the field wins. These rules are in
> the shipped instruction (English and Swedish); an owner who has not changed the instruction gets them.

## 7A. Plain words, fewer questions, the owner's notes, trusted texts (owner 2026-12-16, changelog E42, E41)

Owner after a work day: "it writes complex words and weird ways of describing items", "asking sometimes unnecessary
questions", and he wants to tell the writer what he found researching by hand without making a field. Evidence
`usage_2026-12-15.md` §Writer. Decided with the owner (2026-12-16):

1. **The lengths have one source.** The numbers the instruction states are built from the stored target lengths
   (never typed into the instruction text), and the length check uses the same numbers. Stored lengths still at the
   pre-A29 defaults (description 60–120, condition report 45) are upgraded to today's defaults (40–100, 35) once, the
   way WR3 upgraded the instruction; lengths the owner changed are kept. "With little to say, write less": the minimum
   is a target the retry never pads to with detail from the photo note.
2. **Plain buyer language** (shipped instruction, English and Swedish; an owner who has not edited the instruction
   gets it; an edited one is left alone and the narrative tells the owner what to add):
   - Write for a buyer, not a cataloguer: everyday words (top, legs, frame, shelf, drawer, door, leaves, seat, back,
     armrests), short sentences, one idea each.
   - Never name hardware, joints, undersides or hidden parts (screws, fasteners, pins, plates, blocks, runners, glides,
     rails, aprons, stretchers, dovetails, mounting, fixings) unless a field names them.
   - Never mention what is absent, what the fields record, what the owner answered, or the restoration as a list of
     remaining marks: remaining marks belong only in the condition report.
   - The photo note is used only to confirm what the piece is and its main features (drawers, shelves, doors, leaves,
     castors), never as a source of construction detail.
   - Built-in banned words added: comprises, incorporating, provides, allowing, retains, consistent with, traces of
     use, following the work, as part of the restoration, longitudinal, transverse, fastener(s), stretcher(s).
   - The shipped style examples are replaced by the owner's own shop texts (evidence §Writer), covering a stool or
     chair, a bookshelf or sideboard and a dining table with leaves.
3. **Defaults from the owner's answers** (shipped instruction; the safeguard never asks about them):
   - The item type as set is right (a table with castors stays a side or coffee table; "with castors" may be a title
     detail). Never ask about the item type.
   - Condition fields left at the shop's default value are the owner's assessment; dark lines are grain; debris,
     fixings and hidden supports are never damage.
   - "Outside extension": separate leaves stored outside the table, inserted in the centre; "Inside extension": leaves
     stored in the table. The quantity field wins over a photo showing one leaf fitted.
   - Values from research (country, years, wood) are taken as they are; when unsure, leave it out; never ask to
     confirm a research value.
   - Never ask about measurements.
   - **Kept:** when several chairs are photographed together and the quantity is empty, ask how many are sold (the
     owner: useful, he had forgotten the Quantity field).
   The safeguard filter enforces the never-ask rules in code (a question about the item type, a measurement key or a
   research value is dropped; a question without a field it is about is dropped; condition fields at their shop
   default count as decided for plain questions too).
4. **Notes for the publisher.** The Details step has a free-text box **Notes for the publisher** (an app-local field,
   `local.writer_note`, like `local.restoration`: never published, never researched, never sent to the shop; Mac only).
   The writer receives it as the owner's own research: it uses the names, model names and ways of naming the object it
   gives for the title and description; it wins over listings and the photo note; it is never copied verbatim and never
   asked about. The post-check accepts facts that come from the note. When the note changes after the texts were
   written, the writer block shows "Notes changed since the texts were written · Write texts"; nothing rewrites by
   itself.
5. **Trusted texts.** Settings › Writer gets the same "Doesn't need my approval" switch per text (title, description,
   condition report, SEO title, SEO description), with the same record (08A §7B). A text still carrying a post-check
   "Check:" note is low and always listed.

## 7B. A warmer voice, written again from the owner's own texts (owner 2026-12-17, changelog E47)

Owner after the second work day: the titles and descriptions "are too overly simple, they lack country, years, it lacks
color (this is a simple sell speech) … if it is more simple to redo the whole instruction then it is better so as to not
patch on top of something that is already broken". Evidence `usage_2026-12-17.md` §6. Decided:

1. **Trusted research values are facts.** A research suggestion whose field is trusted (08A §7B) is a fact the writer
   may state at any confidence, as an accepted one is; an untrusted, unchecked low suggestion stays out (WC2 otherwise
   unchanged). When a value the texts left out later becomes a fact (accepted or trusted), the writer block says
   "New facts since the texts were written · Write texts" (as §7A.4's note hint); nothing rewrites by itself.
2. **The shipped instruction is written again from scratch**, English and Swedish, around the owner's shop texts
   (the style examples of §7A.2, kept) instead of patched. It keeps every safety rule of §7A.2–3 (facts only, never
   guess, names as given, no hardware or hidden parts, nothing absent or internal, the remaining marks in the condition
   report, the never-ask rules, extension words, quantity, set wording) and lifts the bans that made the texts bare:
   - **A short selling paragraph, not a list:** the provenance sentence first whenever the country or the years are
     facts ("Designed by … for … in … during …", "Made in … during …"); then what the piece is in its wood, with its
     **colours** (the wood's tone, the upholstery's colour, a contrasting part) and the **shapes that give it
     character** (slim tapered legs, a softly rounded edge, splayed legs); then the restoration in the owner's words
     ("restored and refinished by our team"); then **one sentence of what it is good for** (where it fits, what it
     holds, how many it seats, how leaves extend it) whenever the facts give one, for a single piece too.
   - **Warm, never hype:** a few precise adjectives that a buyer can see in the photos (deep striped grain, warm teak,
     olive-green wool); never superlatives or empty praise (stunning, gorgeous, iconic, timeless, must-have,
     perfect); the banned words of §7A.2 stay.
   - **Title:** the title formula as before (A29: singular; designer or manufacturer, wood, type, one detail; never a
     country, decade, count or measurement), with the detail preferring a colour or a feature a buyer searches for
     ("with Green Woven Seat", "with Pull-Out Leaves").
   - Lengths, search title and search description as before (§7A.1); the search description names the country and
     decade when they are facts.
3. **Who gets it:** an owner who has not edited the instruction gets the new one (the stored text equal to any earlier
   shipped version is replaced once, as WR3 and §7A did); an edited one is left alone, and Settings › Writer shows
   "A new shipped instruction is available · Use it" (the old text kept among the earlier versions).
4. **Checked against the owner's texts:** the request built from each of the four shop texts' facts (evidence
   2026-12-15 §Writer) and from the 2026-12-17 items (evidence §6) is part of the try-out: a text with the country and
   years as facts opens with the provenance sentence, names the wood and a colour, and has one use sentence.

## 8. Settings (Settings → Writer)

- **Model and effort**, with the price table shared with research.
- **Instruction:** editable, with "Preview what is sent" (the exact request with an example item),
  earlier versions kept, and "Reset to default".
- **Fields the writer may see:** a checklist over the layout's fields. Default: all Details and
  Condition fields. Prices are excluded by default.
- **Style examples** per language, banned words (added to the built-in list), and target lengths.
- **Language:** English or Swedish, default English (owner 2026-11-18).
- **Safeguard:** one off/note/ask switch per type (§6); `writer.max_questions` (default 3).
- **Automatic writing** on "Next to review": on by default.
- **Built-in parts** (A23, 2026-11-19): four switches, all off by default: start the condition
  report with the grade word (post-check rule 8), always end it with a stability sentence (rule 9),
  send the built-in title formula, end the description with a dimensions line.
- **Export… / Import…** (A23): the writer settings (only the `writer` slot, without earlier
  instruction versions) saved to a JSON file and read back on another Mac; an import is validated
  as Save is and keeps the replaced instructions among the earlier versions.
- **The item** (A23): the writer also receives the item's type (the Shopify product type) and SKU.

## 9. Fields the writer writes

| Field | Shop target |
|---|---|
| `product.title` | product title (A29: and the URL handle, see below) |
| `product.description` | product body (HTML from paragraphs) |
| `custom.condition_report_description` | the existing metafield |
| `product.seo_title` (new) | Shopify product SEO title |
| `product.seo_description` (new) | Shopify product SEO description |

The two SEO fields are new built-in Product fields and need a publish step that writes Shopify's
`seo` input (owner 2026-11-18: yes). Every other field stays research's or the photographer's.

> **Amended 2026-11-20 (A29):** when the publisher changes a product's title and the product's URL
> handle is still the one Shopify made from the SKU (`ch2-201126`, or it with Shopify's `-N` suffix),
> the same `productUpdate` sets the handle made from the new title (`handle`, with
> `redirectNewHandle: true`, so the old address answers with a 301 redirect). A handle Shopify reports
> as taken is tried once more with `-<sku>` appended. A handle the owner customised is never changed,
> and nothing about handles happens on delete.

## 10. Where it lives

A second kind of run inside the research engine (`writer` next to `research`). It reuses:
- the job queue
- the run, step and call record
- the cost and day cap
- the provider gateway and secrets
- export and replay

It is the same service-ready shape as 08A §4. The planner may split it into its own crate behind
the same ports if the research crate grows too large. That is a planning decision, not an
intention change.

## 11. Observability

The writer's run appears in the research panel as its own block: inputs used (fields, note,
listing titles), the reasoning per text, post-check hits and regenerations, findings, questions,
cost. It is exported with Export research.

A24 (2026-11-19, owner: "it is hard to tell if the publisher is working on it"):
- the session's row and the session header show "Writing texts…" while a writer run waits or
  writes, and "Writing failed" after a failed one;
- a toast when a run the app saw writing ends: "Texts ready for <SKU> — see AI review", or the
  failure (never for a run already over when the app opened);
- AI review: a failed run says why, with **Try again**; a finished run lists each requested text it
  did not offer and why, in plain words;
- the research panel's Writer block opens with "Last written: <time> · finished / failed /
  stopped".

## 12. Scope ladder

**Must ship:**
- the product note (§4) with owner overrides
- the writer run (§5) with post-check
- the five texts
- review integration
- questions and the safeguard types
- the settings in §8
- the two SEO fields and their publish step
- the panel and export

**Only if cheap:**
- per-text "Write again"
- a word-level comparison against the previous text in review

**Deferred (owner 2026-11-18 or later):**
- learning from the owner's edits (record, show, suggest instruction changes)
- Google Search Console and DataForSEO keyword sources
- Google Merchant Center feed (`structured_title` disclosure)
- per-item-type instructions
- batch writing for many items
- sending one photo to the writer

**Non-goals:** fine-tuning; AI-text detectors or "humanizer" rewrites (evidence §4: unsupported);
the writer changing any non-text field.

## 13. ⚠ OWNER DECISIONS REQUIRED (0 open)

**Answered 2026-11-19:**
- **"Attributed to"** is allowed when the designer field marks the attribution as uncertain.
- **Era:** the writer uses the item's era field as it stands.
- **Restoration** becomes fixed choices: sanded, oiled, lacquered, new foam, webbing, papercord,
  fabric, and others to be listed in planning. The writer states them exactly. The free-text
  Restoration field stays for anything extra.
- **Search texts:** yes to the shop name in the search title when it fits within 60 characters,
  and yes to "Ships from Sweden" in the search description when it fits.
- **Style examples:** start from the evidence file's examples. The owner tunes them once the
  writer runs and compares the results with the manager.
- **Provider:** the same provider as research, one key. Models and effort are tested for the best
  result.

- **Grade word:** yes. It comes from the existing Detailed condition field (owner 2026-11-19), so
  there is no new field.
- **Use sentence:** at most one per description. The owner may remove it later through the
  instruction.

## Shaping changelog

1. 2026-11-18: draft from the owner's brief:
   - texts: title, description, condition report; more fields later
   - inputs: evidence fields and photos, with photos analysed once by research
   - not AI-sounding, and search-aware, starting from matching-listing words
   - settings: model, effort, instruction, visible fields
   - reasoning shown; questions as a typed safeguard
   - language setting, English default
   - trigger after review on moving to the next session
   - SEO fields yes; condition text only in "Condition Report Description"
   - review decisions final (HW3); learning from edits deferred

   Research: `evidence/publication_writer_research.md`.
2. 2026-11-19: owner answers to §13 decisions 2, 3, 4, 6, 7 and 8. Decisions 1 (grade word) and 5
   (use sentence) were re-explained and are still open.
3. 2026-11-19: decision 1 answered: the grade word comes from the existing Detailed condition
   field. Decision 5 answered: at most one use sentence. No decisions are open, so the chapter is
   ready for ratification.
4. 2026-11-19: RATIFIED by the owner.
5. 2026-11-19 (A23): owner correction from the company's listing rules: grade word off (now a
   switch), stability sentence, title formula and dimensions line switches; item type and SKU sent
   to the writer; settings export and import; Damage details as the normal restoration source.
6. 2026-11-19 (A24): owner correction: deliberate requests offer new texts over reviewed ones
   (Keep previous restores them exactly); the writer's state shows on the session, in toasts, in AI
   review and in the research panel.
