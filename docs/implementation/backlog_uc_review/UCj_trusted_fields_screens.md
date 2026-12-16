# UCj_trusted_fields_screens — reviewer notes (r1, 2026-12-16, opus)

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

- **N1 — the trust records are read once per app run and never marked changed.** `reads.trustRecords` sits under
  `['research','trust-records',…]` with the client's `staleTime: Infinity`, and nothing invalidates it (not
  `trustChanged`, not an accept/clear/edit decision). After the owner reviews more suggestions, Settings still shows
  the record from the first visit ("6 of 10") until the app restarts, so the number the owner uses to decide trust
  lags. Fix: mark `['research','trust-records']` changed after a review decision (or read it fresh when the Settings
  section opens). → next corrections round / orchestrator.
- **N2 — a switch saves the whole shown section.** Research: `saveResearchSettings({ ...research, trusted_keys })`
  carries every other unsaved edit on the page; Writer: `{ ...settings, trusted_keys }` carries unsaved instruction
  text and lengths (the banned-words box is left out). An invalid unrelated edit makes the switch refuse and flip back
  with an error about another field; a valid one is saved silently. Implementer assumption 2, reported to the owner.
  A narrower save (the saved block with only `trusted_keys` changed) would avoid it. → owner via narrative.
- **N3 — the plan's "only the selectors / only one line" in `FormDialog.tsx` and `AiReviewTab.tsx` was exceeded by one
  prop (`trusted={trustedSuggestions}`, optional `trusted` prop).** Declared deviation; the tab had no other input.
  Small conflict risk with lane I's UC14 in the props block. → orchestrator at the lane merge.
- **N4 — two quick switches can flicker.** Each switch's save answer writes `trusted_keys` from that save's reply, so
  when the first reply lands after the second switch was flipped, the second switch shows off for a moment until its
  own reply arrives. End state is right. → backlog, low.
