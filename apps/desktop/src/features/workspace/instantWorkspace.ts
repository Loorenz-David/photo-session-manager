/**
 * IA6 Mac (`master_plan_corrections.md` §5 IA6, IA7, IA11; book 11 "Instant actions, one standard" decision 2): the
 * Mac's prediction of its session's instant actions. `predictWorkspace({view, template}, action)` builds the shared
 * arrangement from the session view (classification, position) and the template view (slots, the current shot),
 * applies the shared rule (`lib/instant/arrangement.ts`), and writes back each photo's classification and position
 * (P7: slotted Main photos by final number, then the extras; Condition 1…n) and the template view's slots and
 * `next_shot`. Undo and redo (IA11) put the photo at the place the lane recorded at the tap, then the current shot
 * settles as after any action (the history moves no current shot).
 *
 * Kept equal to the Mac's services by `__tests__/fixtures/mac_prediction_cases.json` (recorded from Rust by
 * `crates/testkit/tests/suite/cr21_mac_prediction_cases.rs`).
 *
 * Not predicted (the Mac's alone): "differs", the session's counts, previews, compositions.
 */
import { applyDrop, type Arrangement, type ArrangedShot, predictArrangement, settleCurrent } from '@/lib/instant/arrangement';
import type { Predicted } from '@/lib/instant/pending';

/** The fields of a session-view photo the prediction reads and writes. */
export type WorkspacePhoto = {
  id: number;
  classification: 'unreviewed' | 'main' | 'condition' | 'deleted';
  position: number | null;
  captured_at?: number | null;
};
/** The fields of a template-view photo the prediction reads and writes. */
export type WorkspaceTemplatePhoto = { photo_id: number; slot: number | null };
/** The fields of a session view the prediction reads. */
export type WorkspaceView<P extends WorkspacePhoto = WorkspacePhoto> = { session: { id: number }; photos: P[] };
/** The fields of a template view the prediction reads and writes. */
export type WorkspaceTemplate<TP extends WorkspaceTemplatePhoto = WorkspaceTemplatePhoto> = {
  templated: boolean;
  containers: { id: number; final_no: number; shoot_no: number }[];
  photos: TP[];
  next_shot: number | null;
  incoming?: { container_id: number | null }[];
};

/** IA2: what the Mac's session shows: its session view and its template view (`null` before the first is read). */
export type WorkspaceShown<V extends WorkspaceView = WorkspaceView, T extends WorkspaceTemplate = WorkspaceTemplate> = {
  view: V;
  template: T | null;
};

/** IA11: a photo's place (the lane records it from the shown view at the tap). `deleted`: not in the session view. */
export type PhotoPlace = { classification: WorkspacePhoto['classification']; position: number | null; slot: number | null };

/**
 * The session lane's actions (`session_id` is the subject's). Undo and redo carry the photo they put back (`photo_id`,
 * `place`; with `photo` and `template_photo`, the rows as shown at the tap, for a photo the view no longer holds); an
 * undo with nothing recorded (`photo_id: null`) is sent unpredicted and shows at its answer's revision.
 */
export type WorkspaceAction<P extends WorkspacePhoto = WorkspacePhoto, TP extends WorkspaceTemplatePhoto = WorkspaceTemplatePhoto> =
  | { kind: 'classify'; session_id: number; photo_id: number; to: 'main' | 'condition' }
  | { kind: 'delete'; session_id: number; photo_id: number }
  | { kind: 'undo' | 'redo'; session_id: number; photo_id: number | null; place: PhotoPlace | null; photo?: P; template_photo?: TP };

type Image<P> = { photo_id: number; photo: P };
type Shot<P> = ArrangedShot<Image<P>> & { final_no: number; shoot_no: number };
type Arranged<P> = Arrangement<Image<P>, Shot<P>>;

const byPosition = (a: WorkspacePhoto, b: WorkspacePhoto) => (a.position ?? Number.MAX_SAFE_INTEGER) - (b.position ?? Number.MAX_SAFE_INTEGER) || a.id - b.id;
const byCapture = (a: WorkspacePhoto, b: WorkspacePhoto) => (a.captured_at ?? Number.MAX_SAFE_INTEGER) - (b.captured_at ?? Number.MAX_SAFE_INTEGER) || a.id - b.id;

/** The arrangement of a shown session (§4.21): shots in shooting order, the extras, Condition, the unreviewed photos. */
function arrangementOf<P extends WorkspacePhoto, TP extends WorkspaceTemplatePhoto>(shown: WorkspaceShown<WorkspaceView<P>, WorkspaceTemplate<TP>>): Arranged<P> {
  const { view, template } = shown;
  const image = (photo: P): Image<P> => ({ photo_id: photo.id, photo });
  const templated = template?.templated ?? false;
  const slots = new Map((template?.photos ?? []).map(entry => [entry.photo_id, entry.slot]));
  const main = view.photos.filter(photo => photo.classification === 'main').sort(byPosition);
  const used = new Set<number>();
  const shots: Shot<P>[] = templated && template
    ? [...template.containers].sort((a, b) => a.shoot_no - b.shoot_no).map(container => {
      const photo = main.find(candidate => !used.has(candidate.id) && slots.get(candidate.id) === container.final_no) ?? null;
      if (photo) used.add(photo.id);
      const incoming = (template.incoming ?? []).some(entry => entry.container_id === container.id);
      return { container_id: container.id, final_no: container.final_no, shoot_no: container.shoot_no, photo: photo && image(photo), incoming };
    })
    : [];
  const next = templated && template ? template.containers.find(container => container.shoot_no === template.next_shot) : undefined;
  return {
    id: view.session.id,
    templated,
    current: !templated ? null : next ? { kind: 'shot', container_id: next.id } : { kind: 'free' },
    shots,
    extras: main.filter(photo => !used.has(photo.id)).map(image),
    condition: view.photos.filter(photo => photo.classification === 'condition').sort(byPosition).map(image),
    unreviewed: view.photos.filter(photo => photo.classification === 'unreviewed').sort(byCapture).map(image),
  };
}

/** The shown session the arrangement makes (positions by P7, the template's slots and `next_shot`). */
function shownOf<P extends WorkspacePhoto, TP extends WorkspaceTemplatePhoto, V extends WorkspaceView<P>, T extends WorkspaceTemplate<TP>>(
  before: WorkspaceShown<V, T>,
  arranged: Arranged<P>,
  added: { photo?: P; template_photo?: TP },
): WorkspaceShown<V, T> {
  const placed = new Map<number, { photo: P; classification: WorkspacePhoto['classification']; position: number | null; slot: number | null }>();
  const main = [...arranged.shots].sort((a, b) => a.final_no - b.final_no).flatMap(shot => (shot.photo ? [{ image: shot.photo, slot: shot.final_no as number | null }] : []));
  [...main, ...arranged.extras.map(image => ({ image, slot: null }))].forEach(({ image, slot }, index) => placed.set(image.photo_id, { photo: image.photo, classification: 'main', position: index + 1, slot }));
  arranged.condition.forEach((image, index) => placed.set(image.photo_id, { photo: image.photo, classification: 'condition', position: index + 1, slot: null }));
  (arranged.unreviewed ?? []).forEach(image => placed.set(image.photo_id, { photo: image.photo, classification: 'unreviewed', position: null, slot: null }));
  const known = new Set(before.view.photos.map(photo => photo.id));
  // A photo outside the groups (denied, as `session_get` never lists it) stays as it was; one the action removed leaves.
  const photos = before.view.photos.flatMap(photo => {
    const place = placed.get(photo.id);
    if (place) return [{ ...photo, classification: place.classification, position: place.position }];
    return photo.classification === 'deleted' ? [photo] : [];
  });
  for (const [id, place] of placed) if (!known.has(id)) photos.push({ ...place.photo, classification: place.classification, position: place.position });
  const view = { ...before.view, photos };
  const template = before.template;
  if (!template) return { view, template };
  const listed = new Set(template.photos.map(entry => entry.photo_id));
  const entries = template.photos.flatMap(entry => {
    const place = placed.get(entry.photo_id);
    return place ? [{ ...entry, slot: place.slot }] : [];
  });
  if (added.template_photo && !listed.has(added.template_photo.photo_id)) {
    const place = placed.get(added.template_photo.photo_id);
    if (place) entries.push({ ...added.template_photo, slot: place.slot });
  }
  const current = arranged.current;
  const next_shot = current?.kind === 'shot' ? arranged.shots.find(shot => shot.container_id === current.container_id)?.shoot_no ?? null : null;
  return { view, template: { ...template, photos: entries, next_shot: template.templated ? next_shot : template.next_shot } };
}

/** IA11: the photo put at `place` (out of where it is first; `deleted`: out of the session view). */
function placeAt<P extends WorkspacePhoto>(arranged: Arranged<P>, image: Image<P>, place: PhotoPlace): Arranged<P> {
  const out = applyDrop(arranged, image.photo_id, { kind: 'remove' });
  const shots = [...out.shots];
  const extras = [...out.extras];
  const condition = [...out.condition];
  const unreviewed = [...(out.unreviewed ?? [])];
  const at = (list: Image<P>[], position: number | null, offset = 0) => Math.max(0, Math.min(list.length, (position ?? list.length + offset + 1) - 1 - offset));
  if (place.classification === 'main') {
    const shot = place.slot === null ? -1 : shots.findIndex(candidate => candidate.final_no === place.slot);
    if (shot >= 0) {
      const other = shots[shot].photo;
      shots[shot] = { ...shots[shot], photo: image };
      if (other) extras.push(other);
    } else {
      const slotted = shots.filter(candidate => candidate.photo !== null).length;
      extras.splice(at(extras, place.position, slotted), 0, image);
    }
  } else if (place.classification === 'condition') condition.splice(at(condition, place.position), 0, image);
  else if (place.classification === 'unreviewed') unreviewed.push(image);
  return { ...out, shots, extras, condition, unreviewed };
}

/**
 * IA6: the Mac's prediction of `action` on the shown session: the session view and template view the Mac's services
 * will answer, or the code they would refuse with. An action for another session → `session_changed`.
 */
export function predictWorkspace<
  P extends WorkspacePhoto,
  TP extends WorkspaceTemplatePhoto,
  V extends WorkspaceView<P>,
  T extends WorkspaceTemplate<TP>,
>(shown: WorkspaceShown<V, T>, action: WorkspaceAction<P, TP>): Predicted<WorkspaceShown<V, T>> {
  if (action.session_id !== shown.view.session.id) return { refused: 'session_changed' };
  const arranged = arrangementOf<P, TP>(shown);
  if (action.kind === 'classify' || action.kind === 'delete') {
    const result = predictArrangement(arranged, action);
    return 'view' in result ? { view: shownOf(shown, result.view, {}) } : result;
  }
  const { photo_id, place } = action;
  if (photo_id === null || place === null) return { view: shown };
  const photo = shown.view.photos.find(candidate => candidate.id === photo_id) ?? action.photo;
  if (!photo) return { view: shown };
  const moved = settleCurrent(placeAt(arranged, { photo_id: photo.id, photo }, place));
  return { view: shownOf(shown, moved, { photo: action.photo, template_photo: action.template_photo }) };
}

/** IA11: where `photoId` is in the shown session (`deleted` when the view does not hold it). */
export function placeOf(shown: WorkspaceShown, photoId: number): PhotoPlace {
  const photo = shown.view.photos.find(candidate => candidate.id === photoId);
  if (!photo || photo.classification === 'deleted') return { classification: 'deleted', position: null, slot: null };
  const slot = photo.classification === 'main' && shown.template?.templated ? shown.template.photos.find(entry => entry.photo_id === photoId)?.slot ?? null : null;
  return { classification: photo.classification, position: photo.position, slot };
}
