/** UCj (book 08A §7B.3; `master_plan_uc_review.md` §4.5): the AI review tab's words about trusted values. */

/** Under "All checked ✓" / "Nothing to confirm" when only trusted suggestions remain. */
export const trustedNote = (n: number) =>
  n === 1 ? '1 AI value you trust is filled in without waiting for you.' : `${n} AI values you trust are filled in without waiting for you.`;
