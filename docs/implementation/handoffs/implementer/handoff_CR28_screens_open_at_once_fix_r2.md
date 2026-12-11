---
plan: CR28_screens_open_at_once
role: fix
round: 2
state: DONE
date: 2026-12-08
actor: claude opus 5.5 (pipeline-implementer)
---
# CR28 — Screens open at once: fix 1 (round 2)

Gate: the plan's Tracker line showed `CHANGES_REQUESTED` (review r1). The task list was review r1's three blocking
findings, all routed `production`. All three are resolved. The closing gate is green. The Tracker line is now
`IMPLEMENTED` (fix 1), and the Review log has a "fix 1" entry.

## Finding → what changed → files
| Finding | What changed | Files |
|---|---|---|
| **B1-1** kept views stay stale after an item or property write that sends no change message | New `KeptViews::item_changed(item_id)`. It marks stale every part (session, template, drawings, phone) of each kept session whose kept session view shows that item, plus any entry whose session view is not kept yet. It also marks the pages stale and queues the rebuild. It is called after each write succeeds: `item_type_set` (body moved to the new `session_actions::set_type`), `item_update_identity`, `item_pick::read_values` (covers `item_adopt`, `item_refresh` and `start`'s shop read), `form_read_integration`, `attribute_values_set`, `attribute_fill_defaults`, the `decision` helper (accept, accept all, clear, conflict resolve), `session_actions::set_field` (Mac and phone), `search_put_text` / `search_put_value` (`put`), `search_put_back`, `search_keep_link`. New row **C10(f)** `cr28_kept_views::cr28_c10f_item_type_and_set_field_writes_keep_the_views_current`. After `set_type(I, "Tables")`, and again after `set_field(S, Extensions, 2)` (the set in use changes), `instant::session_view` and `instant::template_view` equal the store's builds; the template then has `Some(Tables)` and then the set's `rule_id`. Guide 04 has a new row. | `crates/integrations/src/{kept.rs, session_actions.rs, item_pick.rs}`, `apps/desktop/src-tauri/src/commands/{items.rs, attributes.rs, search.rs}`, `crates/testkit/tests/suite/cr28_kept_views.rs`, `docs/guide/04_change_impact.md` |
| **B2-1** C4(a) lacks the row's fixture and checks lengths only | The test now builds the row's S under `TestApp::with_camera_and_shop()`: 24 Main photos (one framed, one split, one with an `uploaded` gallery link, two shot through the camera with their exposures, one of those with a quick picture file), 3 Condition and 3 unreviewed. It asserts `upload_states`, `quick_previews` and `exposures` element by element against the stored facts, and the compositions against `compositions_in_session` in photo order (the framed rect and the split kind as saved). `locks=1` is still checked. | `crates/testkit/tests/suite/cr28_open_never_waits.rs` |
| **B2-2** C6(c) never waits for the switches it guards | After open S, open T and leave, a new helper `switched_to` waits until the fake records `set_current_collection:…/<folder>` for that switch before the next step and before counting. That op is the switch's last Capture One step. The detector counts at the funnel's entry, so every slow step of the switch has been counted by then. No open is overtaken, so `activate` and `deactivate` both run. | `crates/testkit/tests/suite/cr28_open_never_waits.rs` |

**Found while fixing (for the re-review).** Attribute writes through `AttributesService::act` with the history already
announce `SessionChanged` (CR8 RU6, `crates/core/src/services/attributes.rs` :670–675). This is why the set-field half
of C10(f) also passes without the new call (probe below). Three writes really announced nothing:
`ItemsService::set_type`, `ItemsService::update_identity` and `read_integration_values` (the shop's type, title and
values). The finding lists the attribute paths too, so the calls stay there. Each costs one extra stale mark on parts
the event has already marked (a queued session is queued once). Drawings are marked as well, because the dimension guide
follows the item type.

## Divergences
- **`item_type_set`'s body moved to `session_actions::set_type`** (an allowed file). The suite cannot call a Tauri
  command, and the row needs "after `item_type_set`" checked at a boundary that holds the announcement. The command now
  calls the shared body, the SX8 pattern of the other item commands. Behaviour is unchanged: `ItemsService::set_type`
  with `h.clock` (the App's system clock) instead of a `SystemClock` literal.
- `crates/integrations/src/phone/routes.rs` (allowed) needed no edit. The phone's only item write is `set_field`,
  which now announces.
- The new row is numbered **C10(f)** ("kept current"). Sessions do not edit the plan's criteria tables, so the row is
  recorded in the Review log and here.

## Files changed
In checkpoint `1a2d4ad4`:
- `crates/integrations/src/kept.rs`, `crates/integrations/src/session_actions.rs`, `crates/integrations/src/item_pick.rs`
- `apps/desktop/src-tauri/src/commands/items.rs`, `apps/desktop/src-tauri/src/commands/attributes.rs`,
  `apps/desktop/src-tauri/src/commands/search.rs`
- `crates/testkit/tests/suite/cr28_kept_views.rs`, `crates/testkit/tests/suite/cr28_open_never_waits.rs`
- `docs/guide/04_change_impact.md`
- `docs/implementation/plans/CR28_screens_open_at_once.md` (Tracker line, Review log entry "fix 1")

Not committed by me: this handoff (the runner commits handoffs).

**Probe files (applied and reverted, in no commit):**
- `crates/integrations/src/session_actions.rs`: the `item_changed` call removed from `set_type`. C10(f) went red: the
  kept session view still showed `item_type: "Chair"`. The call was then removed from `set_field` instead, and C10(f)
  stayed green (the RU6 announcement above). The file was restored from a copy each time.
- `crates/testkit/tests/suite/cr28_kept_views.rs`: two temporary `eprintln!` lines during the second probe showed
  `HistoryChanged` and `SessionChanged` emitted by the set-field write. Restored from a copy.

`git status --short` was clean after the commit.

## Checkpoint SHA
`1a2d4ad4` (on `feature/corrections-e13`, parent `b31376cc`).

## Stamp
Run once, one command after the other, on the tree committed as `1a2d4ad4`. The only change after the runs was the
plan file's Tracker line and Review log.
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- cr28_open_never_waits:: cr28_kept_views::` (while fixing) | 27 passed |
| `cargo fmt --all -- --check` | clean (after `rustfmt` of the two test files) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cd apps/desktop && npm run build` | ok (chunk-size warning only) |
| `cargo test -p psm-testkit` (the whole behaviour suite) | 2208 passed, 0 failed (4 min 59 s) |
| `cargo test --workspace --exclude psm-testkit` (core, infra, integrations, research, desktop, the rest) | every test program ok, 0 failed (desktop lib 142, integrations 165, core 273, research 306 + engine 466) |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 1833 passed |

The workspace suite was split into two commands, as in implement r1, to stay inside the tool's 10-minute limit.
Pre-existing failures: none.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
