---
plan: NE8_adjust_actions
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---
# NE8 adjust actions — review r1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. Seven notes went to the backlog.

## Gate
- The plan's Tracker line read IMPLEMENTED.
- Checkpoint `5ef0c9bd` is in `git log` (branch `feature/native-development`).
- `git show --stat 5ef0c9bd` lists 24 paths, the same as the handoff's Files changed, with each deviation declared.
- `tauri.conf.json` was declared unchanged, and the app does have `"csp": null`, so no `img-src` change is needed.

## Verified correct
**Checks.** The plan has no Review mode section, so the default scope was run. Each command ran once, in the
foreground, one at a time:

| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- native::ne8_actions::` | 8/8 |
| `cargo test -p psm-testkit --test suite -- native::` (NE1–NE7) | 104/104 |
| `cargo test -p psm-desktop ne` | 52/52, including the 8 NE8 IPC tests |
| `cargo test -p psm-integrations --lib develop::` (the `ImageCache` tests) | 3/3 |
| `cargo test -p psm-core --lib` | 343/343 |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | exit 0 |
| `npm run typecheck` | clean |
| vitest `src/lib/query` + `ne5_source_tag` | 35/35 |
| vitest `cr30_read_guard` | 15/15 |

The implementer's full-suite stamp stands. Its 7 failures are outside develop and pass when run alone in the
foreground. The p66 UI failure depends on the clock (it fails between 00:00 and 00:03).

**Rows.** For each row I read the production code, then its test:
- **C1(a)–(c):**
  - `DevelopService::adjust` is MC-ND9 §2's person write, so `following` becomes `look_pinned` and by hand. It emits
    exactly one `DevelopChanged`.
  - `validate_changes` refuses an out-of-range value before any transaction. It allows `null` only for a control that is
    registered for that layer.
  - The command never touches the lane. If it awaited a render, C1(c) would time out, because nothing pumps the lane in
    that test. So the test can fail.
- **C2(a)/(b):**
  - `back_to_look_many` and `set_look_many` go through `person_actions`: one `DevelopBatch` step, or NE6's single step
    for one photo.
  - The look origin is worked out when read, from the effective template's containers.
  - Both tests assert the exact view and the stored row.
- **C3(a)/(b):**
  - `copy_develop` copies the source's `overrides` and `look_id` onto each target. The source is never changed, even
    when it is in the selection.
  - All targets change in one transaction and one `DevelopBatch` step. Undoing that step in `history.rs` is
    all-or-nothing.
  - A pinned native target keeps its pins and is re-resolved on them. Its session is announced through `touched`.
  - The tests compare the full `DevelopState`, the pins, the hash and `change_seq`.
- **C4(a):**
  - The new look's layers are the look revision the photo uses, with the photo's own layer on top. The matched
    transform is kept.
  - The photo is then set to the new look with empty overrides.
  - The test asserts the exact layers, revision 1, the name, and an unchanged `resolved_hash`.
- **C5(a)–(d):**
  - `interactive_spec` resolves in a read-only transaction with the person-write cell. Its key is `spec_render_key`, so
    it is deterministic, and C5(d) checks this.
  - The request goes to the lane at purpose `Interactive`, which keeps only the latest request.
  - When the render finishes, the JPEG goes into the requesting webview's cache, and then `DevelopRendered` is emitted.
  - `psm_img_response` is the handler that is actually registered. It answers 200 with `image/jpeg` and
    `Cache-Control: immutable`, or 404.
  - C5(c) decodes the JPEG to `preview_size()` of a 2600 × 100 scene, a size that only a correct scale produces.
- **C6(a)/(b):**
  - `coalesce_develop` merges a write only when the photo and the `(gesture_id, layer)` pair match the top of the
    session's undo list and the redo list is empty. The merged step keeps the first `before`.
  - Both tests undo once and compare the full state.
- **C7(a):**
  - Changes are applied on top of the newest session revision, and NE6 propagation re-resolves only `following` and
    `look_pinned` photos.
  - The test checks: the revision 1 layer, new hashes and `session_rev` for those two, the pinned photo's state
    unchanged, and `change_seq` unchanged.
- **C8(a)/(b):**
  - The read guard classes are appended (1 READ, 7 ACTION, 2 EVENT).
  - `develop_controls` lists `CONTROLS` in order. The test's expected default comes from `merge` over empty layers,
    independently of the command's own mapping.

**Hard constraints H1–H8.**
- No external write and no RAW is touched.
- The H7 grep (`objc2_core_image|objc2_vision|CIRAW|VNGenerate`) over core, infra, integrations and src-tauri finds
  nothing.
- The commands are thin wrappers over `DevelopService` (H8).
- The JPEG encoder for interactive images lives in integrations. It is not an output (H3's single encode applies to
  outputs).

**Registries.** The `AppEvent` variants, the `collect_commands!` entries, the `TauriEvents` arms and the read-guard
entries are all appended at the end.

**Assumptions 1–9.** None contradicts 10K or 10M. They are explained to the owner in the narrative.

**Tests.** None is coupled to the implementation or orphaned. The 3 `ImageCache` unit tests are the plan's named Core
mechanism.

## Findings
None blocking. No B1, B2, B3 or B4.

## Notes written to backlog
These are under "NE8_adjust_actions reviewer r1" in `docs/implementation/backlog.md`:
1. The look origin is worked out when read:
   - an explicit pick of the template shot's own look reads `template_shot`;
   - after a template shot's look changes, earlier photos read `picked`.
   → NE9.
2. A drag that ends where it started leaves an "Adjust" undo step that changes nothing.
3. `save_as_look` creates the look before the photo write, so a failed write leaves an unused look. Undo keeps the look.
   → NE10.
4. A multi-photo step lives only in the source's (or the first photo's) session list.
5. `develop_adjust` calls the service twice (`adjust`, then `view`); still thin.
6. NE6 note 2 is still open: propagation is synchronous. The session layer is bounded by one session. → NE10/NE18.
7. Owner N16 settles the untrusted-mask rule. NE8's commands accept Subject and Background changes on any photo, so NE9
   must show that they won't apply on an untrusted-mask photo. → NE9.

## Lessons for the plans
- C2–C4, C6 and C7 name a Tauri command as their boundary but were tested at the service method that the command calls
  once. This is acceptable because the commands are one-line DTO mappings, but future plans should name the service
  boundary directly when they mean it.
- The plan's Files list asked for a CSP edit, but the app has no CSP. Planners should check `tauri.conf.json` before
  listing that change.

## Mutation-probe declaration
- No production file was touched; flow §4 forbids mutation probes.
- No database or state side effects: all tests ran in their own temporary directories.

## Write perimeter
- `docs/implementation/plans/NE8_adjust_actions.md`: the Tracker line, and the review r1 entry appended to the Review log.
- `docs/implementation/backlog.md`: one appended line.
- `docs/implementation/narratives/NE8_adjust_actions.md`: new.
- This handoff.
- No commits were made.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
