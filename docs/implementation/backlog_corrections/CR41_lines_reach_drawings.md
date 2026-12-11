# Backlog — CR41_lines_reach_drawings

## Review r1 notes (opus, 2026-12-11)
- **A failed item-type lookup drops the turn's whole notice list.** `illustrator_scan` (`trigger.rs`) takes `noted`
  and `guide_saved` out of memory, then runs the per-type lookup with `?`. If that read fails (a locked or broken
  database), the function returns early: the saved types and every session noted by an event are gone, and nothing
  re-notes them until the next event or restart. Why it matters: a transient database error would make a Settings save
  (and any photo/value change noted in the same turn) silently not reach its drawings. Low, and the same pattern
  already holds for the first-turn `SELECT id FROM sessions` lookup (pre-existing); a later change could log and skip a
  failed type, or put the taken sets back on error.
- **`IllustratorApi::guide_saved` has no doc comment** (`illustrator/api.rs`), unlike its neighbours (`noted` explains
  who calls it). Why it matters: the trait is where a new command author looks; one line ("a Settings save of the
  guide of this item type; the next turn scans its sessions, LN1") would carry the rule `03_rules_and_principles.md`
  states. Cosmetic.
- **Architecture graph delta not written.** The implementer reports the archgraph MCP saw this repo's paths as
  missing, so no delta was recorded for the new `items_item_type` index and the commands → illustrator coupling.
  Why it matters: the graph drifts from the code for this coupling; the orchestrator may want to look at the MCP
  workspace mismatch once, since it will recur for every phase.
