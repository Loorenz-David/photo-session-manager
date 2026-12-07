/**
 * Sort and arrange on the phone (book 10J LV-D20; master_plan_live §5 PH9): the pure rules the
 * Preview's swipe and the strips' drag and drop stand on. The Mac decides every placement (PH4a);
 * these only say what to ask it and what to show meanwhile.
 */
import { applyDrop, type Drop, type Removal } from '@/lib/instant/arrangement';
import type { PhoneSession } from './api';
import { DOCK } from './gestures';
import { photoIds, type PreviewSubject } from './state';

export type SwipeDirection = 'left' | 'right' | 'up';
/** What a counted swipe does: a request, the confirmation first (`main_confirm`), or nothing. */
export type SwipeAction = 'retake' | 'delete' | 'main' | 'main_confirm' | 'condition' | 'none';

/**
 * PH9.1: left denies (a template shot's photo by Retake, so its shot is empty and current), right
 * makes Main (a template shot's photo asks first; an extra already is), up sends to Condition (a
 * Condition photo already is).
 */
export function swipeAction(subject: PreviewSubject, direction: SwipeDirection): SwipeAction {
  if (direction === 'left') return subject.kind === 'shot' ? 'retake' : 'delete';
  if (direction === 'right') return subject.kind === 'shot' ? 'main_confirm' : subject.kind === 'extra' ? 'none' : 'main';
  return subject.kind === 'condition' ? 'none' : 'condition';
}

/**
 * Plan point P4: the photo after `photoId` in the strip's order (template shots that have a photo
 * in shooting order, the extras, the Condition images); `null` after the last one, or when the
 * photo is not in the session.
 */
export function nextPhoto(view: PhoneSession, photoId: number): number | null {
  const ids = photoIds(view);
  const at = ids.indexOf(photoId);
  return at < 0 ? null : ids[at + 1] ?? null;
}

/**
 * A tile's home (PH9.3): where it stands in the strip's content, measured once when a photo is
 * lifted and never during the drag (tiles sliding aside move on screen, not their homes).
 */
export type Home = {
  /** The dock tile's key (`p<photo>`, an empty shot's `s<container>`, `free`). */
  key: string;
  kind: 'shot' | 'extra' | 'free' | 'condition';
  /** The tile's centre: x in content coordinates (client left − strip left + `scrollLeft`). */
  centre: number;
  /** A template shot's container. */
  container_id: number | null;
};

/** IA6: `Drop`, `Removal` and `applyDrop` are the shared arrangement rules (`lib/instant/arrangement.ts`). */
export { applyDrop, type Drop, type Removal };

/**
 * PH9.3: the target under the finger. `fingerX` is in content coordinates; `inBand` says the
 * finger is within the band above and below the strip. Over a template shot other than the
 * source → swap. In the span of the extras or of the Condition images (from half a pitch before
 * the first tile's centre to half a pitch after the last one's) → insert within the source's own
 * group (its place after the move = 1 + the others whose centre is left of the finger; its own
 * place → nothing), or to that group's end from outside it (a template shot's photo into the
 * extras asks first). Anywhere else (its own tile, the Free shot, a gap, out of the band) → nothing.
 */
export function dropTarget(homes: readonly Home[], source: string, fingerX: number, inBand: boolean): Drop | null {
  const from = homes.find(home => home.key === source);
  if (!inBand || !from || from.kind === 'free') return null;
  const half = DOCK.nearPx;
  const shot = homes.find(home => home.kind === 'shot' && home.key !== source && home.container_id !== null && Math.abs(fingerX - home.centre) < half);
  if (shot && shot.container_id !== null) return { kind: 'swap', container_id: shot.container_id };
  const group = (kind: 'extra' | 'condition') => homes.filter(home => home.kind === kind).sort((a, b) => a.centre - b.centre);
  const within = (tiles: Home[]) => tiles.length > 0 && fingerX >= tiles[0].centre - half && fingerX < tiles[tiles.length - 1].centre + half;
  const insert = (kind: 'extra' | 'condition', tiles: Home[]): Drop | null => {
    const index = 1 + tiles.filter(home => home.key !== source && home.centre < fingerX).length;
    return index === 1 + tiles.findIndex(home => home.key === source) ? null : { kind: 'insert', group: kind, index };
  };
  const extras = group('extra');
  if (within(extras)) return from.kind === 'shot' ? { kind: 'main_confirm' } : from.kind === 'condition' ? { kind: 'to_main' } : insert('extra', extras);
  const condition = group('condition');
  if (within(condition)) return from.kind === 'condition' ? insert('condition', condition) : { kind: 'to_condition' };
  return null;
}

/**
 * PH9.4: which photo is where. A drag is cancelled when this changes under it; a new preview
 * picture, a revision or the current shot is not part of it (a picture arriving never cancels).
 * The shots' `container:photo` (`-` when empty) in shooting order, then the extras' ids, then the
 * Condition ids.
 */
export function arrangementKey(view: PhoneSession): string {
  return [
    view.shots.map(shot => `${shot.container_id}:${shot.photo?.photo_id ?? '-'}`).join(','),
    view.extras.map(image => image.photo_id).join(','),
    view.condition.map(image => image.photo_id).join(','),
  ].join('|');
}
