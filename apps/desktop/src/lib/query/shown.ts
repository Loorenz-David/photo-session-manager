/**
 * QC5 (`master_plan_corrections.md` §5 QC5; book 11 rule 7 "An action's shown result … is written into the same kept
 * answers"): the lane's owner writes `fold(stored, pending)` to `shown(subject)` whenever the stored part or the pending
 * list changes; every part of the window that shows the subject reads it. The stored keys hold only stored answers.
 */
import { skipToken } from '@tanstack/react-query';
import { useWindowQuery, windowClient } from './client';
import { qk } from './keys';

/** Writes the subject's shown result (with nothing pending: the stored part itself, the same object). */
export function publishShown<T>(subject: string, value: T): void {
  windowClient().setQueryData(qk.shown(subject), value);
}

/** The subject's shown result as its lane's owner last published it (`undefined` before it was opened). */
export function useShown<T>(subject: string): T | undefined {
  return useWindowQuery<T>({ queryKey: qk.shown(subject), queryFn: skipToken }).data;
}
