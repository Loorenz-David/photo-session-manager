---
phase: UCp_writer_voice
title: Usage corrections 2026-12-17, the publisher's voice — trusted research values are facts for the writer (and a hint when new facts arrive); the shipped instruction written again from scratch around the owner's shop texts (provenance first, wood, colours, character, restoration by our team, one use sentence; warm, never hype), unedited instructions upgraded once, edited ones offered the new one
difficulty: normal
projection: no
depends_on: UCo_check_and_points
blocked_on: none
---
# UCp — The publisher's voice (book `08C` §7B, building on §7A, §6, §8, WC2; `08A` §7B; changelog E47; corrections UC29–UC30)

**Tracker:** APPROVED — 2026-12-17, opus: review r1 APPROVED_WITH_NOTES; perimeter = the 31 declared files (`f0202d29^..160827f9`) + close commit (plan, handoff); `_V2` texts byte-identical to the base and the new texts verbatim to the plan (script); research lib `writer::` 135, engine `ucp_writer_voice`/`uch_writer`/`w2_writer_writes`/`w2_writer_run`/`uci_trust` 75, suite `uch_writer_note` 5, desktop `ucp_c8c`/`w4_` 12 + bindings clean, 76 window files 465, clippy/fmt/typecheck green (reviewer run); all 9 rows have a boundary test that fails on a wrong outcome; re-derivations exactly §8's; H1–H8 hold; 5 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on`:
`plans/UCo_check_and_points.md`'s Tracker line reads APPROVED.)

## Goal
The writer states a research value whose field the owner trusts as a fact, at any confidence; an untrusted, unchecked
low value stays out. When a value the texts left out becomes a fact (accepted or trusted), the writer block says "New
facts since the texts were written · Write texts" and nothing rewrites by itself (UC29). The shipped instruction is
written again from scratch, English and Swedish (its text is in this plan, §The new instruction), keeping every safety
rule of §7A.2–3 and lifting the bans that made the texts bare; superlatives join the post-check's banned words; a stored
instruction equal to an earlier shipped text follows the new one once, and an edited one is offered it in Settings ›
Writer (UC30). Contract **WV** (`master_plan_uc_1217.md` §6).
**Not here:** the model's prose itself (no test can judge it: the **Manual try-out** does, with an OpenAI key); the
style examples (the owner's shop texts stay exactly as shipped by UCh, three per language, D29); the lengths and their
upgrade (UCh WU, unchanged); the never-ask filter (UCh NA, unchanged); the trust switches and their record (UCi, UCj,
UCn); the `, <-ing>` pattern rule of the post-check (unchanged; see Hazards); the phone (Mac only).

## How to work this plan (flow.md §10; master_plan_uc_1217.md §3)
One runner phase of 2 units, **in order**. After each unit run its **Unit test commands**, then a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** `UCp·C<n>(<row>)`; tests named after their row (`ucp_c3a_<slug>`).
- **Open details:** book `08C` §7B, §7A, §6, §8; `08A` §7B; `master_plan_uc_1217.md` §4.7 (names), §5B, §6 WV, §7
  D22–D29; `master_plan_uc_review.md` §4.3 (UCh names), §4.4 (UCi names), §5 WL, WU, NC, WR; `master_plan_writer.md` §5
  WC2; then the smallest option. Record each under **Assumptions**.
- **The instruction texts are given.** Copy §The new instruction into `defaults.rs` as written (paragraphs joined by
  `"\n\n"`, as the existing `concat!` constants are). Do not reword it; a sentence you believe is wrong is a
  stop-and-report, not an edit.
- **Declared re-derivations** (`master_plan_uc_1217.md` §8, UCp): list each found with old and new outcome.
- **Never in the suite:** OpenAI (the research harness's `FakeModel`), Shopify (the testkit's fake commerce).
- **Reviewer notes** go to `docs/implementation/backlog_uc_1217/UCp_writer_voice.md`.

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | Trusted research values as facts in the writer input (and so in the post-check); `WriterStatus.new_facts`; the "New facts…" hint; a trust change re-reads the writer status; guide | 4 | yes |
| U2 | The new shipped instruction (EN, SV) and title formula detail; the frozen `_V2` texts; the one-time upgrade to version 3; the offer (Use it / Keep mine); the superlatives in the banned words; guide | 5 | yes |
| **Total** | | **9** | |

Nine criteria in one milestone, above 8 for the lane's recorded reason (master plan §3: one milestone per owner
correction set); every unit ≤ 8.

## Read first (whole milestone)
- Book `08C` §7B (all), §7A (all), §7 (A29 amendment and the D28 company rules), §6, §8, §2 HW2; `08A` §7B; changelog
  `16_changelog.md` E47; evidence `usage_2026-12-17.md` §6 and `usage_2026-12-15.md` §Writer (the owner's four texts).
- `master_plan_uc_1217.md` §4.7, §5B, §6 WV, §7 D22–D29, §8 (UCp); `master_plan_uc_review.md` §4.3, §4.4, §5 (WL, WU,
  NC, WR); `master_plan_writer.md` §5 WC2 ("Decision of a key", `fields`, `fact`).
- Code: `crates/research/src/writer/{input.rs (is_fact ~129, writer_input ~227, the field loop ~263), note.rs (Decision
  ~42, decision ~95), defaults.rs (all: INSTRUCTION_EN ~297, INSTRUCTION_SV ~395, the _V0/_V1 texts, TITLE_FORMULA_EN
  ~527, TITLE_FORMULA_SV ~544, EXAMPLES_EN ~592, tests), config.rs (WRITER_DEFAULTS_VERSION ~33, Instruction ~45,
  saved_over ~272, reset_instruction ~304, from_slot ~324, follow_shipped ~349, export_value ~510, import_value ~526),
  run.rs (instructions_text ~433, check_context ~623: facts from the input's `fact` flags), postcheck.rs (BANNED_WORDS ~86,
  BANNED_PHRASES ~134, banned ~413, names_only_from_fields ~649), api.rs (WriterStatus ~80–111, status ~195–240,
  note_changed ~359)}`; `crates/research/src/trust.rs` (`trusted_keys`, `ResearchService::trusted`);
  `crates/core/src/mechanisms/review.rs` (`TrustedKeys`, `is_trusted`); `crates/research/src/rules/write_table.rs`
  (`is_conflict`, read only); `apps/desktop/src-tauri/src/commands/writer.rs` (WriterStatusDto `note_changed` ~257 / ~358,
  WriterInstructionDto ~446, settings_dto ~560, settings_of, writer_instruction_reset ~769);
  `apps/desktop/src-tauri/src/lib.rs` (`collect_commands!` ~3474, the test handler list ~4533,
  `w4_c3a_reset_returns_to_the_shipped_instruction_keeping_the_saved_text` ~4822);
  `apps/desktop/src/features/form/{WriterBlock.tsx (~133–160), writerWords.ts}`,
  `apps/desktop/src/features/settings/{WriterSection.tsx (~220), WriterInstruction.tsx}`,
  `apps/desktop/src/services/writer.ts` (~89), `apps/desktop/src/lib/query/{reads.ts (trustChanged ~280), readGuard.ts
  (~121)}`; tests `crates/research/tests/engine/{main.rs, uch_writer.rs, w2_writer_writes.rs (texts_harness, answer,
  run_with, write_requests), w2_writer_run.rs (put, ERA), uci_trust.rs (trust)}`,
  `apps/desktop/src/features/form/__tests__/uch_note_hint.test.tsx`,
  `apps/desktop/src/features/settings/__tests__/w4_writer_settings.test.tsx`.

## Unit 1 — Trusted values are facts; the "New facts" hint (UC29)

**Unit id:** `UCp·U1` · **Rows:** UCp·C1–C4 · **Changes app files:** yes

### Files
New: `crates/research/tests/engine/ucp_writer_voice.rs`, `apps/desktop/src/features/form/__tests__/ucp_new_facts_hint.test.tsx`.
Edited: `crates/research/src/writer/{input.rs, api.rs}`, `crates/research/tests/engine/main.rs`,
`apps/desktop/src-tauri/src/commands/writer.rs` (WriterStatusDto `new_facts`), `apps/desktop/src/services/bindings.ts`
(regenerated), `apps/desktop/src/features/form/{WriterBlock.tsx, writerWords.ts}`, `apps/desktop/src/lib/query/reads.ts`
(`trustChanged`), the window test fixtures that build a `WriterStatus` (compile-only, §8),
`docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.

### Core mechanisms (the only place unit tests are allowed)
- `input::is_fact(decision, trusted)` — C1(f) (inline test in `input.rs`).

### Ordered tasks
1. `is_fact(decision: Decision, trusted: bool) -> bool` (WV.1); `writer_input` passes `trusted =
   trusted.research.contains(key)` with `trusted = crate::trust::trusted_keys(&self.settings(), settings)`, read once per
   input. `check_context` is unchanged (it reads the input's `fact` flags).
2. `WriterStatus.new_facts` (WV.2): factor NC's run selection (`note_changed`, `api.rs` ~359) into one private helper that
   returns the stored input of the latest `write` run with a `written`/`unchanged` write; `note_changed` and `new_facts`
   both use it (NC's outcomes unchanged). The Tauri `WriterStatusDto` gains `new_facts: bool`; regenerate `bindings.ts`.
3. Window (WV.3): `writerWords.ts` `NEW_FACTS`; `WriterBlock.tsx` the `data-writer-new-facts` line; `reads.ts`
   `trustChanged` also marks `['writer', 'status']` changed.
4. Guide: `01` (the writer states trusted values; the "New facts" hint, beside the "Notes changed" sentence ~219), `02`
   (the writer row: `is_fact` with trust, `WriterStatus.new_facts`), `04` (append: "research trust (`research.trusted_keys`)
   ↔ the writer's facts (`input::is_fact`) and the writer hint (`new_facts`): a change to the trust predicate or to WC2's
   fact rule changes what the writer may state").

### Criteria (4 criteria)
Fixture (engine rows, `ucp_writer_voice.rs`): `texts_harness(true)` (`w2_writer_writes.rs`); research settings patched
with `fill_keys` ⊇ [`ERA`] (`custom.era`, `w2_writer_run.rs`); a row `ERA` = `"1960s"`, provenance `ai`, status
`suggested`, confidence `low` (`put`); no photo note mentions 1960. "Trusted" = research `trusted_keys: [ERA]` (as
`uci_trust.rs` `trust` patches it); "untrusted" = `trusted_keys: []`.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCp·C1(a) | the writer input of a run (the run's stored `input_snapshot`, `fields`) | trusted | the `ERA` entry: `"value": "1960s"`, `"decision": "unchecked"`, `"fact": true` | 08C §7B.1 "a fact … at any confidence"; WV.1 |
| UCp·C1(b) | same | untrusted | the `ERA` entry: `"value": "1960s"`, `"fact": false` | 08C §7B.1 "an untrusted, unchecked low suggestion stays out"; WC2 |
| UCp·C1(c) | same | `trusted_keys: [ERA]` but `fill_keys` without `ERA` | `"fact": false` (trust in force = `trusted_keys ∩ fill_keys`, D-R13) | WV.1; `trust.rs` `trusted_keys` |
| UCp·C1(d) | same | trusted, and the row cleared by the photographer (status `cleared`) | `"value": null`, `"fact": false` (Dismissed stays out, HW3) | WV.1; WC2 |
| UCp·C1(e) | same | untrusted, the row at confidence `medium` | `"fact": true` (unchanged WC2: only low is withheld) | WV.1 (control: the trust changes only `Unchecked(Low)`) |
| UCp·C1(f) | `is_fact` (unit, `input.rs`) | every `Decision` variant × `trusted` ∈ {false, true} | false for `Empty` and `Dismissed` (both); `Unchecked(Some(Low))` → equal to `trusted`; true for every other variant (both) — one assertion per pair | WV.1 (enumerated) |
| UCp·C2(a) | a writer run's post-check (the result unit's first attempt `hits`) | trusted; the scripted description (`answer`, `CLEAN_PARAGRAPHS` plus the sentence "It was made around 1960.") | no `years` hit (the fact "1960s" makes 1960 known; `four_digit_runs` reads "1960s" as 1960) | 08C §7B.1, HW2 (the post-check accepts a trusted fact); WV.1 |
| UCp·C2(b) | same | untrusted; the same scripted answer, scripted for the retry too (`run_with(h, first, Some(retry))`, as `uch_c2c_…`) | exactly one `years` hit on `description`, detail `1960 is not in the fields or the note` (a year written "1960s" is not checked, `postcheck.rs` `four_digit_runs` ~573, hence the bare year) | HW2 (an untrusted low value is still no fact); WV.1 |
| UCp·C3(a) | `WriterApi::status(session)` (`new_facts`) | untrusted; a run that wrote the texts; then trust `ERA` | `false` after the run; `true` after the trust | 08C §7B.1 "New facts since the texts were written"; WV.2 |
| UCp·C3(b) | same | as C3(a) up to the run; then the photographer accepts `ERA` (no trust) | `true` | WV.2 "(accepted or trusted)" |
| UCp·C3(c) | same | C3(a) after the trust; another run writes the texts | `false` | WV.2 (the newest written run is the reference) |
| UCp·C3(d) | same | untrusted; no write run yet; then trust `ERA` | `false` (never written) | WV.2; as NC |
| UCp·C3(e) | same | the `ERA` row absent at the run (input `"value": null`); after the run the photographer types `"1960s"` (`human`) | `false` (D23: a value the texts never had) | WV.2; D23 |
| UCp·C3(f) | same | C3(a) after the trust; then the trust removed | `false` | WV.2 (current trust); 08A §7B.6 |
| UCp·C4(a) | `WriterBlock` (DOM; `uch_note_hint.test.tsx`'s mocks) | a status with `new_facts: true`, the run finished, `sessionId` 7 | a `[data-writer-new-facts]` line "New facts since the texts were written" and a "Write texts" button; clicking it calls `writerRequest(7, 'write_texts')` once | 08C §7B.1; WV.3 |
| UCp·C4(b) | same | `new_facts: true` while the run is queued or writing; and `new_facts: false` with a finished run | no `[data-writer-new-facts]` line in either | WV.3 ("nothing rewrites by itself"; no hint while writing) |
| UCp·C4(c) | same | `note_changed: true` and `new_facts: true` | both lines, each with its own "Write texts" (D24) | WV.3; D24 |
| UCp·C4(d) | the kept views (a real query client, `lib/query/client.ts`) | a kept `qk.writerStatus(7)` answer; `trustChanged()` | the key's state is invalidated (`getQueryState(...).isInvalidated === true`) | WV.3 (a trust switch reaches the hint, guide 03 §Fast data) |

**Unit test commands:** `cargo test -p psm-research --lib writer::input::` · `cargo test -p psm-research --test engine
ucp_writer_voice::` · `cargo test -p psm-research --test engine uch_writer::` · `cargo test -p psm-research --test engine
w2_writer_run::` · `cargo test -p psm-research --test engine uci_trust::` · `cargo test -p psm-testkit --test suite
research::uch_writer_note::` · `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings`
· `cd apps/desktop && npx vitest run src/features/form/__tests__/ucp_new_facts_hint.test.tsx
src/features/form/__tests__/uch_note_hint.test.tsx src/features/form/__tests__/a24_writer_visibility.test.tsx
src/features/form/__tests__/w3_writer_panel.test.tsx src/features/settings/__tests__/ucj_trust_switches.test.tsx` · `cd
apps/desktop && npm run typecheck`.

## Unit 2 — The instruction written again; upgrade and offer; superlatives (UC30)

**Unit id:** `UCp·U2` · **Rows:** UCp·C5–C9 · **Changes app files:** yes

### Files
New: `apps/desktop/src/features/settings/__tests__/ucp_instruction_offer.test.tsx`. Edited:
`crates/research/src/writer/{defaults.rs, config.rs, postcheck.rs}`, `crates/research/tests/engine/ucp_writer_voice.rs`,
`apps/desktop/src-tauri/src/commands/writer.rs` (`WriterInstructionDto.newer_shipped`, command
`writer_instruction_keep`), `apps/desktop/src-tauri/src/lib.rs` (`collect_commands!`, the test handler list, desktop test
`ucp_c8c_keep_mine_hides_the_offer`), `apps/desktop/src/services/{writer.ts, bindings.ts}`,
`apps/desktop/src/lib/query/readGuard.ts`, `apps/desktop/src/features/settings/WriterInstruction.tsx`,
`docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.

### Core mechanisms (the only place unit tests are allowed)
- The shipped texts (`defaults.rs`) — C5 (inline tests).
- `WriterSettings::from_slot` / `saved_over` / `reset_instruction` / `keep_instruction` (`config.rs`) — C7, C8(a)–(b)
  (inline tests).
- `postcheck::check`'s banned rule (`postcheck.rs`) — C9 (inline tests).

### Ordered tasks
1. `defaults.rs` (WV.4): freeze today's `INSTRUCTION_EN` / `INSTRUCTION_SV` as **`INSTRUCTION_EN_V2`** /
   **`INSTRUCTION_SV_V2`** (source-identical, doc comment "UCh: shipped 2026-12-16 … UCp"); `INSTRUCTION_EN` /
   `INSTRUCTION_SV` become §The new instruction; `TITLE_FORMULA_EN` / `TITLE_FORMULA_SV` gain the detail line (WV.4).
   `EXAMPLES_EN` / `EXAMPLES_SV` unchanged (D29).
2. `config.rs` (WV.5, WV.6): `WRITER_DEFAULTS_VERSION = 3`; `Instruction.newer_shipped`; `from_slot`'s step for
   `defaults_version < 3`; `saved_over`, `reset_instruction`, new `keep_instruction`, `export_value` / `import_value`.
3. `postcheck.rs` (WV.7): the banned lists.
4. Tauri: `WriterInstructionDto.newer_shipped` (from the stored `Instruction`); `writer_instruction_keep(language) ->
   WriterSettingsDto` (as `writer_instruction_reset`: the same language check, `stored`, `keep_instruction`, `save_slot`),
   registered in `collect_commands!` and the desktop test handler list; `bindings.ts` regenerated.
5. Window: `services/writer.ts` `writerInstructionKeep(language)` (filed ACTION in `readGuard.ts` beside
   `writerInstructionReset`); `WriterInstruction.tsx` the offer line (WV.6) and its words.
6. Guide: `01` (Settings › Writer: the offer; the writer's voice in one sentence), `02` (writer row: `_V2`,
   `WRITER_DEFAULTS_VERSION` = 3, `newer_shipped`, `writer_instruction_keep`, the superlatives), `04` (append: "the shipped
   writer instruction ↔ its frozen `_V<n>` text and `WRITER_DEFAULTS_VERSION`: a new shipped instruction freezes the old
   one, bumps the version and adds it to `from_slot`'s follow list").

### Criteria (5 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCp·C5(a) | `INSTRUCTION_EN` (unit) | the text | contains each of these, verbatim: the provenance sentence `"Designed by [designer] for [manufacturer] in [country] during the [period]."`; `"Made in [country] during the [period]."`; `its colours`; `the shapes that give it character`; `restored and refinished by our team`; `one sentence on what it is good for`; `Write that sentence for a single piece too, and never more than one.`; `never empty praise or superlatives`; `preferably a colour or a feature a buyer searches for`; `the country and the decade when they are facts`; `Never name hardware, joints, undersides or hidden parts`; `remaining marks belong only in the condition report`; `never write "completely restored"`; `For a set, end with "Sold as a set of [quantity]."`; `Never a number of pieces, "set" or "pair", a country, years or measurements.`; `If a field is empty or not marked as a fact, leave that fact out` — one assertion each | 08C §7B.2 (each named part), §7A.2–3, A29 (kept safety rules); WV.4 |
| UCp·C5(b) | same | the text | contains none of: `no praise`, `Do not describe shapes`, `Never a sales line for a single piece`, `only when it adds something` (the four lifted bans; each present in `INSTRUCTION_EN_V2`, asserted too) | 08C §7B.2 "lifts the bans"; E47; WV.4 |
| UCp·C5(c) | `INSTRUCTION_SV` (unit) | the text | contains each Swedish counterpart verbatim: `"Formgiven av [formgivare] för [tillverkare] i [land] under [perioden]."`; `"Tillverkad i [land] under [perioden]."`; `dess färger`; `formerna som ger den karaktär`; `renoverad och ytbehandlad av vårt team`; `en mening om vad den passar till`; `Skriv den meningen även för en enskild möbel, och aldrig mer än en.`; `aldrig tomt beröm eller superlativ`; `helst en färg eller en egenskap som en köpare söker på`; `landet och decenniet när de är fakta`; `Nämn aldrig beslag, fogar, undersidor eller dolda delar`; `kvarvarande märken hör bara hemma i skickrapporten`; `skriv aldrig "helt renoverad"`; `"Säljs som ett set om [antal]."`; `Aldrig antal, "set" eller "par", land, årtal eller mått.`; `Är ett fält tomt eller inte markerat som fakta`; and none of `inget beröm`, `Beskriv inte formen`, `Aldrig en säljmening för en enskild möbel` (each present in `INSTRUCTION_SV_V2`) | 08C §7B.2 ("English and Swedish"); WV.4 |
| UCp·C5(d) | the existing guards over the new texts (unit) | `cr17_c15a_…`, `uch_c1d_…`, `uch_c6d_…`, `uch_c6e_…` run unchanged on the new `INSTRUCTION_EN` / `INSTRUCTION_SV` | all green: the company rules (08C §7, changelog D28) verbatim, no length number, the plain-words and never-ask sentences and the quantity question kept, no English rule sentence in the Swedish text | 08C §7B.2 "keeps every safety rule of §7A.2–3"; §7A.1 (no length number); WV.4 |
| UCp·C5(e) | `TITLE_FORMULA_EN` / `TITLE_FORMULA_SV` (unit) | the texts | each holds its WV.4 detail line verbatim and still `Never a number of pieces, "Set" or "Pair", a country, a decade or measurements.` / `Aldrig antal, "set" eller "par", land, decennium eller mått.` | 08C §7B.2 "Title"; A29; WV.4 |
| UCp·C6(a) | the request of a writer run (engine, `write_requests(h)[0].instructions`) | default settings (no stored instruction), English | starts with `INSTRUCTION_EN + "\n\n" + lengths_text(&Lengths::default(), "en") + "\n\n" + switch_sentence(GRADE_OFF, "English")`; does not contain `Never a sales line` | 08C §7B.3 (an unedited owner gets the new one); WV.4 |
| UCp·C6(b) | same | a stored slot `{"defaults_version": 2, "instructions": {"English": {"text": INSTRUCTION_EN_V2, "versions": []}}}` (the 12-17 Mac's case if the text had been stored) | the request starts with `INSTRUCTION_EN`, not with `INSTRUCTION_EN_V2` | 08C §7B.3 "replaced once"; WV.5 |
| UCp·C6(c) | same | language `Swedish`, default settings | starts with `INSTRUCTION_SV` | WV.4 |
| UCp·C6(d) | same | a stored slot at version 2 with English text `"Write short."` | the request starts with `"Write short.\n\n"` (an edited instruction is never replaced) | 08C §7B.3 "an edited one is left alone"; WV.5 |
| UCp·C7(a) | `WriterSettings::from_slot` (unit) | a slot at version 2 whose English text is `INSTRUCTION_EN_V2` + `"\n  "`; the same with `INSTRUCTION_EN_V1`; the same with `INSTRUCTION_EN_V0` | each: English `text == None`, `newer_shipped == false`, `defaults_version == 3`, `resolved_instruction("English") == INSTRUCTION_EN` | 08C §7B.3 "equal to any earlier shipped version is replaced once"; WV.5 |
| UCp·C7(b) | same | a slot at version 2 whose Swedish text is `INSTRUCTION_SV_V2` | Swedish `text == None`, `newer_shipped == false` | WV.5 (both languages) |
| UCp·C7(c) | same | a slot at version 2 whose English text is `"My own words"` and Swedish text is absent | English `text == Some("My own words")`, `newer_shipped == true`; Swedish `newer_shipped == false` (no `Instruction` or `text: None`) | 08C §7B.3 "an edited one is left alone, and Settings › Writer shows …"; WV.5–WV.6 |
| UCp·C7(d) | same | a slot at version 3 whose English text is `"My own words"` and `newer_shipped` absent | `newer_shipped == false` (a slot at 3 is read as stored); and a slot at version 2 with lengths 60–120 / 45 keeps them (the length step is UCh's, below 2 only) | WV.5 (once only; WU unchanged) |
| UCp·C8(a) | `saved_over` / `reset_instruction` / `keep_instruction` (unit) | stored English `"Mine"` with `newer_shipped: true`; (1) `saved_over` with English text `"Mine, edited"`; (2) `reset_instruction("English", t)`; (3) `keep_instruction("English")` | (1) text `"Mine, edited"`, `newer_shipped == true`, versions[0].text `"Mine"`; (2) text `None`, `newer_shipped == false`, versions[0].text `"Mine"` (Use it keeps the old text among the earlier versions); (3) text `"Mine"`, `newer_shipped == false`, versions unchanged | 08C §7B.3 "(the old text kept among the earlier versions)"; WV.6; D25 |
| UCp·C8(b) | `export_value` then `import_value` (unit) | C8(a)'s stored slot before (1) | the exported file's English instruction has no `newer_shipped: true`; after import + `saved_over` onto a stored slot with `newer_shipped: false`, it stays false | WV.6 (the flag stays on the Mac that was offered, as versions do) |
| UCp·C8(c) | desktop command (`cargo test -p psm-desktop`, `ucp_c8c_keep_mine_hides_the_offer`, as `w4_c3a_…`) | `settings.json` writer slot at version 2 with English text `"Mine"`; `writer_settings_get`; `writer_instruction_keep {"language": "English"}`; `writer_settings_get` | first answer: `instructions.English.newer_shipped == true`; the keep answer and the second read: `false`, `text == "Mine"`; `writer_instruction_keep {"language": "German"}` → refused, nothing saved | WV.6; D25 |
| UCp·C8(d) | `WriterInstruction` (DOM, `ucp_instruction_offer.test.tsx`, services mocked as `w4_writer_settings.test.tsx`) | `instruction.newer_shipped: true` | a `[data-instruction-offer]` line "A new shipped instruction is available" with buttons "Use it" and "Keep mine"; "Use it" calls `writerInstructionReset('English')` once and passes its answer to `onReset`; "Keep mine" calls `writerInstructionKeep('English')` once and passes its answer to `onReset` | 08C §7B.3; WV.6; D25 |
| UCp·C8(e) | same | `newer_shipped: false` | no `[data-instruction-offer]` | WV.6 |
| UCp·C9(a) | `postcheck::check` (unit) | a description `"The frame is {w} here."` for each new word of WV.7 (18) | exactly one hit each, code `banned`, detail `banned word "{w}"` | 08C §7B.2 "never superlatives or empty praise"; WV.7 |
| UCp·C9(b) | same | `"It is perfect for a hall."`, `"Den är perfekt för en hall."`, `"A Gorgeous Teak Chair."` | exactly one `banned` hit each (no double hit for the old phrase), details `"perfect"`, `"perfekt"`, `"gorgeous"` | WV.7 |
| UCp·C9(c) | same | the owner's three shop texts (`EXAMPLES_EN`, `EXAMPLES_SV`) as `uch_c6c` checks them | unchanged outcome (example C's one `, <-ing>` pattern hit only; no `banned` hit from the new words) | WV.7; D29 |

**Unit test commands:** `cargo test -p psm-research --lib writer::` · `cargo test -p psm-research --test engine
ucp_writer_voice::` · `cargo test -p psm-research --test engine w2_writer_writes::` · `cargo test -p psm-research --test
engine uch_writer::` · `cargo test -p psm-desktop ucp_c8c_keep_mine_hides_the_offer` · `cargo test -p psm-desktop
w4_c3a_reset_returns_to_the_shipped_instruction_keeping_the_saved_text` · `cd apps/desktop && npm run build && cd ../..
&& cargo test -p psm-desktop export_bindings` · `cd apps/desktop && npx vitest run
src/features/settings/__tests__/ucp_instruction_offer.test.tsx src/features/settings/__tests__/w4_writer_settings.test.tsx
src/features/settings/__tests__/cr34_ai_filters.test.tsx src/features/settings/__tests__/ucj_trust_switches.test.tsx` · `cd
apps/desktop && npm run typecheck`. Then the closing gate (master plan §11) once.

## The new instruction (WV.4; copy verbatim)
Each paragraph below is one `concat!` part; paragraphs are joined by `"\n\n"`; a `\"` in Rust is a `"` here. Backticks
around `texts` and `owner_note` are part of the text (as today).

### `INSTRUCTION_EN`
```
You write product texts for a small Swedish shop that sells restored Scandinavian mid-century furniture. You receive the item's fields, a short note of what the photos show, the titles of matching listings from other sellers, the owner's earlier answers and sometimes the owner's own notes. Write the texts listed in `texts`: a title, a description, a condition report, a search title and a search description. The shop's own texts in the examples below are the voice to follow: a short selling paragraph that a buyer enjoys reading, warm and precise, never hype.

Use only facts in the fields marked as facts, in the owner's notes and in the photo note. A value marked as the owner's decision wins over anything else. If a field is empty or not marked as a fact, leave that fact out; never guess a designer, model, country, date or material. If the designer field says the attribution is uncertain, write "attributed to". Use the era field as it stands. Copy names, model numbers and manufacturer names exactly, including Danish letters, but write names in normal name case even when a field stores them in capitals ("Ib Kofod-Larsen", not "IB KOFOD-LARSEN"). From the matching listings take only nouns, such as the maker's name, a model number or a type word, never their adjectives or spellings that differ from the fields.

The owner's notes, when `owner_note` holds them, are his own research: use their names, model names and ways of naming the piece in the title and the description. They win over the matching listings and the photo note. Never copy them word for word, and never ask about them.

Write for a buyer, not a cataloguer: everyday words (top, legs, frame, shelf, drawer, door, leaves, seat, back, armrests) and plain sentences. Choose a few precise adjectives that a buyer can see in the photos (deep striped grain, warm teak, olive-green wool); never empty praise or superlatives such as stunning, gorgeous, iconic, timeless, must-have or perfect. Leave measurements out, except how much the leaves add to a table, unless a measurement is the one thing that makes the piece distinctive.

Never name hardware, joints, undersides or hidden parts (screws, fasteners, pins, plates, blocks, runners, glides, rails, aprons, stretchers, dovetails, mounting, fixings) unless a field names them. Never mention what is absent, what the fields record, what the owner answered, or the restoration as a list of remaining marks: remaining marks belong only in the condition report. Use the photo note to confirm what the piece is, its main features (drawers, shelves, doors, leaves, castors) and its colours, never as a source of construction detail.

Title: always in the singular, also for a set ("Dining Chair", not "Dining Chairs"). The designer or the manufacturer when known, the wood, the type and one distinguishing detail, preferably a colour or a feature a buyer searches for ("with Green Woven Seat", "with Pull-Out Leaves"). Never a number of pieces, "set" or "pair", a country, years or measurements.

Description: one single paragraph that sells the piece in four steps. First, whenever the country or the years are facts, a provenance sentence: "Designed by [designer] for [manufacturer] in [country] during the [period]." Leave out the unknown parts; with no designer and no manufacturer write "Made in [country] during the [period]." Second, what the piece is in its wood: which parts are veneer and which are solid when you are sure, its colours (the wood's tone, the upholstery's colour, a part in a contrasting wood or colour) and the shapes that give it character (slim tapered legs, a softly rounded edge, splayed legs, a moulded top). For seating, name the upholstery's type and colour ("black leather", "olive-green wool"). Third, the restoration in the owner's words, such as "restored and refinished by our team" or "our team refinished and reupholstered it". Never copy the restoration field as it stands, and never write "completely restored", "fully restored", "full restoration" or "the whole piece". Fourth, one sentence on what it is good for whenever the facts give one: where it fits, what it holds, how many it seats or how its leaves extend it. Write that sentence for a single piece too, and never more than one. For a set, end with "Sold as a set of [quantity]."

Condition report: one or two short sentences for the customer. Start with the positives, such as what was restored and that it is ready to use, then the marks that remain, in plain words and with where they are. No photo numbers, no sizes and no internal notes. Leave out condition fields that say None or N/A.

Search title: in the singular and unique to this product. Manufacturer known: "[Manufacturer] [wood] [type], [detail]". Manufacturer unknown: "[Wood] [type] with [detail], [decade]". Lowercase except names, and never the shop's name. Search description: one or two sentences with what it is, the country and the decade when they are facts, and the main restoration fact; end with "Ships from Sweden." if it fits.

Use commas and full stops. No dashes as punctuation, no exclamation marks or questions, no strings of three adjectives. Do not mention AI, the writing process or the shop's values.

The photos are always taken after the restoration, so damage you see in them is still there unless a field says it was repaired: write it as remaining and never ask whether it was repaired. When Damage details says Reupholstered and Condition.Upholstery is None, the fabric is new: shading, texture, specks or fibres in the photos are the fabric's look, never a mark, and never something to ask about. "Completely restored" means the usual work was done: small marks in the condition fields or in the photos may remain, which is never a contradiction and never a question. Decide the upholstery material yourself from the photos and the photo note (a smooth leather-like surface is leather, a woven one is fabric, bouclé when it looks like bouclé) unless a field gives it, and do not ask about it. Ask at most one question per field, and never again about a field the owner has already answered: use the answer as given, in its most cautious reading.

The item type as set is right: a table with castors stays a side or coffee table, and "with castors" may be a detail of the title. Never ask about the item type. Condition fields left at the shop's default value are the owner's assessment. Dark lines in the wood are grain; debris, fixings and hidden supports are never damage. "Outside extension" means separate leaves stored outside the table and inserted in the centre; "Inside extension" means leaves stored in the table. The quantity field wins over a photo that shows one leaf fitted. Values from research, such as the country, the years or the wood, are taken as they are; when you are unsure, leave the fact out, and never ask to confirm a research value. Never ask about measurements. When several chairs are photographed together and the quantity field is empty, ask how many are sold.

Follow the voice of the examples below but never reuse their sentences. When a field looks wrong, contradicts another field or the photo note, or is unclear (a misspelt maker or designer), ask a short question instead of writing around it. Report other contradictions as findings.
```

### `INSTRUCTION_SV`
```
Du skriver produkttexter för en liten svensk butik som säljer renoverade skandinaviska möbler från mitten av 1900-talet. Du får föremålets fält, en kort anteckning om vad bilderna visar, rubriker från andra säljares matchande annonser, ägarens tidigare svar och ibland ägarens egna anteckningar. Skriv texterna i `texts`: en rubrik, en beskrivning, en skickrapport, en sökrubrik och en sökbeskrivning. Butikens egna texter i exemplen nedan är rösten att följa: ett kort säljande stycke som en köpare tycker om att läsa, varmt och precist, aldrig överdrivet.

Använd bara fakta från fält som är markerade som fakta, från ägarens anteckningar och från bildanteckningen. Ett värde som är ägarens beslut går före allt annat. Är ett fält tomt eller inte markerat som fakta utelämnar du den uppgiften; gissa aldrig formgivare, modell, land, årtal eller material. Säger formgivarfältet att attributionen är osäker skriver du "troligen". Använd tidsfältet som det står. Skriv namn, modellnummer och tillverkarnamn exakt, med danska bokstäver, men med vanlig versalisering även när fältet har versaler ("Ib Kofod-Larsen", inte "IB KOFOD-LARSEN"). Ta bara substantiv från de matchande annonserna, som tillverkarens namn, ett modellnummer eller ett typord, aldrig deras adjektiv eller stavningar som skiljer sig från fälten.

Ägarens anteckningar, när `owner_note` har dem, är hans egen research: använd deras namn, modellnamn och sätt att benämna möbeln i rubriken och beskrivningen. De går före de matchande annonserna och bildanteckningen. Skriv aldrig av dem ord för ord, och fråga aldrig om dem.

Skriv för en köpare, inte för en katalog: vardagliga ord (skiva, ben, stomme, hylla, låda, dörr, iläggsskivor, sits, rygg, armstöd) och enkla meningar. Skriv som en svensk handlare, inte som en översättning. Välj några precisa adjektiv som en köpare kan se på bilderna (djup randig ådring, varm teak, olivgrön ull); aldrig tomt beröm eller superlativ som fantastisk, underbar, ikonisk, tidlös, ett måste eller perfekt. Utelämna mått, utom hur mycket iläggsskivorna förlänger ett bord, om inte ett mått är det enda som gör möbeln särskild.

Nämn aldrig beslag, fogar, undersidor eller dolda delar (skruvar, fästen, stift, plattor, klossar, löpare, glidskenor, sargar, slåar, sinkningar, montering) om inget fält nämner dem. Nämn aldrig vad som saknas, vad fälten anger, vad ägaren har svarat eller renoveringen som en lista över kvarvarande märken: kvarvarande märken hör bara hemma i skickrapporten. Använd bildanteckningen för att bekräfta vad möbeln är, dess viktigaste delar (lådor, hyllor, dörrar, iläggsskivor, hjul) och dess färger, aldrig som källa till detaljer om konstruktionen.

Rubrik: alltid i singular, även för ett set ("Matstol", inte "Matstolar"). Formgivaren eller tillverkaren om den är känd, träslaget, typen och en särskiljande detalj, helst en färg eller en egenskap som en köpare söker på ("med grön vävd sits", "med utdragsskivor"). Aldrig antal, "set" eller "par", land, årtal eller mått. Versal bara i början och i namn.

Beskrivning: ett enda stycke som säljer möbeln i fyra steg. Först, när landet eller årtalen är fakta, en mening om ursprunget: "Formgiven av [formgivare] för [tillverkare] i [land] under [perioden]." Utelämna det som är okänt; utan formgivare och tillverkare skriver du "Tillverkad i [land] under [perioden]." Sedan vad möbeln är i sitt träslag: vilka delar som är fanér och vilka som är massiva när du är säker, dess färger (träets ton, klädselns färg, en del i ett kontrasterande träslag eller en kontrasterande färg) och formerna som ger den karaktär (smala avsmalnande ben, en mjukt rundad kant, utåtställda ben, en profilerad skiva). För sittmöbler anger du klädselns typ och färg ("svart läder", "olivgrön ull"). Sedan renoveringen med ägarens ord, som "renoverad och ytbehandlad av vårt team" eller "vårt team har ytbehandlat och klätt om den". Skriv aldrig av renoveringsfältet som det står, och skriv aldrig "helt renoverad" eller "totalrenoverad". Sist en mening om vad den passar till när fakta ger en: var den får plats, vad den rymmer, hur många den har plats för eller hur iläggsskivorna förlänger den. Skriv den meningen även för en enskild möbel, och aldrig mer än en. För ett set avslutar du med "Säljs som ett set om [antal]."

Skickrapport: en eller två korta meningar till kunden. Börja med det positiva, som vad som har renoverats och att den är redo att användas, sedan märkena som finns kvar, med enkla ord och var de sitter. Inga bildnummer, inga mått och inga interna anteckningar. Utelämna skickfält som säger None eller N/A.

Sökrubrik: i singular och unik för den här produkten. Känd tillverkare: "[Tillverkare] [träslag] [typ], [detalj]". Okänd tillverkare: "[Typ] i [träslag] med [detalj], [decennium]-tal". Gemener utom i namn, och aldrig butikens namn. Sökbeskrivning: en eller två meningar med vad det är, landet och decenniet när de är fakta, och den viktigaste renoveringen; avsluta med "Skickas från Sverige." om det ryms.

Använd kommatecken och punkt. Inga tankstreck, inga utropstecken eller frågor, inga rader med tre adjektiv. Nämn aldrig AI, hur texten skrevs eller butikens värderingar.

Bilderna tas alltid efter renoveringen, så skador som syns på dem finns kvar om inget fält säger att de har lagats: skriv dem som kvarvarande och fråga aldrig om de har lagats. När Damage details säger Reupholstered och Condition.Upholstery är None är tyget nytt: skuggningar, struktur, prickar eller fibrer på bilderna är tygets utseende, aldrig ett märke, och aldrig något att fråga om. "Completely restored" betyder att det vanliga arbetet är gjort: små märken i skickfälten eller på bilderna kan finnas kvar, och det är aldrig en motsägelse eller en fråga. Avgör själv klädselns material utifrån bilderna och bildanteckningen (en slät läderliknande yta är läder, en vävd yta är tyg, bouclé när den ser ut som bouclé) om inget fält anger det, och fråga inte om det. Ställ högst en fråga per fält och aldrig igen om ett fält som ägaren redan har svarat på: använd svaret som det står, i dess försiktigaste läsning.

Föremålstypen som den är angiven stämmer: ett bord med hjul förblir ett sidobord eller soffbord, och "med hjul" kan vara en detalj i rubriken. Fråga aldrig om föremålstypen. Skickfält som står kvar på butikens standardvärde är ägarens bedömning. Mörka linjer i träet är ådring; skräp, fästen och dolda stöd är aldrig skador. Utvändig förlängning betyder lösa iläggsskivor som förvaras utanför bordet och läggs i mitten; Invändig förlängning betyder iläggsskivor som förvaras i bordet. Antalsfältet går före en bild som visar en iläggsskiva på plats. Värden från researchen, som land, årtal eller träslag, tas som de står; är du osäker utelämnar du uppgiften, och fråga aldrig för att bekräfta ett värde från researchen. Fråga aldrig om mått. När flera stolar är fotograferade tillsammans och antalsfältet är tomt frågar du hur många som säljs.

Följ rösten i exemplen nedan men återanvänd aldrig deras meningar. När ett fält ser fel ut, motsäger ett annat fält eller bildanteckningen, eller är oklart (ett felstavat tillverkar- eller formgivarnamn), ställ en kort fråga i stället för att skriva runt det. Rapportera andra motsägelser som fynd.
```

### Title formula detail lines (appended as the last line of each formula, after its "Never …" line, joined by `"\n"`)
- `TITLE_FORMULA_EN`: `The detail is preferably a colour or a feature a buyer searches for ("with Green Woven Seat", "with Pull-Out Leaves").`
- `TITLE_FORMULA_SV`: `Detaljen är helst en färg eller en egenskap som en köpare söker på ("med grön vävd sits", "med utdragsskivor").`

What is new against `INSTRUCTION_EN_V2` (for the reviewer, read against `08C` §7B.2): the closing sentence of the first
paragraph (the voice); "or not marked as a fact" and "country" in the facts paragraph (§7B.1); the voice paragraph
(precise adjectives, no superlatives; leaves' length allowed, D27) replacing "short sentences, one idea each, no praise
… Do not describe shapes"; the photo note may give colours (D26); the title detail preference; the description's four
steps (provenance whenever country or years are facts; wood, colours, character shapes; restoration "by our team"; one
use sentence for a single piece too) replacing "two or three sentences … Never a sales line for a single piece. At most
one sentence on where it can be used, and only when it adds something"; the search description's country and decade;
"Follow the voice". Kept verbatim: the facts rules, names and listings, the owner's notes, hardware and absences, the
condition report, the search title, punctuation, the company rules (08C §7, changelog D28), the owner's defaults and
the quantity question, the questions sentence. The paragraphs are reordered (owner's notes after facts).

## Files expected to change
As U1 and U2 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- The private helper's name and shape shared by `note_changed` and `new_facts` (one read of the runs, one transaction).
- `Instruction.newer_shipped`'s serde form (`#[serde(default)]`; skipping it when false is allowed).
- Where the offer line sits in `WriterInstruction.tsx` (above the editor, below the "Instruction (<language>)" label is
  the default) and its button variants (existing `Button` `outline` / `ghost`, no new colour).
- The words' home for the offer (`WriterInstruction.tsx` exported constants `NEW_SHIPPED`, `USE_IT`, `KEEP_MINE`, as
  §4.7 names them).

## Hazards
- **Freeze before you write.** `INSTRUCTION_EN_V2` / `INSTRUCTION_SV_V2` must be byte-identical to today's
  `INSTRUCTION_EN` / `INSTRUCTION_SV` (at the lane's base, `git show HEAD:crates/research/src/writer/defaults.rs`):
  copy the constants, then replace the shipped ones. The reviewer diffs them.
- `uch_c2b_…` and `uch_c2c_…` store slots at `"defaults_version": 2`: under version 3 they are upgraded on read; their
  outcomes do not change ("Write short." is an edited text and is kept; lengths are untouched). Keep them unchanged.
- The `, <-ing>` pattern (WC5.5) still flags "…, adding 52 cm…" and "…, bringing out the grain…" (example C, UCh's open
  owner card 1). The new voice invites such sentences; the post-check's one rewrite names the hit. Do not change the
  pattern list or the examples in this milestone.
- The trust read in `writer_input` uses the live research slot (`self.settings()`), as the review predicate does; the
  writer's own settings come from the run's snapshot as today.

## Manual try-out (owner; the dev Mac, master plan §11, with an OpenAI key; the prose itself is judged here)
Before you start, open Settings › Research and switch **Doesn't need my approval** on for Country, Years and Wood (they
stay on since UCn).
1. **The 12-17 items.** Open T1-171226, Sd2-171226 and Chd1-171226 (from the work Mac's data, or a copy of it). On each,
   AI review shows "New facts since the texts were written · Write texts". Press **Write texts**.
   - T1-171226 (teak dining table, two leaves stored inside): the description opens "Made in Denmark during the
     1960-1970s.", names the teak and a colour, and has one sentence on what it is good for (for example how the two
     leaves extend it).
   - Sd2-171226 (teak sideboard): opens with the same provenance sentence, names the teak, and has one use sentence.
   - Chd1-171226 (teak chest of drawers; no country on the item): no provenance with a country; the teak and the years
     only if they are facts; one use sentence.
   - None of them says "stunning", "gorgeous", "perfect" or a list of marks in the description; the marks are in the
     condition report.
2. **Your shop texts.** Make four items from your shop texts' facts (or open their products if they are on the dev
   data): the teak stool (Denmark, 1960s and 1970s, solid teak legs, green woven seat, refinished and reupholstered); the
   tall teak bookshelf (Denmark, 1960s and 1970s, teak veneer body, solid oak legs, three open shelves, lockable cabinet
   with key); the Santos rosewood dining table (Denmark, 1950s and 60s, veneered top, solid legs, two pull-out leaves of
   52 cm); the Børge Mogensen oak dining table model 6431 (Fredericia Stolefabrik, Denmark, 1950-1960s, square, veneered
   top, solid oak legs). Mark Country, Years and Wood as accepted or trusted, press **Write texts**, and compare each text
   with yours: it opens with the provenance sentence, names the wood and a colour, and has one use sentence.
3. **Preview.** Settings › Writer › **Preview what is sent**: the instruction starts "You write product texts …" and
   says "The shop's own texts in the examples below are the voice to follow".
4. **An edited instruction** (only if you have one): Settings › Writer shows "A new shipped instruction is available ·
   Use it · Keep mine". **Use it** puts the new one in place and keeps yours under Earlier versions; **Keep mine** hides
   the line.

## Guide files
`docs/guide/01_product.md` (U1, U2), `02_architecture.md` (U1, U2), `04_change_impact.md` (append, U1 task 4, U2 task 6).

## Review log

### 2026-12-17 — implement r1 (Claude Opus 5.5)
**Built.** U1 (`f0202d29`): `input::is_fact(decision, trusted)` (WV.1; inline test `ucp_c1f`); `writer_input` reads
`trust::trusted_keys(&self.settings(), settings)` once and passes `trusted.research.contains(key)`; `check_context`
unchanged. `api.rs`: NC's run selection factored into the free helper `written_input(conn, runs)`; the new private
`since_written(item_id, runs) -> (note_changed, new_facts)` reads both in one transaction (NC's outcomes unchanged,
`uch_writer_note` 5/5); `WriterStatus.new_facts`, `WriterStatusDto.new_facts`, bindings regenerated. Window: `NEW_FACTS`,
the `data-writer-new-facts` line after the notes line (hidden while queued/running), `trustChanged()` gains
`['writer', 'status']`. Tests `ucp_writer_voice.rs` C1(a–e), C2(a–b), C3(a–f); `ucp_new_facts_hint.test.tsx` C4(a–d).
Guide 01, 02, 04 (appended). U2 (`160827f9`): `INSTRUCTION_EN_V2` / `INSTRUCTION_SV_V2` source-identical to the base's
`INSTRUCTION_EN` / `INSTRUCTION_SV` (checked by script, string values and source bodies); `INSTRUCTION_EN` / `_SV` = the
plan's texts verbatim (checked by script against the plan's code blocks); title formula detail lines. `config.rs`:
`WRITER_DEFAULTS_VERSION = 3`; `Instruction.newer_shipped` (`skip_serializing_if` false); `from_slot`'s length step now
guarded by `< 2`, then `follow_shipped` over `_V0`, `_V1`, `_V2`, then `newer_shipped` on each remaining `Some` text;
`saved_over` (from the stored slot, false when the text is `None`), `reset_instruction` (clears it),
`keep_instruction` (new), `export_value` / `import_value` (clear it). `postcheck.rs`: 62 words / 21 phrases. Tauri:
`WriterInstructionDto.newer_shipped` (`#[serde(default)]`, from the stored instruction; `settings_of` ignores it),
command `writer_instruction_keep` (registered in `collect_commands!` and the writer test handler list); window
`writerInstructionKeep` (ACTION in `readGuard.ts`), `WriterInstruction.tsx` offer line with `NEW_SHIPPED` / `USE_IT` /
`KEEP_MINE`. Tests: inline `ucp_c5a/b/c/e`, `ucp_c7a–d`, `ucp_c8a–b`, `ucp_c9a–b`; C5(d) and C9(c) by the existing
guards unchanged; engine `ucp_c6a–d`; desktop `ucp_c8c_keep_mine_hides_the_offer`; `ucp_instruction_offer.test.tsx`
C8(d–e). Guide 01, 02, 04 (appended).
**Assumptions.** A1 `since_written` returns both hints from one transaction (the delegated helper shape). A2
`newer_shipped` is skipped from the stored slot when false. A3 the offer line sits below the "Instruction (<language>)"
label; Use it is `outline`, Keep mine `ghost`, both `size="sm"`, disabled while another instruction action runs. A4
`keep_instruction` on a language with no stored entry does nothing (creates none). A5 the version-3 step also sets
`newer_shipped` for any language beyond English/Swedish whose text is still the owner's (WV.5 "each language"). A6 in
C9(a) the phrase "most beautiful" is asserted beside the 18 words (one hit, same detail form).
**Deviations.** None from the plan. Re-derivations, exactly master plan §8 UCp: `config.rs` `w2_c1a` (`defaults_version`
2→3), `cr17_c14a` (`== 2` → `== 3`), `cr17_c14b`, `uch_c3a`, `uch_c3e` (`read.defaults_version` 2→3; other assertions
unchanged); `postcheck.rs` `uch_c5c_the_lists_hold_44_words_and_22_phrases` → `uch_c5c_the_lists_hold_62_words_and_21_phrases`
(44/22 → 62/21). Compile-only: three `Instruction { … }` literals in `config.rs` tests and `settings_of` gain
`newer_shipped: false`; `new_facts: false` in the `WriterStatus` fixtures of `a24_writer_visibility`, `cr3_mentions_ui`,
`uch_note_hint`, `w3_writer_panel`, `w3_writer_review`, `w5_carried`, `w3_writer_triggers`; `newer_shipped: false` in the
instruction fixtures of `cr34_ai_filters`, `ucj_trust_switches`, `w4_writer_settings`. No other test changed outcome.

### 2026-12-17 — review r1 (Claude Opus 5.5): APPROVED_WITH_NOTES
**Verified correct.** Perimeter: `git diff --stat f0202d29^ 160827f9` = the 31 files of U1 + U2 Files (and the
compile-only fixtures §8 names), no extra, none missing; the close commit holds only the plan and the handoff. WV.1:
`is_fact(d, trusted)` = false for `Empty`/`Dismissed`, `trusted` for `Unchecked(Some(Low))`, true otherwise; its only
caller `writer_input` passes `trust::trusted_keys(&self.settings(), settings).research.contains(key)` (`trusted_keys ∩
fill_keys`, live research slot); `decision` code unchanged; `check_context` unchanged. WV.2: `written_input` is NC's run
selection moved verbatim; `since_written` reads note and facts in one transaction with the live trust, skips `fact != false`
and `null` values (D23), and uses `note::decision` + `is_fact` on current rows/feedback; NC outcome unchanged
(`uch_writer_note` 5/5). WV.3: the line renders only when not queued/running, after the notes line, its button is
`writeTexts` (`writerRequest(id, 'write_texts')`); `trustChanged()` gains `['writer','status']`. WV.4: `INSTRUCTION_EN_V2` /
`_SV_V2` source bodies byte-identical to `f0202d29^`'s `INSTRUCTION_EN` / `_SV`, and the new `INSTRUCTION_EN` / `_SV`
equal the plan's code blocks joined by `"\n\n"` (reviewer script); title detail lines present. WV.5: `from_slot` keeps the
`< 1` and `< 2` steps (lengths now guarded `< 2`), follows `_V0`/`_V1`/`_V2`, marks remaining `Some` texts, sets 3; a slot
at 3 read as stored. WV.6: `saved_over` takes `newer_shipped` from the stored slot only and drops it when the text is
`None`; `reset_instruction` clears it, keeps the old text as a version; `keep_instruction` clears only it; export/import
clear it; `settings_of` ignores the DTO's flag; `writer_instruction_keep` = reset's language check + `stored` +
`keep_instruction` + `save_slot` (thin, H8), registered in both handler lists, `bindings.ts` regenerated (clean tree after
`export_bindings`). WV.7: 18 words appended, `perfect for`/`perfekt för` removed, `most beautiful` appended (62/21) exactly
as §4.7. Every row's test observes its boundary and fails on a wrong outcome (C2(a)/(b) the same answer with and without
trust; C3 each transition both ways; C6(b)/(d) the version-2 slots; C8(c) through the real command). Assumptions A1–A8 are
within the delegated choices and the book. H1–H8 hold (no external write; logic in `psm-research`, commands thin; no
platform concept in core). Checks (reviewer run, tree `32cdce7d`): research lib `writer::` 135, engine 75, suite
`research::uch_writer_note::` 5, desktop 12, 76 window files / 465 tests, clippy, fmt, typecheck green; the implementer's
full-suite stamp stands.
**Notes** (`backlog_uc_1217/UCp_writer_voice.md`): R1 D22 holds by construction, no row; R2 C4(c) does not assert line
order; R3 the version-3 step runs in memory until the next save (keep it for version 4); R4 the new voice invites the
`, <-ing>` rewrite (UCh-1); R5 prompt template actor `codex`.
