/**
 * UCj (book 08A §7B.1–7B.2, 08C §7A.5; `master_plan_uc_review.md` §4.5): the words of the "Doesn't need my approval"
 * switches and their record in Settings › Research and Settings › Writer.
 */
export const TRUST_SWITCH = "Doesn't need my approval";

/** A field's record: approved unchanged of all checks over its latest 100 checks (TR). */
export const trustRecord = (a: number, n: number) => `${a} of ${n} approved unchanged`;

/** A field never checked yet (`0 of 0`). */
export const NO_RECORD = 'Not checked yet';

/** The list's name in Settings › Research (under "Fields research fills"). */
export const RESEARCH_TRUST_LIST = 'Fields that need no approval';

/** The list's name and its heading in Settings › Writer. */
export const WRITER_TRUST_LIST = 'Texts that need no approval';

/** One line under each list: what the switch does. */
export const TRUST_HELP = 'Switched on: its suggestions are filled in without waiting for your review. A value that disagrees with an earlier one is still listed.';

/** The writer's five texts (08C §7A.5), by the name shown; the condition report's key is the settings' own. */
export const WRITER_TEXT_LABELS = {
  title: 'Title',
  description: 'Description',
  condition_report: 'Condition report',
  seo_title: 'Search title',
  seo_description: 'Search description',
} as const;
