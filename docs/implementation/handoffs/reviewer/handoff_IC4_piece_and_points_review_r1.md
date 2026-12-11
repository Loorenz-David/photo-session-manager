---
plan: IC4_piece_and_points
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-08
actor: opus
---
# Handoff — IC4_piece_and_points, review r1

**Gate:** the plan's Tracker line was `IMPLEMENTED`; checkpoints `05175bca` (U1), `ac978172` (U1 corrections),
`45668bee` (U2), `425ea4a1` (U3) and the record `7c6f1089` exist. Intention `RATIFIED`. Passed.
**Code tree reviewed:** `425ea4a1` (after it: the runner's record `7c6f1089` and review prompt `3c6a986f`, docs only;
`git status --porcelain` clean at review start).

## ⚠ OWNER DECISIONS REQUIRED (0)

None.

## Verified correct

- **Perimeter (prompt step 1).** `git diff --stat 05175bca^ 425ea4a1` = 49 paths: the handoff's 44 declared IC4 paths
  exactly, plus the 5 paths of the orchestrator's interleaved E14 planning commit `984b80d1` (CR28/CR29 plans, master
  plan corrections, phases list, its planning handoff), which is not IC4's. The three files outside the units' lists
  (`research/src/illustrator/trigger.rs`, `infra/src/sqlite/session_delete.rs`, `apps/desktop/src/test/setup.ts`) are
  disclosed under Deviations with their reason. Nothing missing.
- **Checks (plan's Review mode, run once, one cargo command at a time, never in the background):**

  | Command | Result |
  |---|---|
  | `cargo test -p psm-illustrate --lib choose` | 9/9 ok |
  | `cargo test -p psm-illustrate --test engine -- ic4_piece:: id1_clearing::` | 15/15 ok (Apple Vision rows C4(c), C4(d), `id1_c2b` real on this Mac) |
  | `cargo test -p psm-core --lib composition` | 9/9 ok (4 `ic4_source_box_tests`) |
  | `cargo test -p psm-testkit --test suite -- illustrator:: p01_storage_identity::` | 123/123 ok (74 s) |
  | `cd apps/desktop && npx vitest run src/features/workspace` | 29 files / 204 tests ok |
  | `cargo clippy --workspace --all-targets -- -D warnings` | ok |
  | `cargo fmt --all -- --check` | ok |
  | `npm run typecheck` | ok |

  The plan's two multi-filter commands need `--` before the filters (as written, cargo refuses them; note 5). The
  implementer's full-suite stamp (3663/0, `npm test` 1811/1812 with the known P33 flake) stands: not contradicted.
- **U1 production against PC1–PC4, §4.10:**
  - `choose`: share = pixels whose centre `((x+.5)/W, (y+.5)/H)` lies in F (edges included) ÷ area; share 0 never
    kept; `None` when no share > 0; tie band `best − share ≤ TIE_SHARE`; then centroid distance to F's centre in
    pixels, larger area, lower index. Tap pixel `(min(⌊x·W⌋, W−1), min(⌊y·H⌋, H−1))` after clamping; containing
    instances have distance 0, so "under the tap, else nearest" with area/index ties is one ordering. `seen` counts
    nonempty instances; `by` is `Framing` iff `hint.frame` is set.
  - `FakeCutout::{new, instances, failing}` all go through `choose`; `NothingInFrame {seen}` only when `seen > 0`,
    else today's "no foreground found". `VisionCutout` builds one scaled mask per instance (loop bounded by
    `NSNotFound` = `isize::MAX`), chooses, and refines the chosen hard mask (as before U1). Error text exact.
  - `source_box`: straighten about the turned frame's centre with the renderer's sign (`u = c + cos·dx + sin·dy`,
    `v = c − sin·dx + cos·dy`), then flip `wt − u`, then turns as `Turned::source` in continuous form (1 → `(v, H0−u)`,
    2 → `(W0−u, H0−v)`, 3 → `(W0−v, u)`), axis-aligned box, clamped. Per-corner clamping before the axis maps equals
    clamping the box after (each output axis is a monotone map of one input axis). The only caller outside its tests
    is `run.rs`; no other code inverts the renderer.
- **U2 production against PC4–PC6, TP1–TP3, KG.3, IS9:**
  - The cut-out unit reads `tx.composition(photo)` and `valid_piece_tap` (which deletes a stale tap) before the unit;
    identity `{photo, framing: composition.revision, tap: millionths | null, rule: PIECE_RULE}`. The hint frame is
    `source_box` over the pixel size of `render_whole`'s copy, which is unturned, unflipped and uncropped. No rect →
    no frame → PC3's whole-photo path. Output `{mask, by, seen}` or `{mask: null, by: null, seen, error}`; the four step
    summaries are §4.10's exact texts. `style_call`/`style_rect` are unchanged, so the style input is still the whole
    photo cropped to the kept object (C5(a) observes the table's crop aspect; C5(c) the whole photo, backstop skipped).
  - `put_piece_tap` has exactly one caller, `illustration_tap_piece`. It refuses as Send back does (removed, no
    drawing, the day's limit), clamps to 0..1 (NaN → 0), takes a blank note as none, and stores the tap and its
    `correct` run in one transaction (`queue_illustrate_with`), so H4 holds. `session_piece_taps` gives the card only
    a tap whose revision equals the photo's current one (`COALESCE(revision, 0)`). KG.3: `delete_illustration_rows`
    (session delete and `clear_item` retention) deletes the taps of the sessions' photos.
  - Command `illustration_tap_piece` is a thin wrapper (H8); `research_unavailable` without the engine; the bindings
    carry `illustrationTapPiece` and `piece_tap?: PointDto | null`.
- **U3 production against DS1–DS4, PP1–PP4, TP4:** `WorkspacePage` asks `requestIllustrations` on every non-Unassigned
  open; the cache shares the read in flight, remembers 8 sessions (least recent dropped), lets only the newest read
  answer, and preloads each new WebP path once before notifying. `useIllustrations` shows the remembered list only
  for its own session id. `illustrator.listed session= cards= ms=` is on target `psm::illustrator`, once per call.
  Place points lists `view.lines` in order, picks the first unplaced (else the first), draws the others plain and
  gives handles only to the picked line; Done is unchanged. Tap mode, marker (`aria-label` "The piece you tapped"),
  the disabled button at the limit, the `correction_limit` text, and Send back's hand-over with its note follow TP4.
- **Rows (prompt step 3).** All 45 rows have a test at the row's boundary that fails on a wrong outcome. Judged by
  reading, re-deriving each fixture's arithmetic:
  - C1(a) share 0.104 vs 1.0 (largest-wins fails it); C1(c) B 81/85 = 0.953 then 81/90 = 0.90 (fails if the band
    widens); C1(d) A's last pixel centre 0.295 < 0.30, B 5/10 rows inside; C2(b) distances 3 vs 10; C2(c) areas 200
    vs 120.
  - C3(b) turn 1 → `(0, 0.5, 0.25, 0.5)` re-derived.
  - C5(d) fails if the identity drops the framing (the unit would be reused, giving the table); C7(b) fails if a stale
    tap is honoured or not deleted; C7(c) fails if taps were read per session rather than per photo; C10(d) fails if
    the hook showed the previous session's answer; C10(c) records `cardsShown = 0` at each preload.
  - No orphan tests: every new test is named after its row; the re-derived `id1_c2a/b` and `id3_c23a/c25a` rows are
    the plan's declared re-derivations.
- **Assumptions (prompt step 4).** None contradicts 08D §17 or the master plan:
  - the tap is stored while a run is open (Send back's no-op);
  - Tap the piece is offered wherever IS9 allows it;
  - framing revision 0 without a framing (= PC5);
  - Cancel/Esc in tap mode;
  - the read is in `WorkspacePage` (delegated);
  - DS5 measured 0.45 / 1.18 ms median, so no speed fix.

  The millionths deviation represents PC5's tap and is forced by the fingerprint's no-float rule; the guide already
  records it. All are in the narrative's "Choices made for you".
- **Hard constraints (prompt step 5).** H1–H8 hold:
  - H1: no external write.
  - H2: no RAW is touched.
  - H3: masks stay inside the illustrator engine; no new pixel processing in core.
  - H4: tap and run are one transaction; the unit identity makes reuse exact.
  - H5: no UI automation.
  - H6: no commerce dependency.
  - H7: `source_box` is generic geometry; the taps table is an illustrator table.
  - H8: the command is thin.

  Tests use fakes only (`FakeCutout`, `FakeImageEdit`, `FakeModel`, a fake key); Apple Vision runs locally on fixture
  photos, as the plan allows.
- **Guide (flow §7A).** `02_architecture.md`, `04_change_impact.md` (the revision ↔ tap row, the table row) and
  `05_working.md` (the `illustrator.listed` line) are updated as §Guide files asks.

## Findings

None blocking (no B1–B4).

## Notes written to backlog

`docs/implementation/backlog_illustrator/IC4_piece_and_points.md` (the plan's named notes file; 5 notes, none blocks):
1. Tap-mode Photo layout is unverified in WebKit. The inline-block wrapper may leave a portrait photo uncapped, and
   the marker's `top %` may then drift from the image. It is in the narrative's try-out step 4.
2. A tap in the short window before the strip shows `drawing` stores the tap but queues no correction (busy, Send
   back's no-op).
3. Master plan illustrator PC5/§4.10 should say the identity's tap is in millionths (fold upstream).
4. "Tap the piece on the photo" on a card without a photo preview enters a hidden tap mode (one extra Esc).
5. The plan's multi-filter cargo commands need `--` (as IC3's note said); plans should write `-- <filters>`.

**Carry-forward:** notes 1, 2 and 4 → the next illustrator corrections milestone (owner try-out decides 1). Note 3 →
the orchestrator's next fold of `master_plan_illustrator.md`. Note 5 → the orchestrator's plan template.

**Lessons for the plans:** the phase was well specified; the only planning slip is the missing `--` (note 5). PC5's
`[x, y]` met a research-engine rule (no floats in a unit identity) that the plan did not cite. When an identity's
contents are prescribed, the plan should cite MA's fingerprint rules.

## Write perimeter of this session

- `docs/implementation/handoffs/reviewer/handoff_IC4_piece_and_points_review_r1.md` (new, this file)
- `docs/implementation/narratives/IC4_piece_and_points.md` (new)
- `docs/implementation/backlog_illustrator/IC4_piece_and_points.md` (new)
- `docs/implementation/plans/IC4_piece_and_points.md` (Tracker line → APPROVED; Review log entry appended)

No production or test file touched; no probes (flow.md §4: no mutation regime). No archgraph or other tool state.
The build cache under `apps/desktop/src-tauri/target` was refreshed by the test runs. Nothing committed (the runner
commits).
