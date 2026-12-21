---
plan: NE17_perspective_compose
role: review
round: 2
verdict: APPROVED
state: DONE
date: 2026-12-21
actor: opus
---

# NE17 perspective in Compose: re-review after fix 1 (round 2)

**History.** Round 1 verified every row from C1(a) to C7(a), H1–H8 and assumptions 1–10. Those are settled and were not re-verified here. It left one blocking finding: F1, Amendments v2 row C6(b), the phone feed carrying no perspective. This round covers only that seam.

**Gate.** The tracker read `IMPLEMENTED` with a fix note, and the fix checkpoint `93e1bc5c` exists. The gate passed.

## Perimeter check
`git show --stat 93e1bc5c` lists 4 files:
- `crates/core/src/services/phone_view.rs`
- `crates/testkit/tests/suite/ne17_phone_perspective.rs` (new)
- `crates/testkit/tests/suite/main.rs` (one `mod` line)
- `docs/implementation/plans/NE17_perspective_compose.md` (Tracker line and Review log only)

All four are within F1's allowed files. `api.ts` was not touched, which is allowed because its type already matched. Between `93e1bc5c` and HEAD, only the runner's fix handoff and this round's prompt were added. The tree I tested is the checkpoint's code.

**Checks (reviewer, HEAD `0660d886`, one cargo command at a time):**
- `cargo test -p psm-testkit --test suite ne17_phone_perspective::`: 1 passed.
- `cargo test -p psm-core --lib`: 367 passed.
- `cargo test -p psm-testkit --test suite -- phone cr16_ lv10_`: 212 passed. This covers every phone-wire module, including the quick-framing builder.
- `cargo clippy -p psm-core -p psm-testkit --all-targets -- -D warnings`: clean.
- `cargo fmt --all --check`: clean.
- `npm run typecheck`: exit 0.

## Findings resolved
- **F1: resolved as the correction said.**
  - `PhoneComposition` gains `perspective: Option<Perspective>` with `skip_serializing_if = "Option::is_none"`.
  - The photo builder fills it with `c.perspective.clone()`, inside the same arm that sends `rect` and `frame` (`c.frame()`, the fingerprint's frame). After NE16's `set_perspective`, that frame is the perspective frame. So the phone receives a rect and a frame in the same space as the warp, which is MC-ND13 §5.
  - The quick-framing builder sets the field to `None`. That is correct, because a quick picture has no stored perspective.
  - The wire shape `{points: [[x,y]×4], aspect}` matches the phone's hand-written `api.ts` type, and `composedOf` passes it through to the layers verified in round 1.
- **The C6(b) test can fail on a wrong outcome (B2).** I read the code it exercises:
  - Drop the fill → the `assert_eq!(with.perspective, stored)` fails.
  - Drop the `skip_serializing_if` → `json.get("perspective")` is `Some(null)` and the absence assert fails.
  - Rename or reshape the field → the JSON equality fails.
  - The fixture saves through the real `set_perspective` service at the stored revision, on two natively developed Main photos. It uses no mocks of internal collaborators, so it passes the over-engineering test.
- **Backlog note 1 from round 1 (the `full_frame` gate) is answered.** Both native photos received a composition, so the gate does not exclude a natively developed photo's served preview. I marked the note answered in the backlog.

**Adversarial read of the seam.** Nothing else wrong:
- `Perspective` is `Clone` and serialized by field name.
- No other constructor of `PhoneComposition` exists. If one did, the build would fail on the missing field.

## Triage
No blocking items remain, so there is nothing to triage.

| Item | Class | Disposition |
|---|---|---|
| — | — | — |

## Remaining findings
None blocking. Round 1's notes 2–4 stay in `docs/implementation/backlog.md` with the round 1 carry-forward:

| Note | Destination |
|---|---|
| 2 perspective save lane | NE18 or the next corrections pass |
| 3 NE16 r2 notes 1–2 and the service's paste fit | NE18, or the next phase that touches history or the guide |
| 4 Perspective row placement | the owner's try-out (named in the narrative) |

**Lessons for the plans.** None new.

**Mutation-probe declaration.** None. No production file was edited (flow.md §4).

**Write perimeter of this session:**
- this handoff;
- the plan's Tracker line and a "Re-review r2" Review log entry;
- the narrative `docs/implementation/narratives/NE17_perspective_compose.md`;
- one line in `docs/implementation/backlog.md` marking round 1 note 1 answered.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
