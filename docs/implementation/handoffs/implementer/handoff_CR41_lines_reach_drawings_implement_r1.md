---
plan: CR41_lines_reach_drawings
role: implement
round: 1
state: DONE
date: 2026-12-11
actor: codex
---
# CR41 implement r1 handoff

## What was built
A saved Dimensions guide now reaches existing session drawings on the next research turn without a restart. Every successful Settings guide save reports its item type; the turn coalesces repeated saves, looks up sessions of those types through the new index, and uses the existing scan. Unpublished drawings whose lines changed are recomposed without another illustrator call and keep approval. Published sessions follow the same scan as at startup. The guide documents the path.

## Tests → criterion rows
- `illustrator::cr41_lines_reach_drawings::u2::cr41_c1a_unpublished_drawing_gets_saved_lines` → C1(a): changed WebP, state, approval, snapshot, zero calls, exact log.
- `cr41_c1b_only_saved_type_sessions_are_scanned` → C1(b): exactly one type log with two matching sessions, changed Front.
- `cr41_c1c_published_session_matches_startup_scan` → C1(c): published row and call, run, and session-change counts match a restarted world.
- `cr41_c1d_set_line_reaches_its_sessions` → C1(d): set's effective line, changed WebP, approval, zero calls.
- `cr41_c1e_saves_between_turns_coalesce` → C1(e): one saved-type log, one line redraw, last snapshot.
- `cr41_c1f_no_save_notification_no_scan` → C1(f): unchanged before notification, changed after.
- `va3a_command_tests::cr41_c2a_each_original_save_notifies` → C2(a): 14 Original saves each add exactly one `Sideboards` notice.
- `cr41_c2b_each_set_save_notifies` → C2(b): 9 set saves each add exactly one `Sideboards` notice.
- `cr41_c2c_assistant_saves_notify` → C2(c): draft confirmation and line move each add one notice.
- `cr41_c2d_reads_and_refused_saves_note_nothing` → C2(d): five reads succeed, two saves return their refusal codes, no notice.

## Assumptions
- `guide_save` extracts the domain result's item type before constructing the DTO. The 23 guide writes share it; five reads keep the read helper.
- A saved type adds its sessions with the current turn's timestamp, matching the first-turn scan. There is no timer beyond the turn.
- The Wide drawing fixture supplies an Extension value so moving that set line changes pixels, as the row requires.

## Deviations
- No product contract deviation. The full suite's eight failures are the documented environment groups, listed below.
- Architecture graph: the MCP graph is initialized, but its dry run reports the changed repository paths as missing, and absolute paths are rejected. No graph delta was written to that mismatched workspace.
- Clippy found a complex return type in the new test after the unit checkpoint. A small follow-up checkpoint records the type alias fix.

## Files changed
Unit checkpoint: `apps/desktop/src-tauri/src/commands/dimension_guide.rs`, `apps/desktop/src-tauri/src/commands/view_setup.rs`, `apps/desktop/src-tauri/src/lib.rs`, `crates/infra/src/sqlite/ensure.rs`, `crates/research/src/api_impl.rs`, `crates/research/src/illustrator/api.rs`, `crates/research/src/illustrator/trigger.rs`, `crates/testkit/tests/suite/illustrator/mod.rs`, `crates/testkit/tests/suite/illustrator/cr41_lines_reach_drawings.rs`, `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`, `docs/guide/04_change_impact.md`. Closing documentation: `docs/implementation/plans/CR41_lines_reach_drawings.md` and this handoff. No mutation probes were used.

## Checkpoint SHA
1. Unit U1: `4d5521d65c092325fe1104a05a5a2fa81e02d4e9`.
2. Clippy-only test fix: `614f2ab7`.

## Stamp
- `cargo test -p psm-testkit --test suite -- illustrator::cr41_ illustrator::ic2_sets:: cr32_query_plans::`: 55 passed.
- `cd apps/desktop && npm run build`: passed at unit and closing gates.
- `cargo test -p psm-desktop --lib va3a_command_tests`: 9 passed.
- `cargo test -p psm-research --test engine -- id2_ ic2_`: 70 passed.
- `cargo check --workspace`: passed.
- `cargo test --workspace --no-fail-fast`: all CR41 tests passed; 3 `psm-illustrate` Vision cases failed (`ic4_c4c`, `ic4_c4d`, `id1_c2b`) because the Apple model file cannot load; 5 `psm-testkit` `cr18_smooth_updates` cases failed (`cr18_c6a`, `cr18_c6b`, `cr18_c7b`, `cr18_c7c`, `cr18_c7f`) under sandbox process restrictions. `cr18_c7b` prints `pids_with_prefix:2: operation not permitted: /bin/ps` and `helper_pids:2: operation not permitted: /bin/ps`. No new failure ID.
- `cargo clippy --workspace --all-targets -- -D warnings`: initially flagged the new test's complex return type. After the fix, `cargo clippy -p psm-testkit --test suite -- -D warnings` passed. The full workspace lint was not repeated, per the closing gate's rerun rule.
- `cargo fmt --all -- --check`: passed.
- `cd apps/desktop && npm run typecheck`: passed.
- `cd apps/desktop && npm test`: 2,107 passed. An initial `npm test` from the repository root found no `package.json`; it was rerun from `apps/desktop`, the location specified by the environment topology.

## Manual try-out
1. Open an unpublished coffee table session with a ready “front side” drawing and note Width's position.
2. In Settings → Dimensions → Coffee Tables → “front side,” change Width's Side to Top.
3. Within a few seconds, the session drawing shows Width on top without a restart; approval stays as it was and Settings → AI spending has no new illustrator cost.
4. Change Width back to Bottom; the drawing follows. A published session follows its current startup behavior.
5. The app log records `illustrator.guide_saved item_type="Coffee Tables" sessions=<n>` once for each turn with a save.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
