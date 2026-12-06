/**
 * CR21 fix 1 (review r1 F1) — IA8's reading rule, a listed core mechanism (`RevisionedRead`,
 * `master_plan_corrections.md` §5 IA8; SY3 (3)): when a read returns, one more read iff `wanted > shown`. The fake owner
 * answers each read at its revision when the read starts (as the Mac reads `rev` before it builds a view), so every
 * read answers at a `rev` ≥ every signal sent before it.
 */
import { expect, it } from 'vitest';
import { RevisionedRead } from '../revisioned';

const settle = () => new Promise(resolve => setTimeout(resolve, 0));

it('cr21_ia8_a_signal_during_a_read_that_brings_nothing_newer_is_still_read', async () => {
  let current = 10;
  const answers: (() => void)[] = [];
  const applied: (number | undefined)[] = [];
  const reader = new RevisionedRead<null>({
    read: () => new Promise(resolve => {
      const rev = current;
      answers.push(() => resolve({ session: null, rev }));
    }),
    apply: view => applied.push(view.rev),
    failed: () => undefined,
  });

  void reader.read();
  answers[0]();
  await settle();
  expect(reader.shownRev).toBe(10);

  // A change without a revision (publish progress, research) reads; it brings nothing newer than 10.
  reader.message(undefined);
  expect(reader.readsStarted).toBe(2);
  // Meanwhile the owner changes to 11 and signals it.
  current = 11;
  reader.message(11);
  expect(reader.readsStarted).toBe(2);
  answers[1]();
  await settle();

  // Rule 3: 11 is wanted and 10 is shown, so exactly one more read starts, and it shows 11.
  expect(reader.readsStarted).toBe(3);
  answers[2]();
  await settle();
  expect(reader.shownRev).toBe(11);
  expect(applied).toEqual([10, 10, 11]);
  expect(reader.readsStarted).toBe(3);
});
