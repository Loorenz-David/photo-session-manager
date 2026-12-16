---
phase: UCa_illustrator_runtime
title: Usage corrections, illustrator runtime — no local drawing unless asked for, code drawings count as not drawn, a refused tap answers, one queue state for cards and pills, the view follows its current photo, a follow-up placing run, one log line per drawing
difficulty: normal
projection: no
depends_on: none
blocked_on: none
---
# UCa — Illustrator runtime (book `08D` §27.1–§27.9; changelog E39; corrections UC1–UC7, backend)

**Tracker:** APPROVED (2026-12-16, opus; review r1 APPROVED_WITH_NOTES: perimeter = the 30 declared paths of `ac46aa51`; reviewer run on the checkpoint tree: `uca_` engine 28/0, unit 3+1, desktop 1, app suite 2743/0, research engine 732/0, clippy, fmt, typecheck green; all 36 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 7 notes in `backlog_uc_illustrator/UCa_illustrator_runtime.md`)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on`:
none — this is the lane's first milestone.)

## Goal
The illustrator's backend after the 2026-12-15 work day: the setting `illustrator.local_fallback` (off by default) and,
off, a failed view with the call's reason in plain words instead of a code drawing (LF); code drawings never count as
"drawn" for Draw or the trigger (CD); a refused Draw/Redraw/Send back/Tap/Use other answers `illustration_busy` with
`drawing` or `waiting` (RT); one queue position for the card list and a new illustrator entry in the research overview,
both refreshed by events on queue and start (QS); Redraw and the trigger follow the photo now in the view's slot (FP); a
follow-up placing run for a value that arrived during a placing run (FU); one `illustrator.drawing` log line per
delivered drawing (DL).
**Not here:** any screen (UCb: the toggle, card words, pill, notice); parts, measured values, cropping, cut-out stop
(UCc); AI review (UCd); framing (UCe). The window keeps compiling: new DTO fields are optional to it until UCb.

## How to work this plan (flow.md §10; master_plan_uc_illustrator.md §3)
One runner phase of 2 units, **in order**. After each unit run its **Unit test commands**, then a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** `UCa·C<n>(<row>)`; tests named after their row (`uca_c4b_<slug>`).
- **Open details:** book `08D` §27 and §6–§7, §18; `master_plan_uc_illustrator.md` §4 (names), §6 LF, CD, RT, QS, FP,
  FU, DL (contracts), §7 (choices); `master_plan_illustrator.md` §5 DI3, DI5, IS; then the smallest option. Record each
  under **Assumptions** in the handoff.
- **Declared re-derivations** (`master_plan_uc_illustrator.md` §8, UCa list): list each in the handoff with old and
  new outcome. Every other existing test stays green unchanged.
- **Never in the suite:** OpenAI, Shopify, Capture One. Research engine rows use `psm_research::fakes`
  (`FakeImageEdit::fault` with `fakes::status(…)` / `fakes::offline()`, `FakeModel::before_call`) and the
  fixture of `crates/research/tests/engine/id2_runs.rs` (`pub(crate) fn ill()` ~232 and its `Ill` helpers `styled`,
  `shoot`, `draw`, `run`, `view`, `no_model_key` ~284–365) over `harness.rs`; app rows use `psm_testkit::TestApp` as `illustrator/id2_commands.rs` does.
- **Reviewer notes** go to `docs/implementation/backlog_uc_illustrator/UCa_illustrator_runtime.md` (new).

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | Local drawing setting and failure, code drawings not drawn, refusal error, the view follows its photo | 6 | yes (core error, research, testkit, desktop error test) |
| U2 | Queue state (card + overview + events), follow-up placing run, the drawing log line, bindings, guide | 5 | yes (research, desktop bindings, guide) |
| **Total** | | **11** | |

## Read first (whole milestone)
- Book `08D` §27 (all nine items), §6 (steps 1–6), §7.1, §18 items 1–2, §22 item 1; `master_plan_illustrator.md` §5
  DI3.5–DI3.7, DI5.1–DI5.8, IS1, IS4.
- `master_plan_uc_illustrator.md` §4.1–§4.3 (UCa parts), §4.6, §4.7, §5 (UC1–UC7 findings), §6 LF, CD, RT, QS, FP,
  FU, DL, §7 D1–D3, D5–D7, D9–D10, §8 (UCa).
- Evidence `docs/intention/evidence/usage_2026-12-15.md` §Illustrator.
- Code: `crates/research/src/illustrator/{run.rs (gate ~90, refused ~121, style_call ~328, code ~458, execute ~592,
  go ~640, draw ~753, result ~841), trigger.rs (container_sources ~79, queue_illustrate_with ~109, scan_session ~275),
  actions.rs (redraw_values ~553, mark_out_of_date ~831, illustrations_list_of ~891, illustration_draw ~1129,
  illustration_redraw ~1165, illustration_use_other ~1218, illustration_send_back ~1611, illustration_tap_piece ~1640),
  config.rs (IllustratorSettings ~220, from_slot ~259, validate ~317), place.rs (code_reason ~37, NO_CUTOUT_REASON ~43,
  view_outcome ~1307), api.rs (IllustrationCard ~21), images.rs (style_rect ~66)}`; `crates/research/src/runs.rs`
  (`tick` ~499, `start_illustrate` ~645, `line` ~811, `overview` ~854); `crates/research/src/api.rs`
  (`SessionResearch` ~82, `WriterOverview` ~100); `crates/research/src/store.rs` (`latest_drawing` ~1117,
  `illustrate_runs_of_item`); `crates/core/src/error.rs` (`IllustrationActionRefused` ~23, `code_and_data` ~218);
  `crates/illustrate/src/mask.rs`; `apps/desktop/src-tauri/src/lib.rs` (the `line_place_taken` CommandError test ~6645);
  `crates/research/tests/engine/{harness.rs, id2_runs.rs, id2_after.rs}`;
  `crates/testkit/tests/suite/illustrator/id2_commands.rs`.

## Unit 1 — Local drawing, code drawings, refusals, the current photo

**Unit id:** `UCa·U1` · **Rows:** UCa·C1–C6 · **Changes app files:** yes

### Files
New: `crates/research/tests/engine/uca_runtime.rs`, `crates/testkit/tests/suite/illustrator/uca_commands.rs`. Edited:
`crates/research/src/illustrator/{config.rs, run.rs, place.rs, trigger.rs, actions.rs}`, `crates/research/src/store.rs`
(`latest_styled_drawing`), `crates/core/src/error.rs` (`IllustrationBusy`), `crates/research/tests/engine/main.rs`,
`crates/testkit/tests/suite/illustrator/mod.rs`, `apps/desktop/src-tauri/src/lib.rs` (one CommandError test), the
re-derived tests of §8 (UCa).

### Core mechanisms (the only place unit tests are allowed)
- `place::plain_failure(why) -> String` — LF.2 (unit test in `place.rs`, one assertion per mapping row, C2(e)).
- `IllustratorSettings::from_slot` / `validate` for `local_fallback` — C1 (in `config.rs`'s test module).

### Ordered tasks
1. `local_fallback` per §4.1 (default false, validation); `run.rs` `draw`: when `style:1` has no PNG and
   `local_fallback` is off, return a delivery with no drawing and a **failure reason** `plain_failure(why)` (a new field
   of `Delivery`), which `result` writes as the run's `error` and every view's `reason` (LF.1); `illustrator.failed`
   logged. On: today's path unchanged.
2. `store::latest_styled_drawing`; use it in `illustration_draw` and in the trigger's `drawn` (CD.1–2).
3. `Error::IllustrationBusy { state }` with `code_and_data` (§4.2); `queue_illustrate(_with)` return `Queued` (§4.2);
   the five actions map `Busy` to the error (RT.1); `illustration_use_other` checks busy before the swap (RT.2).
4. FP.1 (`illustration_redraw` reads the slot's photo) and FP.2 (the follow rule in `scan_session`).
5. Re-derive the tests of §8 (UCa) that this unit touches.

### Criteria (6 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCa·C1(a) | `IllustratorSettings::from_slot` | slot without `local_fallback`; slot `{}`; no slot | `local_fallback == false` in all three | 08D §27.1; LF |
| UCa·C1(b) | same + `validate` | `{"local_fallback": true}`; `{"local_fallback": "yes"}` | reads `true`; validate refuses `"yes"` with the text "local_fallback must be true or false" and accepts `true`/`false` | 08D §27.1 |
| UCa·C2(a) | research engine run (`uca_runtime.rs`), default settings | a shot of a view with a guide; no model key; tick until the run ends | run `failed` with `error` "No AI key is set"; 0 rows in `illustration_drawings`; the view's row `failed`, reason "No AI key is set", `webp_sha` none; no `code` unit output; zero gateway calls | 08D §27.1; LF.1–2 |
| UCa·C2(b) | same | key set; `FakeImageEdit` faults with `fakes::status(429, "You have no credits remaining. Add credits …")` | run `failed`; view `failed`, reason "No AI credit left"; one style call recorded (failed); no check call; no drawing row | 08D §27.1; LF.2; evidence §Illustrator |
| UCa·C2(c) | same | key set; the image fake faults `fakes::offline()` | view `failed`, reason "Offline" | LF.2 |
| UCa·C2(d) | same, after C2(b)'s failure | 3 more ticks with the session noted each time and the quiet time passed; then `illustration_redraw(id)` | the ticks queue nothing (one run in total); Redraw queues exactly one `draw` run for the photo | 08D §27.1 "waits for Redraw"; LF.3 |
| UCa·C2(e) | `place::plain_failure` (unit) | `no key`, `day limit`, `cost limit`, `price missing`, `offline`, `the style call failed: You have no CREDITS remaining`, `the style call failed: insufficient_quota`, `the style call failed: server error` | exactly the LF.2 words for each, the last "The AI drawing failed: server error" | LF.2 |
| UCa·C3 | research engine run | `local_fallback: true`; no model key | a `code` drawing row (`source = code`), view `to_check`, reason "Drawn without style — no key" (today's outcome) | 08D §27.1 "On: today's"; LF.1 |
| UCa·C4(a) | `illustration_draw` (research engine) | the slot's photo has only a `code` drawing (made with C3's setup) | one queued run of kind `draw` (not `place`) for that photo | 08D §27.2–3; CD.2 |
| UCa·C4(b) | same | the slot's photo has a `styled` drawing | one queued run of kind `place` | CD.2 |
| UCa·C4(c) | `illustrations_list` | C4(a)'s session before Draw | the card still shows the code drawing (`webp_path` set, `style_note` "Drawn without style — no key") | CD.3 |
| UCa·C5(a) | `IllustratorApi::draw` (testkit `uca_commands.rs`) | a `draw` run for (item, photo) queued, none running; Draw on that view | `Err` whose `code_and_data()` is (`illustration_busy`, {state: "waiting"}); still exactly one open run; one `illustrator.queue_refused` line | 08D §27.4; RT.1 |
| UCa·C5(b) | `redraw`, `send_back`, `tap_piece` | that run now `running` (insert it running, as `id2_after` does) | each `Err(illustration_busy)` with state "drawing"; no run added; Tap's tap row is stored (TP2 unchanged) | RT.1 |
| UCa·C5(c) | `use_other` | a drawing with `other_sha`, its photo busy | `Err(illustration_busy)`; `drawing_sha`/`other_sha` unchanged; approval unchanged | RT.2 |
| UCa·C5(d) | the Mac command error (`apps/desktop/src-tauri/src/lib.rs` test beside `line_place_taken`) | `CommandError::from(Error::IllustrationBusy {state: "waiting"})` | `code == "illustration_busy"`, `data["state"] == "waiting"` | RT.1 |
| UCa·C6(a) | `illustration_redraw` (research engine) | view V drawn from photo A (styled, delivered); the session's order changed so photo B fills V's container; one scan | V's row `out_of_date`; then Redraw queues `draw` for **B**, not A | 08D §27.7; FP.1; evidence session 272 |
| UCa·C6(b) | trigger scan | C6(a)'s state without Redraw; B ready; B had an earlier finished run for another view's container before the change; quiet time passed | exactly one `draw` run for B queued by the scan; V's card keeps A's WebP, state `out_of_date`, until B's result | FP.2 |
| UCa·C6(c) | trigger scan | C6(b) after B's run finished; 3 more scans | no further run for B | FP.2 "ends the follow" |
| UCa·C6(d) | trigger scan | as C6(b) but B already has a styled drawing | nothing queued by the scan | FP.2; CD.1 |
| UCa·C6(e) | trigger scan | as C6(b) but B's follow run failed (LF off, no key) | 3 more scans queue nothing | LF.3 |

**Unit test commands:** `cargo test -p psm-research --test engine uca_runtime::` · `cargo test -p psm-research --lib
illustrator::` · `cargo test -p psm-research --test engine id2_` · `cargo test -p psm-testkit --test suite
illustrator::` · `cargo test -p psm-desktop illustration_busy`.

## Unit 2 — One queue state, the follow-up run, the log line

**Unit id:** `UCa·U2` · **Rows:** UCa·C7–C11 · **Changes app files:** yes

### Files
New: `crates/research/tests/engine/uca_status.rs`. Edited: `crates/research/src/runs.rs` (`illustrate_line`, overview
entry, the start event), `crates/research/src/api.rs` (`SessionResearch.illustrator`, `IllustratorOverview`),
`crates/research/src/illustrator/{api.rs (card fields), actions.rs (list states), trigger.rs (queue event), run.rs (FU,
DL)}`, `crates/illustrate/src/mask.rs` (`SilhouetteStats`, `stats`, `cropped`), the desktop DTOs that mirror
`IllustrationCard` and `SessionResearch` if any (`apps/desktop/src-tauri/src/commands/{illustrations.rs, research.rs}`),
`apps/desktop/src/services/bindings.ts` (regenerated), `crates/research/tests/engine/main.rs`, `docs/guide/
{02_architecture.md, 04_change_impact.md, 05_working.md}`.

### Core mechanisms
- `Mask::stats` — C11(c) (inline unit test in `mask.rs`: a 100 × 50 mask with a 20 × 10 block at (10, 5) → bbox
  (10, 5, 29, 14), fill 0.04, offset (−0.30, −0.70 … exact values computed in the test from the definition)).

### Ordered tasks
1. `illustrate_line` (QS.1); the card list uses it (QS.2: `queued` + `queue_before`, `drawing` = running).
2. Events on queue and start (QS.3).
3. The overview's illustrator entry (QS.4), one grouped query.
4. FU in `go`/`result` (the asked-with keys kept in memory for the run's `result`; after commit, the follow-up).
5. DL: `Mask::stats`, the line in `result`.
6. Bindings, guide (`02` the overview's illustrator entry; `04` rows "queue position → card and pill"; `05` the
   new log lines).

### Criteria (5 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCa·C7(a) | `illustrations_list` (research engine `uca_status.rs`) | a research run of another session `running`; the illustrator's `draw` run for view V queued | V's card `state == "queued"`, `queue_before == Some(1)` | 08D §27.5; QS.1–2 |
| UCa·C7(b) | same | two more illustrate runs queued later for sessions S2, S3; read S3's list | S3's card `queued`, `queue_before == Some(3)` | QS.1 |
| UCa·C7(c) | same | V's run started (tick with nothing else running) | V's card `state == "drawing"`, `queue_before == None` | QS.2 |
| UCa·C8(a) | `overview(None)` | C7(a)'s state | the session's row has `illustrator == Some({state: "waiting", before: Some(1), needs: 0, failed: 0, sku: <item's SKU>})`; research `state == "none"` when the session has no research run | 08D §27.6; QS.4 |
| UCa·C8(b) | same | the run running | `illustrator.state == "drawing"`, `before == None` | QS.4 |
| UCa·C8(c) | same | no open run; rows: one `needs_points`, one `needs_check` unapproved, one `to_check` unapproved, `needs_approval` on; and a second session with one `failed` row | first `{state: "needs_you", needs: 3, failed: 0}`; second `{state: "failed", needs: 0, failed: 1}`; with `needs_approval` off the first has `needs: 2` | QS.4 |
| UCa·C8(d) | same | a **published** session: (1) with only delivered rows; (2) with an open run | (1) no illustrator entry; (2) an entry with `state` `waiting`/`drawing` | QS.4; D7 |
| UCa·C9(a) | events (the harness's event sink) | Draw on a view (queued) | exactly one `IllustrationsChanged {session}` and at least one `ResearchChanged {session}` after the insert; a refused second Draw emits neither | 08D §27.4–5; QS.3 |
| UCa·C9(b) | same | tick starts the run | one more `IllustrationsChanged {session}` | QS.3 |
| UCa·C10(a) | research engine `place` run | view with lines L1 (value set) and L2 (`spots`, no value) on a styled drawing; `FakeModel::before_call` on the spots unit writes L2's value (through the store, as measuring would) | after the run: L2 unplaced in the stored geometry; exactly one new queued `place` run for the photo; `illustrator.follow_up … lines=1` logged | 08D §27.8; FU.1; evidence session 301 |
| UCa·C10(b) | same | no value arrives during the run | no run queued after it | FU.1 |
| UCa·C10(c) | same | as C10(a) but the session is published (or `auto` off) | no run queued; the view stays `needs_points` | FU.2; D9 |
| UCa·C10(d) | same | C10(a)'s follow-up run runs with a spots answer for L2 | L2 placed (origin `model`); no third run queued | FU.3 |
| UCa·C11(a) | log (captured as `id2_c20d` does) | a full styled `draw` run with a cut-out | one `illustrator.drawing` line whose `size`, `silhouette`, `fill`, `offset` equal `Mask::stats` of the stored drawing's cleared silhouette and its size, `mask` the cut-out bbox, `crop` `style_rect(mask)` to 3 decimals | 08D §27.9; DL |
| UCa·C11(b) | same | a `place` run on that drawing; a run that delivers nothing (C2(a)) | the place run: one line with `mask=none crop=none`; the failed run: no `illustrator.drawing` line | DL |
| UCa·C11(c) | `Mask::stats` (unit) | the mask of the Core mechanisms bullet; an empty mask | the values of the bullet; `None` | DL |

**Unit test commands:** `cargo test -p psm-research --test engine uca_status::` · `cargo test -p psm-illustrate --lib
mask::` · `cargo test -p psm-research --test engine overview::` · `cargo test -p psm-testkit --test suite
illustrator::` · `cargo test -p psm-desktop export_bindings`.

## Files expected to change
As U1 and U2 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- How `Delivery` carries the failure reason and how `result` writes it (the observable is C2's).
- Where the asked-with keys live between `go` and `result` (a field of the runner; nothing stored).
- Whether `illustrate_line` reuses `line()` or reads the runs once itself (one source either way, QS.1).
- The order of fields in the log line is §4.6's; spacing exactly as written.

## Manual try-out (owner; this Mac, dev data, see master plan §10)
1. Start the app on the dev data. In Settings › Illustrator nothing new shows yet (the switch comes next phase).
2. Take away the OpenAI key (Settings › Research › keys), open a session with a Dimensions view, press **Redraw** on
   a drawing: after a moment the card says **Failed** with "No AI key is set" — no rough local drawing appears.
3. Put the key back and press **Redraw**: a real drawing comes.
4. Re-order a chair session's photos so another photo fills the drawing's shot: the old drawing fades, and a new one is
   drawn from the new photo by itself.
5. Press Draw twice quickly: the second tap is refused (the next phase shows the words on the card).

## Guide files
`docs/guide/02_architecture.md` (overview's illustrator entry, `illustrate_line`), `04_change_impact.md` (append: queue
position, local fallback setting, follow-up run), `05_working.md` (log lines `illustrator.drawing`, `.failed`,
`.follow_up`).

## Review log

### 2026-12-16 — implement r1 (Claude Opus 5.5, `pipeline-implementer`; the runner's Codex sessions were out of usage)
**Inherited state.** The runner's first Codex session (gpt-6-sol, 08:02–08:27) stopped at its usage limit and left
both units' changes uncommitted and interleaved in the same files (no handoff, no commit, its log overwritten). This
session reviewed every hunk against the plan and §6 contracts, kept what was right, corrected the rest (below), wrote
or tightened every row's test, and made **one** `CHECKPOINT (not approved):` commit for U1 + U2 (splitting the shared
files into a U1 commit would need interactive staging and give a U1 commit never tested on its own).

**Built.** U1: `IllustratorSettings.local_fallback` (default off, `validate`); LF in `run.rs` (`Delivery.failure`,
`place::plain_failure`, run `error` + every view's `reason`, `illustrator.failed`); `store::latest_styled_drawing` in
Draw and the trigger (CD); `Error::IllustrationBusy {state}` + `trigger::Queued`, the five actions answer it, Use other
checks before the swap (RT); Redraw reads the container's photo, the scan's follow rule (FP). U2:
`ResearchService::illustrate_line` (shares `runs_in_line` with `line()`), card `queued` + `queue_before`;
`IllustrationsChanged` + `ResearchChanged` on queue and start; `SessionResearch.illustrator` (`illustrator_overview`:
the open drawing runs and their places from the line the overview already reads, the rows from one statement, a
`UNION` of two index-driven selects grouped by session); FU in `result`; DL (`Mask::stats`,
`Mask::cropped`, the `illustrator.drawing` line); desktop DTOs (`queue_before?`, `illustrator?`, optional to the
window), `bindings.ts` regenerated; guide 02, 04, 05.

**Corrections to the inherited code.** (1) The card's photo had been switched to "the container's photo first", which
changed `source_photo_id`, `corrections_today` and `piece_tap` of out-of-date cards and contradicted C6(b); reverted to
the drawing's source photo (QS.2 "source photo"). (2) FP.2 follow used the earliest out-of-date mark and had no
open-run or LF.3 "latest run failed" exclusion; now the latest mark, no open run, latest run not failed. (3)
`Mask::stats` mixed pixel-index and pixel-area centres (offset −0.305 for the plan's −0.30); now pixel areas.
(4) `illustrator.failed` was logged only for LF failures; now for every run ending with no drawing (§4.6).
(5) `illustrate_line` duplicated `line()`'s reading; one source now. (6) Tests tightened to each row's exact outcome
(C2(a) no `code` output, C2(b) exact calls, C4 queued kind+photo, C5(a) `queue_refused` line, C5(c) approval, C6(b)
built on a *finished* earlier run with the card checked before and after B's result, C6(e) a failed *follow* run,
C7(c)/C8(b)/C9(b) started by the runner's turn instead of SQL, C8(a) SKU, C9(b) exactly one event, C10(a) geometry and
the `follow_up` line). (7) At the closing gate the inherited overview query (one `LEFT JOIN` over every
illustration) was refused by the query-plan check `cr32_query_plans` (scans of `sessions` and `illustrations`, an
automatic index); rewritten index-driven (`sessions_unpublished`, `research_runs_state`, the illustrations
`(session_id, view_id)` key), no ALLOWED entry added. (8) Three clippy findings (collapsible `if`s, a needless borrow).

**Judgment calls.** C2(b) "one style call": MC-A9 retries a 429 (transient), so the one `style:1` call records three
failed attempt rows; the test pins exactly those, and no check call (the retry policy is outside this plan). Card busy
state follows the card's source photo, so an out-of-date card stays `out_of_date` while its follow (or Redraw) run for
the new photo waits — **UCb note:** RT.4's "Waiting…" after Redraw on an out-of-date card will not be answered by
`queued` on that card; end it on the next `illustrations_changed` or 4 s. FP.2 with several out-of-date views uses the
latest mark. `Mask::stats` offset measured on pixel areas (the bullet's "−0.70" read as a slip; from the definition dy =
−0.30). C10(c) uses `auto` off. Tap the piece still emits `IllustrationsChanged` when refused (its tap row was stored,
TP2).

**Re-derivations.** Declared (§8): `id2_c14b`, `id2_c18a`, `id2_c18b` (both halves), `id2_c18c`, `id3_c23` (no-key
half) set `local_fallback: true`; `id3_c17b`, `id2_c29b` `"drawing"` → `"queued"`; `id2_c18d` unchanged. Found: 
`id2_c19c_spots_cannot_run_needs_points` and the no-key half of `cr34_parts::cr34_c16b_none_found_or_no_call_asks_where_each_part_is`
set `local_fallback: true` (their no-key code drawing is the premise);
`id2_c15a_full_styled_run` and testkit `id2_c30a_one_event_after_the_run_commits` `IllustrationsChanged` 1 → 3 (QS.3);
`id2_c7a_defaults_field_by_field` 9 → 10 fields (`local_fallback: false`). Compile-only: `overview.rs` row literal,
the desktop test card literal; visibility only: `id2_after::logged`, `id2_commands::Ill` helpers `pub(crate)`. No
Draw/Redraw/Send back/Tap/Use other test expected `Ok` on a busy photo.

### 2026-12-16 — review r1 (Claude Opus 5.5, `pipeline-reviewer`): APPROVED_WITH_NOTES
**Verified correct.** Perimeter: `git show --stat ac46aa51` = the 30 declared paths (production, tests, guide, plan;
the handoff committed separately by the runner). Checks run by the reviewer on the checkpoint tree: `cargo test -p
psm-research --test engine uca_` 28/0; `--lib uca_` 3/0; `psm-illustrate --lib mask::` 1/0; `psm-desktop uca_` 1/0;
the whole app suite `psm-testkit --test suite` 2743/0 and the whole research engine 732/0 (re-run because the
implementer's full-suite stamp predates its overview query rewrite); clippy `-D warnings`, fmt, typecheck green. Read
against §6: LF (`draw` returns `failure = plain_failure(why)` only when a mask exists and the setting is off; no mask
keeps `NO_CUTOUT_REASON`, as §8 says for UCa), CD (`latest_styled_drawing` in Draw and the trigger; a `place` run's
own lookup unchanged), RT (`Queued::Busy{running}` → `IllustrationBusy` in all five actions; Use other checks before
the swap; refused queue emits nothing), QS (`run_places` = running 0, queued index + running count; card `queued` /
`drawing` from the source photo's open run; overview entry by one grouped `UNION` query, precedence and counts as
QS.4; events on queue and start), FP (Redraw reads `container_sources`; follow = latest out-of-date mark newer than
every run of P, no open run, latest run not failed, no styled drawing), FU (asked-with snapshot from `go`, follow-up
only when delivered, `auto` on and unpublished; busy ignored), DL (stats of the cleared silhouette, PNG header size,
mask bbox and `style_rect` to 3 decimals; `none` for place). Each of the 36 rows has a test at its boundary that
asserts the exact outcome and fails on a wrong one (C4(a) fails if Draw uses `latest_drawing`; C6(d) if the trigger
ignores CD; C9(a) counts exactly one event and none on refusal). Re-derivations: premise-only (`local_fallback: true`
added; `drawing` → `queued`; event count 1 → 3; defaults 9 → 10), as declared. Assumptions: none contradicts the
book; Assumption 3 meets row C6(b) but leaves §27.4 for UCb (note 1). H1–H8 hold (no external write, no RAW, the
illustrator's existing image path only, core error is platform-free, commands map DTOs only).
**Notes** (in `docs/implementation/backlog_uc_illustrator/UCa_illustrator_runtime.md`): Redraw on an out-of-date
card does not show `queued` on it (UCb); a refused Tap emits `IllustrationsChanged` (UCb RT.3); out-of-credit 429
retried thrice; C11(c) bullet slip (−0.70 → −0.30); FP.2 `latest_failed` branch untested; one checkpoint for two
units; full suite stamp predated the last fix.
