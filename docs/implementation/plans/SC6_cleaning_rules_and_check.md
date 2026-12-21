---
phase: SC6_cleaning_rules_and_check
title: Which photos are cleaned — the applies rule, jobs at arrival and on change, the set stamped on a photo, pinning with the recipe, the person's clean-up actions as retouch, the Check clean-up status and the publish warning
difficulty: high
projection: done (r0 2026-12-21 AMENDMENTS_REQUIRED; L1–L25 folded as Amendments v2; no new round)
implementer: default
depends_on: [SC5_evening_and_set_extension]
---
# SC6 — Cleaning rules and Check clean-up (book `10M` MC-SR11, MC-SR12, MC-SR7 §6; R-N7; `10L` SR7, SR10, SR12, SR17, SRS7; M-SR5, M-SR7, M-SR12, M-SR13; amended N14)

**Tracker:** APPROVED (2026-12-21, opus — review r1 APPROVED_WITH_NOTES: sc6_rules + sc2/cr32/p01 73/73, psm-core lib 439/439, clippy, fmt, typecheck, cr30_read_guard 15/15 green; implementer's full-suite stamp stands)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/SC5_evening_and_set_extension.md` reads APPROVED.)

## Goal
Clean-up becomes part of the product's flow: it runs by itself on every native arrival that is not a Condition photo,
follows reclassification, stops at published photos, treats the person's own clean-up actions as retouch, marks unsure
results with a reason, and tells the publish confirmation about them without blocking it.
**Not here:** the screens (SC8–SC10); calibration (SC7); the allowance beyond the edge (SC11).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3, §4.3–§4.8, §5 PC-3, PC-4, PC-9 · book `10M`
**MC-SR11**, **MC-SR12**, MC-SR7 §6, MC-ND9 §2, §4, MC-ND10 §1 · book `10L` SR7, SR10, SR12, SR14, SRS7, §What the
photographer gets 3, 6 · book `07A` MC-10 (the frozen confirmation text) · book `07B` · changelog 44 (unreviewed photos
publish as main) · `crates/core/src/services/{studio.rs, develop.rs, review.rs, publish.rs (`confirm`, `preview`),
arrival.rs, storage.rs}`, `crates/core/src/mechanisms/publish.rs` (`publish_summary`),
`crates/integrations/src/develop/jobs.rs`.

## Files expected to change
`crates/core/src/mechanisms/studio_cleanup.rs` (`applies_to`, `status_of`, `similar_colour`),
`crates/core/src/mechanisms/publish.rs` (the Check clean-up line of the summary), `crates/core/src/domain/studio.rs`,
`crates/core/src/services/{studio.rs, develop.rs, arrival.rs, review.rs, publish.rs, storage.rs, readiness.rs}`,
`crates/core/src/services/history.rs` (`StepKind::Cleanup`, appended), `crates/infra/src/sqlite/{ensure.rs, studio.rs}`
(`photo_cleanup.pinned`, `pinned_evening`), `crates/integrations/src/develop/jobs.rs`,
`apps/desktop/src-tauri/src/commands/studio.rs` (`cleanup_set_enabled`), `apps/desktop/src-tauri/src/lib.rs`,
`apps/desktop/src/services/{bindings.ts, studio.ts}`, `apps/desktop/src/lib/query/{bridge.ts, readGuard.ts}`,
`crates/testkit/tests/suite/native/{mod.rs, sc6_rules.rs}`, `docs/guide/02_architecture.md`,
`docs/guide/04_change_impact.md`.

## Core mechanisms (the only functions that may have unit tests)
`mechanisms::studio_cleanup::applies_to(source, classification, enabled, preset) -> Parts` (MC-SR11 §1),
`status_of(results) -> (CleanupStatus, reasons)` (MC-SR12 §1), `similar_colour(region, piece_parts)` (§2).

## Tasks (in order)
1. `applies_to` (§1): native ∧ classification `main` or `unreviewed` ∧ `enabled` ∧ the preset's part. Otherwise the
   render key's `cleanup` is `"off"`. Condition and Deleted photos never get clean-up, in previews or outputs.
2. The set is stamped on `photo_cleanup.set_id` at arrival (the active set) and never changes by itself (§4); the row
   is created in the arrival's transaction for a native photo.
3. Jobs (§3): a `studio_cleanup` job at arrival for every native photo not placed as Condition; on reclassification
   into `main` or `unreviewed` with no decisions for the current key (§2); when a following photo's decision key
   changes (a new wide plate, calibration, roller kind, set revision, the evening switch). Reclassification changes the
   effective value and so the render key.
4. Evening for a pinned photo (§5): the value pinned at confirmation. Turning the set's switch changes the decision key
   of every following photo without an override, and only theirs.
5. Pinning (§6): at confirmation (NE6's transaction) the photo's decision key, decision file, plate ids and effective
   evening are pinned with its recipe (`photo_cleanup.pinned = 1`); nothing automatic reaches a pinned photo.
6. The person's clean-up actions on one photo — `cleanup_set_enabled`, `cleanup_mark_roller`, `cleanup_unmark`,
   `cleanup_set_evening` — are MC-ND9 §2's "person writes the photo layer" (retouch, dirty, replacement by MC-ND9 §4),
   each one undo step (`StepKind::Cleanup`). Automatic clean-up is never a retouch.
7. Status and reasons (MC-SR12 §1–§2): `status_of`; the closed list `camera_moved` (reserved, N14: only the
   anticipated per-shot plate method would record it; the first build never does), `similar_colour`, `outside_zone`,
   `no_method`, `set_region_unknown`. Photos clean-up does not apply to carry no status.
8. Publishing (§3): never blocked; `preview` and the confirmation list the photos marked Check clean-up by name with
   their reasons ("Check clean-up: <file> (set outline unknown; roller near a part of similar colour)"); the line is part of
   the frozen confirmation text.
9. Storage (MC-SR7 §6): a plate file is never removed while a `photo_cleanup` row references it; a superseded wide
   plate no row references may be cleared by the budget (10F kind `plates`).
10. Timing: each `studio_cleanup` job records a `studio_cleanup` measure (ms); `Readiness` gains `cleanup_p95_ms`
    (reported, not part of `ready`). Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC6·C1 | `applies_to` (unit), one test per row | source {native, capture_one} × classification {unreviewed, main, condition, deleted} × enabled {true, false} × preset rollers {on, off} (32 rows) | rollers apply exactly for native ∧ (unreviewed ∨ main) ∧ enabled ∧ on (2 of the 32); set extension likewise by its own preset part | MC-SR11 §1, M-SR12 |
| SC6·C2(a) | `TestApp`: a roller scene arrives in a native session, `tick` | placed as a main shot; placed as Condition by 10G §4 rule 4 | the first has a `studio_cleanup` job, a decision file and a cleaned preview; the second has no job, no decision file and its preview is byte-identical to the 10K rendering | MC-SR11 §1, §3, 10L SR7, SR12 |
| SC6·C2(b) | `ReviewService::classify` | a cleaned Main photo → Condition → Main | as Condition: render key `cleanup = "off"`, preview and output byte-identical to the 10K rendering; back as Main: cleaned again from the cached decisions (no new finder run) | MC-SR11 §2, M-SR5, M-SR12 |
| SC6·C2(c) | same | a photo that arrived as Condition, reclassified to Main | a `studio_cleanup` job is queued; after `tick` it is cleaned | MC-SR11 §2 |
| SC6·C2(d) | `cleanup_set_enabled(photo, false)` | a cleaned photo | preview and output byte-identical to the 10K rendering | 10L §What the photographer gets 4, M-SR5 |
| SC6·C2(e) | publish (`with_fake_shop`) | an unreviewed cleaned photo in the frozen main list | the uploaded image is the cleaned one | MC-SR11 §1, M-SR12 |
| SC6·C3(a) | arrival, then the active set changes | a photo stamped with set 1; set 2 made active; a new wide plate taken in set 2 | the photo's `set_id` stays 1 and its decision key is unchanged | MC-SR11 §4 |
| SC6·C3(b) | a new wide plate for the set (Retake wide plate) | photos `following` ×2 and one whose session was published | the two following photos get new decisions; the published one's decision key, file and output are unchanged | MC-SR11 §3, §6, M-SR12, 10L SRS7 |
| SC6·C4(a) | `studio_set_even_background(true)` | following photos: one without override, one with override `false`; one pinned at confirmation while the switch was off | only the first one's decision key changes and it is re-cleaned; the pinned photo stays un-evened | MC-SR11 §5–§6, 10L SR14 |
| SC6·C5(a) | `PublishService::confirm`, then studio changes | after confirmation: a roller kind saved, the outline edited, a new calibration revision | each pinned photo's `decision_key`, decision file, plate ids, effective evening and output file (name and bytes) are unchanged | MC-SR11 §6, M-SR12 |
| SC6·C5(b) | `cleanup_mark_roller` on a published photo | — | its `retouch_gen` + 1, its session dirty, the next publish replaces exactly that photo; one undo restores marks and counters' effect | MC-SR11 §6, MC-ND9 §4 |
| SC6·C5(c) | an automatic re-clean of a following photo in a session with a ready link for another photo | a new wide plate | no `retouch_gen` or `change_seq` moves | MC-SR11 §6 |
| SC6·C6 | `status_of` (unit), one test per row | nothing found, nothing evened; a region rebuilt; evened only; a region rebuilt + reason `similar_colour`; reason `no_method` only; reasons `no_method` + `set_region_unknown` | `none_found`; `applied`; `applied`; `check` [similar_colour]; `check` [no_method]; `check` [no_method, set_region_unknown] | MC-SR12 §1, M-SR13 |
| SC6·C6(g) | `similar_colour` (unit) + the job | a violet roller (hue 280°, saturation 0.6) touching a piece part of hue 290°, saturation 0.5; hue 300°; hue 290° with saturation 0.1; hue 290° but 2 % of the long edge away | reason; none; none; none | MC-SR12 §2 |
| SC6·C6(h) | the job | a roller accepted on a textured floor (surround unavailable); the wide plate `stale` for the photo with the shot's set extension on; both at once | [no_method]; [set_region_unknown]; [no_method, set_region_unknown] — `camera_moved` is recorded in none of them (reserved) | MC-SR12 §2, MC-SR8 §3, 10L SR17 |
| SC6·C7(a) | `PublishService::preview` and `confirm` (`with_fake_shop`) | a session with one `check` photo (reasons `set_region_unknown`, `similar_colour`) and two clean ones | the preview names it with both reasons; `confirm` succeeds; the photo is uploaded as shown; the run's frozen confirmation text contains the line | MC-SR12 §3, M-SR13, 10L SR10 |
| SC6·C8(a) | `StorageService::tick` under a low budget | a superseded plate still referenced by a pinned photo's `photo_cleanup`; a superseded plate nothing references | the first stays; the second is cleared | MC-SR7 §6 |
| SC6·C8(b) | `ReadinessService::get` | three clean-up jobs of 800, 900 and 2 500 ms | `cleanup_p95_ms` = 2500 | M-SR7, PC-9 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The wording of each reason in the confirmation line (roller near a part of similar colour; change outside the zone;
  no method available; set outline unknown).
- Whether decision-key changes are detected when the studio change is saved or lazily by a sweep job (C3(b) and C4(a)
  must hold after `tick`).

## Manual try-out (owner; about 5 minutes; controls arrive with SC8–SC9)
1. `cargo test -p psm-testkit --test suite -- native::sc6_rules::` — every line ends `ok`.
2. In a native session, photos of pieces on coloured rollers can already arrive cleaned if a roller kind exists; without
   one (the normal state until SC8) nothing is found and nothing changes.

## Guide files
`docs/guide/02_architecture.md` (§Studio clean-up: which photos, jobs, pinning, Check clean-up),
`docs/guide/04_change_impact.md` (rows: "a studio change must change the decision key", "a person's clean-up action is a retouch").

## Notes
- C1 is 32 tests, enumerated from the four factors; no sampling.
- 10L's constraint text says "outputs with clean-up only for Main"; 10M MC-SR11 §1 (which wins on mechanisms) includes
  `unreviewed`, as changelog 44 publishes them as main photos. C2(e) follows 10M.
- Projection: every reason of MC-SR12 §2 the first build records has a producing row (C6(g), C6(h), SC4·C5, SC4·C2(c),
  SC5·C6); `camera_moved` is reserved (N14) and C6(h) shows it is never recorded; MC-SR11 §3's three triggers against
  C2, C3, C4.
- N14 (2026-12-20): `camera_moved` reserved; C3, C5(c), C6, C6(h) and C7(a) re-scoped to the wide plate and the
  first-build reasons. The criteria count is unchanged.

## Orchestrator note (2026-12-20, owner N16, R55; binds this plan)
10L SR18 / 10M MC-SR9 §8: rollers are removed in any scene (hand-held, close-ups, other objects); the photographer
keeps roller-coloured things out of shot. A photo whose Subject mask is **untrusted** still gets its found roller
regions rebuilt (`surround`), but the location gate, the shift and the contact shadow do not run, Subject and
Background layers are not applied, and the status gains `mask_untrusted` (Check clean-up).
`mask_untrusted` joins the Check clean-up reasons; add one row: a close-up with an untrusted mask is cleaned and marked
Check clean-up. NE7's Subject/Background application skips the layers when the photo's decision says `mask_untrusted`.

## Orchestrator note (2026-12-21, owner: trace logging; binds this plan)
The owner asked that clean-up be traceable from the log when real sessions go wrong. Every clean-up job writes
`tracing::info!(target: "psm::studio", …)` lines (the app's log is INFO; ids and numbers only, no file paths, no pixels):
- `cleanup.started photo=<id> set=<id|none> key=<decision key> cause=<arrival|reclassified|calibration|decision|set_changed|manual>`;
- `cleanup.skipped photo=<id> why=<condition|published|disabled|pinned|not_native|no_set>` (each place the applies
  rule or the job says no);
- one `cleanup.candidate photo=<id> kind=<id> box=<x,y,w,h as fractions, 3 decimals> hue_share=<0..1>
  shape=<score> height_px=<n> verdict=<accepted|rejected> why=<rule that decided>` per candidate the finders
  returned, at most 20 per photo, then `cleanup.candidates_truncated photo=<id> more=<n>`;
- `cleanup.method photo=<id> region=<index> method=<surround|plate_copy|…> mask=<trusted|untrusted>`;
- `cleanup.done photo=<id> status=<none_found|applied|check> reasons=[…] found=<n> ms=<elapsed> result=<first 12 hex of the hash>`;
- `tracing::warn!` `cleanup.audit_failed photo=<id> <the AuditFailure's Display>` and `cleanup.failed photo=<id> error=<…>`.
If a finder drops a candidate without saying why, give its return value the reason (`crates/infra/src/imaging/studio/finders.rs`
and its callers are in this phase's perimeter for that purpose only; finder behaviour unchanged).
**Row SC6·C-LOG:** with the log captured (the thread-scoped capture of `lv2_current_shot.rs`), (a) a native roller
photo's arrival writes, for that photo id, `cleanup.started cause=arrival`, at least one `cleanup.candidate … verdict=accepted`
and `cleanup.done status=applied`; (b) a Condition photo writes `cleanup.skipped … why=condition` and no `cleanup.done`;
(c) a scene with a roller-coloured object the finder rejects writes that candidate with `verdict=rejected` and a non-empty `why`.
Guide: `docs/guide/02_architecture.md` §Studio clean-up gains "Tracing clean-up: grep the log for `psm::studio` and the photo id".

## Amendments v2 (projection r0, 2026-12-21; orchestrator; these win over the text above where they differ)
Ledger: `handoffs/reviewer/handoff_SC6_cleaning_rules_and_check_projection_r0.md`.
- **L1 Files.** Add to Files expected to change (and the first two to Read first): `crates/integrations/src/develop/mod.rs`
  (the `studio_cleanup` job step), `crates/integrations/src/studio/mod.rs` (`register_photo`, `decide_photo`,
  `decisions_of`, `shot_preset`), `crates/core/src/ports/{store.rs, studio.rs}`, `crates/infra/src/sqlite/{store.rs,
  develop.rs}`, `crates/core/src/domain/{develop.rs, publish.rs}`, `crates/core/src/services/template_placement.rs`,
  `crates/core/src/ports/` finder port (L20). `crates/core/src/mechanisms/cleanup.rs` is **not** changed (L11).
- **L2 Reclassification seam.** One seam that every classification writer reaches: after the transaction of a step that
  changes classification, the photos the step names (as `History::announce` lists them) are re-resolved and, when
  clean-up applies and no decisions exist for the new key, a job is queued. Writers covered: `template_placement::classify`
  (Mac and phone), placement rule 5, transfer (`review.rs`), restore, and undo/redo of Classify/Move/Transfer.
  C2(b)/C2(c) Boundary: `template_placement::classify`. Add **C2(i)**: undo of a Classify to Condition restores the
  cleaned render key.
- **L3 Arrival.** The `photo_cleanup` row (set stamped) is written in the arrival transaction; the job is queued after
  `place_arrival` from the placed classification; when not queued, `cleanup.skipped why=condition` is logged there.
- **L4 Following = not pinned.** "Following" means `photo_cleanup.pinned = 0` (any develop pin state except a
  published pin); `queue_following_registrations`' SQL changes accordingly; triggers reach only rows whose stamped
  `set_id` is the changed set. C3(b)'s fixture gains a `look_pinned` unpublished photo, which is re-decided.
- **L5** Registration and decisions both use the row's stamped set (the active set only for a row without one).
- **L6 Counters.** A person's clean-up action, when clean-up applies to the photo and the action changed its inputs,
  bumps `retouch_gen` and the session's `change_seq` in the action's own transaction; the later automatic refresh
  moves `adjusted_gen` only. (Reading of MC-ND9 §4 for a render key that changes asynchronously; recorded in backlog.md.)
- **L7 Undo step.** `StepKind::Cleanup` holds `(enabled, marks, even_override)` and the `DevelopState` before/after,
  written through `StoreTx` in the history transaction. On a following photo the action makes it `look_pinned`,
  `by_hand = true`, `look_rev` = current. C5(b) outcome becomes: after the mark, `retouch_gen` = published + 1, session
  dirty, the next publish replaces exactly that photo; after one undo, marks = before, render key = the pre-mark key
  (cached decision file reused), `retouch_gen` = published + 2, and the next publish uploads bytes equal to the pre-mark
  output. Add to C2(d): on a following photo the action leaves it `look_pinned`, `by_hand = true`.
- **L8 Pinned photo re-decided by a person (orchestrator reading, by MC-ND9 §6's analogy; backlog.md for 10M wording).**
  A job caused by a person's action on a pinned photo (clean-up action or reclassification) re-decides it on its pinned
  plate ids and pinned evening and on the current roller kinds, outline, finders and methods. Add **C5(d)**: a pinned
  photo, a roller kind then changed, then `cleanup_mark_roller` → the new decisions use the pinned plate ids and pinned
  evening; the new kind's band is used.
- **L9** C5(a) input becomes "a roller kind saved, the outline edited, the evening switch turned"; the calibration case
  moves to SC7 (already C4(a) there). Task 3's "calibration" trigger is wired by SC7.
- **L10** Never storage candidates: the decision file and shadow field of every pinned row and of every row's current
  `decision_key`. C8(a)'s fixture adds a pinned photo's decision file that stays after the tick.
- **L11 Plates are kept (10F "Clean plates are a kept kind").** The budget never clears a plate file, referenced or not;
  no new `CleanupKind`. Task 9 becomes: plate files (and their analysis/mask files) are never candidates. C8(a)
  outcome: both plates stay; the unreferenced superseded plate is listed nowhere as a candidate.
- **L12 `similar_colour`.** Roller hue/saturation = circular mean hue and mean saturation of the region's pixels on the
  analysis rendition (the HSV `ColourFinder` reads); piece part = the piece pixels (Subject mask minus roller regions)
  within 1 % of the long edge of the region, taken as one part with circular mean hue and mean saturation; reason when
  both saturations ≥ 0.2 and the circular hue difference ≤ 15°. C6(g)'s four cases are unit cases; the job half is the
  first case through `TestApp` (reason recorded).
- **L13** Add `mask_untrusted` to Task 7's list, the delegated wording list and one `status_of` row (a region rebuilt
  + `mask_untrusted` → `check` [mask_untrusted]); add **C6(i)**: the job on a close-up whose mask is untrusted → the
  roller rebuilt (`surround`), no shift, status `check` [mask_untrusted]. Trace 10M MC-SR9 §8, N16.
- **L14** C-LOG is folded into C2 as **C2(f), C2(g), C2(h)** (its (a), (b), (c)); Trace "owner 2026-12-21, trace
  logging; 10L SR12". Criteria stay C1–C8.
- **L15** `Parts { applies, rollers, set_extension }` (registry, master plan §4.3). C1: in each of the 32 rows the
  preset's `set_extension` is the opposite of `rollers`; outcome `applies = P`, `rollers = P ∧ r`,
  `set_extension = P ∧ ¬r`, P = native ∧ (unreviewed ∨ main) ∧ enabled. The finders do not run when `rollers` is off.
- **L16** C2(b): the fixture shot has the default preset; outcome back as Main: `decision_key`, `result_hash`, the
  decision file's bytes unchanged and the stored render key equal to the first cleaned one (a job may run and reuses the
  file).
- **L17** The "10K rendering" reference = `render_now` of the photo's current spec with `studio_cleanup = "off"`
  (PC-3), plus the stored render key equal to `render_key(resolved_hash, "off", purpose)`.
- **L18** `<file>` = the RAW's file name; reasons in stored order; `PublishPreviewItem` gains
  `cleanup_check: Vec<(photo_id, file, reasons)>`; the line is appended last in the confirmation text. Photo separator
  and the six reason wordings are delegated.
- **L19** Rows per path: import = arrival; copy = the original's `set_id`, `enabled`, `even_override`, marks, not
  pinned, a job queued; becoming native later (`develop_natively`, `set_session_source`) = a row with the active set
  and a job; bring-back = no new row.
- **L20 Log details.** Job payload gains optional `cause` (old jobs read `unknown`); causes: `arrival`, `reclassified`,
  `set_changed` (new wide plate, roller kind saved, outline, reference white, evening switch), `calibration` (SC7),
  `manual` (mark, unmark, enable, override), `copied`, `became_native`. `why=`: `condition` / `deleted` by
  classification; `pinned` = `photo_cleanup.pinned = 1` (there is no separate `published`); `disabled`; `not_native`;
  `no_set` = no stamped set and no active set. The finder port may return rejected candidates with a reason; this
  logging-only change bumps no finder `version()` and no `DEVELOP_ENGINE_VERSION` (outputs unchanged).
- **L21** A measure is recorded only for a job that ran a decision (not skipped, not a cached reuse); `cleanup_p95_ms`
  at `Readiness`' top level, from the last 200 measures.
- **L22** Pinning a native photo with no row creates it with `pinned = 1`. **L23** Re-develop of a pinned photo leaves
  clean-up pins unchanged. **L24** A clean-up action where clean-up does not apply is stored, one undo step, no
  counter moves.
- **L25** Note only (backlog): a set rename moves `studio_sets.rev` and re-decides following photos.

## Review log
- **2026-12-21, claude opus (implementer role; the prompt names actor codex), implement r1.** Built: `applies_to` →
  `Parts` (native ∧ main/unreviewed ∧ enabled ∧ the preset part) read in every resolve, so reclassification moves the
  render key; the `photo_cleanup` row stamped with the active set in the arrival's transaction (copy and became-native
  rows by L19); jobs with a `cause` (arrival after `place_arrival`, reclassified through one seam in
  `History::record_held`/`reverse` → `DevelopHook::classification_changed`, set_changed on kind/methods/outline/white/
  evening switch/new plate, manual, copied, became_native); the job's gate (`skip_reason`) and its trace lines;
  registration and decisions on the stamped set; pinning at confirmation (`pinned`, `pinned_evening`) and a person's job
  re-deciding a pinned row on its pinned plate and evening (L8); the four person actions through
  `DevelopService::cleanup_action` (one `StepKind::Cleanup` step, retouch in the action's transaction, L24 no counters
  where clean-up does not apply) plus the `cleanup_set_enabled` command; `status_of`, `similar_colour`, the
  `mask_untrusted` row; `PublishPreviewItem.cleanup_check` and the last summary line; decision files of current keys
  kept by the budget; `Readiness.cleanup_p95_ms`. Assumptions: `none_found` decisions read as `"off"` in the render key
  (MC-ND10 "effective"; no second render per arrival, NE tests unchanged); studio changes are detected at save time
  (delegated choice); a set rename queues nothing (L25 note only); candidate `hue_share`/`shape` = the merged
  confidence when that finder found it, else `-`; `why` = `mark`/`mask_untrusted`/`location`/`threshold`; the Tauri
  publish and readiness DTOs are unchanged (the summary text carries the line). Deviations: the arrival-time
  `studio_cleanup` row left `queue_native_develop` (L3); `place_arrival` returns the photos it reclassified; SC2·C7(a)'s
  fixture also sets `photo_cleanup.pinned` (L4); P01's schema list and CR32's allowed list gained the new columns and
  the storage read; `bridge.ts` needed no change (`develop_changed` already invalidates `cleanup`). C7(a)'s two reasons
  are written onto a really decided row by SQL (the boundary is the publish).
- **2026-12-21, opus (reviewer), review r1 — APPROVED_WITH_NOTES.** Gate passed (IMPLEMENTED; checkpoint 31866f2f in
  the log). Committed paths equal the declared perimeter (35 files; `review.rs` and `bridge.ts` unchanged as declared).
  Ran: `native::sc6_rules::` + `native::sc2_registration::` + `cr32_query_plans::` + `p01_storage_identity::` 73/73,
  `cargo test -p psm-core --lib` 439/439, clippy `-D warnings`, fmt, `npm run typecheck`, vitest `cr30_read_guard`
  15/15; the implementer's full-suite stamp (load flakes green alone, as recorded in backlog) stands. Verified by
  reading: `applies_to` is read in every resolve (`effective_cleanup_in`, `rekey_pinned`), in the job's gate
  (`skip_reason`), in `decide_photo` and in the publish's `cleanup_check`; the reclassification seam fires from
  `History::record_held` and `HistoryService::reverse` after the commit; arrival queues after `place_arrival`;
  `queue_following` selects `pinned = 0` rows of the stamped set only; a pinned row keeps its wide plate and pinned
  evening, and only person causes reach it; `cleanup_commit_in` bumps `retouch_gen`/`change_seq` in the action's
  transaction and nothing where clean-up does not apply (L24); the decision keys of every row are excluded from the
  budget; the Check line is appended last to the summary, which is the frozen confirmation text. Every row C1–C8 and
  the added C2(f)–(i), C5(d), C6(g)–(i) has a test at its boundary that fails on a wrong outcome. H1–H8: the Tauri
  command is thin (H8); no platform terms in core (H7); no RAW written (H2); `ensure` step idempotent. Assumptions:
  none contradicts the book (none_found → `"off"` key is consistent with MC-ND10 "effective" and renders identical).
  Notes (backlog): the publish/readiness DTOs do not yet carry the Check list or `cleanup_p95_ms`; C2(b)'s test
  drives `ReviewService::classify`, not `template_placement::classify` (both reach the seam); a roller kind *created*
  also queues following photos.
