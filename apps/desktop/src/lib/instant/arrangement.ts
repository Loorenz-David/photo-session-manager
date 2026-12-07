/**
 * IA6 (`master_plan_corrections.md` §5 IA6, §4.21; book 11 "Instant actions, one standard" decision 2): the
 * arrangement rules, once, for both apps. Moved from the phone (`phone/predict.ts`: `taken`, `nextUntaken`,
 * `settleCurrent` and the choose / retake / move / classify / delete branches; `phone/arrange.ts`: `applyDrop`); PL2's
 * table is their contract. The phone's `predict` and the Mac's `predictWorkspace` both call them; each app's case file,
 * recorded from the Mac's services, keeps them equal (`phone/__tests__/fixtures/prediction_cases.json`,
 * `features/workspace/__tests__/fixtures/mac_prediction_cases.json`).
 *
 * They work on an `Arrangement`: the subset of a session both apps can build (the phone's `PhoneSession` is one as it
 * is; the Mac builds one from its session view and template view).
 */

/** A photo in the arrangement (the phone's `PhoneImage`, the Mac's photo). */
export type Placed = { photo_id: number };

/** A template shot, in shooting order: its container, its photo, and whether a shutter is on its way to it (CS4a). */
export type ArrangedShot<I extends Placed = Placed> = { container_id: number; photo: I | null; incoming?: boolean };

/** The current shot (CS1): a container, or Free. */
export type ArrangedCurrent = { kind: 'shot'; container_id: number } | { kind: 'free' };

/**
 * §4.21 `Arrangement`: a session's places. `shots` in shooting order, `extras` (Main photos without a shot, in Main
 * order), `condition` (in Condition order), `current` (`null` untemplated), `counts` as the Mac gives them.
 * `unreviewed` is the Mac's own (photos not reviewed yet, IA7's first row); the phone's view has none, so an action on
 * a photo outside its groups stays `not_found` there.
 */
export type Arrangement<I extends Placed = Placed, S extends ArrangedShot<I> = ArrangedShot<I>> = {
  id: number;
  templated: boolean;
  current: ArrangedCurrent | null;
  shots: S[];
  extras: I[];
  condition: I[];
  counts?: { main: number; condition: number };
  unreviewed?: I[];
};

/** A move's target as the route takes it (the phone's `MoveTarget`). */
export type ArrangeTarget =
  | { kind: 'container'; container_id: number }
  | { kind: 'main_position'; position: number }
  | { kind: 'extra_end' }
  | { kind: 'condition'; position: number }
  | { kind: 'condition_end' }
  | { kind: 'extra_insert'; index: number }
  | { kind: 'condition_insert'; index: number };

/** The actions the arrangement rules predict (`{kind, session_id, …}`, as the phone's routes take them). */
export type ArrangeAction =
  | { kind: 'current'; session_id: number; container_id: number | null }
  | { kind: 'retake'; session_id: number; container_id: number }
  | { kind: 'move'; session_id: number; photo_id: number; target: ArrangeTarget }
  | { kind: 'classify'; session_id: number; photo_id: number; to: 'main' | 'condition' }
  | { kind: 'delete'; session_id: number; photo_id: number };

/** The arrangement the Mac will answer, or the code it would refuse with. */
export type Arranged<V> = { view: V } | { refused: string };

/** Where a lifted photo would go if released now, and so what the Mac is asked (PH9.3). */
export type Drop =
  /** Onto a template shot: the two swap, an empty shot is filled (card LV8) → move `{container}`. */
  | { kind: 'swap'; container_id: number }
  /** Among its own group: put at place `index` (1-based), the others shift → move `{extra_insert | condition_insert}`. */
  | { kind: 'insert'; group: 'extra' | 'condition'; index: number }
  /** Into the other group, at its end (book 06) → classify. */
  | { kind: 'to_main' }
  | { kind: 'to_condition' }
  /** A template shot's photo into the extras: the confirmation first, then as `to_main`. */
  | { kind: 'main_confirm' };

/** PH9.5a: a denied photo (a swipe's Retake or delete) leaves its place; it is no drop target. */
export type Removal = { kind: 'remove' };

/**
 * CS4 `taken`: the shots with a photo, or with a shutter on its way (`incoming`): the Mac counts the
 * containers held by shutters on the way (`current_shot.rs::taken`, CS4a).
 */
export function taken(view: Pick<Arrangement, 'shots'>): Set<number> {
  return new Set(view.shots.filter(shot => shot.photo !== null || shot.incoming).map(shot => shot.container_id));
}

/**
 * CS4 `next_untaken` (`mechanisms/current_shot.rs`): the first container after `from` in `order`
 * that is not taken, wrapping to the start; `null` when every one is taken. `from` null (or not in
 * `order`) starts at the beginning.
 */
export function nextUntaken(order: readonly number[], takenSet: ReadonlySet<number>, from: number | null): number | null {
  const at = from === null ? -1 : order.indexOf(from);
  const start = at < 0 ? 0 : at + 1;
  const found = [...order.slice(start), ...order.slice(0, start)].find(id => !takenSet.has(id));
  return found ?? null;
}

export const shotCurrent = (container_id: number | null): ArrangedCurrent => (container_id === null ? { kind: 'free' } : { kind: 'shot', container_id });

/**
 * After every predicted action. CS1 `resolve` (`current_shot.rs`): a current shot that is taken, or
 * left the template, moves on to the next not taken after it (none → Free). The counts as the Mac
 * gives them: Main = the shots with a photo and the extras; Condition = the Condition images.
 */
export function settleCurrent<V extends Arrangement<Placed, ArrangedShot<Placed>>>(view: V): V {
  const counts = { main: view.shots.filter(shot => shot.photo !== null).length + view.extras.length, condition: view.condition.length };
  let current = view.current;
  if (current?.kind === 'shot') {
    const id = current.container_id;
    const order = view.shots.map(shot => shot.container_id);
    const takenSet = taken(view);
    if (!order.includes(id) || takenSet.has(id)) current = shotCurrent(nextUntaken(order, takenSet, id));
  }
  return { ...view, current, counts };
}

/** Where a photo is in the arrangement. */
export function whereIs<V extends Arrangement<Placed, ArrangedShot<Placed>>>(view: V, photo_id: number): { kind: 'shot'; shot: V['shots'][number] } | { kind: 'extra' } | { kind: 'condition' } | { kind: 'unreviewed' } | null {
  const shot = view.shots.find(candidate => candidate.photo?.photo_id === photo_id);
  if (shot) return { kind: 'shot', shot };
  if (view.extras.some(image => image.photo_id === photo_id)) return { kind: 'extra' };
  if (view.condition.some(image => image.photo_id === photo_id)) return { kind: 'condition' };
  if (view.unreviewed?.some(image => image.photo_id === photo_id)) return { kind: 'unreviewed' };
  return null;
}

/**
 * PH9.5, PH9.5a: the arrangement the strips show while the Mac answers a drop or a swipe of
 * `photoId`. Swap: the two exchange places; an empty shot is filled and the source's place is left
 * empty (a shot) or closed up (an extra, a Condition image). Insert: the photo is put at its place,
 * the others keep their order. To Main / to Condition: out of its place, to that group's end.
 * Remove: out of its place (a template shot keeps its slot, empty; an extra or a Condition image
 * leaves its group). Nothing else changes (the current shot and the counts are the Mac's). A photo
 * that is not in the view changes nothing. (IA7: an unreviewed photo, the Mac's, leaves its list
 * the same way.)
 */
export function applyDrop<V extends Arrangement<Placed, ArrangedShot<Placed>>>(view: V, photoId: number, drop: Drop | Removal): V {
  type I = V['extras'][number];
  type S = V['shots'][number];
  const shots: S[] = [...view.shots];
  const extras: I[] = [...view.extras];
  const condition: I[] = [...view.condition];
  const unreviewed: I[] | undefined = view.unreviewed ? [...view.unreviewed] : undefined;
  const inShot = shots.findIndex(shot => shot.photo?.photo_id === photoId);
  const inExtras = extras.findIndex(image => image.photo_id === photoId);
  const inCondition = condition.findIndex(image => image.photo_id === photoId);
  const inUnreviewed = unreviewed ? unreviewed.findIndex(image => image.photo_id === photoId) : -1;
  const image: I | null = (shots[inShot]?.photo as I | null | undefined) ?? extras[inExtras] ?? condition[inCondition] ?? (unreviewed && inUnreviewed >= 0 ? unreviewed[inUnreviewed] : null) ?? null;
  if (!image) return view;
  /** The photo leaves its place; `other` (a swap's counterpart) takes it, if there is one. */
  const leave = (other: I | null) => {
    if (inShot >= 0) shots[inShot] = { ...shots[inShot], photo: other };
    else if (inExtras >= 0) extras.splice(inExtras, 1, ...(other ? [other] : []));
    else if (inCondition >= 0) condition.splice(inCondition, 1, ...(other ? [other] : []));
    else unreviewed?.splice(inUnreviewed, 1, ...(other ? [other] : []));
  };
  if (drop.kind === 'swap') {
    const target = shots.findIndex(shot => shot.container_id === drop.container_id);
    if (target < 0 || target === inShot) return view;
    const other = shots[target].photo as I | null;
    shots[target] = { ...shots[target], photo: image };
    leave(other);
  } else if (drop.kind === 'insert') {
    const list = drop.group === 'extra' ? extras : condition;
    const at = list.findIndex(candidate => candidate.photo_id === photoId);
    if (at < 0) return view;
    list.splice(at, 1);
    list.splice(drop.index - 1, 0, image);
  } else {
    leave(null);
    if (drop.kind === 'to_condition') condition.push(image);
    else if (drop.kind !== 'remove') extras.push(image);
  }
  return unreviewed ? { ...view, shots, extras, condition, unreviewed } : { ...view, shots, extras, condition };
}

/**
 * The arrangement branches of the Mac's rules (PL2's table): the view the action leaves before `settleCurrent`, or the
 * Mac's refusal. `predictArrangement` adds the session guard and `settleCurrent`.
 */
export function arrange<V extends Arrangement<Placed, ArrangedShot<Placed>>>(view: V, action: ArrangeAction): Arranged<V> {
  switch (action.kind) {
    case 'current': {
      // CS7 `set` (`current_shot.rs`): untemplated → no_template; a shot not in the template →
      // not_in_template; a taken shot → shot_filled; else it is current.
      if (!view.templated) return { refused: 'no_template' };
      const c = action.container_id;
      if (c === null) return { view: { ...view, current: { kind: 'free' } } };
      if (!view.shots.some(shot => shot.container_id === c)) return { refused: 'not_in_template' };
      if (taken(view).has(c)) return { refused: 'shot_filled' };
      return { view: { ...view, current: { kind: 'shot', container_id: c } } };
    }
    case 'retake': {
      // CS7 Retake (`template_placement.rs::retake`): untemplated → no_template; a shot without a
      // photo (or not in the template) → not_in_template; else the photo is denied, the shot is
      // empty and current.
      if (!view.templated) return { refused: 'no_template' };
      const shot = view.shots.find(candidate => candidate.container_id === action.container_id);
      if (!shot?.photo) return { refused: 'not_in_template' };
      return {
        view: {
          ...view,
          shots: view.shots.map(candidate => (candidate === shot ? { ...candidate, photo: null, incoming: false } : candidate)),
          current: { kind: 'shot', container_id: shot.container_id },
        },
      };
    }
    case 'move': {
      // `move_to` (`template_placement.rs::move_photo`); the route first asks the photo of the
      // session (not_found). Onto a shot: the swap arms; among its own group: the insert arms
      // (a photo outside that group, or a place outside 1…length → invalid_value). `applyDrop` is
      // the arrangement rule.
      const where = whereIs(view, action.photo_id);
      if (!where || where.kind === 'unreviewed') return { refused: 'not_found' };
      const target = action.target;
      if (target.kind === 'container') {
        if (!view.templated) return { refused: 'no_template' };
        return { view: applyDrop(view, action.photo_id, { kind: 'swap', container_id: target.container_id }) };
      }
      if (target.kind === 'extra_insert' || target.kind === 'condition_insert') {
        const group = target.kind === 'extra_insert' ? 'extra' : 'condition';
        const length = group === 'extra' ? view.extras.length : view.condition.length;
        if (where.kind !== group || target.index < 1 || target.index > length) return { refused: 'invalid_value' };
        return { view: applyDrop(view, action.photo_id, { kind: 'insert', group, index: target.index }) };
      }
      // The phone sends no other target; the Mac's answer will say.
      return { view };
    }
    case 'classify': {
      // IA7, `template_placement::classify`: to Main — a Condition photo goes to the extras' end, a
      // shot's photo too and its shot is current (`set_after_take_out`), an extra is unchanged; to
      // Condition — a Main photo goes to Condition's end (a shot's: its shot is current), a Condition
      // photo is unchanged; an unreviewed photo (the Mac's) goes to that group's end.
      const where = whereIs(view, action.photo_id);
      if (!where) return { refused: 'not_found' };
      if ((action.to === 'main' && where.kind === 'extra') || (action.to === 'condition' && where.kind === 'condition')) return { view };
      const moved = applyDrop(view, action.photo_id, { kind: action.to === 'main' ? 'to_main' : 'to_condition' });
      return { view: where.kind === 'shot' ? { ...moved, current: { kind: 'shot', container_id: where.shot.container_id } } : moved };
    }
    case 'delete': {
      // `ReviewService::delete`: the photo is denied and leaves its group (a shot's photo leaves its
      // shot empty).
      if (!whereIs(view, action.photo_id)) return { refused: 'not_found' };
      return { view: applyDrop(view, action.photo_id, { kind: 'remove' }) };
    }
  }
}

/**
 * The arrangement actions predicted in full: an action for another session → session_changed (the routes' session
 * guard); after the action, `settleCurrent`.
 */
export function predictArrangement<V extends Arrangement<Placed, ArrangedShot<Placed>>>(view: V, action: ArrangeAction): Arranged<V> {
  if (action.session_id !== view.id) return { refused: 'session_changed' };
  const result = arrange(view, action);
  return 'view' in result ? { view: settleCurrent(result.view) } : result;
}
