# Backlog: MG6_manager_search (reviewer notes; none of them blocks)

- **MG6 reviewer r1 (note): the Mac dialog and the phone share one kept search.**
  - `WorkService` keeps one search per app (`Inner.search`). Suppose a phone searches a different text while the Mac's
    New session dialog waits for a waking Manager. The phone's search replaces the Mac's kept answer and its wait
    (`Joiner::Search(<mac text>)` is no longer "still waiting"), so the Mac never gets `work_search_ready` for its text
    and its box stays on "Starting Manager…" until the photographer types. A phone ask on the *same* text sets `until`,
    which cuts the Mac's open-ended wait to 10 s. This only happens when two people search at once.
  - Why it matters: a stuck "Starting Manager…" reads like a broken Manager. Route: MG8 (the dialog re-asks on any
    `work_search_ready` or on its own 3 s poll while `waking`) or production (one kept search per asker).
- **MG6 reviewer r1 (note): a text answered "unavailable" stays unavailable for that text.**
  - `search_held` answers a kept `unavailable` with no new call while the text and the dialog stay the same. After one
    500 from Manager, re-asking the identical text (a re-render, a `work_changed` refresh) never retries. Changing the
    text or closing the dialog does retry. Route: MG8 (decide whether the group offers a retry), else nothing.
- **MG6 reviewer r1 (note, plan for MG8·U3): phone hits do not say whether they have a picture.**
  - The Mac DTO carries `has_preview` / `has_swatch`. The phone shape (master plan §11 `PhoneSupplierHit`) omits them,
    so the phone has to call `…/manager/image` for every hit to learn that there is none. That call answers `null`
    with no Manager call, so the cost is small. Route: MG8·U3 planning (add the two flags to the phone shape, or accept).
- **MG6 reviewer r1 (note, fold-back): the phone answers both 05B refusals with the code `sku_collision`.**
  - Master plan §11 says a pick refusal answers "`sku_collision` / `sku_in_shop`". The phone wire
    (`phone/wire.rs`) maps both `SkuCollision` and `SkuInShop` to `sku_collision`, and only the message names which.
    MG6·U4 follows "as `start` refuses today" (C18(a) compares byte for byte with `StartFrom::New`), which is correct.
    Route: coordinator, fix master plan §11's wording. MG8·U3's phone text must read the message, not the code.
- **MG6 reviewer r1 (note, low): an unfolded pick creates the item and links it in two steps.**
  - `pick_supplier` → `create_item` (its own transaction), then `link_supplier_item` (link + barcode, one
    transaction, as MC-MG14 §3 asks). A crash between the two leaves a local item with the SKU but no Manager link or
    barcode. Picking the same hit again is refused (the SKU is on this Mac). The next search folds that hit into the new
    Mac row by SKU, and picking the folded row links it, so the photographer can recover. Route: none unless MG9's live
    check shows it.
- **MG6 reviewer r1 (note, plan lesson): the plan's frame was out of date in three places.**
  - The header says "3 units" (Unit 4 was added on 2026-12-11). U1/U2 list the adapter (`work/manager/{mod.rs,
    wire.rs}`) as edited, but MG1 had already built search and preview and they needed no change. The plan omits
    `services/work/tracker.rs`, which every new joiner needs (`Inner`, the lane turn). Row C3(b)'s "both re-sent after
    `READY`" contradicts MC-MG15 §2 (a heartbeat is not re-sent; the next goes on rhythm). The implementer followed the
    book, and the test checks the book's outcome. Route: coordinator (MG7/MG8 plans: list `tracker.rs` when adding a
    joiner or a lane turn; cite MC-MG15 §2 for heartbeats).
