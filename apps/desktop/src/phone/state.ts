/**
 * The phone app's state (design README §State Management, adapted to the Mac's `PhoneSessionView`,
 * PH6). The Mac owns the session (MC-LV3: one current shot, server-side): `mac` is the last view it
 * sent. CR13 PL1: `view`, what every reader shows, is `mac` with the person's actions the Mac has not
 * yet included (`pending`) applied by the Mac's rules (`predict.ts`).
 */
import { composedLayout } from '@/features/compose/composed';
import { OVERLAY_ORDER, type OverlayKind } from '@/features/compose/useComposePrefs';
import type { CompositionValues, Frame } from '@/services/compositions';
import type { Hello, PhoneComposition, PhoneImage, PhoneSession, PhoneShot, QuickRef, WaitingPicture } from './api';
import { ratioLabel } from './geometry';
import { ANSWERED_WITHOUT_REV } from '@/lib/instant/lane';
import { dropWithDependants as dropPending, settled } from '@/lib/instant/pending';
import { isSessionAction, type PendingAction, predict, shownOf, taken } from './predict';
import type { CameraMessage } from './socket';

/** master_plan_live §6: the phone's texts. */
export const TEXT = {
  notPaired: 'Scan the QR code in Session Manager → Settings → Phone to connect this phone.',
  /** LV-D19 (2): a removed phone's installed app stays unpaired; it is deleted and added again. For the 401 and the socket's 4401. */
  removed: 'This phone was removed in Session Manager. Delete this app from the home screen, then scan the new QR code in Session Manager → Settings → Phone and add it again.',
  cameraNotConnected: 'Camera not connected',
  liveUnavailable: 'Live unavailable on this camera',
  cameraBusy: 'Camera busy',
  couldNotFocus: 'Could not focus there',
  focusAreaNotMovable: "Set the camera's Focus Area to a movable spot (e.g. Flexible Spot) to focus from the phone",
  /** CR19 AX3 (§6 v11): a capture with no exposure (`failed`, or no report within the 8 s bound). */
  notTaken: 'The camera did not take the picture',
  sessionChanged: 'Session changed on the Mac',
  conditionAdded: 'Condition image added',
  noSession: 'Open a session in Session Manager to start shooting.',
  failed: 'That did not work. Try again.',
  /** CR13 §6 v8: the notices of a refused action, by the answer's code (PL5 (b)). */
  shotFilled: 'That shot already has a photo',
  shotChanged: 'That shot changed on the Mac',
  noTemplate: 'This session has no template',
  photoGone: 'That photo is no longer in the session',
  moveNotPossible: 'That move is not possible',
  pictureNotReady: "The photo's picture is not ready yet",
  /** LV-D20 (1): asked before a template shot's photo leaves its shot for the extra Main photos. */
  confirmMain: 'Move this photo to Main, outside its template order?',
  imageDeleted: 'Image deleted',
  movedToMain: 'Moved to main images',
  sentToCondition: 'Sent to condition images',
  /** LV-D21 (6): Reframe waits for the full frame the composition is measured in (the Mac's own words). */
  reframeWaiting: "Waiting for Capture One's full-frame preview",
  framingSaved: 'Framing saved',
  framingChanged: 'Framing changed on the Mac. Open Reframe again.',
  framingInvalid: 'That framing could not be saved.',
  /** CR23 §6 v13: the Sessions screen (PS5). */
  searchPlaceholder: 'SKU, title or barcode',
  openSessions: 'Open sessions',
  noOpenSessions: 'No open sessions',
  showMore: 'Show more',
  sessionsHeading: 'Sessions',
  searching: 'Searching…',
  nothingFound: 'Nothing found',
  published: 'Published',
  arranged: 'Arranged',
  /** CR23 §6 v13: shooting (PS6–PS8). */
  backLabel: 'Sessions',
  done: 'Done',
  arrangedNext: 'Arranged — next',
  sessionsRow: 'Sessions',
  /** CR23 §6 v13: a refused session action (PS4). */
  remoteItem: 'Bring this item back on the Mac to shoot it',
  sessionGone: 'That session is no longer on the Mac',
  /** CR24 §6 v13: starting a session (PS9–PS11). */
  skuTaken: 'That SKU is taken. Try again.',
  startHeading: 'Start a new session',
  inTheShop: 'in the shop',
  searchingShop: 'Searching the shop…',
  shopUnavailable: 'Shop unavailable',
  // MG8 (09D §5; master_plan_manager.md §4.9, §11): the "In Manager" group, as the Mac's.
  inManager: 'In Manager',
  managerMore: 'More in Manager: type more',
  managerNothing: 'Nothing in Manager',
  managerUnavailable: 'Manager unavailable',
  managerStarting: 'Starting Manager…',
  managerFolded: '· in Manager',
  /** MGCa (09D §5, E36): where a Manager hit was found, on its row (as a shop row's `in the shop`). */
  managerWhere: 'in Manager',
  barcode: 'Barcode',
  noBarcode: 'No barcode found',
  scan: 'Scan a barcode',
  setInUse: 'Set in use',
  original: 'Original',
  startShooting: 'Start shooting',
  changeOnMac: 'Change this on the Mac',
  newItem: 'New item',
  sku: 'SKU',
  /** MGC5 (master_plan_manager.md §13.2): the New item sheet's empty SKU box (the Mac's placeholder). */
  skuPlaceholder: 'Required',
  type: 'Type',
  /** SC10 (book 10L SR17, N14): the set's wide plate in the item drawer, the Mac's words (SC8, SC9). */
  widePlate: 'Wide plate',
  noWidePlate: 'No wide plate yet',
  takeWidePlate: 'Take wide plate',
  retakeWidePlate: 'Retake wide plate',
  widePlateArmed: 'Next shot is the wide plate…',
  cancel: 'Cancel',
} as const;

/** SC10: the wide plate's capture time as the Mac shows it, "09:12" (24 h, this phone's clock). */
export function plateTime(ms: number): string {
  return new Intl.DateTimeFormat(undefined, { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }).format(ms);
}

/** SC10 (MC-SR7 §5, MC-SR8 §4): the row's line: armed, "Wide plate · 09:12", or "No wide plate yet". */
export function widePlateLine(plate: NonNullable<PhoneSession['wide_plate']>): string {
  if (plate.armed) return TEXT.widePlateArmed;
  if (plate.state !== 'present') return TEXT.noWidePlate;
  return plate.taken_at === null ? TEXT.widePlate : `${TEXT.widePlate} · ${plateTime(plate.taken_at)}`;
}

/** CR24 §6 v13: the Sessions screen's New item group ("New item · <SKU>"). */
export const newItemHeading = (sku: string) => `${TEXT.newItem} · ${sku}`;
/** CR24 §6 v13: the set-fields step's line ("Set in use: <name>" / "Set in use: Original"). */
export const setInUseText = (name: string | null) => `${TEXT.setInUse}: ${name ?? TEXT.original}`;

/** CR13 §6 v8: what the person is told when the Mac (or the phone's own prediction, PL4) refuses an action with `code`. */
export function refusalNotice(code: string): string {
  switch (code) {
    case 'session_changed': return TEXT.sessionChanged;
    case 'shot_filled': return TEXT.shotFilled;
    case 'not_in_template': return TEXT.shotChanged;
    case 'no_template': return TEXT.noTemplate;
    case 'not_found': return TEXT.photoGone;
    case 'invalid_value': return TEXT.moveNotPossible;
    case 'frame_unknown': return TEXT.pictureNotReady;
    case 'composition_changed': return TEXT.framingChanged;
    case 'composition_invalid': return TEXT.framingInvalid;
    case 'camera_not_connected': return TEXT.cameraNotConnected;
    default: return TEXT.failed;
  }
}

/** CR23 PS4 (§6 v13): the notice of a refused session action (`open`, `leave`, `finish`; CR24 `start`, `field`). */
export function sessionRefusalNotice(code: string): string {
  if (code === 'remote_item') return TEXT.remoteItem;
  if (code === 'not_found') return TEXT.sessionGone;
  if (code === 'sku_collision') return TEXT.skuTaken;
  return refusalNotice(code);
}

/** master_plan_live §6 (v1.3): the composition guides' names (10D Overlay), in the Mac's order. */
export const GUIDE_LABELS: Record<OverlayKind, string> = { off: 'Off', thirds: 'Thirds', grid: 'Grid', golden: 'Golden ratio', diagonals: 'Diagonals' };
export const GUIDE_KINDS: readonly OverlayKind[] = OVERLAY_ORDER;
/** The guides inside the reframe editor's frame, remembered on this phone (plan point P6). */
export const REFRAME_GUIDES_KEY = 'psm.phone.reframeGuides';
/** The guides over the live view, a separate choice (plan point P10: framing live and checking a crop are different moments). */
export const LIVE_GUIDES_KEY = 'psm.phone.liveGuides';

/** A guide choice kept on this phone; anything else stored there is `fallback`. */
export function readGuides(key: string, fallback: OverlayKind): OverlayKind {
  try {
    const stored = window.localStorage.getItem(key);
    return OVERLAY_ORDER.find(kind => kind === stored) ?? fallback;
  } catch {
    return fallback;
  }
}
export function writeGuides(key: string, kind: OverlayKind): void {
  try {
    window.localStorage.setItem(key, kind);
  } catch {
    // A phone that keeps nothing still shows the choice until the app closes.
  }
}

/** LV-D22 (1), SV1: the simplified live view, kept on this phone ("on" / "off"; anything else is off). */
export const SIMPLE_VIEW_KEY = 'psm.phone.simpleView';
export function readSimpleView(): boolean {
  try {
    return window.localStorage.getItem(SIMPLE_VIEW_KEY) === 'on';
  } catch {
    return false;
  }
}
export function writeSimpleView(on: boolean): void {
  try {
    window.localStorage.setItem(SIMPLE_VIEW_KEY, on ? 'on' : 'off');
  } catch {
    // A phone that keeps nothing still shows the choice until the app closes.
  }
}

/** The design's default template overlay (0–100 %, shared by live view and preview). */
export const DEFAULT_OVERLAY = 35;
/** CR14 QP7: the shutter shows the phone's own last frame only if it was drawn at most this long before the press. */
export const QUICK_LOCAL_MS = 1000;

/** A shot that keeps the camera's own shape uses the live frame's; before any frame, the sensor's 3:2. */
const SENSOR_ASPECT = 1.5;
/** The Free shot's viewport (the design's session ratio). */
const FREE_RATIO = 1;

/** The focus marker: where the person tapped, as 0…1 of the image (so it turns with a rotated viewport). */
export type FocusMark = { x: number; y: number; id: string | null; confirmed: boolean };

export type PhoneState = {
  hello: Hello | null;
  /** The Mac's last view applied (SY3): `undefined` until `GET /session` first answered; `null` when no session is open on the Mac. */
  mac: PhoneSession | null | undefined;
  /** Its revision (`null` from an older Mac, or before the first view). */
  macRev: number | null;
  /** PL1: the person's actions the Mac has not included yet, in the order they were made. */
  pending: PendingAction[];
  /**
   * PL1: what every reader shows: `shownOf(mac, pending)`. Recomputed only when `mac` or `pending`
   * changes (never per live frame).
   */
  view: PhoneSession | null | undefined;
  camera: CameraMessage | null;
  /** Hold for live (released on pointer up, cancel, blur). */
  holding: boolean;
  /** Live stays on (slide up); double-tap unlocks. */
  locked: boolean;
  overlay: number;
  /** PH7: the current demand generation (the socket's). */
  gen: number;
  /** The generation of the last frame drawn: the live layer shows only when it is the current one. */
  drawnGen: number | null;
  /** The size of the last live frame drawn. */
  frame: { width: number; height: number } | null;
  focus: FocusMark | null;
  /** `n` counts toasts, so the same text twice shows twice. */
  toast: { text: string; n: number } | null;
  /** Counts captures: each one flashes. */
  flash: number;
  /** The photo whose preview is open (by id, so the preview follows the image when the Mac moves it). */
  preview: number | null;
  /** The Item drawer, the photo drawer (over a preview: its details and actions) and the item properties page. */
  menuOpen: boolean;
  detailsOpen: boolean;
  propsOpen: boolean;
};

export const initialState: PhoneState = {
  hello: null,
  mac: undefined,
  macRev: null,
  pending: [],
  view: undefined,
  camera: null,
  holding: false,
  locked: false,
  overlay: DEFAULT_OVERLAY,
  gen: 0,
  drawnGen: null,
  frame: null,
  focus: null,
  toast: null,
  flash: 0,
  preview: null,
  menuOpen: false,
  detailsOpen: false,
  propsOpen: false,
};

export type Action =
  | { type: 'hello'; hello: Hello }
  /** A view of the Mac's applied (SY3) with its revision. */
  | { type: 'view'; view: PhoneSession | null; rev?: number }
  /** PL4: an action made: shown at once, sent in its turn. */
  | { type: 'pending-add'; entry: PendingAction }
  /**
   * CR15 SF6: a capture made: the unsent shot choices before it (of its session) leave without being sent (the capture
   * carries the choice in its `shot`), then it is shown like any pending action.
   */
  | { type: 'capture-add'; entry: PendingAction }
  /** PL4: it went out (`at`: the time of its first send is kept). */
  | { type: 'pending-sent'; request_id: string; at: number }
  /** PL5 (c): no HTTP answer: it stays shown, unsent, to be sent again with the same id. */
  | { type: 'pending-unsent'; request_id: string }
  /** PL5 (a): the Mac answered it (`rev` null: an answer without one, from an older Mac). */
  | { type: 'pending-answered'; request_id: string; rev: number | null }
  /** CR14 QP7: the Mac accepted the capture (`capture_id`); it stays until the camera's report. */
  | { type: 'pending-accepted'; request_id: string; capture_id: string }
  /** PL5 (b), (d): it leaves, and with it every later action the prediction now refuses. */
  | { type: 'pending-drop'; request_id: string }
  /** PL5 (b): a refused `session_changed` drops every action of that session. */
  | { type: 'pending-drop-session'; session_id: number }
  /** PL5 (e): the Mac relaunched: every action not yet answered leaves. */
  | { type: 'pending-drop-unanswered' }
  /** CR23 PS4: a refused session action leaves with every later session action. */
  | { type: 'pending-drop-session-actions'; request_id: string }
  /** CR24 PS2, PS9: a `start` answered: its session, and whether the Mac opened it (the target follows). */
  | { type: 'pending-started'; request_id: string; session_id: number; opened: boolean }
  | { type: 'camera'; camera: CameraMessage }
  | { type: 'hold'; holding: boolean }
  | { type: 'lock'; locked: boolean }
  | { type: 'overlay'; overlay: number }
  | { type: 'demand'; gen: number }
  | { type: 'drawn'; gen: number; width: number; height: number }
  | { type: 'focus'; focus: FocusMark | null }
  | { type: 'focus-id'; id: string }
  | { type: 'focus-confirmed'; id: string }
  | { type: 'focus-lost'; id: string }
  | { type: 'toast'; text: string }
  | { type: 'flash' }
  | { type: 'preview'; photo_id: number | null }
  | { type: 'menu'; open: boolean }
  | { type: 'details'; open: boolean }
  | { type: 'props'; open: boolean };


/** PL1: `mac` and `pending` changed: `view` follows (the only place it is computed). */
function withPending(state: PhoneState, mac: PhoneSession | null | undefined, macRev: number | null, pending: PendingAction[]): PhoneState {
  return { ...state, mac, macRev, pending, view: shownOf(mac, pending) };
}

/** PL5 (b): without `request_id`, and without every later action the prediction now refuses on what remains (IA5 (b), `lib/instant/pending.ts`). */
export function dropWithDependants(mac: PhoneSession | null | undefined, pending: readonly PendingAction[], request_id: string): PendingAction[] {
  return dropPending(mac, pending, request_id, { shownOf, predict: (view, entry) => predict(view, entry.action) });
}

export function reduce(state: PhoneState, action: Action): PhoneState {
  switch (action.type) {
    case 'hello':
      return { ...state, hello: action.hello };
    case 'view': {
      // PL5 (a): an answered action leaves once the Mac's view includes it (`rev` ≥ its answer's); one answered without
      // a revision (`ANSWERED_WITHOUT_REV`, the shared lane's) leaves at this view, and every answered one at a view
      // without `rev` (an older Mac). CR22: the shared rule (`lib/instant/pending.ts::settled`).
      const rev = action.rev ?? null;
      const pending = settled(state.pending, rev ?? Infinity);
      return withPending(state, action.view, rev, pending);
    }
    case 'pending-add':
      return withPending(state, state.mac, state.macRev, [...state.pending, action.entry]);
    case 'capture-add': {
      const session = action.entry.action.session_id;
      const kept = state.pending.filter(entry => entry.sent || entry.action.kind !== 'current' || entry.action.session_id !== session);
      return withPending(state, state.mac, state.macRev, [...kept, action.entry]);
    }
    case 'pending-sent':
      return withPending(state, state.mac, state.macRev, state.pending.map(entry => (entry.request_id === action.request_id ? { ...entry, sent: true, first_sent_at: entry.first_sent_at ?? action.at } : entry)));
    case 'pending-unsent':
      return withPending(state, state.mac, state.macRev, state.pending.map(entry => (entry.request_id === action.request_id ? { ...entry, sent: false } : entry)));
    case 'pending-answered': {
      const rev = action.rev ?? ANSWERED_WITHOUT_REV;
      // The answer's own session was applied just before (SY3 (4)): if it already holds the action, it leaves now.
      const included = action.rev !== null && state.macRev !== null && state.macRev >= action.rev;
      const pending = included ? state.pending.filter(entry => entry.request_id !== action.request_id)
        : state.pending.map(entry => (entry.request_id === action.request_id ? { ...entry, answered_rev: rev } : entry));
      return withPending(state, state.mac, state.macRev, pending);
    }
    case 'pending-accepted':
      return withPending(state, state.mac, state.macRev, state.pending.map(entry => (entry.request_id === action.request_id ? { ...entry, awaiting: action.capture_id } : entry)));
    case 'pending-drop':
      return withPending(state, state.mac, state.macRev, dropWithDependants(state.mac, state.pending, action.request_id));
    case 'pending-drop-session':
      return withPending(state, state.mac, state.macRev, state.pending.filter(entry => entry.action.session_id !== action.session_id));
    case 'pending-drop-unanswered':
      return withPending(state, state.mac, state.macRev, state.pending.filter(entry => entry.answered_rev !== null));
    case 'pending-drop-session-actions': {
      const at = state.pending.findIndex(entry => entry.request_id === action.request_id);
      if (at < 0) return state;
      const kept = [...state.pending.slice(0, at), ...state.pending.slice(at + 1).filter(entry => !isSessionAction(entry.action))];
      return withPending(state, state.mac, state.macRev, kept);
    }
    case 'pending-started':
      return withPending(state, state.mac, state.macRev, state.pending.map(entry => (entry.request_id === action.request_id && entry.action.kind === 'start'
        ? { ...entry, action: { ...entry.action, session_id: action.session_id, started: { session_id: action.session_id, opened: action.opened } } }
        : entry)));
    case 'camera':
      return { ...state, camera: action.camera };
    case 'hold':
      return state.holding === action.holding ? state : { ...state, holding: action.holding };
    case 'lock':
      return { ...state, locked: action.locked, holding: false };
    case 'overlay':
      return { ...state, overlay: action.overlay };
    case 'demand':
      return { ...state, gen: action.gen };
    case 'drawn':
      return { ...state, drawnGen: action.gen, frame: { width: action.width, height: action.height } };
    case 'focus':
      return { ...state, focus: action.focus };
    case 'focus-id':
      return state.focus && state.focus.id === null ? { ...state, focus: { ...state.focus, id: action.id } } : state;
    case 'focus-confirmed':
      return state.focus?.id === action.id ? { ...state, focus: { ...state.focus, confirmed: true } } : state;
    case 'focus-lost':
      return state.focus?.id === action.id ? { ...state, focus: null } : state;
    case 'toast':
      return { ...state, toast: { text: action.text, n: (state.toast?.n ?? 0) + 1 } };
    case 'flash':
      return { ...state, flash: state.flash + 1 };
    case 'preview':
      // The photo drawer never outlives the photo it was opened for.
      return { ...state, preview: action.photo_id, detailsOpen: false };
    case 'menu':
      return { ...state, menuOpen: action.open };
    case 'details':
      return { ...state, detailsOpen: action.open };
    case 'props':
      return { ...state, propsOpen: action.open };
  }
}

export const pad = (n: number) => String(n).padStart(2, '0');

/** Both first answers are in: the connecting overlay leaves and the stage takes presses (design §1). */
export const connected = (s: PhoneState) => s.hello !== null && s.view !== undefined;

/** The template shot the Mac says is current, if it is one. */
export function currentShot(view: PhoneSession | null | undefined): PhoneShot | null {
  if (!view || view.current?.kind !== 'shot') return null;
  const id = view.current.container_id;
  return view.shots.find(shot => shot.container_id === id) ?? null;
}

/** Free shot: a session is open and no template shot is current (after the last shot, or no template at all). */
export const inFreeShot = (view: PhoneSession | null | undefined) => !!view && currentShot(view) === null;

/**
 * The person sees Live: hold, lock, or Free shot (there is no template to show, so live is the
 * picture; the design's "FREE SHOT · LIVE"). This is the demand's `live` (MC-LV2).
 */
export const wantsLive = (s: PhoneState) => s.holding || s.locked || inFreeShot(s.view);
/** PH7: the live layer shows only once a frame of the current generation is drawn (never an old picture as live). */
export const liveShown = (s: PhoneState) => wantsLive(s) && s.drawnGen !== null && s.drawnGen === s.gen;

/** A ratio the Mac leaves open (`null`: the camera's own shape) is the live frame's. */
export function frameAspect(s: PhoneState): number {
  return s.frame && s.frame.height > 0 ? s.frame.width / s.frame.height : SENSOR_ASPECT;
}

/** The main viewport's aspect ratio. */
export function stageRatio(s: PhoneState): number {
  const shot = currentShot(s.view);
  if (!shot) return FREE_RATIO;
  return shot.ratio ?? frameAspect(s);
}

/** 10J §Status: what the camera notice says while the person asks for Live and the camera cannot give it (CR5 NH1). */
export function cameraNotice(s: PhoneState): string | null {
  if (!wantsLive(s) || !s.camera) return null;
  if (s.camera.status === 'busy') return TEXT.cameraBusy;
  if (s.camera.status !== 'connected') return TEXT.cameraNotConnected;
  if (s.camera.live === 'unavailable') return TEXT.liveUnavailable;
  return null;
}

/** Design §2 mode pill. */
export function modeLabel(s: PhoneState): string {
  if (inFreeShot(s.view)) return s.locked ? 'FREE SHOT · LOCKED' : 'FREE SHOT · LIVE';
  return s.locked ? 'LIVE · LOCKED' : s.holding ? 'LIVE' : 'TEMPLATE';
}

/** The exposure readout on live (read-only from the camera). */
export function exposureText(camera: CameraMessage | null): string | null {
  const e = camera?.exposure;
  return e ? `${e.shutter} · ${e.aperture} · ${e.iso}` : null;
}

/** The control bar's next step: `done` = Done (CR23 PS7: the `finish` action instead of a shot choice). */
export type NextStep = { enabled: boolean; label: 'Next shot' | 'Free shot' | 'Done'; container_id: number | null; done?: true };

/**
 * The control bar's Next: the next template shot after the current one in shooting order that is
 * not taken (PL2's `taken`: no photo and none on its way, so the Mac never refuses it as filled),
 * and Free shot after the last (then the label says so). Off in Free shot.
 * CR23 PS7: with the `sessions` feature (`sessions`), Done when the session has a template with at least one shot and
 * every shot is taken in what is shown (a shot a pending capture is taking counts only after its `exposed` report:
 * `taking` is never in `taken`).
 */
export function nextStep(view: PhoneSession | null | undefined, sessions = false): NextStep {
  if (sessions && view && view.templated && view.shots.length > 0) {
    const takenSet = taken(view);
    if (view.shots.every(candidate => takenSet.has(candidate.container_id))) return { enabled: true, label: 'Done', container_id: null, done: true };
  }
  const shot = currentShot(view);
  if (!view || !shot) return { enabled: false, label: 'Next shot', container_id: null };
  const takenSet = taken(view);
  const after = view.shots.slice(view.shots.indexOf(shot) + 1).find(candidate => !takenSet.has(candidate.container_id));
  return after ? { enabled: true, label: 'Next shot', container_id: after.container_id } : { enabled: true, label: 'Free shot', container_id: null };
}

/** Every photo the session view lists. */
export function photoIds(view: PhoneSession): number[] {
  return [...view.shots.flatMap(shot => (shot.photo ? [shot.photo.photo_id] : [])), ...view.extras.map(i => i.photo_id), ...view.condition.map(i => i.photo_id)];
}

/** The Main position of extra `index` (extras follow the template's containers). */
export const extraPosition = (view: PhoneSession, index: number) => view.shots.length + index + 1;

/** The capture toast for a photo, by where the Mac placed it (10J: reconciled with the camera, C3). */
export function landedToast(view: PhoneSession, photo_id: number): string | null {
  const shot = view.shots.find(candidate => candidate.photo?.photo_id === photo_id);
  if (shot) return `Shot ${pad(shot.final_no)} captured`;
  if (view.condition.some(image => image.photo_id === photo_id)) return TEXT.conditionAdded;
  const extra = view.extras.findIndex(image => image.photo_id === photo_id);
  return extra >= 0 ? `Extra image ${pad(extraPosition(view, extra))} added` : null;
}

/** One tile of the shot dock (design §3), in the dock's order. */
export type DockTile =
  | { key: string; kind: 'shot'; shot: PhoneShot; tag: string; label: string; current: boolean }
  | { key: string; kind: 'extra'; image: PhoneImage; tag: string; label: string; current: false }
  | { key: 'free'; kind: 'free'; tag: ''; label: string; current: boolean }
  | { key: string; kind: 'condition'; image: PhoneImage; tag: string; label: string; current: false }
  /** LV-D21 (1): a photo on its way to the end of a group (PH6b); it has no number yet. CR14 QP3, QP7: its picture. */
  | { key: string; kind: 'incoming'; group: 'extra' | 'condition'; tag: ''; label: string; current: false; quick: WaitingPicture | null };

/** master_plan_live §6 (v1.3): what a group's waiting tile is called. */
export const INCOMING_LABEL = 'Photo on its way';

/**
 * The dock's tiles: template shots in shooting order with their final numbers (card LV5), extra
 * Main images (tag = Main position) and the photos on their way to them, the Free shot tile, then
 * the Condition images (C1…) and the photos on their way to those.
 *
 * LV-D21 (2): a tile follows its photo. Its key is `p<photo_id>` wherever the photo stands (a
 * template shot included), so a photo that moves keeps its element and its picture; an empty shot
 * is `s<container_id>`, the Free shot `free`, a waiting tile `w<group><n>`.
 */
export function dockTiles(view: PhoneSession): DockTile[] {
  const now = currentShot(view);
  const incoming = (group: 'extra' | 'condition', count: number) => Array.from({ length: count }, (_, index): DockTile => ({
    key: `w${group}${index + 1}`, kind: 'incoming', group, tag: '', label: INCOMING_LABEL, current: false,
    quick: view.incoming_quick?.[group === 'extra' ? 'extras' : 'condition'][index] ?? null,
  }));
  return [
    ...view.shots.map((shot): DockTile => ({
      key: shot.photo ? `p${shot.photo.photo_id}` : `s${shot.container_id}`, kind: 'shot', shot, tag: pad(shot.final_no), label: `${pad(shot.final_no)} · ${shot.name}`, current: shot === now,
    })),
    ...view.extras.map((image, index): DockTile => ({
      key: `p${image.photo_id}`, kind: 'extra', image, tag: pad(extraPosition(view, index)), label: `${pad(extraPosition(view, index))} · Extra image`, current: false,
    })),
    ...incoming('extra', view.incoming.extras),
    { key: 'free', kind: 'free', tag: '', label: 'Free shot · no template', current: now === null },
    ...view.condition.map((image, index): DockTile => ({
      key: `p${image.photo_id}`, kind: 'condition', image, tag: `C${index + 1}`, label: `Condition ${pad(index + 1)}`, current: false,
    })),
    ...incoming('condition', view.incoming.condition),
  ];
}

/** The image a dock tile shows, if it has one. */
export const tileImage = (tile: DockTile): PhoneImage | null => (tile.kind === 'shot' ? tile.shot.photo : tile.kind === 'extra' || tile.kind === 'condition' ? tile.image : null);

/**
 * LV-D21 (1): the tile stands for a photo on its way (a template shot the camera has fired for, or
 * a group's waiting tile). It shows the loading cue and takes no tap, lift or drop (plan point P2).
 */
/** CR19 AX2: a shot waits while a reported shutter is on its way (`incoming`) or the phone's capture is `taking` it. */
export const isWaiting = (tile: DockTile): boolean =>
  tile.kind === 'incoming' || (tile.kind === 'shot' && tile.shot.photo === null && (tile.shot.incoming || tile.shot.taking === true));

/** CR14 QP3, QP7: the picture a waiting tile shows under the sweep (`null`: the sweep alone). */
export function waitingPicture(tile: DockTile): WaitingPicture | null {
  if (tile.kind === 'incoming') return tile.quick;
  return tile.kind === 'shot' && isWaiting(tile) ? tile.shot.quick ?? null : null;
}

/** CR16 QF3: a quick picture of the Mac's with the framing held on it. */
export type FramedQuick = QuickRef & { composition: PhoneComposition };

/**
 * CR16 QF7: the quick picture a waiting tile can be reframed on: the Mac's (not the phone's own frame) and with its
 * framing (`null`: none, the tile takes no tap, PH6b).
 */
export function framedQuick(tile: DockTile): FramedQuick | null {
  const picture = waitingPicture(tile);
  if (!picture || 'local' in picture || !picture.composition) return null;
  return { ...picture, composition: picture.composition };
}

/** What an open preview shows: a template shot's photo, an extra Main image, or a Condition image. */
export type PreviewSubject =
  | { kind: 'shot'; image: PhoneImage; shot: PhoneShot }
  | { kind: 'extra'; image: PhoneImage; position: number }
  | { kind: 'condition'; image: PhoneImage; position: number };

/** Where the photo is now in the Mac's session (`null`: it is no longer there). */
export function previewSubject(view: PhoneSession | null | undefined, photo_id: number | null): PreviewSubject | null {
  if (!view || photo_id === null) return null;
  const shot = view.shots.find(candidate => candidate.photo?.photo_id === photo_id);
  if (shot?.photo) return { kind: 'shot', image: shot.photo, shot };
  const extra = view.extras.findIndex(image => image.photo_id === photo_id);
  if (extra >= 0) return { kind: 'extra', image: view.extras[extra], position: extraPosition(view, extra) };
  const condition = view.condition.findIndex(image => image.photo_id === photo_id);
  return condition >= 0 ? { kind: 'condition', image: view.condition[condition], position: condition + 1 } : null;
}

/**
 * What a previewed photo is (design §4's header; since LV-D21 (4) the Preview's name and the photo
 * drawer's heading): kicker, title and the ratio chip. A split composition is two squares (ratio 2).
 */
export function previewHeader(subject: PreviewSubject, ratio: number): { kicker: string; title: string; chip: string } {
  const split = subject.kind === 'shot' ? subject.shot.split : subject.image.ratio === 2;
  const chip = ratioLabel(ratio, split);
  if (subject.kind === 'shot') return { kicker: `SHOT ${pad(subject.shot.final_no)} · CAPTURED`, title: subject.shot.name, chip };
  if (subject.kind === 'extra') return { kicker: `IMAGE ${pad(subject.position)} · EXTRA`, title: 'Extra image', chip };
  return { kicker: `CONDITION ${pad(subject.position)}`, title: 'Condition image', chip };
}

/**
 * PH6c: an image's composition as the Mac's composition geometry takes it (its values and the full
 * frame they are measured in), or `null` for a picture that is shown as it is.
 */
export function composedOf(image: PhoneImage): { values: CompositionValues; frame: Frame; perspective: PhoneComposition['perspective'] } | null {
  const c = image.composition;
  if (!c) return null;
  return {
    values: { kind: c.kind, shape: c.shape, orientation: c.orientation, quarter_turns: c.quarter_turns, flip: c.flip, straighten: c.straighten, rect: c.rect },
    frame: c.frame,
    // NE17 (MC-ND13 §5): drawn through its perspective (the frame is then the perspective frame).
    perspective: c.perspective ?? null,
  };
}

/**
 * The preview image's aspect ratio: a composed photo's is its frame's (10D §The result is shown);
 * else its own composition's shape; a split shot is 2; an open one the live frame's.
 */
export function previewRatio(s: PhoneState, subject: PreviewSubject): number {
  const composed = composedOf(subject.image);
  if (composed) return composedLayout(composed.values, composed.frame).ratioValue;
  if (subject.kind === 'shot' && subject.shot.split) return 2;
  return subject.image.ratio ?? (subject.kind === 'shot' ? subject.shot.ratio : null) ?? frameAspect(s);
}

/** The Item drawer's rows (LV-D17, design §6). "Article number" only for an item that has a barcode. */
export function itemRows(s: PhoneState, view: PhoneSession): { label: string; value: string }[] {
  const shot = currentShot(view);
  const ratio = ratioLabel(stageRatio(s), shot?.split ?? false);
  return [
    { label: 'SKU', value: view.item.sku },
    ...(view.item.article_number !== null ? [{ label: 'Article number', value: view.item.article_number }] : []),
    { label: 'Current shot', value: shot ? `${pad(shot.final_no)}/${pad(view.shots.length)} · ${ratio}` : `FREE SHOT · ${ratio}` },
    { label: 'Angle', value: shot?.name ?? '' },
    // CR8 RU7, CR10 RU7 amended (10G §12 rule 1): the set in use, or the Original.
    ...(view.templated ? [{ label: 'Set', value: view.rule ?? 'Original' }] : []),
    { label: 'Images', value: `${view.counts.main} main · ${view.counts.condition} condition` },
  ];
}
