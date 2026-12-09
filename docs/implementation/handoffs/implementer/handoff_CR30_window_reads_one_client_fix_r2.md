---
plan: CR30_window_reads_one_client
role: fix
round: 2
state: DONE
date: 2026-12-09
actor: claude-opus (pipeline-implementer, fix 1)
---

# CR30 — The window reads one client · fix r2 (fix 1)

**Gate.** The plan's Tracker line read `CHANGES_REQUESTED` (review r1). Passed.

## Finding → what changed → files

### CR30-R1-B1: a template write's answer was kept under the wrong item type
**What changed** (`apps/desktop/src/features/settings/TemplatesSection.tsx`):
- **New module function `keepTemplate(type, answer, picked)`.**
  - It writes the answer to `qk.template(type)`, where `type` is the template's own item type, never the type picked
    when the answer arrives.
  - When the picked type is the same type in another spelling, it writes the answer under that spelling too. Same
    type means the same `type_key`: trimmed and lower case, as the service compares types.
  - It calls `templateWritten()` (QC7, as before).
  - It returns whether `type` is still the picked one.
- **Lane `send` (template part).** Keys the answer by `answer.item_type`. It sets the editor's stored template only
  while the lane is alive *and* that type is still picked.
- **`storeTemplate(type, next)`** now takes the type, and the editor shows `next` only while the type is picked:
  - create passes `made.item_type`;
  - add photos passes `latest.item_type`;
  - delete passes the deleted template's `item_type`, captured before the call, so `null` is kept under the deleted
    type.
- **`failure`.** A failed write still reads its type again, fresh, under that type's key. The editor shows that read
  only while the type is still picked. The correction's second clause ("take an answer as its shown template only when
  that type is still the one picked") covers this path too.

**Test** (`apps/desktop/src/features/settings/__tests__/cr30_settings_templates_health.test.tsx`): one boundary test,
`it.each` over the two ways an add can be answered late:
- the "Add container" case: `cr30_c10_add_answered_after_switching_types_leaves_each_types_kept_template_its_own`;
- the "Add without a photo" case (the lane):
  `cr30_c10_add_without_a_photo_answered_after_switching_types_leaves_each_types_kept_template_its_own`.

The test steps:
1. Pick Armchairs and start an add.
2. Switch to Tables, then let Armchairs' answer arrive.
3. It asserts `qk.template('Armchairs')` = containers [1,2,3,4] and `qk.template('Tables')` = [11,12], and that the
   editor still shows Tables' cards.
4. Picking Armchairs again shows the added container; picking Tables again shows Tables' cards only.

On the r1 code both cases fail (`expected [1,2,3] to deeply equal [1,2,3,4]`). On the fix both pass. To check this I
swapped the file temporarily for its HEAD version and restored it straight after; it is not part of the perimeter.

## Divergences
None from the correction as written. One judgment call is recorded:
- **Same type, other spelling.** The answer is also kept under the picked spelling when it is the same type by
  `type_key` (e.g. the shop's "armchairs" vs the template's "Armchairs").
  - Why: without it, keying only by `answer.item_type` would leave that spelling's kept answer stale. That would be a
    regression against r1 in that case.
  - Scope: other, unpicked spellings of a type are not swept. That would need a key search over the client, beyond the
    finding.

## Files changed
- `apps/desktop/src/features/settings/TemplatesSection.tsx`
- `apps/desktop/src/features/settings/__tests__/cr30_settings_templates_health.test.tsx`
- `docs/implementation/plans/CR30_window_reads_one_client.md`: the Tracker line, and the Review log entry "fix r2".
- This handoff (committed by the runner).

There is no mutation-probe file. No database, app state or archgraph was touched.

## Checkpoint SHA
`f6564bf7`: `CHECKPOINT (not approved): CR30 fix 1 — a template write's answer kept under its own item type (CR30-R1-B1)`.
It holds only the three paths above.

## Stamp
Commands run one after the other, from `apps/desktop` (npm) and the repository root (cargo):
- `npx vitest run src/features/settings/__tests__/cr30_settings_templates_health.test.tsx`: 10/10.
- `npm run build`: green.
- `npm run typecheck`: clean.
- `npm test`: last run 264 files / 1916 tests green. See the flake note below.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace`: not run. The fix changed no Rust and no shared code (flow §4A, fix). The implementer's
  full-suite stamp stands.

**Flake note (for the reviewer and the backlog, not fixed: outside this finding's files).**
`src/components/photo/__tests__/cr15_quick_readers.test.tsx` › `cr15_c2b_the_pinned_photo_shows_the_quick_picture_then_the_adjusted_preview`:
- It failed in 2 of 4 full `npm test` runs with the fix.
- It passed alone 3/3, and in the final full run.
- One full run on the unchanged HEAD also passed.
- It mounts nothing from templates, and vitest isolates files, so it reads as timing under full parallel load.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
