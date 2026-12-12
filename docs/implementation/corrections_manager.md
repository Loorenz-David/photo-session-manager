# Manager integration — pending corrections (not started)

Owner, 2026-12-12, after MG1…MG9 were approved and before the first try-out: "we will keep them as a list of fixes we
will correct once I come back with more correction". Nothing here is planned or built yet. When the owner returns,
these are planned together with the new ones as a corrections track on `feature/manager-integration` (book first:
09D is already amended for MGC1–MGC2, changelog E36).

| Id | Correction | Book | Where it lands |
|---|---|---|---|
| MGC1 | The "In Manager" hits in the New session search (Mac and phone) use **the same card as shop results**: no visible difference between found items. Drop category/upholstery/swatch lines that the shop card does not have; upholstery is a later item property, not identity. Manager's preview photo stays the card's picture (never stored). | 09D §2, §5 (E36) | MG8 screens: `apps/desktop/src/features/manager/ManagerGroup.tsx` and `apps/desktop/src/phone/components/ManagerGroup.tsx`; MG6 hit shape may drop upholstery |
| MGC2 | Card MG3-1 (b): after a crash, the relaunched app takes back **its own** leftover activity: the Mac persists its last launch's `instanceId`; at launch, if Manager's current activity is owned by that instance, the launch `set` carries `takeOver: true`. Another Mac is never taken over. | 09D §6.5 (E36) | MG3 launch reconciliation (`crates/core/src/services/work/`), MC-MG11 §4; backlog `backlog_manager/MG3_activity_tracker.md` note 1 |
| MGC3 | Found at the owner's first try-out (2026-12-12): the Time tracking switch stays disabled with "Needs a key, a photographer and a pause reason" although a key, a photographer (in the list) and a reason are set. The switch needs **who is shooting** (`settings.current`, picked in the header's "Who's shooting?"), not just a photographer in the list (`ManagerPage.tsx` `complete`). Proposed: say what is missing ("Choose who's shooting in the header"), and when only one photographer is listed, make them the one shooting. To confirm with the owner when the corrections are planned. | 09D §4 (to amend) | `apps/desktop/src/features/manager/ManagerPage.tsx`, `texts.ts`; `PhotographerPicker.tsx` |

Reviewer notes still open from the build (routes named in each file): `backlog_manager/MG*.md`.
