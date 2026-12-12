# Backlog: MGCa_header_avatar_and_cards (reviewer notes; none of them blocks)

- **MGCa reviewer r1 (note, look): a Manager card names its SKU twice.**
  - By §12 SC and D20 the Mac card's title is the SKU and its line starts with the SKU again (`PSMT-01` /
    `PSMT-01 · Armchair · in Manager`). On the phone the mono SKU and the title are both `PSMT-01`. A shop row has a
    real title in that place ("Oak chair").
  - Why it matters: this is what the plan asked for, but it is the one visible difference left between a Manager card
    and a shop card. Route: the owner's try-out. If it reads oddly, a book fold-back to 09D §5 is needed first (for
    example, the proposed type as the title).
- **MGCa reviewer r1 (note, look): `Nobody` is never shown checked.**
  - `ManagerAvatar.tsx` gives `Nobody` `checked: false` always (implementer assumption 4). With nobody chosen, the
    panel has no check at all, and only the avatar's person mark says so.
  - Why it matters: an owner who opens the panel after choosing Nobody may expect a check beside it. §12 AV says only
    "the current one checked". Route: the owner's try-out. Changing it is one line plus the C5(d) test.
- **MGCa reviewer r1 (note, tests): two call counts on boundary commands.**
  - `mgca_c5c` asserts `workSettingsGet` called once (the answer is kept, not re-asked). `mgca_c9d` asserts
    `workState` called twice. Both commands are boundary mocks, not internals, and each test's outcome assertions
    already carry its row.
  - Why it matters: these counts would change if the window's refetch policy changed while the behaviour stayed the
    same (flow §4's over-engineering test). Route: drop them the next time these tests are touched.
- **MGCa reviewer r1 (note, look): the layout is unchecked in WebKit.**
  - jsdom does no layout. Nothing in the suite has seen the 26 px avatar beside the header buttons, the dot's corner,
    the bare trigger's ring, or the long waking sentence wrapping in the panel.
  - Why it matters: these are the CSS-only parts of MGC4. Route: the owner's Manual try-out, steps 1, 2, 4 and 8.
- **MGCa reviewer r1 (note, plan lesson): two row inputs were written against the wrong DOM.**
  - C7(c) says "ArrowDown to Continue", but Radix focuses the first item when the keyboard opens the menu. C10(a) lists
    two children of a result row, but `components/ui/command`'s item adds a check mark to every row. In both cases the
    implementer kept the outcome and declared the difference.
  - Why it matters: future rows that name Radix keyboard paths or cmdk row trees should be checked against the real
    part first. Route: the coordinator (plan template lesson).
