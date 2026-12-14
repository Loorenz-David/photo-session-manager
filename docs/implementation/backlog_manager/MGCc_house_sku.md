# Backlog: MGCc_house_sku (reviewer notes; none of them blocks)

- **MGCc reviewer r1 (note, behaviour for MGCd): a hanging Manager slows every house-SKU proposal.**
  - `WorkService::holds_sku` skips Manager without a call only when no key is stored or a wake flow runs. A Manager
    that accepts the connection and never answers (not a fast 503) is asked again by every proposal, and each one
    waits for the adapter's 15 s time-out before it falls back (HS-4, HS-5; `mgcc_c9c` proves the fallback, not the
    wait). 05B House SKU 4 says "not asked again for this proposal", so nothing is remembered between proposals.
  - Why it matters: in MGCd the SKU box follows the type, so while Manager hangs each type change could take up to
    15 s to fill the box (D37 keeps the box as it is meanwhile, and the photographer can type). Route: the MGCd
    try-out; if it is felt, a book fold-back to 05B (for example, "a time-out skips Manager for a minute") before any
    change.
