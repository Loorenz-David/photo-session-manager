---
plan: corrections
role: plan
round: 9
state: DONE
date: 2026-12-01
actor: pipeline-planner (Claude Opus 5.5)
---
# Handoff — corrections track, plan round 9: milestones CR15, CR16, CR17 (changelog D28; book 10J LV-D24, 10G §13, 08A §7, 08C §6 and §7, 09 amendment)

**Summary.**
- **Gate.** Passed. The intention map reads **RATIFIED** (2026-10-24); the book entries of D28 are committed
  (`27b0bd05`, "intention D28 …"): 10J **LV-D24**, 10G **§13**, 08A **§7 amendment**, 08C **§6 and §7 amendments**,
  09 Shopify adapter **amendment**, changelog **D28**. CR14's Tracker line reads APPROVED (2026-12-01). Worktree clean at
  `27b0bd05` before this session.
- **The orchestrator's seven causes, verified** (each in the plans' "What planning found", with `file:line`):
  1. Mac quick picture: confirmed (scope = previews + templates only, `lib.rs:3591–3595`); also found two more readers
     that skip the quick picture (`PhotoPeek`, the search window's pinned photo) and that Compose never shows it. The Mac's
     template view **does** re-read after `quick.kept` (events held until the row is stored; `useTemplateView` reloads on
     `session_changed`): no change needed.
  2. Framing waits for the file: confirmed (every framing path is keyed by a photo id, on both apps).
  3. Shutter late: confirmed (phone queue `PhoneApp.tsx:227–241`; Mac turn held through `with_session`; `af: true` on every
     capture, `direct/adapter.rs:1017–1021`). **Found by planning:** sending the shutter at once would misplace "tap a shot,
     then shoot at once" (the binding uses the Mac's current shot at the camera's report), so the capture now **names its
     shot** (SF3, SF6). Also: the store is a single mutex, so view builds block every other read.
  4. Arrow keys: confirmed (`useComposeKeys` one px / Shift 10; card drag only).
  5. Shop values: confirmed (adopt keeps four fields; `apply_remote` skips `Ai` rows; `properties` ignores `Suggested`
     rows, so set conditions also miss the value). The `barcode:` filter of `productVariants` is **not** in the pinned
     evidence (SV-6 captured `sku:` only); designed best effort, confirmed by the try-out.
  6. Review page: confirmed (`FormDialog` `act` awaits each action then reloads the whole form; buttons busy meanwhile).
  7. Publisher: confirmed (label-word terms, English only + 17 Swedish stems). **Correction to the prompt:** a `Damage` hit
     already sends the report back to the writer once (`run.rs:834`, any hit); what changes is the default mode (note) and
     the stored copy's upgrade. **No writer instruction version exists** (`INSTRUCTIONS_VERSION` is research's, EK1A);
     WR3's `defaults_version` makes an unchanged stored copy follow instead.
- **Milestones.** Three, in the owner's priority order, each closing green on its own. Counted with `grep` on
  `^| CR<n>·C<k>(<row>)`:

  | Milestone | Unit | What | Criteria | Rows |
  |---|---|---|---|---|
  | `CR15_shutter_first` | U1 | the Mac shows the quick picture (asset scope; peek and pinned photo) | 2 | 4 |
  | | U2 | the shutter lane on the Mac: no turn, own repeats, no session, named shot, no second focus, tap time (SF1–SF5) | 5 | 15 |
  | | U3 | faster answers: turn before view, one view per revision, the view's cost measured and cut (SA1–SA4) | 3 | 7 |
  | | U4 | the shutter lane on the phone: at once, named shot, tap time, no read, case 28 (SF6) | 4 | 9 |
  | `CR16_framing_on_the_quick_picture` | U1 | held on the exposure: start, saves, carry-over, after arrival, retention, older data (QF1–QF6) | 7 | 15 |
  | | U2 | the phone frames on it; cases 29–30 (QF7) | 4 | 8 |
  | | U3 | the Mac frames on it (QF8) | 3 | 6 |
  | `CR17_shop_values_review_and_writer` | U1 | shop values at pick, precedence, set conditions, research re-read (SH1–SH4, PR2 v9) | 4 | 16 |
  | | U2 | barcode (SH5) | 3 | 5 |
  | | U3 | instant review page (IR) | 3 | 7 |
  | | U4 | publisher rules (WR; `psm-research` only) | 5 | 13 |
  | | U5 | template arrow keys (TK) | 1 | 5 |
  | **Total** | | | **44** | **110** |
- **Settings.** CR15 `depends_on: [CR14_quick_picture]`, CR16 `[CR15_shutter_first]`, CR17
  `[CR16_framing_on_the_quick_picture]`; all `difficulty: high`, `projection: no` (reason in master plan §3 v9: every
  fixture is our own shape; the one external fact, Shopify's barcode filter, has no row asserting it). Implementer Claude
  (`PSM_IMPLEMENTER=claude`, no `implementer:` key). The work-Mac builds after CR15 and CR16 need the helper built with `--sdk`.
- **Not touched.** Code and book are untouched. Nothing is committed.
- **Limits of this session.** The day's log and research export are on the owner's Mac, outside this session's folders;
  every log number in the plans is the orchestrator's (as given). The 0.6 s session answer's cause could therefore not be
  measured here: CR15·U3 task 1 measures it on a scaled fixture first and records the numbers (SA4); the cache and the
  shutter lane do not depend on the cause.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. D28's book entries decide the behaviour. Readings that go beyond the book's words are recorded in
master plan §8 (v9) for the narratives, not as cards: the shutter names its shot (needed so "shoot at once" never
misplaces a photo); the Mac's own shutter also skips the second focus; a framing saved after the photo arrived still counts
unless the photo's framing changed since; a tap on the phone's waiting tile opens Reframe directly; Missing in text becomes
a note by default but the setting still offers Ask; the shop's barcode search is unconfirmed until the try-out; arrow-key
moves save once the keys rest 0.3 s.

## Files written (full write perimeter)
| File | Change |
|---|---|
| `docs/implementation/plans/CR15_shutter_first.md` | New: the milestone plan in CR14's format (frontmatter; Tracker `NOT_STARTED`; units table; read first; what planning found, with fixtures by type; per unit: goal, read first, files, earlier tests expected to change with their clause (`cr12_c3c`, `lv3_c14a`), tasks, criteria with trace cells, delegated choices, notes, unit test commands; guide files; closing gate; review mode; manual try-out; empty Review log). Folds the CR14 backlog item "the shutter waits behind an action already on its way". |
| `docs/implementation/plans/CR16_framing_on_the_quick_picture.md` | New: the same format; rewrites the case file (cases 29–30). |
| `docs/implementation/plans/CR17_shop_values_review_and_writer.md` | New: the same format; U4 changes only `psm-research`. |
| `docs/implementation/master_plan_corrections.md` | v9. **Header:** the v9 note. **§1** goal and what LV-D24 opens. **§2** a D28 row; contracts and plans lists. **§3** the CR15–CR17 delta (units, split reason, gates, implementer, projection off and why, perimeter). New **§4.16** (CR15), **§4.17** (CR16), **§4.18** (CR17). **§5** (dated v9, citing LV-D24 / D28): **SF** (SF1–SF6), **SA** (SA1–SA4), **QF** (QF1–QF8), **SH** (SH1–SH5 with the precedence table), **IR** (IR1–IR4), **WR** (WR1–WR5 with the word table), **TK** (TK1), and the v9 amendments of QP4, QP5, QP6, SY2, SY3 (4), RQ3, PL2, PL4, PL5 (b), PR2, CS5. **§6** texts (v9; the writer rules' exact English and Swedish paragraph). **§7** tracker (v9). **§8** points (v9, incl. other tracks' stale rows and the CR14 notes not folded). **§10** three rows, totals (17 milestones, 57 units, 237 criteria, 690 rows, recounted over all plan files) and sequencing. |
| `docs/implementation/phases_corrections.txt` | Three header comments (CR15–CR17) and the three ids appended. |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r9.md` | This file. |

Nothing else was touched: no code; no book chapter or evidence file; no guide file (the plans order the guide updates:
`02_architecture.md`, `03_rules_and_principles.md` (SH2's precedence), `04_change_impact.md`, `05_working.md`,
`01_product.md`); no other track's file (stale rows listed in §8 v9 for the orchestrator); no tracker row of another
phase; no `STATUS*.md`; no archgraph state (there is none in this repo); no scratch files.

## The milestones in plain words
**CR15 — the shutter first.**
- The Mac shows the quick picture (its window was not allowed to open that folder); the hover preview and the search
  window's pinned photo show it too.
- The phone sends the shutter at once, beside anything still on its way, and says which shot it is for, so the photo
  lands in the shot the person saw even when the shot choice is still travelling. On the Mac the shutter never waits for
  the phone's other actions and its answer builds no session.
- After a tap-to-focus that succeeded in the last 10 s, the camera fires without focusing again (also from the Mac's
  shutter).
- The Mac builds the phone's session view once per change and reuses it; each build logs what it cost; the implementer
  measures the cost first and removes its largest part.
- The log tells when the person tapped the shutter on the phone and how long the tap took to reach the Mac.

**CR16 — framing on the quick picture.**
- As soon as the quick picture shows, a tap on the phone's tile opens Reframe on it, and a click on the Mac's container
  opens Compose on it. The crop is kept with the shot and becomes the photo's crop when the photo arrives; a crop finished
  just after the arrival still counts unless someone changed the photo's crop meanwhile. A retake starts from the shot's
  usual framing; a picture that never arrives takes its crop with it.

**CR17 — the shop's values, the review page and the writer.**
- Picking a shop product reads all its fields before the session step, so a table's extension quantity is filled and its
  set is used; a failed read never blocks the session. The shop's value fills every field the person has not decided; an
  open AI suggestion keeps its place and shows the shop's value as its "before". Research reads the shop again before
  each run.
- The New session box finds a barcode, on the Mac and in the shop.
- AI review buttons answer at the tap; the work runs in order behind; a refusal goes back with its reason.
- The writer recognises "nick", "discolouration" and the like; a missing condition goes back to the writer once and is at
  most a note; a field the owner answered is never asked again; the four company rules are in the shipped instruction; an
  owner who never changed these settings gets the new defaults.
- On a template card, a zoomed crop moves with the arrow keys like re-framing in a session.
