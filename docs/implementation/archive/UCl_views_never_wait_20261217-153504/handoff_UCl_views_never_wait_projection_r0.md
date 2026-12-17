---
plan: UCl_views_never_wait
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-17
actor: claude-opus-5.5 (pipeline-projectionist)
---
# Projection of UCl_views_never_wait (round 0)

The plan can be built: the per-view scan, the new card states and the template noting all fit the code as it stands,
and every file, function and test the plan names exists. But several test rows cannot be written as they stand. Four
rows of the first unit check a card state that only the second unit builds. Two rows accept either of two outcomes.
Two rows need a run that is queued but not yet started, and one runner turn never leaves a run in that state. The
template-command row starts with a call the fixture refuses ("a template already exists"). Its id type also cannot
name a rule's shot. These are paragraph fixes to the plan and nothing here needs the owner. Once the coordinator
folds the amendments below into the plan, the implementer prompt can be compiled.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner: every gap below is settled by the plan, the master plan or an explicit delegation, within
book 08D §30 as ratified.

## Gate check
- Intention map `docs/intention/intention.md`: **RATIFIED**. Chapter `08D` header: RATIFIED (§30 added by E44).
- `depends_on` UCk_cutout_second_look: Tracker **APPROVED** (2026-12-17, r1 APPROVED_WITH_NOTES).
- No upstream handoff for UCl in `OWNER_DECISIONS_PENDING`. `projection: yes` in frontmatter (flow §10).
- Base tree: `ba023397` (HEAD), worktree clean apart from this handoff.

## Decision ledger
| # | Decision point (where the artifacts stop determining the next step) | Class | Proposed routing |
|---|---|---|---|
| P1 | U1 rows C4(a), C4(b), C4(d), C7 (and C5's "then Side flat gets its row" is fine) assert the card state `ready`, but `ready`/`preparing` in `illustrations_list_of` are **U2 task 1**. U1's checkpoint test commands would run red, or the implementer silently builds U2 work in U1. | plan gap | Amend: move U2 task 1 (VW.1/VW.4 list states `preparing`, `ready`, `source_photo_id`) into U1 as task 2b, add `api.rs` (state doc) to U1's Files, and leave U2 with VW.6, the window and the guide. C8 stays in U2 (it is the list's own boundary row; it now runs on U1's code). |
| P2 | C1(a) (and C1(b) "the same outcome") expect "Side flat … state `to_check` **or** `needs_points`": a disjunction (charter rule 2; flow §5 B2 "accepts several outcomes"). | plan gap | Amend: pin **`to_check`**, and state Side flat's lines: the width and height lines `view_add` gives a new view (as `ill()`'s Front/Side). They are placed from the same silhouette Side was placed from, so the place run leaves them placed. If the planner wants `needs_points`, the fixture must name a line that cannot be placed. |
| P3 | C9 expects "Side `ready` (auto off) **or** `queued` (auto on)". This is a disjunction, and with auto on the queue's own `IllustrationsChanged` (trigger.rs `queue_illustrate_with` ~167) is emitted anyway, so VW.6 is not discriminated. | plan gap | Amend: C9 runs with **`auto` off**. The outcome is "≥ 1 `IllustrationsChanged {session}` after the turn, and Side `ready`". With auto off nothing else in that turn emits the event: no row changes and no queue. |
| P4 | C4(d) ("place run cancelled before it starts") and C8(e) ("place run queued, not started") need a queued, unstarted run that the scan made. `ResearchService::tick` (runs.rs ~534) scans and then, in the same turn, starts the first queued run, and the run executes synchronously (id2_c30a: queued, started and delivered in one tick). With turns alone the state cannot be produced. | plan gap (fixture producibility) | Amend: name the hold. Before the turn that queues the place run, leave another photo's run `running` (SQL `UPDATE research_runs SET state='running'`, the `uca_commands.rs` `start_latest` precedent ~71). `tick` then returns before starting anything. Pin C8(e)'s `queue_before == Some(1)` (QS.2: the running run counts as one). |
| P5 | C6 calls `template_create` "on the Sideboards template", but `guide_world` (lib.rs ~7527) already creates Sideboards, and `template_create` refuses with `TemplateExists` (infra store.rs ~3281). `template_delete` also leaves later calls without a template. As written the row is not producible. | plan gap | Amend the call order: every edit command first, then `template_delete` (the Sideboards template), then `template_create("Sideboards")`, each with `guide_saved == ["Sideboards"]`. |
| P6 | §4.3 `TemplateRef { Template, Container, Rule }` cannot resolve `template_rule_shot_remove(shot_id)` or `template_rule_shot_presets_set(shot_id)`, both C6 commands, nor `template_rule_shot_label_set` / `_example_set`. A rule shot is a `template_rule_shots.id`, a separate id space (`TemplateRulesService::shot_of` → `template_rule_shot_owner`; `EditorTarget::Shot`). `template_create` has no id at all (its argument is the item type). | plan gap (contract) | Amend master plan §4.3: add **`TemplateRef::Shot(i64)`** (rule shot → its rule → template → item type), and state that `template_create` notes its own trimmed `item_type` argument. Note also that §4.3's "`templates.item_type`" is the table **`shooting_templates`** (`item_type`, `type_key`). |
| P7 | D10 says "every template change" notes, and §4.3 changes `announce` and **all** its callers. C6 enumerates 18 commands, but `announce` has 10 more callers: `template_container_example_set`, `template_container_label_set`, `template_rule_name_set`, `template_rule_shot_example_set`, `template_rule_type_example_set`, `template_rule_type_example_reset`, `template_rule_type_label_set`, `template_rule_shot_label_set`, `template_comparison_set`, `template_comparison_remove` (comparisons via `comparisons_write` ~1192). The row samples rather than enumerates (charter rule 2), and nothing says whether comparisons note at all. | plan gap | Amend C6 to enumerate all 28 `announce` callers (comparisons resolve through `CardRef.template_id` → `TemplateRef::Template`). Or, if the planner prefers, state in §4.3 that labels, examples, rule names and comparisons do **not** note, and change D10's sentence to match. Recommended: enumerate (D10 as written). |
| P8 | Fixture: "photo P1 in S1 and P2 in S2, both with adjusted previews", auto on, quiet 0. P1 is then auto-drawn (or fails for lack of a second image reply) during the setup turns of C1, C2, C4 and C7. Whether "no style call", "exactly one `illustrator.skipped`" (PD1 logs once per service life, trigger.rs ~372) and "no run queued" hold then depends on P1's history, not on the row's predicate (charter rule 2 companion: the row's predicate must be the only reason). | plan gap | Amend the fixture: P1 is shot **only where a row names it** (C3 and C8's Front). Each row's setup ends with "turns until idle" before the measured step, and "no style call" / log counts are taken from that point. |
| P9 | C1(b): "`set_view_add` on the set the session's rule uses". `ill()`'s shape has no rule, so the session uses no set. | plan gap | Amend C1(b)'s input: before P2 is shot, add a rule with no conditions (`TemplateRulesService::rule_add`, as `ic2_sets.rs` `fx()` ~84). It is the session's rule at its next read (`settle`). Then `set_view_add(set, "Side flat", Some(S2), None)` and the guide-saved note. |
| P10 | VW.1's table defines cards "with no open run of P". It does not say whether the scan still forms a `place` candidate for a photo with an open run. If it does, every turn logs `illustrator.queue_refused` and the once-guard may be spent on a refusal. | free choice | Delegate explicitly (Delegated choices): "the scan forms no candidate for a photo with an open run. That run's delivery already writes V, since V is among `views_of_photo(P)`. `placed_views` is recorded only when a run is actually queued." |
| P11 | The scan's `place` run delivers to **every** view of P (run.rs `result` ~1015 loops `views`). Sibling views with rows are re-composed (approval kept, ~1027; C1(a) relies on this), and a `removed` sibling is rewritten, because `result` has no `Removed` guard. That contradicts VW.1's "a removed row stays removed". The behaviour already exists for today's automatic draw runs; VW adds more occasions. | free choice | Record as a delegated choice with today's behaviour ("the placing run re-places every view of the photo, as Draw does"), plus a backlog note for a `removed` guard. Narrowing delivery would need the job to carry who queued it, which is out of this plan's scope. The coordinator may instead amend VW.3 to skip `removed` rows for runs the scan queued. |
| P12 | VW.1 decides with `latest_styled_drawing` (CD.1). The place run reuses `store::latest_drawing`, which is any source (run.rs `go` ~717). If P's newest drawing is a code drawing (local fallback on) newer than a styled one, the scan's place run delivers the code drawing, contrary to §30.2 "an AI drawing". The mismatch already exists for Draw. | free choice | Out of scope (local fallback is off by default, E39). Record it in the plan's Assumptions or the backlog. No row needed. |
| P13 | Item-type matching: templates match items by `type_key` (trim + lowercase; infra store.rs `template_for_session` ~1849), while guides and LN2's session query (`trigger.rs` ~207 `i.item_type=?1`) match exactly. `item_type_of` returning the template's `item_type` misses sessions whose item type differs only in case or spaces. | free choice | Delegate explicitly: "`item_type_of` returns `shooting_templates.item_type`, and noting matches as LN2 does today (exact)". A session whose item type differs from its guide's exact name has no guide views anyway. |
| P14 | Where `announce` gets the engine. Today it receives only `KeptViews`, and `write`/`rules_write`/`comparisons_write` hold `State` while the `*_editor_run` helpers hold `app` inside `spawn_blocking`. | free choice | Already delegated ("a parameter … or a small wrapper"). No change. |

## Reality checks
- **Paths and symbols:** every file in U1/U2 **Files** and **Read first** exists or is marked new. Symbols resolve:
  `IllustratorLive` (trigger.rs 29), `illustrator_guide_saved` (79), `container_sources` (90), `queue_illustrate_with`
  (120), `illustrator_scan` (187), `session_guide` (254), `scan_session` (290), `clear_timers` (439);
  `views_of_photo` (run.rs 66); `state_name` (actions.rs 73), `mark_out_of_date` (870), `illustrations_list_of`
  (932), `illustration_draw` (1170), `illustration_redraw` (1205), `illustration_cancel_source` (1240);
  `IllustrationCard` (api.rs 20), `guide_saved` (253); `latest_styled_drawing` (store.rs 1143),
  `illustrate_runs_of_item` (1213), `put_illustration` (995); `images::source` (174); `set_replace` (guide.rs 797);
  `settle` (template_rules.rs 1041); `announce` (commands/templates.rs 332), `write` (343), `editor_run` (354),
  `rules_write` (756), `rules_editor_run` (766); `kill_and_restart` (test_app.rs 864); `ill()` (id2_commands.rs 61);
  `ic2_sets.rs` `rules` (64), `fx` (80); `wordsOf` (DimensionCard.tsx 48), `actionsOf` (63).
- **Line drift (cosmetic):** run.rs `go` is ~712 (plan ~679) and `result` ~954 (plan ~921). In lib.rs, `BlockingFinish`
  is ~6886 (plan ~6830), `guide_world` ~7527 (plan ~7472) and `cr41_c2a` ~7641 (plan ~7586). All still resolve by name.
- **All 18 C6 commands exist** with those names (commands/templates.rs 400–1081). For their id parameters see P5–P7.
- **Unit test commands:** `psm-testkit --test suite`, `psm-research --test engine` (`id2_after/calls/runs.rs`,
  `uca_runtime/status.rs` exist), `psm-desktop`, and the four vitest files all exist (`ucl_card_words` is new).
- **Cited sections resolve and say what the rows claim:** 08D §30.2–§30.3, §18, §27.7. The master plan has §4.3, §6 VW,
  §7 D7–D10 and §8 UCl. `master_plan_uc_illustrator.md` has §6 LF (211), CD (224), RT (230), QS (242) and FP (261).
  The evidence `usage_2026-12-17.md` §2 cases A (4738, 4776, set 15), B (rule 17, 4808) and C are there. E44 is in the
  changelog. Corrections UC22–UC23 rows exist.
- **Prior-phase outputs used:** UCk's second look is in the tree (APPROVED). `"No AI key is set"` is the LF.1 text
  (place.rs 48). A run's `error` carries the failure words (run.rs ~1150). The research seam survives
  `kill_and_restart`, by precedent (`cr41_lines_reach_drawings.rs` ~695 and `id4_publish.rs` ~646 tick the
  illustrator after a restart).
- **Window seam to watch (not a gap):** `actionsOf` returns `[]` for every `illustration_id === null` card after its
  first `switch` (DimensionCard.tsx ~70). `ready` must be handled in the **first** switch to get `['draw']`.
- **Side effects outside the rows (notes for the coordinator, no amendment):** every template write now emits
  `AppEvent::GuideSaved` (trigger.rs 83), which the measuring tape hears as `drawings_changed(None)` (measuring/mod.rs
  332). VW.6's `IllustrationsChanged` also fires on every turn for a session with a quiet timer and a ready view, and
  once per such session at the first scan after start. The delegated "skip when nothing changed" is optional. Bounded
  by quiet time (default 1 s).

## Criteria decidability (two questions per row: writable now with one exact outcome? fixture producible?)
| Row | Writable, one outcome | Fixture producible | Finding |
|---|---|---|---|
| C1(a) | no (state disjunction) | yes (`illustration_approve`, `view_add`, `api().guide_saved`) | P2, P8 |
| C1(b) | no (inherits C1(a)) | no (no rule/set in the fixture) | P2, P9 |
| C2 | yes | yes (no key set; LF.1 text; `illustration_redraw(id)`) | P8 |
| C3 | yes | yes (a no-condition rule is chosen at the next `settle`; `drop_on_container` emits PhotoChanged → noted) | — (P8: P1 is named here) |
| C4(a) | yes after P1 | yes | P1, P8 |
| C4(b) | yes after P1, P8 | yes (`sessions.published_at` set; PD1 skip once per service life) | P1, P8 |
| C4(c) | yes | yes (`ManualClock`; quiet 30 within 0–600) | — |
| C4(d) | yes after P1 | no (a queued, unstarted run cannot be produced by turns) | P1, P4 |
| C5 | yes | yes (`kill_and_restart`, the first scan covers every session) | — |
| C6 | no (samples the `announce` callers) | no (`template_create` → `TemplateExists`; shot ids not resolvable) | P5, P6, P7 |
| C7 | yes after P1 | yes (`api().draw` then `cancel_source` before any turn) | P1 |
| C8(a)–(d) | yes | yes (C8(b): drop without `complete_preview`) | — |
| C8(e) | no (`queue_before` unpinned) | no (same as C4(d)) | P4 |
| C9 | no (disjunction) | yes (the preview job emits `PhotoChanged`, previews.rs ~512) | P3 |
| C10(a) | yes | yes | — |
| C10(b) | yes | yes (RT.4 "Waiting…" note) | — |

**Trace, both directions:** every row traces to 08D §30.2/§30.3 or VW.1–VW.6. Every VW clause is served: VW.1 by all
rows, VW.2 by C2 and C8(d), VW.3 by C1 and C4, VW.4 by C8, VW.5 by C3, C5 and C6, and VW.6 by C9. Both §4.3 log lines
are asserted (C1(a), C2) and the §4.3 words by C10(a). No row is orphaned.

## Write perimeter
Only this file: `docs/implementation/handoffs/reviewer/handoff_UCl_views_never_wait_projection_r0.md`. No code, plan,
book, tracker or graph change. No commit.

## Appendix (non-authoritative skeleton; discard, never hand to the implementer)
`scan_session`: sources = `view_sources`. Per view without a row and with P = sources[V] not open, P ready: styled
drawing → place candidate (P) unless (s, V, P) ∈ placed_views; else latest run failed → write the failed row, log,
emit; else never had a run → draw candidate. Candidates per photo → place if any place, else draw. The quiet timer and
gates follow as today. On queue, insert (s, V, P) for the photo's place views and log `view_placed`. After the queue,
emit once if any view is preparing or ready.
