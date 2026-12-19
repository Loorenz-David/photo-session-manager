# STATUS — native development and studio clean-up (books 10K, 10L, 10M)

Running log of the native track on branch `feature/native-development`. The main tracker `STATUS.md` and other tracks'
files are not edited by this track. Master plan: `docs/implementation/master_plan_native.md`; run order:
`docs/implementation/phases_native.txt`.

## Where things stand
- **2026-12-19:** plan written (planner handoff `handoffs/reviewer/handoff_native_plan_r1.md`,
  OWNER_DECISIONS_PENDING, 1 card: OD-1, a "hand-held" mark on template shots; nothing waits for it): 32 phases
  (20 `NE`, 12 `SC`), 226 criteria, 460 criterion rows. Nothing built yet.
- Counts are derived from the plan files:
  `ls docs/implementation/plans | grep -cE '^(NE|SC)[0-9]+_'` → 32;
  `grep -hE '^\| (NE|SC)[0-9]+·C[0-9]+' docs/implementation/plans/{NE,SC}*.md | wc -l` → 460;
  `for f in docs/implementation/plans/{NE,SC}*.md; do grep -oE '^\| (NE|SC)[0-9]+·C[0-9]+' "$f" | sort -u | wc -l; done | paste -sd+ - | bc` → 226.

## Phases
| Id | Tracker (copy of the plan file's line) | Narrative |
|---|---|---|
| `NE1_recipes` | NOT_STARTED | draft |
| `NE2_engine_ports_and_lane` | NOT_STARTED | draft |
| `NE3_apple_engine` | NOT_STARTED | draft |
| `NE4_shadow_previews` | NOT_STARTED | draft |
| `NE5_source_tag` | NOT_STARTED | draft |
| `NE6_following_and_pinning` | NOT_STARTED | draft |
| `NE7_adjustment_stack` | NOT_STARTED | draft |
| `NE8_adjust_actions` | NOT_STARTED | draft |
| `NE9_look_section` | NOT_STARTED | draft |
| `NE10_looks_and_match` | NOT_STARTED | draft |
| `NE11_looks_settings` | NOT_STARTED | draft |
| `NE12_native_source` | NOT_STARTED | draft |
| `NE13_native_outputs` | NOT_STARTED | draft |
| `NE14_readiness_and_redevelop` | NOT_STARTED | draft |
| `NE15_source_screens` | NOT_STARTED | draft |
| `NE16_perspective_core` | NOT_STARTED | draft |
| `NE17_perspective_compose` | NOT_STARTED | draft |
| `NE18_chart_calibration` | NOT_STARTED | draft |
| `NE19_chart_card` | NOT_STARTED | draft |
| `SC1_sets_and_plates` | NOT_STARTED | draft |
| `SC2_registration` | NOT_STARTED | draft |
| `SC3_finders_and_methods` | NOT_STARTED | draft |
| `SC4_decisions_and_audit` | NOT_STARTED | draft |
| `SC5_evening_and_set_extension` | NOT_STARTED | draft |
| `SC6_cleaning_rules_and_check` | NOT_STARTED | draft |
| `SC7_studio_calibration` | NOT_STARTED | draft |
| `SC8_studio_set_page` | NOT_STARTED | draft |
| `SC9_cleanup_in_editor_and_shooting` | NOT_STARTED | draft |
| `SC10_plates_on_phone` | NOT_STARTED | draft |
| `SC11_beyond_the_edge` | NOT_STARTED | draft |
| `SC12_beyond_the_edge_editors` | NOT_STARTED | draft |
| `NE20_retirement` | NOT_STARTED | draft |

## Owed before a phase can be dispatched
- **NE18:** the ColorChecker Classic reference table (24 patches, L\*a\*b\* D50, with its source and date) and the
  ΔE2000 check pairs in `docs/intention/evidence/native_develop_r0_r1.md` (master plan §7.6). Not there on 2026-12-19.
- **NE20:** the owner has made native their default (its plan's gate).

## The owner's day-1 checks (white studio; never dispatched by the runner; results go to the evidence file)
| Check | Ledger | Where the steps are |
|---|---|---|
| Develop one real RAW from the terminal; a portrait-orientation RAW if there is one | M-ND5, IP6 | `plans/NE3_apple_engine.md` §Manual try-out |
| Chart shot and ΔE | M-ND2 | `plans/NE19_chart_card.md` §Manual try-out |
| The look, compared on about 30 items | M-ND3 | `plans/NE11_looks_settings.md`, `plans/NE15_source_screens.md` §Manual try-out |
| Speed and memory on the work Mac | M-ND4, M-ND6, M-SR7 | the readiness card (`plans/NE15_source_screens.md`); `tools/spikes/native_develop/time_work_mac.sh` |
| Plates, registration on the white set, rollers, pieces without rollers, a big piece past the set | M-SR1, M-SR2, M-SR4, M-SR6 | `plans/SC8_studio_set_page.md`, `plans/SC9_cleanup_in_editor_and_shooting.md` §Manual try-out |
| Two working weeks natively, then without Capture One | M-ND1, M-ND7 | `plans/NE15_source_screens.md`, `plans/NE20_retirement.md` §Manual try-out |

## Log
- 2026-12-19 (planner): baseline on `feature/native-development` at `c16b1754`, before any phase. Typecheck clean;
  vitest 351 files, 2 457 tests passed; clippy `-D warnings` exit 0; `cargo fmt --check` exit 0;
  `cargo test --workspace --no-fail-fast`: 4 962 passed, 3 failed — `ucn_settings_log::ucn_c4a`, `c4b`, `c4c`, "start
  the isolated test process: Bad file descriptor", because the planner ran that one command detached from a terminal;
  the same three pass when run in the foreground (`cargo test -p psm-testkit --test suite -- ucn_settings_log::` → 3
  passed). The build directory (`apps/desktop/src-tauri/target`) was absent at the start; a cold build of the suite
  takes about 80 s. Details: master plan §7.
