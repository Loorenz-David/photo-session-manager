# Backlog: CR20_split_reframe_and_set_photos (reviewer notes; none of them blocks)

- **CR20 reviewer r1 N1 (note, route: plan): C2(a)'s late-match scenario cannot happen through a public path.**
  - `LedgerService::exposure_observed` (`camera_ledger.rs:595–648`) creates the exposure and carries in the same call, so
    no held framing at revision ≥ 1 can exist before a late match (handoff Assumption 2). The test writes the held row by
    hand and calls `quick_framing::carry` directly. The fit itself is proven; the late-match carry of a held framing is
    effectively dead code.
  - Why it matters: a future plan may build on "a late match carries the phone's framing", which today never happens.
- **CR20 reviewer r1 N2 (note, route: plan): the Original's add-tile wording disagrees between documents.**
  `master_plan_corrections.md` §6 v12 says "the Original keeps 'Add shot'"; the plan's C10(d) and the code say "Add
  container". Code is unchanged from before CR20; fix §6 so the next editor of that tile is not misled.
- **CR20 reviewer r1 N3 (note): on a type card in a set the description button always looks filled when the Original has
  a description** (`TemplatesSection.tsx` `DescriptionButton`, `data-filled={value || placeholder}`), so it cannot show
  whether the set has its own description. Cosmetic.
- **CR20 reviewer r1 N4 (note): typing the Original's exact name into a set's name field stores it as the set's own**
  (`rule_type_label_set` stores any non-blank name), so the card reads "Changed" although nothing differs. Minor; the
  smallest fix stores `NULL` when the trimmed name equals the Original's.
- **CR20 reviewer r1 N5 (note, process): U2 has no red baseline** (its tests were written after its code). By reading,
  each U2 test fails without its production change (different source colours, file-absence checks, dropped columns).
- **CR20 reviewer r1 N6 (note, route: plan lessons):** the U1 command names `cr16_framing_on_the_quick_picture::`, a stem
  that does not exist (`cr16_quick_framing::`); and "Earlier tests expected to change in behaviour: none" missed
  `cr9_c9c_a_type_card_in_a_rule_cannot_rename_replace_or_remove_the_types_shot`, which RE4 v12 necessarily changes.
