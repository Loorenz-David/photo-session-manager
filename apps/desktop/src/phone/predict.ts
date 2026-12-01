/**
 * The phone's prediction (master_plan_corrections §5 PL2; book 10J LV-D23 (1)): what the Mac will
 * answer to a phone action, worked out with the Mac's own rules so the result shows at the tap.
 * The Mac decides; the phone predicts. Every branch cites the Mac rule it follows, and the case file
 * `__tests__/fixtures/prediction_cases.json` (recorded from the Mac by the suite, PL3) keeps the two
 * equal: a rule changed on the Mac changes the file, and the file fails this module until it follows.
 *
 * Not predicted (the Mac's alone): presets, the set in use, other shutters' `incoming`, previews and
 * their tokens.
 */
import { applyDrop } from './arrange';
import type { CompositionValuesBody, MoveTarget, PhoneComposition, PhoneCurrent, PhoneImage, PhoneSession, PhoneShot, QuickRef, WaitingPicture } from './api';
import { resetValues } from './reframe';

/** A phone action as its route takes it (`{kind, session_id, …}`, one kind per action POST). */
export type PhoneAction =
  | { kind: 'current'; session_id: number; container_id: number | null }
  | { kind: 'retake'; session_id: number; container_id: number }
  | { kind: 'move'; session_id: number; photo_id: number; target: MoveTarget }
  | { kind: 'classify'; session_id: number; photo_id: number; to: 'main' | 'condition' }
  | { kind: 'delete'; session_id: number; photo_id: number }
  | { kind: 'composition'; session_id: number; photo_id: number; revision: number; values: CompositionValuesBody }
  | { kind: 'composition_reset'; session_id: number; photo_id: number; revision: number }
  /**
   * CR14 QP7: the shutter. `local` is the phone's own last drawn frame (an object URL) when live was shown and that
   * frame is at most `QUICK_LOCAL_MS` old, else absent (the sweep alone). CR15 SF6: `shot` is the shot the person saw as
   * current at the press (`{container_id: null}` = Free; absent: the Mac's current shot, an older capture), `tapped_at`
   * the press in the Mac's clock (`null` without a clock offset) and `pressed_at` the press on the phone's clock (for
   * `wait_ms`); only `session_id`, `shot` and SF5's fields go to the Mac.
   */
  | { kind: 'capture'; session_id: number; local?: string | null; shot?: { container_id: number | null }; tapped_at?: number | null; pressed_at?: number }
  /**
   * CR16 QF7: Reframe's Done (and Reset then Done) on a quick picture, with the revision the editor opened with; sent to
   * the exposure's route whatever the prediction aimed at.
   */
  | { kind: 'compose_quick'; session_id: number; exposure_id: number; revision: number; values: CompositionValuesBody }
  | { kind: 'compose_quick_reset'; session_id: number; exposure_id: number; revision: number };

/**
 * PL1: an action made on the phone and not yet in the Mac's view: its request id (PL4), whether it
 * was sent, when it was first sent, and the Mac's revision of its answer (PL5 (a)).
 */
export type PendingAction = {
  request_id: string;
  action: PhoneAction;
  sent: boolean;
  first_sent_at: number | null;
  answered_rev: number | null;
  /**
   * CR14 QP7: a capture the Mac accepted (its `capture_id`), waiting for the camera's report: its HTTP answer does
   * not end it; the `capture` message does (`exposed` → answered with its `rev`, `failed` → it leaves).
   */
  awaiting?: string;
};

/** The predicted view, or the code the Mac would refuse with. */
export type Prediction = { view: PhoneSession } | { refused: string };

/**
 * CS4 `taken`: the shots with a photo, or with a shutter on its way (`incoming`): the Mac counts the
 * containers held by shutters on the way (`current_shot.rs::taken`, CS4a).
 */
export function taken(view: PhoneSession): Set<number> {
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

const shotCurrent = (container_id: number | null): PhoneCurrent => (container_id === null ? { kind: 'free' } : { kind: 'shot', container_id });

/**
 * After every predicted action. CS1 `resolve` (`current_shot.rs`): a current shot that is taken, or
 * left the template, moves on to the next not taken after it (none → Free). The counts as the Mac
 * gives them: Main = the shots with a photo and the extras; Condition = the Condition images.
 */
export function settleCurrent(view: PhoneSession): PhoneSession {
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

/** Where a photo is in the view. */
function whereIs(view: PhoneSession, photo_id: number): { kind: 'shot'; shot: PhoneShot } | { kind: 'extra' } | { kind: 'condition' } | null {
  const shot = view.shots.find(candidate => candidate.photo?.photo_id === photo_id);
  if (shot) return { kind: 'shot', shot };
  if (view.extras.some(image => image.photo_id === photo_id)) return { kind: 'extra' };
  if (view.condition.some(image => image.photo_id === photo_id)) return { kind: 'condition' };
  return null;
}

/** `photo_id`'s image with `change` applied, wherever it is. */
function withImage(view: PhoneSession, photo_id: number, change: (image: PhoneImage) => PhoneImage): PhoneSession {
  const one = (image: PhoneImage) => (image.photo_id === photo_id ? change(image) : image);
  return {
    ...view,
    shots: view.shots.map(shot => (shot.photo?.photo_id === photo_id ? { ...shot, photo: change(shot.photo) } : shot)),
    extras: view.extras.map(one),
    condition: view.condition.map(one),
  };
}

function imageOf(view: PhoneSession, photo_id: number): PhoneImage | null {
  return view.shots.find(shot => shot.photo?.photo_id === photo_id)?.photo ?? view.extras.find(i => i.photo_id === photo_id) ?? view.condition.find(i => i.photo_id === photo_id) ?? null;
}

/** A composition with new values (its frame and state kept: the frame is the photo's, MC-27). */
const composed = (composition: PhoneComposition, values: CompositionValuesBody): PhoneComposition => ({
  ...composition, kind: values.kind, shape: values.shape, orientation: values.orientation, quarter_turns: values.quarter_turns, flip: values.flip, straighten: values.straighten, rect: values.rect,
});

/** Whether a composition already holds `values` (the Mac compares the stored values exactly). */
function sameValues(composition: PhoneComposition, values: CompositionValuesBody): boolean {
  return composition.kind === values.kind && composition.shape === values.shape && composition.orientation === values.orientation
    && composition.quarter_turns === values.quarter_turns && composition.flip === values.flip && composition.straighten === values.straighten
    && composition.rect.x === values.rect.x && composition.rect.y === values.rect.y && composition.rect.w === values.rect.w && composition.rect.h === values.rect.h;
}

/** CR16 QF7: the image of the photo whose delivery's exposure is `exposure_id`, if the view shows it. */
function imageOfExposure(view: PhoneSession, exposure_id: number): PhoneImage | null {
  const images = [...view.shots.flatMap(shot => (shot.photo ? [shot.photo] : [])), ...view.extras, ...view.condition];
  return images.find(image => image.exposure_id === exposure_id) ?? null;
}

/** CR14 QP3: a waiting picture that is the Mac's quick picture (not the phone's own frame). */
const isQuickRef = (picture: WaitingPicture | null | undefined): picture is QuickRef => !!picture && !('local' in picture);

/** CR16 QF7: every quick picture of the view with `change` applied to the one of `exposure_id`. */
function withQuick(view: PhoneSession, exposure_id: number, change: (ref: QuickRef) => QuickRef): PhoneSession {
  const one = (picture: WaitingPicture | null) => (isQuickRef(picture) && picture.exposure_id === exposure_id ? change(picture) : picture);
  return {
    ...view,
    shots: view.shots.map(shot => (isQuickRef(shot.quick) && shot.quick.exposure_id === exposure_id ? { ...shot, quick: change(shot.quick) } : shot)),
    incoming_quick: view.incoming_quick && { extras: view.incoming_quick.extras.map(one), condition: view.incoming_quick.condition.map(one) },
  };
}

/** CR16 QF7: the quick picture of `exposure_id` the view shows, if any. */
function quickOf(view: PhoneSession, exposure_id: number): QuickRef | null {
  const all = [...view.shots.map(shot => shot.quick), ...(view.incoming_quick?.extras ?? []), ...(view.incoming_quick?.condition ?? [])];
  return all.find((picture): picture is QuickRef => isQuickRef(picture) && picture.exposure_id === exposure_id) ?? null;
}

/** The view the action leaves before `settleCurrent`, or the Mac's refusal. */
function apply(view: PhoneSession, action: PhoneAction): Prediction {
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
      if (!where) return { refused: 'not_found' };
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
      // `classify_to` (`template_placement.rs`): to Main — a Condition photo goes to the extras'
      // end, a shot's photo too and its shot is current (`set_after_take_out`), an extra is
      // unchanged; to Condition — a Main photo goes to Condition's end (a shot's: its shot is
      // current), a Condition photo is unchanged.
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
    case 'capture': {
      // CS5 (`current_shot.rs::bind_exposure`): the exposure is bound to the current shot `c`, which
      // counts as taken at once (CS4a: `incoming`) and shows the phone's own frame when it has one
      // (QP7); then `advance_after_binding`: the first shot after `c` not taken (`nextUntaken` over
      // `taken ∪ {c}`), wrapping, none → Free. Bound to no shot (Free) it waits at Condition's end
      // in a templated session, at the end of Main in an untemplated one (PH6b), and the current
      // shot becomes the first not taken (`advance_after_binding` from none); an untemplated session
      // has no current shot.
      // CR15 PL2 v9 (SF3): a capture that names its shot binds to that shot (a container not among the shots counts as
      // none, CS3), else to the current shot. A named shot that already has a photo holds it without a waiting tile
      // (the Mac's `incoming` needs an empty shot).
      const picture: WaitingPicture | null = action.local ? { local: action.local } : null;
      const c = action.shot !== undefined ? action.shot.container_id : view.current?.kind === 'shot' ? view.current.container_id : null;
      if (c !== null && view.shots.some(shot => shot.container_id === c)) {
        const shots = view.shots.map(shot => (shot.container_id === c && shot.photo === null ? { ...shot, incoming: true, quick: picture } : shot));
        const bound = { ...view, shots };
        const takenSet = new Set([...taken(bound), c]);
        return { view: { ...bound, current: shotCurrent(nextUntaken(shots.map(shot => shot.container_id), takenSet, c)) } };
      }
      const quick = view.incoming_quick ?? {
        extras: Array.from({ length: view.incoming.extras }, () => null),
        condition: Array.from({ length: view.incoming.condition }, () => null),
      };
      if (!view.templated) {
        return { view: { ...view, incoming: { ...view.incoming, extras: view.incoming.extras + 1 }, incoming_quick: { ...quick, extras: [...quick.extras, picture] } } };
      }
      const waiting = { ...view, incoming: { ...view.incoming, condition: view.incoming.condition + 1 }, incoming_quick: { ...quick, condition: [...quick.condition, picture] } };
      return { view: { ...waiting, current: shotCurrent(nextUntaken(view.shots.map(shot => shot.container_id), taken(waiting), null)) } };
    }
    case 'composition':
    case 'composition_reset': {
      // `CompositionService::{set_at_revision, reset_at_revision}`: a photo without its full frame
      // (no `composition` on the wire, PH6c) → frame_unknown; else the values (Reset: the default
      // framing, PH12's `resetValues`), the revision one higher.
      const image = imageOf(view, action.photo_id);
      if (!image) return { refused: 'not_found' };
      const composition = image.composition;
      if (!composition) return { refused: 'frame_unknown' };
      const reset = resetValues(composition.frame, view.default_shape ?? '1:1');
      const values: CompositionValuesBody = action.kind === 'composition' ? action.values : { ...reset, straighten: reset.straighten ?? 0 };
      // The Mac saves nothing (and keeps its revision) when the stored framing already is these values
      // (`save_composition`); so a save re-applied over a view that already holds it changes nothing
      // (CR13 review note (2), applied in CR14).
      if (composition.state === 'ok' && sameValues(composition, values)) return { view };
      return { view: withImage(view, action.photo_id, current => ({ ...current, revision: current.revision + 1, composition: composed(composition, values) })) };
    }
    case 'compose_quick':
    case 'compose_quick_reset': {
      // CR16 QF4, QF7 (PL2 v9): the photo of that exposure, once the view shows it, takes the framing as a photo save
      // does (QF4 (d): `set_at_revision`/`reset_at_revision` on it); before that the quick picture's held framing takes
      // the values (QF4 (c): always one revision higher). Reset: the default framing on its frame (PH12's `resetValues`).
      const valuesOn = (frame: PhoneComposition['frame']): CompositionValuesBody => {
        if (action.kind === 'compose_quick') return action.values;
        const reset = resetValues(frame, view.default_shape ?? '1:1');
        return { ...reset, straighten: reset.straighten ?? 0 };
      };
      const image = imageOfExposure(view, action.exposure_id);
      if (image) {
        const composition = image.composition;
        // The Mac saves on the photo's own frame; without it on the wire the phone cannot show the result.
        if (!composition) return { view };
        const values = valuesOn(composition.frame);
        if (composition.state === 'ok' && sameValues(composition, values)) return { view };
        return { view: withImage(view, image.photo_id, current => ({ ...current, revision: current.revision + 1, composition: composed(composition, values) })) };
      }
      const ref = quickOf(view, action.exposure_id);
      if (!ref) return { refused: 'not_found' };
      const composition = ref.composition;
      if (!composition) return { view };
      const values = valuesOn(composition.frame);
      return { view: withQuick(view, action.exposure_id, current => ({ ...current, revision: (current.revision ?? 0) + 1, composition: composed(composition, values) })) };
    }
  }
}

/**
 * PL2: `predict(view, action)`: the view the Mac will answer, or its refusal. An action for
 * another session → session_changed (the routes' session guard).
 */
export function predict(view: PhoneSession, action: PhoneAction): Prediction {
  if (action.session_id !== view.id) return { refused: 'session_changed' };
  const result = apply(view, action);
  return 'view' in result ? { view: settleCurrent(result.view) } : result;
}

/**
 * CR19 AX2: a capture before the camera's report. Its shot (the named one, SF6, else the current one) shows it is being
 * taken (`taking`, with QP7's local picture) when it is among the shots and has no photo; in Free, or for a named shot
 * not among the shots or holding a photo, one more waiting tile as QP7 (Condition's end templated, Main's end
 * untemplated). `current` does not move on: it is the shot being taken (the named shot, which may carry an unsent shot
 * choice, SF6), and moves on only at `exposed` (`predict` from then on).
 */
export function taking(view: PhoneSession, action: Extract<PhoneAction, { kind: 'capture' }>): PhoneSession {
  if (action.session_id !== view.id) return view;
  const picture: WaitingPicture | null = action.local ? { local: action.local } : null;
  const c = action.shot !== undefined ? action.shot.container_id : view.current?.kind === 'shot' ? view.current.container_id : null;
  const shot = c === null ? undefined : view.shots.find(candidate => candidate.container_id === c);
  if (shot && shot.photo === null) {
    // The shot the capture names stays (or is) the current one: it carries a shot choice that was not sent (SF6).
    const shots = view.shots.map(candidate => (candidate === shot ? { ...candidate, taking: true as const, quick: picture } : candidate));
    return { ...view, shots, current: shotCurrent(shot.container_id) };
  }
  const quick = view.incoming_quick ?? {
    extras: Array.from({ length: view.incoming.extras }, () => null),
    condition: Array.from({ length: view.incoming.condition }, () => null),
  };
  if (!view.templated) {
    return { ...view, incoming: { ...view.incoming, extras: view.incoming.extras + 1 }, incoming_quick: { ...quick, extras: [...quick.extras, picture] } };
  }
  return { ...view, incoming: { ...view.incoming, condition: view.incoming.condition + 1 }, incoming_quick: { ...quick, condition: [...quick.condition, picture] } };
}

/**
 * PL1: what the phone shows: the pending actions folded over the Mac's view in the order they were
 * made, an action the prediction refuses skipped. CR19 AX2: a capture folds with `predict` (QP7) only once its
 * `exposed` report came (`answered_rev !== null`); before that with `taking`.
 */
export function shownOf(mac: PhoneSession | null | undefined, pending: readonly PendingAction[]): PhoneSession | null | undefined {
  if (!mac || pending.length === 0) return mac;
  return pending.reduce((view, entry) => {
    if (entry.action.kind === 'capture' && entry.answered_rev === null) return taking(view, entry.action);
    const result = predict(view, entry.action);
    return 'view' in result ? result.view : view;
  }, mac);
}
