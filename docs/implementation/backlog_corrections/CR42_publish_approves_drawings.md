# Backlog — CR42_publish_approves_drawings

## Review r1 notes (opus, 2026-12-11)
- **`approved_by` is read and written by inline SQL in `illustrator/actions.rs`, beside the research store.**
  `illustrations_list` runs its own `SELECT id,approved_by FROM illustrations WHERE session_id=?1` and `set_approved`
  runs `UPDATE illustrations SET approved_by='hand'` after `put_illustration`, while every other illustration column
  goes through `research::store` (`Illustration`, `illustrations`, `put_illustration`). Why it matters: the next change
  to how approvals are stored has three places to find instead of one; a later tidy-up could give `store.rs` a
  `set_approved_by` / an `approved_by` field on its read (still never named by `put_illustration`'s upsert, PA6 (a)).
  Cosmetic; behaviour is correct.
- **The perimeter grew by 14 test files the plan did not list** (declared in the handoff): 12 workspace vitest
  fixtures gained `approved_by_publish: false` (forced by the new required DTO field), and two pinned schema-column
  lists (`id2_guide.rs` `id2_c1a`, `p01_storage_identity.rs` `c1a`) gained `approved_by`. Why it matters: a plan
  that adds a required card field or a table column should list the fixtures and pinned schema lists it will touch,
  so the perimeter check stays exact. A planning lesson, no code change.
- **`drawing_partition` computes `has_webp` and then matches on `row.webp_sha` again** (`services/publish.rs`).
  Harmless duplication; a reader may wonder whether the two can disagree (they cannot). Cosmetic.
