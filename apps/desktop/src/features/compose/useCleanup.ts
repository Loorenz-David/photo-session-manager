import { useSyncExternalStore } from 'react';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import type { CleanupMark, CleanupView } from '@/services/studio';

/**
 * SC9 (book `10L` §Design, §What the photographer gets 3–4, 6; master plan §3 "clean-up", never "retouch"): the editor's
 * clean-up words, the photo's clean-up read and the marks the window learned.
 */

/** One region of `cleanup_get`'s `found`. */
export type CleanupFound = CleanupView['found'][number];

/** MC-SR12 §2's reasons as a sentence names them (the same words as the publish confirmation's line). */
const REASON_WORDS: Record<string, string> = {
  camera_moved: 'camera moved',
  similar_colour: 'roller near a part of similar colour',
  outside_zone: 'change outside the zone',
  no_method: 'no method available',
  set_region_unknown: 'set outline unknown',
  mask_untrusted: 'piece outline unsure',
};

/** A reason in words, lower case (`similar_colour` → "roller near a part of similar colour"). */
export function reasonWords(reason: string): string {
  return REASON_WORDS[reason] ?? reason.replace(/_/g, ' ');
}

/** A reason as a label starts it ("Roller near a part of similar colour"). */
export function reasonLabel(reason: string): string {
  const words = reasonWords(reason);
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** The removal methods in words (`surround@1` → "surrounding floor"). */
const METHOD_WORDS: Record<string, string> = { surround: 'surrounding floor' };

/** The method's name without its version (`surround@1` → `surround`); `null` when the region has none. */
export function methodName(found: Pick<CleanupFound, 'method'>): string | null {
  return found.method ? found.method.split('@')[0] : null;
}

function methodWords(name: string): string {
  return METHOD_WORDS[name] ?? name;
}

/** The overlay's label of a changed region: "Marked by you" for a person's mark, else its method ("Surrounding floor"). */
export function regionLabel(found: Pick<CleanupFound, 'method' | 'finders'>): string {
  if (found.finders.includes('mark')) return 'Marked by you';
  const name = methodName(found);
  if (!name) return 'Not removed';
  const words = methodWords(name);
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** What `summaryText` reads: the photo's clean-up as decided and what the editor knows of the photo. */
export type CleanupSummaryView = Pick<CleanupView, 'enabled' | 'status' | 'reasons' | 'found' | 'evening'> & {
  /** The photo is a Condition photo (never cleaned, SR7). */
  condition: boolean;
  /** The photo is natively developed (clean-up exists only then, 10L "Builds on 10K"). */
  native: boolean;
  /** Things outside the set that were replaced (set extension, SR13); absent: none known. */
  outside?: number;
};

const count = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

/**
 * SC9 core mechanism (10L §Design): the one sentence of the clean-up summary.
 * - a Condition photo: "Condition photos are never cleaned"; a Capture One photo: "Clean-up needs native development";
 * - switched off: "Clean-up is off for this photo"; nothing decided yet: "Not cleaned yet";
 * - Check clean-up: "Check clean-up: <reasons>";
 * - else the parts, joined by " · ": "2 rollers removed (surrounding floor)", "1 thing outside the set replaced",
 *   "Background evened" (lower case after another part); none: "Nothing to clean".
 */
export function summaryText(view: CleanupSummaryView): string {
  if (view.condition) return 'Condition photos are never cleaned';
  if (!view.native) return 'Clean-up needs native development';
  if (!view.enabled) return 'Clean-up is off for this photo';
  if (view.status === null) return 'Not cleaned yet';
  if (view.status === 'check') return `Check clean-up: ${view.reasons.map(reasonWords).join('; ')}`;
  const parts: string[] = [];
  const removed = view.found.filter(found => methodName(found) !== null);
  if (removed.length > 0) {
    const methods = [...new Set(removed.map(found => methodWords(methodName(found)!)))];
    parts.push(`${count(removed.length, 'roller', 'rollers')} removed (${methods.join(', ')})`);
  }
  if ((view.outside ?? 0) > 0) parts.push(`${count(view.outside!, 'thing', 'things')} outside the set replaced`);
  if (view.evening && view.status === 'applied') parts.push(parts.length === 0 ? 'Background evened' : 'background evened');
  return parts.length === 0 ? 'Nothing to clean' : parts.join(' · ');
}

/** The photo's clean-up (`qk.cleanup(photoId)`; `develop_changed` reads it again). */
export function useCleanupView(photoId: number): CleanupView | undefined {
  const { data } = useWindowQuery({ ...reads.cleanup(photoId), enabled: photoId > 0 });
  return data && data.photo_id === photoId ? data : undefined;
}

/** A clean-up write's answer is the photo's clean-up as `cleanupGet` shows it: kept at once. */
export function cleanupAnswered(view: CleanupView): CleanupView {
  return writeAnswer(qk.cleanup(view.photo_id), view);
}

/**
 * The photo's marks as the last Mark roller / remove answer gave them (no read carries the marks: `cleanup_mark_roller`
 * and `cleanup_unmark` answer them). Kept while the window lives.
 */
const marksByPhoto = new Map<number, readonly CleanupMark[]>();
const markListeners = new Set<() => void>();
const NO_MARKS: readonly CleanupMark[] = [];

/** A mark or remove answered the photo's marks. */
export function marksAnswered(photoId: number, marks: readonly CleanupMark[]): void {
  marksByPhoto.set(photoId, marks);
  markListeners.forEach(listener => listener());
}

/** Forgets the marks the window learned (a test's fresh run). */
export function forgetMarks(): void {
  marksByPhoto.clear();
  markListeners.forEach(listener => listener());
}

function subscribeMarks(listener: () => void): () => void {
  markListeners.add(listener);
  return () => { markListeners.delete(listener); };
}

/** The photo's marks the window knows (`[]` until a mark or remove answered them). */
export function useMarks(photoId: number): readonly CleanupMark[] {
  return useSyncExternalStore(subscribeMarks, () => marksByPhoto.get(photoId) ?? NO_MARKS);
}
