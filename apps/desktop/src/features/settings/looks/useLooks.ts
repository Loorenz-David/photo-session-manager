import { open } from '@tauri-apps/plugin-dialog';
import { qk, windowClient, writeChanged } from '@/lib/query';
import type { LookView } from '@/services/looks';
import { openSettingsSection } from '../SettingsNav';

/** Settings › Looks' words (book `10K` §Design 4; `10M` MC-ND17). */
export const LOOKS_TEXTS = {
  page: 'Looks',
  lead: 'Light and colour, set once. Template shots pick a look; every photo that arrives gets it.',
  newLook: 'New look',
  stillUsed: 'Still used',
  notUsed: 'Not used',
  mainDefault: 'Main shots without a look',
  conditionDefault: 'Condition photos',
  noLook: 'No look',
  changeReference: 'Change reference photo…',
  noReference: 'No reference photo yet. Choose one of this session\'s photos.',
  match: 'Match to an approved photo…',
  matched: 'Matched to an approved photo',
  removeMatch: 'Remove match',
  earlier: 'Fitted on an earlier version of this look',
  fitAgain: 'Fit again',
  notSamePhoto: 'This picture is not of the same photo',
  lens: 'Lens corrections are always on',
  wholePhoto: 'Detail applies to the whole photo',
  followNote: 'Changing a look updates unpublished photos that use it. Photos you adjusted by hand keep their values; published photos never change.',
};

/** A look's where-used line: "Chair · Front, Settings: main look · 3 photos" (NE10's `where_used`). */
export function whereUsedLine(look: Pick<LookView, 'where_used'>): string {
  const { places, photos } = look.where_used;
  const parts: string[] = [];
  if (places.length > 0) parts.push(places.map(place => place.label).join(', '));
  if (photos > 0) parts.push(photos === 1 ? '1 photo' : `${photos} photos`);
  return parts.length > 0 ? parts.join(' · ') : LOOKS_TEXTS.notUsed;
}

/** A look is in use while a template shot, a rule, Settings or a photo names it (Remove is refused, `look_in_use`). */
export function inUse(look: Pick<LookView, 'where_used'>): boolean {
  return look.where_used.places.length > 0 || look.where_used.photos > 0;
}

/**
 * A look write's answer is kept at once: the list shows it (a new look is added at the end) and its Before / After is read
 * again where shown. `looks_changed`, which every look write announces, then reads the whole list again (where-used lines
 * of the other looks).
 */
export function lookAnswered(answer: LookView): void {
  windowClient().setQueryData<LookView[]>(qk.looks(), list => {
    if (!list) return list;
    return list.some(look => look.id === answer.id) ? list.map(look => (look.id === answer.id ? answer : look)) : [...list, answer];
  });
  void writeChanged(qk.look(answer.id));
}

/** A removed look leaves the kept list at once. */
export function lookDropped(id: number): void {
  windowClient().setQueryData<LookView[]>(qk.looks(), list => list?.filter(look => look.id !== id));
}

/** Where-used lines changed outside a look write (a default look saved): the list is read again where shown. */
export function looksWritten(): Promise<void> {
  return writeChanged(qk.looks());
}

/** The look Settings › Looks opens on, asked for before the page was shown; taken once. */
let requested: number | null = null;

export function takeRequestedLook(): number | null {
  const look = requested;
  requested = null;
  return look;
}

/** Master plan §6: "Colour ranges, curves, detail ›" in the editor opens Settings › Looks on the photo's look. */
export function openLookInSettings(lookId: number | null): void {
  requested = lookId;
  openSettingsSection('looks');
}

/** The approved picture for Match (a JPEG, PNG or TIFF export of the reference photo); `null` when cancelled. */
export async function pickApprovedPicture(): Promise<string | null> {
  const chosen = await open({
    multiple: false, directory: false, title: 'Match to an approved photo',
    filters: [{ name: 'Pictures', extensions: ['jpg', 'jpeg', 'png', 'tif', 'tiff'] }],
  });
  return typeof chosen === 'string' ? chosen : null;
}
