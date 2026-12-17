---
plan: uc_1217
role: plan
round: 1
state: DONE
date: 2026-12-17
actor: Claude Opus 5.5 (pipeline-planner, implementation-planner doctrine; orchestrated)
---
# Usage corrections 2026-12-17 (lane `uc_1217`) — plans for UC21–UC26

**Summary.** A master plan (`master_plan_uc_1217.md`) whose contracts TS, EX, SL, VW, SC (§6) stand in for the
mechanism inventory (as for the two earlier usage-correction lanes), a names registry (§4), what planning found in the
code (§5), 14 delegated choices decided once (§7), the declared re-derivations with old/new outcomes (§8), the contract
resolution per corrections row (§9), the verified environment (§11), and four milestone plans in the units format of
flow §10 with the fixed ids. Gate: the intention map is RATIFIED; `book/08D_dimension_illustrator.md` (RATIFIED) carries
§30 (E44) and `book/08A_research_agent.md` (RATIFIED) carries §7B.7 and the §10A sentence (E45), both recorded as owner
decisions in `16_changelog.md` E44, E45. Every plan was grounded in the code at `bcd88806` (every cited path verified to
exist or marked new; counts computed from the plan files). No owner card: every open point fits inside the owner's
decisions as a delegated choice.

Counts (computed from the plan files): 4 milestones, 7 units, 33 criteria, 75 rows; every unit ≤ 8 criteria.
| Milestone | Units | Criteria | Rows | App files | Projection | Implementer | Difficulty |
|---|---|---|---|---|---|---|---|
| UCn_settings_and_export | 2 (4 + 4) | 8 | 18 | yes | no | runner default | normal |
| UCk_cutout_second_look | 1 | 5 | 14 | yes | no | runner default | normal |
| UCl_views_never_wait | 2 (7 + 3) | 10 | 19 | yes | **yes** | runner default | **high** |
| UCm_use_another_shot | 2 (6 + 4) | 10 | 24 | yes | no | **opus** | normal |

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. The book answers every semantic question of UC21–UC26; the remaining mechanism choices are in
master plan §7 (each one sentence in its narrative's "Choices made for you").

## Phase map (plain lines)
1. `UCn_settings_and_export` (depends on none): trust switches stay saved — every Settings › Research save writes the
   window's kept settings, saves one after the other, a refused switch says why beside the switches; one
   `settings.saved` log line per settings save; export puts setup runs in `setup/`, a deleted item's runs under its
   number, runs off the async runtime, shows a folder-picker failure.
2. `UCk_cutout_second_look` (depends on UCn): when nothing is inside the framing, the cut-out looks again at the framed
   area alone and places the mask back; only then "Could not find the piece in the photo"; step words say which look;
   no paid call added.
3. `UCl_views_never_wait` (depends on UCk; projection round 0 first): per-view scan — a view without a drawing whose
   shot is in place gets the photo's drawing re-placed (placing run), or the photo's failure, or the usual queued
   drawing; template writes note the item type's sessions; cards "Preparing shot N…", "Waiting for shot N" (empty
   container only), "Shot N is ready" + Draw; the 12-17 views recover on the first scan.
4. `UCm_use_another_shot` (depends on UCl; implementer opus): a stored per-(session, view) shot choice that wins over the
   container, Use another shot (picker of the session's photos, drawn at once by Draw's rule), "Shot chosen by you",
   Back to shot N, dropped by itself when the photo is deleted or moved; on the strip, the large view and AI review ›
   Drawings; Mac only.

## Findings for the coordinator (technical)
- **Evidence verified** (master plan §5): all four causes hold on `bcd88806`. Additions: (1) the research site commands
  and Reset also leave the kept settings stale — folded into UC25 (TS.1; UCn·C2(b)–(c)); (2) illustrate runs reuse no
  cut-out unit (`earlier_run: None`), so the corrections list's "add the rule version so old failed units are not
  reused" is already true — `PIECE_RULE` is bumped to 2 anyway, with no row; (3) `template_rules::settle` is left
  unchanged: a rule switch follows a value change that already notes the session, and a new template is a template write
  (VW.5).
- **Implementer lines**: the planner prompt fixes `implementer: opus` for UCm only; UCn is about two-thirds window rows
  by count but the prompt names it "Mac + small backend" with no implementer — planned without the line as instructed.
  If the coordinator reads flow log v1.9 ("mostly screens") as applying to UCn, it is one frontmatter line to add.
- **Projection focus for UCl** (risk): VW.1's table (the row order: styled drawing before latest-failed), VW.3's single
  run per photo when several views of it are candidates of different kinds, `placed_views` vs. a restart, VW.6's event
  frequency, and `announce`'s item-type resolution before a delete (C6).
- **Fixture grounding (charter rule 17)**: the only dependency-owned shape is Apple Vision's mask size (input image
  size), grounded in `crates/illustrate/src/vision.rs` ~70–100; `FakeCutout::by_size` fakes exactly that. The window's
  folder-picker failure is a rejected promise (`@tauri-apps/plugin-dialog` `open`). UCk's engine fixtures use binary-exact
  fractions so the pixel rule has no rounding case.
- **Re-derivations** declared in master plan §8 (UCn: `ucj_c3c` text location; UCk: `ic4_c5c` output and step; UCl:
  `id3_c17a` words, Rust "waiting" → "ready"/"preparing", "no new run" → one place run; UCm: `p01` table set, compile-only
  `IllustratorApi` fakes).

## Files written (write perimeter: documents only; no code, no book, no commit; no archgraph in this repo)
- `docs/implementation/master_plan_uc_1217.md` (new)
- `docs/implementation/phases_uc_1217.txt` (new)
- `docs/implementation/STATUS_uc_1217.md` (new)
- `docs/implementation/plans/UCn_settings_and_export.md` (new)
- `docs/implementation/plans/UCk_cutout_second_look.md` (new)
- `docs/implementation/plans/UCl_views_never_wait.md` (new)
- `docs/implementation/plans/UCm_use_another_shot.md` (new)
- `docs/implementation/narratives/UCn_settings_and_export.md` (new, draft)
- `docs/implementation/narratives/UCk_cutout_second_look.md` (new, draft)
- `docs/implementation/narratives/UCl_views_never_wait.md` (new, draft)
- `docs/implementation/narratives/UCm_use_another_shot.md` (new, draft)
- `docs/implementation/handoffs/reviewer/handoff_uc_1217_plan_r1.md` (this file)
