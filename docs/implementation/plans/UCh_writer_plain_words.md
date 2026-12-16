---
phase: UCh_writer_plain_words
title: Usage corrections UC15–UC17 — the writer's lengths come from one source (stored lengths upgraded once, the minimum never padded); plain buyer words, new banned words and the owner's shop texts as examples in the shipped instruction; the never-ask rules in the safeguard filter; "Notes for the publisher" (app-local, Mac only) sent to the writer as the owner's research, with a "Notes changed" hint
difficulty: normal
projection: no
depends_on: [UCg_tape_attends]
blocked_on: none
---
# UCh — The writer in plain words (book `08C` §7A.1–7A.4; E42; corrections UC15–UC17)

**Tracker:** APPROVED (2026-12-16, opus, review r1: APPROVED_WITH_NOTES — 39 rows read at their boundaries; review-mode checks green; H1–H8 hold; C6(c) example C carries one pattern hit, owner card 1; notes N1–N5 in the lane backlog)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of `plans/UCg_tape_attends.md`.)

## Goal
The writer states its target lengths from the stored `Lengths` (never typed in the instruction) and the post-check uses
the same numbers; stored lengths still at the pre-A29 defaults are upgraded once (60–120 → 40–100, 45 → 35) and a
description below its minimum is no longer a hit, so the retry never pads. The **shipped** instruction (English and
Swedish) asks for plain buyer words, carries the owner's defaults (item type is right, shop-default condition values are
his assessment, extension words, research values as they are, never ask about measurements, ask how many when the
quantity is empty), and its style examples are the owner's three shop texts; the built-in banned list gains the book's
15 entries. The safeguard filter drops what must never be asked (N1–N4). The Details step gets **Notes for the
publisher** (`local.writer_note`, app-local, never published, never researched), sent to the writer as `owner_note`,
accepted as facts by the post-check, and the writer block shows "Notes changed since the texts were written · Write
texts" when it changed after the texts were written.
**Not here:** trusted texts (`writer.trusted_keys`, 08C §7A.5: UCi, UCj); an owner-edited instruction (never changed:
the narrative lists what the owner should add by hand, D-R8); the research agent; the phone (the note is Mac only).

## How to work this plan (flow.md §10, master_plan_uc_review.md §3)
One runner phase of 3 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `UCh·C<n>(<row>)`. Tests are named after their row (`uch_c3a_<slug>`).
- **Open details:** book `08C` §7A.1–7A.4 (verbatim), §6 (safeguard, WC6 rules), §7 (post-check), §8 (settings), WR3
  (the earlier upgrade); `master_plan_uc_review.md` §4.3 (names), §5 WL, WU, NA, NC, §6 D-R7–D-R11; `master_plan_writer.md`
  (the writer's names); then the smallest option. Record each under **Assumptions** in the Review log.
- **Declared re-derivations** (master plan §8; listed in the handoff with old and new outcome):
  `crates/research/src/writer/config.rs` `cr17_c14a_missing_in_text_is_a_note_by_default` (`WRITER_DEFAULTS_VERSION == 1`
  → `== 2`); `crates/research/src/writer/postcheck.rs` `w2_c5b_description_length_in_words` (`at(39) == [Length]` →
  `at(39) == []`; `at(101)` unchanged); tests pinning a sentence of the shipped instruction or a shipped example that the
  book replaced (`postcheck.rs` tests over `EXAMPLES_EN`/`EXAMPLES_SV` ~1429/1443, `run.rs` ~1381,
  `crates/research/tests/engine/defaults.rs`, `w2_writer_writes.rs` ~200 if its prefix assertion breaks) — each
  re-derived to the new text, listed one by one. Any `ALWAYS_PRESENT` count assertion (3 → 4) likewise.
- **Must stay green unchanged:** `crates/research/tests/engine/cr34_lengths.rs` (the length rule itself) except a row
  that asserts the description minimum as a hit (declared if so); `w2_safeguard.rs` rows 1–6; every `research::w5_*`,
  `research::w6_restoration` row (publishing and `local.restoration` unchanged).
- **Never in the suite:** OpenAI, SerpApi, Shopify. The writer's model answers are the engine harness's scripted answers
  (`crates/research/tests/engine/harness.rs`); publishing uses the fake shop.
- **Test homes:** C1, C3–C6 unit tests in `crates/research/src/writer/defaults.rs`, `config.rs`, `postcheck.rs`; C2,
  C4(b), C8, C10 in `crates/research/tests/engine/uch_writer.rs` (new; `main.rs` gains it); C7 unit tests in
  `crates/research/src/writer/safeguard.rs`; C9, C11(a), C11(b) in `crates/testkit/tests/suite/research/uch_writer_note.rs`
  (new; `research/mod.rs` gains it); C11(c) in `apps/desktop/src/features/form/__tests__/uch_note_hint.test.tsx` (new).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Lengths from one source, the upgrade, never pad, banned words, the new shipped instruction and examples | 6 | 22 | yes (research) |
| U2 | The never-ask rules in the filter and their inputs | 2 | 8 | yes (research) |
| U3 | Notes for the publisher: the field, the writer input, the post-check facts, "Notes changed", the Mac hint, guide | 3 | 9 | yes (core, research, desktop, testkit, guide) |
| **Total** | | **11** | **39** | |

## Read first (whole milestone)
- Book `08C_publication_writer.md` §6, §7, §7A, §8, §9; `08A` §2 (`local.*` fields); changelog E42.
- `master_plan_uc_review.md` §3, §4.3, §5 WL, WU, NA, NC, §6, §8.
- Evidence: `docs/intention/evidence/usage_2026-12-15.md` §Writer (E42): the length failures, the padding words, the 33
  questions by kind, the owner's shop texts (the first three are the stool, the bookshelf and the Santos rosewood
  table; the fourth is shortened with "…" in the evidence and is not used as an example).
- Code: `crates/research/src/writer/defaults.rs` (`INSTRUCTION_EN` 17, `INSTRUCTION_EN_V0` 93, `INSTRUCTION_SV` 157,
  `INSTRUCTION_SV_V0` 229, `EXAMPLES_EN` 353, `EXAMPLES_SV` 431, `instruction`, `examples`);
  `crates/research/src/writer/config.rs` (`Lengths`, `WriterSettings`, `WRITER_DEFAULTS_VERSION` 31, `from_slot` ~313);
  `crates/research/src/writer/run.rs` (`instructions_text` 432, `request_of`, `check_context` 617, the retry, the
  `FilterInput` construction ~1287, `run.input_snapshot`); `crates/research/src/writer/postcheck.rs` (`HitCode`,
  `BANNED_WORDS`, `BANNED_PHRASES`, `length` 357, the facts rules ~632); `crates/research/src/writer/safeguard.rs`
  (`Candidate`, `KeyState`, `FilterInput`, `filter` 183, `Mode`); `crates/research/src/writer/note.rs` (`Decision`,
  `decision()`); `crates/research/src/writer/input.rs` (`InputParts` 351, `assemble`, `visible_keys`, `text_keys`,
  `item_of`); `crates/research/src/writer/api.rs` (`WriterStatus` 87); `crates/research/src/rules/write_table.rs`
  (`never_written` 31); `crates/core/src/services/attributes.rs` (`LOCAL_RESTORATION` 43, `ALWAYS_PRESENT` 65,
  `builtin_definitions`); `crates/core/src/services/dimension_guide.rs` (`get` 415);
  `apps/desktop/src-tauri/src/commands/writer.rs` (`WriterStatusDto` 237); `apps/desktop/src/features/form/
  WriterBlock.tsx`, `ProductNote.tsx` (its "Photos changed since they were looked at" hint is the pattern).

## What planning found (verified 2026-12-16, HEAD `bbd5adc9`)
- The shipped `INSTRUCTION_EN` types the lengths ("40 to 100 words", "at most 35 words", "At most 70 characters", the
  search lengths); `Lengths` defaults agree, but stored slots kept 60–120 / 45 because WR3 upgraded only the
  instruction. The post-check's `length` rule reads the stored `Lengths`, hence 60 of 96 first tries failing.
- `postcheck::length` makes a description below `description_min_words` a hit; the retry then pads.
- The writer has no item-type field: the item's type reaches it as input `item.type` (`item_of`), so a question about
  the type names no layout key — N1 drops it.
- Every Details field is visible to the writer by default (`visible_keys`), so `local.writer_note` would be sent as a
  field unless left out; `check_context` builds the facts the Names/Years/Models rules accept from fields marked as facts
  and the photo note, so the note's names would be hits unless they join the facts.
- A writer run keeps its assembled input in `input_snapshot`, so "Notes changed" compares with the note the texts were
  written from, without a new column.

## Unit 1 — Lengths, never pad, banned words, the shipped texts

**Unit id:** `UCh·U1` · **Rows:** UCh·C1–C6 · **Changes app files:** yes

### Goal
WL, WU and D-R7 in code; the shipped instruction and examples per `08C` §7A.2–7A.3.

### Files
Edited: `crates/research/src/writer/defaults.rs`, `crates/research/src/writer/config.rs`, `crates/research/src/writer/
run.rs` (`instructions_text`), `crates/research/src/writer/postcheck.rs`; new `crates/research/tests/engine/uch_writer.rs`,
`crates/research/tests/engine/main.rs`; the declared re-derivations.

### Core mechanisms (the only place unit tests are allowed)
- `defaults::lengths_text` (WL) — C1. `WriterSettings::from_slot` upgrade (WU) — C3. `postcheck::length` (D-R7) — C4(a).
  The banned lists — C5. The shipped texts — C6.

### Ordered tasks
1. Freeze the current shipped texts as `INSTRUCTION_EN_V1` / `INSTRUCTION_SV_V1` (byte-equal copies, doc line "shipped
   2026-11 … 2026-12-16, WR3 target").
2. `lengths_text(lengths, language)` per WL (English and Swedish wording; the "with little to say, write less; never
   fill up with detail from the photo note" sentence).
3. Rewrite `INSTRUCTION_EN` / `INSTRUCTION_SV`: no length numbers; the plain-buyer paragraph (08C §7A.2 bullets 1–4, as
   instructions to the model); the owner's defaults (§7A.3 bullets, including the kept quantity question); the notes
   paragraph (§7A.4: "the owner's notes are his own research; use their names and ways of naming; they win over listings
   and the photo note; never copy them verbatim"). Keep every other rule the shipped text has (title formula switch,
   condition report rules, restoration phrases).
4. `instructions_text`: instruction (stored or shipped) + `lengths_text(&settings.lengths, language)` + the switch
   sentences as today.
5. `WRITER_DEFAULTS_VERSION = 2`; `from_slot` per WU.
6. `postcheck`: banned additions (appended, master plan §4.3); `length`: no hit below the description minimum.
7. `EXAMPLES_EN` = the owner's three texts as descriptions (verbatim from the evidence), each with a title, condition
   report and search texts composed from the description's facts by the guide's rules; `EXAMPLES_SV` = their Swedish
   versions (3 entries; D-R9). Each example must pass the post-check of its own language (C6(c)).

### Criteria (6 criteria, 22 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCh·C1(a) | `lengths_text` (unit) | `Lengths::default()`, `"en"` | contains `70 characters`, `40 to 100 words`, `35 words`, `60 characters`, `120 to 155 characters`, and the never-fill sentence | 08C §7A.1 "built from the stored target lengths" |
| UCh·C1(b) | `lengths_text` (unit) | lengths 80 / 50–90 / 30 / 55 / 110–150, `"en"` | contains `80 characters`, `50 to 90 words`, `30 words`, `55 characters`, `110 to 150 characters`; none of `70`, `40 to 100`, `35 words` | WL |
| UCh·C1(c) | `lengths_text` (unit) | `Lengths::default()`, `"sv"` | Swedish text holding the same numbers (`70`, `40`, `100`, `35`, `60`, `120`, `155`) | WL (both languages) |
| UCh·C1(d) | `defaults` (unit) | `INSTRUCTION_EN`, `INSTRUCTION_SV` | neither matches `(?i)\d+\s*(to\s*\d+\s*)?(words\|characters\|ord\|tecken)` | 08C §7A.1 "never typed into the instruction text" |
| UCh·C2(a) | the writer request (`request_of`; engine harness, `uch_writer.rs`) | default settings | `instructions` = `INSTRUCTION_EN` + `lengths_text(&Lengths::default(), "en")` + the switch sentences, in that order | WL |
| UCh·C2(b) | the same | an owner-edited instruction `"Write short."` | `instructions` starts with `"Write short."` (unchanged) and contains `lengths_text(…)` | D-R8 |
| UCh·C2(c) | a writer run (engine harness) | stored lengths description 50–90; the scripted answer's description has 95 words | the post-check reports `description: 95 words` as a `Length` hit (the bound the request stated) | 08C §7A.1 "the length check uses the same numbers" |
| UCh·C3(a) | `WriterSettings::from_slot` (unit) | slot `defaults_version: 1`, description 60–120, condition 45, instruction `None` | description 40–100, condition 35, `defaults_version == 2`; other lengths unchanged | 08C §7A.1 "upgraded … once"; WU |
| UCh·C3(b) | the same | version 1; description 60–120; condition 50 | description 40–100; condition 50 (kept) | WU (each independently) |
| UCh·C3(c) | the same | version 1; description 70–110; condition 45 | description 70–110 (kept); condition 35 | WU |
| UCh·C3(d) | the same | version 1; instruction = `INSTRUCTION_EN_V1` + `"\n  "`; then (another slot) instruction `"My own words"` | first → `instruction == None`; second → `"My own words"` kept | WU (4); 08C §7A.2 "an edited one is left alone" |
| UCh·C3(e) | the same | slot `defaults_version: 2`, description 60–120, condition 45 | read as stored (60–120, 45) | WU "a slot at 2 is read as stored" |
| UCh·C4(a) | `postcheck` (unit) | descriptions of 12, 39 and 101 words with default lengths | 12 → no `Length`; 39 → no `Length`; 101 → `[Length]` | D-R7; 08C §7A.1 "never pads" |
| UCh·C4(b) | a writer run (engine harness) | the scripted first answer: a 25-word description with no other hit | exactly one write call (no retry); the description is offered as written | D-R7 |
| UCh·C5(a) | `postcheck` (unit) | a description containing each new word once (`comprises`, `incorporating`, `provides`, `allowing`, `retains`, `longitudinal`, `transverse`, `fastener`, `fasteners`, `stretcher`, `stretchers`), one per case | each → a `Banned` hit naming that word | 08C §7A.2 banned list |
| UCh·C5(b) | the same | each new phrase (`consistent with`, `traces of use`, `following the work`, `as part of the restoration`), and `Traces Of Use` | each → a `Banned` hit (case ignored) | 08C §7A.2 |
| UCh·C5(c) | the same | `BANNED_WORDS.len()`, `BANNED_PHRASES.len()` | 44, 22 | master plan §4.3 |
| UCh·C6(a) | `defaults` (unit) | `EXAMPLES_EN` | 3 examples; their descriptions equal, verbatim, the evidence's stool, bookshelf and Santos rosewood texts in that order | 08C §7A.2 "replaced by the owner's own shop texts" |
| UCh·C6(b) | the same | `EXAMPLES_SV` | 3 examples | D-R9 |
| UCh·C6(c) | `postcheck` over each shipped example (unit) | every part of every `EXAMPLES_EN` / `EXAMPLES_SV` example checked with default lengths and the example's own facts | no hit | 08C §7A.2 (examples obey the rules they teach) |
| UCh·C6(d) | `defaults` (unit) | `INSTRUCTION_EN` | contains the sentences `Write for a buyer`, `Never ask about the item type`, `Never ask about measurements`, `Outside extension`, `Inside extension`, and the quantity sentence; `INSTRUCTION_EN_V1` contains `40 to 100 words` | 08C §7A.2, §7A.3 |
| UCh·C6(e) | `defaults` (unit) | `INSTRUCTION_SV` | contains the Swedish equivalents of the C6(d) sentences (the implementer lists them in the test) and no English sentence of C6(d) | 08C §7A.2 "English and Swedish" |

### Unit test commands
`cargo test -p psm-research --lib writer::` · `cargo test -p psm-research --test engine uch_` ·
`cargo test -p psm-research --test engine` (whole engine: re-derive only the declared rows)

## Unit 2 — The never-ask rules

**Unit id:** `UCh·U2` · **Rows:** UCh·C7–C8 · **Changes app files:** yes

### Goal
`filter` drops N1–N4 candidates (NA); the run passes the measurement and condition keys.

### Files
Edited: `crates/research/src/writer/safeguard.rs` (`FilterInput` fields, rules N1–N4), `crates/research/src/writer/
run.rs` (the `FilterInput` construction: `measurement_keys` from `DimensionGuideService::get(item_type)` dimensions'
field keys, `condition_keys` from the layout's Condition step), every other `FilterInput` literal (tests: `&[]`),
`crates/research/tests/engine/uch_writer.rs`.

### Core mechanisms
- `safeguard::filter` N1–N4 — C7.

### Ordered tasks
1. `FilterInput.measurement_keys`, `condition_keys`; N1–N4 after rule 5a, before the cap, per NA; dropped candidates are
   not stored and not counted (they never reach `kept`).
2. Wire the two key lists in `run.rs`; an item type with no guide → `measurement_keys` empty.

### Criteria (2 criteria, 8 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCh·C7(a) | `filter` (unit) | a plain question (`finding_type None`) with `keys` none in the layout and `text_field ""` ("Is this a side table?") | not in `stored`; not in `dropped_questions` | 08C §7A.3 "a question without a field it is about is dropped", "never ask about the item type"; N1 |
| UCh·C7(b) | the same | `measurement_keys = ["dims.width"]`; a plain question on `dims.width`; a finding in mode `ask` on it; the same finding type set to `note` | the first two dropped; the note kept | 08C §7A.3 "never ask about measurements"; N2; D-R10 |
| UCh·C7(c) | the same | a plain question on `country` whose state decision is `Unchecked(Low)`; another on `wood` at `Accepted`; another on `designer` at `Typed` | `country` and `wood` dropped; `designer` kept | 08C §7A.3 "never ask to confirm a research value"; N3 (the owner's useful designer question) |
| UCh·C7(d) | the same | `condition_keys = ["condition.stains"]`; a plain question on it at `ShopDefault`; then at `Typed` | dropped; kept | 08C §7A.3 "condition fields at their shop default count as decided"; N4 |
| UCh·C7(e) | the same | a plain question on `product.quantity` at `Empty` ("How many chairs are sold?") | kept | 08C §7A.3 "Kept: … ask how many are sold" |
| UCh·C7(f) | the same | `max_questions 1`; candidates: an N1 question, then a quantity question | `stored` = the quantity question only; `dropped_questions` empty | NA "not counted against `max_questions`" |
| UCh·C8(a) | a writer run (engine harness; an item type whose guide has dimension `width` on field `dims.width`) | the scripted answer asks: about the item type (no field), about `dims.width`, about a research value `country`, about the empty quantity | stored questions = the quantity one only | 08C §7A.3; NA wiring |
| UCh·C8(b) | the same, an item type with no guide | a question on `dims.width` (a layout key, a typed value) | stored (no measurement keys for that type) | D-R11 |

### Unit test commands
`cargo test -p psm-research --lib writer::safeguard` · `cargo test -p psm-research --test engine uch_` ·
`cargo test -p psm-research --test engine w2_safeguard`

## Unit 3 — Notes for the publisher

**Unit id:** `UCh·U3` · **Rows:** UCh·C9–C11 · **Changes app files:** yes

### Goal
The app-local note exists on the Details step of every form, is never published or researched, reaches the writer as
`owner_note` and as facts, and a changed note shows the hint.

### Files
Edited: `crates/core/src/services/attributes.rs` (`LOCAL_WRITER_NOTE`, its built-in definition, `ALWAYS_PRESENT`),
`crates/research/src/rules/write_table.rs` (`never_written`), `crates/research/src/writer/input.rs` (`owner_note` part;
`visible_keys` leaves the key out), `crates/research/src/writer/run.rs` (`check_context` facts; the input part),
`crates/research/src/writer/api.rs` (`WriterStatus.note_changed`), `apps/desktop/src-tauri/src/commands/writer.rs`
(`WriterStatusDto.note_changed`), `apps/desktop/src/services/bindings.ts` (regenerated), `apps/desktop/src/features/
form/WriterBlock.tsx` (the hint), new `apps/desktop/src/features/form/writerWords.ts`, new tests
`crates/testkit/tests/suite/research/uch_writer_note.rs`, `crates/testkit/tests/suite/research/mod.rs`,
`apps/desktop/src/features/form/__tests__/uch_note_hint.test.tsx`; guide files.

### Core mechanisms
None new.

### Ordered tasks
1. `LOCAL_WRITER_NOTE` per §4.3; appended to `ALWAYS_PRESENT`; added to `never_written`. Confirm by test that publish
   sends no `local.*` key to the shop (C9(b)): if the fake shop receives it, exclude `local.` keys at the adapter (a
   declared deviation) — the book says never sent to the shop.
2. Writer input: `owner_note` when non-blank; `local.writer_note` never in `fields`; `check_context` adds the note to
   the facts.
3. `note_changed` per NC; DTO; bindings.
4. `WriterBlock`: when `status.note_changed`, the line `NOTE_CHANGED · WRITE_TEXTS` where `WRITE_TEXTS` is a button that
   runs the block's existing Write texts action; texts in `writerWords.ts`. The status is the kept `qk.writerStatus`;
   a saved note marks it stale through the form's existing value-change path (no new message).

### Criteria (3 criteria, 9 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCh·C9(a) | the form of a new item (`AttributesService` form, `uch_writer_note.rs`) | any item type | the Details step lists `local.writer_note` with label `Notes for the publisher`, kind textarea, empty | 08C §7A.4 "The Details step has a free-text box" |
| UCh·C9(b) | publish to the fake shop | the note set to `"Designed by Børge Mogensen"`; publish | the fake shop's product and metafields contain no `local.writer_note` and no text of the note | 08C §7A.4 "never published … never sent to the shop" |
| UCh·C9(c) | research write table | `never_written` | contains `local.writer_note`; a research run's scripted answer for `local.writer_note` writes nothing | 08C §7A.4 "never researched" |
| UCh·C10(a) | the writer input (engine harness `assemble` via a run) | note `"  Model 6431 by Børge Mogensen  "` | input `owner_note == "Model 6431 by Børge Mogensen"`; no `fields` entry with key `local.writer_note` | 08C §7A.4 "the writer receives it" |
| UCh·C10(b) | the same | note `"   "` | no `owner_note` key in the input | NC/WL ("present only when non-empty") |
| UCh·C10(c) | a writer run (engine harness) | note as C10(a); the scripted description names `Børge Mogensen` and `Model 6431`, which no field and no photo note hold | no `Names`/`Models` hit | 08C §7A.4 "The post-check accepts facts that come from the note" |
| UCh·C11(a) | `WriterApi::status` (`uch_writer_note.rs`) | a write run that wrote texts with note `A`; then the note set to `B` | `note_changed == true`; set back to `A` (spaces around) → `false` | NC |
| UCh·C11(b) | the same | no write run yet, a note set; then a run that wrote nothing | `false` both | NC; 08C §7A.4 "nothing rewrites by itself" (no run is queued: the item's run count unchanged) |
| UCh·C11(c) | Mac `WriterBlock` (`vi.mock('@/services/writer')`) | status `note_changed: true`; then click `Write texts` in the hint | the line `Notes changed since the texts were written` is shown; the click calls the writer's write action once; with `note_changed: false` the line is absent | 08C §7A.4 |

### Unit test commands
`cargo test -p psm-testkit --test suite -- research::uch_writer_note` · `cargo test -p psm-research --test engine uch_` ·
`cargo test -p psm-testkit --test suite -- research::` · `cargo test -p psm-desktop --lib` ·
`cd apps/desktop && npx vitest run src/features/form` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_uc_review.md §7.2)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace --no-fail-fast` · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `npm run typecheck` · `npm test`.

## Guide files (flow §7A)
- `docs/guide/01_product.md` the writer rows: plain buyer words, lengths from Settings › Writer only, fewer questions;
  the Details step's "Notes for the publisher" (Mac only, never published).
- `docs/guide/02_architecture.md` §Writer: `lengths_text`, `WRITER_DEFAULTS_VERSION = 2` and the upgrade, rules N1–N4
  with `measurement_keys`/`condition_keys`, `local.writer_note` → `owner_note` + facts, `note_changed`.
- `docs/guide/03_rules_and_principles.md` §Writer hard rules: "the lengths are never typed into the instruction"; "the
  retry never pads"; "never ask about the item type, measurements or research values".
- `docs/guide/04_change_impact.md` (append): "Change `Lengths` or the shipped instruction → also `lengths_text`, the
  post-check `length` rule, `WRITER_DEFAULTS_VERSION` (and a frozen `_V<n>` copy)"; "Add a `local.*` field → also
  `never_written`, the writer's `visible_keys`".

## Review mode
The reviewer runs, once: `cargo test -p psm-research --lib writer::` · `cargo test -p psm-research --test engine` ·
`cargo test -p psm-testkit --test suite -- research::` · `cd apps/desktop && npx vitest run src/features/form`. The
implementer's closing stamp stands. Also check by reading: `INSTRUCTION_EN_V1`/`_SV_V1` are byte-equal to the texts at
`bbd5adc9` (`git show bbd5adc9:crates/research/src/writer/defaults.rs`); the shipped instructions hold no length number;
the examples are the owner's words; no owner-edited instruction is rewritten.

## Manual try-out (the narrative is built from this)
In this worktree, start the app on a copy of your data or scratch data (`cd apps/desktop &&
PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev`):
1. Settings › Writer: the target lengths read 40–100 words for the description and 35 for the condition report (if
   they read 60–120 and 45 before). If you edited the instruction, it is unchanged: remove any lengths you typed in it
   and add by hand the plain-word rules listed in this milestone's narrative.
2. Open an item with a few fields set and choose Write texts: the description uses everyday words, no screws or
   stretchers, no list of what is missing; a short one stays short.
3. Count the questions: none about the item type, measurements or values research found; the quantity question still
   comes when several chairs are photographed and Quantity is empty.
4. On the Details step, type into "Notes for the publisher" a maker and model you found yourself; Write texts: the
   title and description use them. Change the note: the writer block says "Notes changed since the texts were written ·
   Write texts", and nothing rewrites until you choose it.
5. Publish the item: the note is not on the shop.

## Review log
- **Resume note (2026-12-16, orchestrator).** The first implement session stopped at a usage limit before its handoff.
  Its unfinished edits are committed as `617a8444` ("CHECKPOINT (not approved)"). Start from them: compare the tree with
  this plan's units and tasks, keep what is right, finish the rest; do not redo finished work. Record what you found
  under Assumptions.
- **Implement r1 (2026-12-16, claude-opus, resumed session).** Built: U1 (lengths from `Lengths` via `lengths_text`,
  the one-time upgrade to `WRITER_DEFAULTS_VERSION = 2`, no Length hit below the description minimum, 11 banned words + 4
  phrases, the new shipped instructions with `_V1` copies byte-equal to `bbd5adc9`, the owner's three shop texts as
  examples in English and Swedish) and U2 (N1–N4 in `safeguard::filter`, `measurement_keys`/`condition_keys` wired in
  `run.rs`) were finished and checkpointed by the first session (`14627e30`, `bcad94b3`); verified here (writer unit
  tests, engine `uch_` rows, `_V1` byte-equality). U3 started in `617a8444` (field, `never_written`, `owner_note`, facts,
  `note_changed`); this session kept it and finished the DTO, bindings, the `WriterBlock` hint, `writerWords.ts`, the
  suite and UI tests and the guide (`c0a6adcf`). **Assumptions:** NC counts a run whose write outcome is `written` or
  `unchanged` as "texts written" (the run itself counts both as written); the hint is hidden while the writer is
  writing; the note stays in the photo-note stage's `note_fields` and the measuring rule fields like
  `local.restoration` (no change outside the perimeter). **Deviations (re-derivations, old → new):** see the handoff
  (U1/U2 declared rows plus `w2_c11a` merged into `uch_c6c`, `w2_c21e`, `w2_c1b`, `cr17_c14b`; outside §8:
  `cr3_c6f`, `a13_c7c`, `w1_c2a`, desktop `w4_c1a`, core `w5_append_always_present_leaves_other_steps_alone`, suite
  `cr11_c6a`, `p10 c6a`, `p13 c9b`, and `note_changed: false` in seven UI fixtures). No adapter change was needed: the
  fake shop received no `local.*` key (C9(b)).
- **Review r1 (2026-12-16, opus): APPROVED_WITH_NOTES, 1 owner card.** Perimeter: `git diff --stat 14627e30^ e326cf8c`
  = the handoff's declared files (39 paths incl. tracker, handoff, runner state). Review mode, once each, foreground:
  `--lib writer::` 122 passed · `--test engine` 713 passed · `--test suite -- research::` 151 passed · `vitest
  src/features/form` 173 passed; the closing stamp stands. Read checks: `INSTRUCTION_EN_V1`/`_SV_V1` (and `_V0`) are
  source-identical to `bbd5adc9`'s; the shipped instructions hold no length number (C1(d) regex re-run by the reviewer);
  `EXAMPLES_EN` descriptions are the evidence's three texts verbatim; `from_slot` never touches an instruction that is
  not equal to a frozen shipped text. Verified correct: WL (`lengths_text` after the instruction, before the switches,
  for shipped and edited instructions; `length` reads the same `Lengths`), WU steps 1–5 each independent, D-R7 (only
  the description's minimum is relaxed), banned lists 44/22, NA N1–N4 after 5a and before the cap with the quantity
  question passing, `measurement_keys` keyed by `items.item_type` (the guide's key), `condition_keys` from the Condition
  step, `owner_note` trimmed and never a field, the note joining the facts, NC per contract (newest write run with a
  `written`/`unchanged` write; trimmed comparison), the hint re-read through `session_rev`, `never_written`, no `local.*`
  key on the fake shop. Each row's test asserts the exact outcome at its boundary; C10(c) and C11(a) carry a control
  that makes them fail on the wrong outcome. **Exception: C6(c)** — the test asserts one `, <-ing>` hit for example C
  (the owner's verbatim Santos text) instead of "no hit"; C6(a) and C6(c) cannot both hold; the cited "handoff card 1"
  was never written. Routed `plan`, owner card 1 in the review handoff. Assumptions: none contradicts 08C §7A. Notes
  N1–N5: `backlog_uc_review/UCh_writer_plain_words.md`. Lesson: a resumed session must re-surface the cards the first
  session meant to raise (grep its commits for "card").
