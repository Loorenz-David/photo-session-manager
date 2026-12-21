import { useCallback, useEffect, useReducer, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import type { OverlayKind } from '@/features/compose/useComposePrefs';
import {
  ApiError, capture, classifyPhoto, deletePhoto, exposureCompositionReset, exposureCompositionSave, type FieldView, finishSession, focus, focusClear, forgetToken, hello, leaveSession, movePhoto,
  openSession, type PhoneComposition, type PhoneImage, type PhoneSession, plateArm, plateCancel, quickUrl, resetComposition, retake, saveComposition, type SessionRow, setCurrent, setField, type StartFrom,
  type Started, startSession, takeToken, Unpaired,
} from './api';
import { type Drop, nextPhoto, type SwipeAction } from './arrange';
import { ConfirmSheet } from './components/ConfirmSheet';
import { ConnectingOverlay } from './components/ConnectingOverlay';
import { ControlBar } from './components/ControlBar';
import { Dock } from './components/Dock';
import { FullscreenButton } from './components/FullscreenButton';
import { ItemDrawer } from './components/ItemDrawer';
import type { LiveCanvasHandle } from './components/LiveCanvas';
import { PhotoDrawer } from './components/PhotoDrawer';
import { Preview } from './components/Preview';
import { type CloseTo, PropertiesPage } from './components/PropertiesPage';
import { ReframeEditor, type ReframeResult } from './components/ReframeEditor';
import { SessionsScreen } from './components/SessionsScreen';
import { Stage } from './components/Stage';
import { StartStep } from './components/StartStep';
import { Toast } from './components/Toast';
import { isRotated, type Point } from './geometry';
import { buzz, DRAG, HAPTIC } from './gestures';
import { type CaptureMessage, type FocusMessage, PhoneSocket, type ServerMessage } from './socket';
import { isSessionAction, type PendingAction, type PhoneAction, predict, type SessionAction, shownOf, STARTING } from './predict';
import { keepMeasuring, keepTape, measuringSessionChanged, publishPhoneShown, readPhoneSession } from './query';
import { targetOf, targetSku, ViewCache } from './sessions';
import { SessionSync, type SyncView } from './sync';
import { nextToSend, requestIds } from '@/lib/instant/lane';
import {
  connected, type DockTile, type FramedQuick, initialState, itemRows, landedToast, LIVE_GUIDES_KEY, liveShown, nextStep, type NextStep, pad, photoIds, previewHeader, previewRatio, previewSubject, QUICK_LOCAL_MS, readGuides,
  readSimpleView, reduce, refusalNotice, sessionRefusalNotice, stageRatio, TEXT, tileImage, wantsLive, writeGuides, writeSimpleView,
} from './state';

/** CR23 PS2: the dock of a session the phone is going to before any view of it: empty, with the loading sweep (SW). */
function DockSkeleton() {
  return <div className="ph-dock-strip" data-testid="dock-skeleton">
    <div className="ph-dock-scroller">
      <div className="ph-dock-row">
        {[0, 1, 2].map(index => <div key={index} className="ph-dock-tile"><div className="ph-photo-wait" /></div>)}
      </div>
    </div>
  </div>;
}

/** While the Mac does not answer the first two requests they are asked again this often. */
const RETRY_MS = 2000;
/** PL5 (c): an action without an HTTP answer is sent again this long after, while the socket is open. */
const RESEND_MS = 1000;

/**
 * PL4: this page's request ids, `<page>-<n>`: 8 base-36 characters drawn at page load (no
 * secure-context API, card LV3), then a count from 1.
 */
const nextRequestId = requestIds();

/** The action's request, with its request id (RQ1); `at` is when it starts (the phone's clock). */
function post(token: string, action: PhoneAction, id: string, at: number) {
  switch (action.kind) {
    case 'current': return setCurrent(token, action.session_id, action.container_id, id);
    case 'retake': return retake(token, action.session_id, action.container_id, id);
    case 'move': return movePhoto(token, action.photo_id, action.session_id, action.target, id);
    case 'classify': return classifyPhoto(token, action.photo_id, action.session_id, action.to, id);
    case 'delete': return deletePhoto(token, action.photo_id, action.session_id, id);
    case 'composition': return saveComposition(token, action.photo_id, action.session_id, action.revision, action.values, id, action.made_on);
    case 'composition_reset': return resetComposition(token, action.photo_id, action.session_id, action.revision, id);
    case 'compose_quick': return exposureCompositionSave(token, action.exposure_id, action.session_id, action.revision, action.values, id);
    case 'compose_quick_reset': return exposureCompositionReset(token, action.exposure_id, action.session_id, action.revision, id);
    case 'capture': {
      // CR15 SF5, SF6: the shot it names, the press in the Mac's clock, and the wait from the press to this request.
      const shot = action.shot ?? { container_id: null };
      const wait = Math.max(0, at - (action.pressed_at ?? at));
      return capture(token, action.session_id, shot, action.tapped_at ?? null, wait, id);
    }
    // CR23 SX5, SX6: the session actions (on the one lane, PS3).
    case 'open': return openSession(token, action.session_id, id);
    case 'leave': return leaveSession(token, action.session_id, id);
    case 'finish': return finishSession(token, action.session_id, id);
    // CR24 SX9, SX10: starting a session and the set fields (on the one lane, PS3).
    case 'start': return startSession(token, action.from, id);
    case 'field': return setField(token, action.session_id, action.key, action.value, id);
  }
}

/** CR24 PS10: the set-fields step of a session started and not opened (the item's SKU and title, its set fields). */
type StepState = { session_id: number; sku: string; title: string; fields: FieldView[]; set_in_use: string | null };

/**
 * The Shoot Companion (book 10J §The phone design): the phone follows the Mac's active session
 * (LV-D18). PH7: the token comes from the QR code's link once and stays on the phone; a phone the
 * Mac no longer knows is told to pair again.
 */
export function PhoneApp() {
  const [token] = useState(takeToken);
  const [removed, setRemoved] = useState(false);
  const onRemoved = useCallback(() => {
    forgetToken();
    setRemoved(true);
  }, []);
  if (removed) return <p className="ph-pairing">{TEXT.removed}</p>;
  if (!token) return <p className="ph-pairing">{TEXT.notPaired}</p>;
  return <Companion token={token} onRemoved={onRemoved} />;
}

function Companion({ token, onRemoved }: { token: string; onRemoved: () => void }) {
  const [state, dispatch] = useReducer(reduce, initialState);
  const canvas = useRef<LiveCanvasHandle>(null);
  const socket = useRef<PhoneSocket | null>(null);
  const isConnected = connected(state);
  // CR31 QC9 (c), QC5: the shown session (the reducer's fold of the Mac's view and the pending actions) is written to
  // the phone's client at each change and read from there (the same object), so the client holds what the screen shows.
  const view = publishPhoneShown(state.view) ?? null;
  const toast = useCallback((text: string) => dispatch({ type: 'toast', text }), []);

  // Capture feedback is reconciled with the camera (10J, C3: an acknowledgement is not an
  // exposure, an exposure is not a file): the toast names where the new photo is (PL1: read from the
  // view shown). The photos seen in a session are only ever added to, so a photo the person's
  // pending action took out and a refusal put back is never taken for a new one.
  // CR14 QP7: `mine` maps a capture the Mac accepted to the request id of its pending action; `early` keeps a report
  // that overtook the answer to the capture request.
  const captures = useRef({ mine: new Map<string, string>(), early: new Map<string, CaptureMessage>(), exposed: 0, session: null as number | null, known: new Set<number>() });
  const reconcile = useCallback((next: PhoneSession | null) => {
    const c = captures.current;
    const ids = next ? photoIds(next) : [];
    const same = next !== null && next.id === c.session;
    if (same) {
      for (const id of ids) {
        if (c.exposed === 0) break;
        if (c.known.has(id)) continue;
        c.exposed -= 1;
        const text = landedToast(next, id);
        if (text) toast(text);
      }
    } else c.exposed = 0;
    c.session = next?.id ?? null;
    c.known = same ? new Set([...c.known, ...ids]) : new Set(ids);
  }, [toast]);
  useEffect(() => {
    if (state.view !== undefined) reconcile(state.view);
  }, [state.view, reconcile]);

  // SY3: the session is only ever a view of the Mac's no older than the one shown (its revision); a
  // `session` message the phone already shows starts nothing, several during a read cost one more,
  // and the phone's own actions are answered with the new session. PL1: the reducer keeps it as
  // `mac` and shows it with the pending actions applied.
  const applyView = useRef<(view: SyncView) => void>(() => undefined);
  applyView.current = view => dispatch({ type: 'view', view: view.session, rev: view.rev });
  const readFailed = useRef<(error: unknown) => void>(() => undefined);
  readFailed.current = error => {
    if (error instanceof Unpaired) onRemoved();
  };
  const syncRef = useRef<SessionSync | null>(null);
  if (syncRef.current === null) {
    syncRef.current = new SessionSync({
      // CR31 QC9 (a): a `fetchQuery` of `pk.session()` under the revision rule (QC4).
      read: () => readPhoneSession(token),
      apply: view => applyView.current(view),
      failed: error => readFailed.current(error),
    });
  }
  const sync = syncRef.current;
  const readSession = useCallback(() => sync.read(), [sync]);

  // ---- PL4, PL5: the send queue ----
  // Every action is shown at once (`pending-add`) and goes to the Mac in order, one at a time, with
  // its request id: the next is sent when the one before has its answer or has left `pending`. Just
  // before it is sent it is predicted again on the view without it (refused → it leaves unsent, with
  // the notice). Its ends: (a) answered → it stays shown until the Mac's view includes it (the
  // reducer); (b) refused → it leaves with what was stacked on it, the notice, one read; (c) no HTTP
  // answer → it stays, unsent, and is sent again with the same id at the next socket open (once the
  // Mac's `hello` names the same start) or 1 s later while the socket is open; (d) 8 s after its
  // first send without an answer → it leaves with what was stacked on it, one read, no notice;
  // (e) a socket open whose `hello.boot` is another start → every action not yet answered leaves.
  const latest = useRef(state);
  latest.current = state;
  /** The request id being sent now. */
  const inFlight = useRef<string | null>(null);
  /** (c): the head action had no HTTP answer and waits for the socket's open or the resend timer. */
  const waiting = useRef(false);
  const resend = useRef<ReturnType<typeof setTimeout> | null>(null);
  /** (d): each action's 8 s bound from its first send. */
  const bounds = useRef(new Map<string, ReturnType<typeof setTimeout>>());
  /** RQ4: the `boot` of the last `hello` (`null` before the first). */
  const lastBoot = useRef<{ boot: string | undefined } | null>(null);
  /** Re-renders so the queue looks again with the reducer's state (never from a stale one). */
  const [turn, setTurn] = useState(0);
  const nextTurn = useCallback(() => setTurn(n => n + 1), []);
  const notice = useCallback((code: string) => toast(refusalNotice(code)), [toast]);
  const isPending = (id: string) => latest.current.pending.some(entry => entry.request_id === id);
  const clearBound = (id: string) => {
    const bound = bounds.current.get(id);
    if (bound !== undefined) clearTimeout(bound);
    bounds.current.delete(id);
  };
  const stopWaiting = () => {
    waiting.current = false;
    if (resend.current) clearTimeout(resend.current);
    resend.current = null;
  };
  useEffect(() => () => {
    bounds.current.forEach(bound => clearTimeout(bound));
    if (resend.current) clearTimeout(resend.current);
  }, []);

  const send = useRef<(entry: PendingAction) => Promise<void>>(async () => undefined);
  send.current = async entry => {
    const id = entry.request_id;
    if (entry.action.kind !== 'capture') inFlight.current = id;
    const at = Date.now();
    dispatch({ type: 'pending-sent', request_id: id, at });
    if (!bounds.current.has(id)) {
      bounds.current.set(id, setTimeout(() => {
        // (d) No answer in time: it leaves with what was stacked on it, and the Mac is asked what is true.
        bounds.current.delete(id);
        const now = latest.current.pending.find(candidate => candidate.request_id === id);
        if (!now || now.answered_rev !== null) return;
        if (inFlight.current === id) inFlight.current = null;
        stopWaiting();
        // CR19 AX3 (c): a capture with no report in its bound: the camera did not take the picture (PL5 (d) v11).
        if (now.action.kind === 'capture') toast(TEXT.notTaken);
        dispatch({ type: 'pending-drop', request_id: id });
        sync.refresh();
      }, DRAG.pendingMs));
    }
    const lane = entry.action.kind === 'capture';
    try {
      await sync.act(() => post(token, entry.action, id, at), answer => {
        // CR14 QP7: the Mac accepted a capture: it stays shown (and its 8 s bound runs) until the camera's report.
        const captureId = lane ? (answer as { capture_id?: string }).capture_id : undefined;
        if (captureId !== undefined) return accepted.current(id, captureId);
        clearBound(id);
        // CR24 PS9, PS10: a start's answer moves the target (or shows the step); a field's replaces the set in use.
        sessionAnswer.current(entry, answer);
        if (isPending(id)) dispatch({ type: 'pending-answered', request_id: id, rev: answer.rev ?? null });
      }, { sessionless: lane });
      if (inFlight.current === id) inFlight.current = null;
    } catch (error) {
      if (inFlight.current === id) inFlight.current = null;
      if (error instanceof Unpaired) return onRemoved();
      if (!(error instanceof ApiError)) {
        // (c) The request got no HTTP answer: it stays shown and is sent again with the same id.
        if (isPending(id)) {
          dispatch({ type: 'pending-unsent', request_id: id });
          if (lane) {
            // CR15 SF6: a capture waits beside the queue, never in it.
            captureWaiting.current.add(id);
            if (socket.current?.open) {
              setTimeout(() => {
                if (!socket.current?.open) return;
                captureWaiting.current.delete(id);
                nextTurn();
              }, RESEND_MS);
            }
            return nextTurn();
          }
          waiting.current = true;
          if (socket.current?.open) {
            resend.current = setTimeout(() => {
              resend.current = null;
              if (!socket.current?.open) return;
              waiting.current = false;
              nextTurn();
            }, RESEND_MS);
          }
        }
        return nextTurn();
      }
      clearBound(id);
      if (isPending(id) && isSessionAction(entry.action)) {
        // CR23 PS4: a refused session action leaves with every later session action; one read; the notice for its code.
        dispatch({ type: 'pending-drop-session-actions', request_id: id });
        toast(sessionRefusalNotice(error.code));
        sync.refresh();
      } else if (isPending(id)) {
        // (b) Refused: it leaves, and so does what was stacked on it; the person is told why. CR15 PL5 (b) v9: a shot
        // choice refused `shot_filled` whose shot a later pending capture names says nothing (the capture carries it).
        const carried = error.code === 'shot_filled' && entry.action.kind === 'current' && carriedByCapture(entry.action.container_id);
        if (error.code === 'session_changed') dispatch({ type: 'pending-drop-session', session_id: entry.action.session_id });
        else dispatch({ type: 'pending-drop', request_id: id });
        if (!carried) notice(error.code);
        sync.refresh();
      }
    }
    nextTurn();
  };
  /** CR15 PL5 (b) v9: a capture still pending names shot `container_id`. */
  const carriedByCapture = (container_id: number | null) => latest.current.pending.some(entry =>
    entry.action.kind === 'capture' && entry.action.shot !== undefined && entry.action.shot.container_id === container_id);
  /** CR15 SF6: the captures sent now (beside the queue), and those waiting to be sent again after no HTTP answer. */
  const captureSending = useRef(new Set<string>());
  const captureWaiting = useRef(new Set<string>());
  const sendCapture = (entry: PendingAction) => {
    const id = entry.request_id;
    if (captureSending.current.has(id)) return;
    captureSending.current.add(id);
    void send.current(entry).finally(() => captureSending.current.delete(id));
  };
  useEffect(() => {
    const { mac, pending } = latest.current;
    // CR15 SF6: a capture is sent at once, outside the one-at-a-time order (also again, with its id, after no answer).
    for (const entry of pending) {
      if (entry.action.kind === 'capture' && !entry.sent && entry.answered_rev === null && entry.awaiting === undefined
        && !captureWaiting.current.has(entry.request_id)) sendCapture(entry);
    }
    if (inFlight.current !== null || waiting.current) return;
    // A capture is not in this order; one the Mac accepted is not sent again: it waits for the camera's report (QP7).
    // CR22: the shared lane's rule picks the next one (`lib/instant/lane.ts::nextToSend`).
    const index = nextToSend(pending, entry => entry.awaiting !== undefined || entry.action.kind === 'capture');
    if (index < 0) return;
    const entry = pending[index];
    if (isSessionAction(entry.action)) {
      // CR23 PS3: not predicted on what is shown (only on the target), and not sent while a capture of the session it
      // leaves is pending (accepted, its `exposed` report not in), so that photo is filed to its session.
      const leaving = targetOf(mac?.id ?? null, pending.slice(0, index));
      if (pending.some(other => other.action.kind === 'capture' && other.answered_rev === null && other.action.session_id === leaving)) return;
      void send.current(entry);
      return;
    }
    const before = shownOf(mac, pending.slice(0, index));
    const check = before ? predict(before, entry.action) : { refused: 'session_changed' };
    if ('refused' in check) {
      dispatch({ type: 'pending-drop', request_id: entry.request_id });
      notice(check.refused);
      return;
    }
    void send.current(entry);
  }, [state.mac, state.pending, turn, notice]);

  /**
   * PL1, PL4: the person made `action`: shown at once by the Mac's rules and queued for the Mac. One
   * the prediction refuses on what is shown is not made; its notice says why. True when made.
   */
  const act = (action: PhoneAction): boolean => {
    const shown = latest.current.view;
    const check = shown ? predict(shown, action) : { refused: 'session_changed' };
    if ('refused' in check) {
      notice(check.refused);
      return false;
    }
    dispatch({ type: 'pending-add', entry: { request_id: nextRequestId(), action, sent: false, first_sent_at: null, answered_rev: null } });
    return true;
  };

  /**
   * CR24 PS9, PS10: what a `start` or a `field` answer changes: a start is marked with its session (the target follows,
   * PS2) and, when the Mac did not open it, the set-fields step shows; a field's answer is the field and the set in use.
   */
  const [step, setStep] = useState<StepState | null>(null);
  const sessionAnswer = useRef<(entry: PendingAction, answer: unknown) => void>(() => undefined);
  sessionAnswer.current = (entry, answer) => {
    const action = entry.action;
    if (action.kind === 'start') {
      const started = answer as Started;
      dispatch({ type: 'pending-started', request_id: entry.request_id, session_id: started.session_id, opened: started.opened });
      if (!started.opened) setStep({ session_id: started.session_id, sku: action.sku, title: action.title, fields: started.fields ?? [], set_in_use: started.set_in_use ?? null });
    } else if (action.kind === 'field') {
      const set = answer as { field?: FieldView; set_in_use?: string | null };
      setStep(now => (now === null || now.session_id !== action.session_id ? now : {
        ...now,
        fields: set.field ? now.fields.map(field => (field.key === set.field!.key ? set.field! : field)) : now.fields,
        set_in_use: set.set_in_use ?? null,
      }));
    }
  };

  /** CR23 PS3: a session action: shown at once (the target, PS2) and queued on the one lane, after what was made before. */
  const actSession = (action: SessionAction) => {
    dispatch({ type: 'pending-add', entry: { request_id: nextRequestId(), action, sent: false, first_sent_at: null, answered_rev: null } });
  };

  /** RQ4, PL5 (c), (e): at each socket open the Mac's start is asked again. */
  const opened = useRef<() => Promise<void>>(async () => undefined);
  opened.current = async () => {
    let boot: string | undefined;
    try {
      boot = (await hello(token)).boot;
    } catch (error) {
      if (error instanceof Unpaired) onRemoved();
      return;
    }
    if (lastBoot.current !== null && lastBoot.current.boot !== boot) {
      // (e) Another start of the Mac: it forgot its request ids, so nothing unanswered is sent again.
      inFlight.current = null;
      dispatch({ type: 'pending-drop-unanswered' });
    }
    lastBoot.current = { boot };
    stopWaiting();
    captureWaiting.current.clear();
    nextTurn();
  };

  /** A request the Mac refused: its code decides what the person is told (master_plan_live §6). */
  const refused = useCallback((error: unknown, otherwise: string) => {
    if (error instanceof Unpaired) return onRemoved();
    const code = error instanceof ApiError ? error.code : '';
    if (code === 'session_changed') {
      toast(TEXT.sessionChanged);
      sync.refresh();
    } else if (code === 'camera_not_connected') toast(TEXT.cameraNotConnected);
    else {
      toast(otherwise);
      sync.refresh();
    }
  }, [onRemoved, sync, toast]);

  /**
   * CR14 QP7 ends of a pending capture, on the camera's report: (a) `exposed` with `rev` r → answered at r (it stays
   * shown until the Mac's view holds r; without `rev` it leaves at the next view, PL5 (a)); CR19 AX3: from then on the
   * shot moves on (`shownOf` folds it with `predict`); (b) `failed` → it leaves with what was stacked on it, "The camera
   * did not take the picture" and one read. (c) is PL5 (d)'s 8 s bound (the same notice for a capture).
   */
  const captureReport = (message: CaptureMessage) => {
    const c = captures.current;
    if (message.state === 'acknowledged') return;
    const requestId = c.mine.get(message.capture_id);
    c.mine.delete(message.capture_id);
    if (requestId !== undefined) clearBound(requestId);
    const still = requestId !== undefined && isPending(requestId);
    if (message.state === 'exposed') {
      c.exposed += 1;
      if (still) dispatch({ type: 'pending-answered', request_id: requestId, rev: message.rev ?? null });
      return;
    }
    toast(TEXT.notTaken);
    if (still) {
      dispatch({ type: 'pending-drop', request_id: requestId });
      sync.refresh();
    }
  };
  /** The Mac accepted capture `captureId` for the pending action `id` (its report may already be here). */
  const accepted = useRef<(id: string, captureId: string) => void>(() => undefined);
  accepted.current = (id, captureId) => {
    const c = captures.current;
    const early = c.early.get(captureId);
    c.early.clear();
    c.mine.set(captureId, id);
    if (isPending(id)) dispatch({ type: 'pending-accepted', request_id: id, capture_id: captureId });
    if (early) captureReport(early);
  };

  // The camera's answer to a tap (LV-D14): the marker is confirmed, or taken away with the reason.
  const focusAsked = useRef<{ id: string | null; early: FocusMessage[] }>({ id: null, early: [] });
  const focusReport = useCallback((message: FocusMessage) => {
    if (message.outcome === 'focused') return dispatch({ type: 'focus-confirmed', id: message.focus_id });
    if (message.outcome === 'superseded') return;
    dispatch({ type: 'focus-lost', id: message.focus_id });
    if (message.outcome !== 'refused') toast(TEXT.couldNotFocus);
    else toast(message.reason === 'focus_area_not_movable' ? TEXT.focusAreaNotMovable : message.reason === 'not_connected' ? TEXT.cameraNotConnected : TEXT.couldNotFocus);
  }, [toast]);

  /** CR23 PS5: the highest `rev` a `session` message told, and the count of new ones (the Sessions screen reads per one). */
  const seenRev = useRef(-Infinity);
  const [sessionsStamp, setSessionsStamp] = useState(0);
  /** MT4 (MC-MT11): the socket's opens, counted; the measuring page reads the run and the tape again at each. */
  const [socketOpens, setSocketOpens] = useState(0);

  const onMessage = useRef<(message: ServerMessage) => void>(() => undefined);
  onMessage.current = message => {
    if (message.type === 'session') {
      // CR23 PS5: a `rev` not seen before reads the Sessions screen's list once more (while it shows).
      const known = Math.max(seenRev.current, latest.current.macRev ?? -Infinity);
      if (message.rev === undefined || message.rev > known) setSessionsStamp(n => n + 1);
      if (message.rev !== undefined) seenRev.current = Math.max(seenRev.current, message.rev);
      sync.message(message.rev);
      // MT4: a change of the session (a write on the Mac) reads the measuring page's Properties again while it shows them.
      measuringSessionChanged(message.session_id);
    }
    // MT4 (MC-MT11, MC-MT5): the whole run snapshot (kept under the highest `rev`) and the tape's whole state.
    else if (message.type === 'measuring') {
      const { type: _type, ...snapshot } = message;
      keepMeasuring(snapshot);
    } else if (message.type === 'tape') {
      const { type: _type, ...tape } = message;
      keepTape(tape);
    }
    else if (message.type === 'camera') dispatch({ type: 'camera', camera: message });
    else if (message.type === 'capture') {
      // The report can overtake the answer to the capture request itself.
      if (captures.current.mine.has(message.capture_id)) captureReport(message);
      else captures.current.early.set(message.capture_id, message);
    } else if (message.type === 'focus') {
      if (focusAsked.current.id === message.focus_id) focusReport(message);
      else if (focusAsked.current.id === null) focusAsked.current.early.push(message);
    }
  };

  useEffect(() => {
    let stopped = false;
    let retry: ReturnType<typeof setTimeout> | null = null;
    let greeted = false;
    let loaded = false;
    // Design §1: the overlay stays until `hello` and the session are both answered.
    const load = async () => {
      if (!greeted) {
        try {
          const answer = await hello(token);
          greeted = true;
          if (lastBoot.current === null) lastBoot.current = { boot: answer.boot };
          if (!stopped) dispatch({ type: 'hello', hello: answer });
        } catch (error) {
          if (error instanceof Unpaired) return onRemoved();
        }
      }
      if (!loaded) loaded = await readSession();
      if (!stopped && !(greeted && loaded)) retry = setTimeout(() => void load(), RETRY_MS);
    };
    void load();
    const live = new PhoneSocket(token, {
      onMessage: message => onMessage.current(message),
      onFrame: frame => canvas.current?.draw(frame),
      onDemand: gen => dispatch({ type: 'demand', gen }),
      // What happened while the socket was away is not replayed: read the session again (SY3 (5)),
      // and ask which start of the Mac answers before anything is sent again (RQ4, PL5 (c), (e)).
      onOpen: () => {
        void sync.opened();
        void opened.current();
        setSocketOpens(n => n + 1);
      },
      onRevoked: onRemoved,
    });
    socket.current = live;
    live.start();
    return () => {
      stopped = true;
      if (retry) clearTimeout(retry);
      live.stop();
      socket.current = null;
    };
  }, [token, onRemoved, readSession, sync]);

  // PH7: every change of showing Live is a new demand.
  const wants = isConnected && wantsLive(state);
  useEffect(() => {
    socket.current?.setLive(wants);
  }, [wants]);

  // Design §Reliability: a hold never outlives the window's attention.
  useEffect(() => {
    const release = () => dispatch({ type: 'hold', holding: false });
    const hidden = () => {
      if (document.visibilityState === 'hidden') release();
    };
    window.addEventListener('blur', release);
    document.addEventListener('visibilitychange', hidden);
    return () => {
      window.removeEventListener('blur', release);
      document.removeEventListener('visibilitychange', hidden);
    };
  }, []);

  /** The marker goes, and the camera's focus point goes back to the centre with it (card LV9). */
  const clearFocus = useCallback(() => {
    if (!state.focus || !view) return;
    focusAsked.current = { id: null, early: [] };
    dispatch({ type: 'focus', focus: null });
    focusClear(token, view.id).catch(error => {
      if (error instanceof Unpaired) onRemoved();
    });
  }, [state.focus, view, token, onRemoved]);

  const onFocus = async (mark: Point, point: Point) => {
    if (!view) return;
    buzz(HAPTIC.focus);
    const asking = { id: null as string | null, early: [] as FocusMessage[] };
    focusAsked.current = asking;
    dispatch({ type: 'focus', focus: { ...mark, id: null, confirmed: false } });
    try {
      const { focus_id } = await focus(token, view.id, point.x, point.y);
      if (focusAsked.current !== asking) return;
      asking.id = focus_id;
      dispatch({ type: 'focus-id', id: focus_id });
      asking.early.filter(message => message.focus_id === focus_id).forEach(focusReport);
      asking.early = [];
    } catch (error) {
      if (focusAsked.current === asking) dispatch({ type: 'focus', focus: null });
      refused(error, TEXT.couldNotFocus);
    }
  };

  /**
   * Design §Shutter: the flash and the haptic are immediate; the toast waits for the camera. CR14 QP7: the shutter is a
   * pending `capture` action: at once the current shot shows the phone's own last frame (when live is shown and that
   * frame is at most `QUICK_LOCAL_MS` old; else the sweep alone) and the current shot moves on as the Mac will move it.
   */
  const onCapture = () => {
    if (!view) return;
    // CR15 SF5: the press, and in the Mac's clock when the phone knows the offset (CK2).
    const pressed_at = Date.now();
    const offset = socket.current?.clockOffset() ?? null;
    const tapped_at = offset === null ? null : Math.round(pressed_at + offset);
    buzz(HAPTIC.capture);
    dispatch({ type: 'flash' });
    const frame = canvas.current?.lastFrame() ?? null;
    const local = frame && liveShown(latest.current) && Date.now() - frame.at <= QUICK_LOCAL_MS ? URL.createObjectURL(frame.jpeg) : null;
    // CR15 SF6: it names the shot the person sees as current (the pending actions applied).
    const shown = latest.current.view;
    const shot = { container_id: shown?.current?.kind === 'shot' ? shown.current.container_id : null };
    const action: PhoneAction = { kind: 'capture', session_id: view.id, local, shot, tapped_at, pressed_at };
    const check = shown ? predict(shown, action) : { refused: 'session_changed' };
    if ('refused' in check) {
      notice(check.refused);
      if (local) URL.revokeObjectURL(local);
      return;
    }
    const entry: PendingAction = { request_id: nextRequestId(), action, sent: false, first_sent_at: null, answered_rev: null };
    dispatch({ type: 'capture-add', entry });
    // Sent at once, beside whatever action is in flight.
    sendCapture(entry);
  };

  /** The person chooses the current shot (`null` = Free shot): shown at once, the Mac decides (PL2's CS7 `set`). */
  const choose = (container_id: number | null) => {
    if (!view?.templated) return;
    const now = view.current?.kind === 'shot' ? view.current.container_id : null;
    if (now === container_id) return;
    buzz(HAPTIC.select);
    clearFocus();
    act({ kind: 'current', session_id: view.id, container_id });
  };

  /** Design §Selecting a tile: an image opens its preview; an empty template shot (or Free shot) becomes current. */
  const select = (tile: DockTile) => {
    const image = tileImage(tile);
    if (image) {
      buzz(HAPTIC.select);
      dispatch({ type: 'preview', photo_id: image.photo_id });
    } else choose(tile.kind === 'shot' ? tile.shot.container_id : null);
  };

  // The open preview follows its photo wherever the shown session has it now (design §Move
  // semantics); a photo that left the session closes it.
  const subject = previewSubject(view, state.preview);
  const orphaned = state.preview !== null && state.view !== undefined && !subject;
  useEffect(() => {
    if (orphaned) dispatch({ type: 'preview', photo_id: null });
  }, [orphaned]);

  /**
   * Design §Preview actions, from the photo drawer since LV-D21 (4): Retake reopens a template shot
   * (card LV6) and closes the drawer and the preview, at once (PL1; the Mac's answer follows).
   */
  const retakeShot = () => {
    if (!view || subject?.kind !== 'shot') return;
    buzz(HAPTIC.retake);
    clearFocus();
    if (!act({ kind: 'retake', session_id: view.id, container_id: subject.shot.container_id })) return;
    toast(`Shot ${pad(subject.shot.final_no)} reopened`);
    dispatch({ type: 'preview', photo_id: null });
  };

  // LV-D20 (1): a template shot's photo goes to the extra Main photos only after "Move"; asked
  // after a right swipe in the Preview, and after a drop among the extras in a strip.
  const [confirming, setConfirming] = useState<{ photo_id: number; dropped: boolean } | null>(null);
  const asksStill = confirming !== null && previewSubject(view, confirming.photo_id)?.kind === 'shot';
  useEffect(() => {
    if (confirming !== null && !asksStill) setConfirming(null);
  }, [confirming, asksStill]);

  // LV-D21 (6): the reframe editor, over the Preview of the photo it was opened for. It closes with
  // nothing sent when that photo leaves the session or the Mac no longer has its full-frame preview.
  // `revision` is the photo's when the editor opened: what Done's request is checked against (PH4b).
  // CR16 QF7: or on the quick picture of a shot on its way (a tap on its waiting tile): the editor keeps that picture and
  // framing while it is open, also when the photo arrives meanwhile (Done then predicts on the photo, QF4 (d)).
  const [reframing, setReframing] = useState<
    | { kind: 'photo'; photo_id: number; revision: number }
    | { kind: 'quick'; exposure_id: number; revision: number; image: PhoneImage & { composition: PhoneComposition }; src: string }
    | null
  >(null);
  const reframed = reframing?.kind === 'quick' ? reframing.image
    : reframing !== null && subject?.image.photo_id === reframing.photo_id && subject.image.composition ? { ...subject.image, composition: subject.image.composition } : null;
  useEffect(() => {
    if (reframing !== null && !reframed) setReframing(null);
  }, [reframing, reframed]);
  /** CR16 QF7: Reframe on a quick picture, from the editor's stand-in for a photo that does not exist yet. */
  const reframeQuick = (quick: FramedQuick) => {
    if (!view) return;
    buzz(HAPTIC.select);
    const revision = quick.revision ?? 0;
    setReframing({
      kind: 'quick', exposure_id: quick.exposure_id, revision, src: quickUrl(token, quick),
      image: { photo_id: -quick.exposure_id, revision, ratio: null, preview: null, composition: quick.composition, quick: true, exposure_id: quick.exposure_id },
    });
  };

  /**
   * PH12, PL6: Done in the reframe editor sends one request and closes the editor at once; the
   * Preview draws the new framing (PL2's composition save) until the Mac's view has it. A refusal
   * puts the framing it had back, with its notice (PL5 (b)).
   */
  const saveFraming = (result: ReframeResult) => {
    if (!view || !reframing) return;
    setReframing(null);
    const values = result.kind === 'save' ? { ...result.values, straighten: result.values.straighten ?? 0 } : null;
    const made = reframing.kind === 'quick'
      ? act(values ? { kind: 'compose_quick', session_id: view.id, exposure_id: reframing.exposure_id, revision: reframing.revision, values }
        : { kind: 'compose_quick_reset', session_id: view.id, exposure_id: reframing.exposure_id, revision: reframing.revision })
      // CR25 FM7: the photo's save says the frame Reframe framed on (the core fits it to the stored frame).
      : act(values && result.kind === 'save' ? { kind: 'composition', session_id: view.id, photo_id: reframing.photo_id, revision: reframing.revision, values, made_on: result.frame }
        : { kind: 'composition_reset', session_id: view.id, photo_id: reframing.photo_id, revision: reframing.revision });
    if (!made) return;
    buzz(HAPTIC.select);
    toast(TEXT.framingSaved);
  };

  // LV-D21 (7): the composition guides over the live view, chosen in the Item drawer and kept on this phone.
  const [liveGuides, setLiveGuides] = useState<OverlayKind>(() => readGuides(LIVE_GUIDES_KEY, 'off'));
  const chooseGuides = (kind: OverlayKind) => {
    buzz(HAPTIC.select);
    setLiveGuides(kind);
    writeGuides(LIVE_GUIDES_KEY, kind);
  };
  // LV-D22 (1), SV1: the simplified live view, chosen in the Item drawer and kept on this phone.
  const [simpleView, setSimpleView] = useState<boolean>(readSimpleView);
  // CR23 PS2: the last stored view of each session (8, memory only), shown at the tap on a session seen before.
  const viewCache = useRef(new ViewCache());
  useEffect(() => {
    if (state.mac) viewCache.current.put(state.mac);
  }, [state.mac]);
  /** CR23 PS5, PS7: the Sessions screen's search box (focused in Done's and Arranged — next's tap). */
  const searchBox = useRef<HTMLInputElement | null>(null);
  const chooseSimpleView = (on: boolean) => {
    buzz(HAPTIC.select);
    setSimpleView(on);
    writeSimpleView(on);
  };

  /**
   * PH9.2–PH9.4, PL: a lifted photo was released on a target. A swap or an insert is a move, the
   * other group is a classify; the strips show it at once (PL1) and a successful drop says nothing.
   */
  const drop = (photoId: number, target: Drop) => {
    if (!view) return;
    if (target.kind === 'main_confirm') return setConfirming({ photo_id: photoId, dropped: true });
    const action: PhoneAction = target.kind === 'swap'
      ? { kind: 'move', session_id: view.id, photo_id: photoId, target: { kind: 'container', container_id: target.container_id } }
      : target.kind === 'insert'
        ? { kind: 'move', session_id: view.id, photo_id: photoId, target: { kind: target.group === 'extra' ? 'extra_insert' : 'condition_insert', index: target.index } }
        : { kind: 'classify', session_id: view.id, photo_id: photoId, to: target.kind === 'to_condition' ? 'condition' : 'main' };
    buzz(HAPTIC.move);
    // A template shot that loses its photo to the other group becomes the current shot (plan point P6).
    if (target.kind !== 'swap' && target.kind !== 'insert' && previewSubject(view, photoId)?.kind === 'shot') clearFocus();
    act(action);
  };

  /**
   * PH9.1, PL: a counted swipe on the previewed photo. The Preview shows the next photo of what is
   * shown and the swipe's result shows at once (a Deny takes the photo out, Main and Condition put it
   * at that group's end), with its toast; a refusal puts it back and says why; the Preview does not
   * go back.
   */
  const swipe = (action: Exclude<SwipeAction, 'none' | 'main_confirm'>) => {
    if (!view || !subject) return;
    const id = subject.image.photo_id;
    dispatch({ type: 'preview', photo_id: nextPhoto(view, id) });
    buzz(action === 'retake' || action === 'delete' ? HAPTIC.retake : HAPTIC.move);
    // A template shot that loses its photo becomes the current shot (plan point P6).
    if (subject.kind === 'shot') clearFocus();
    if (action === 'retake' && subject.kind === 'shot') {
      if (act({ kind: 'retake', session_id: view.id, container_id: subject.shot.container_id })) toast(`Shot ${pad(subject.shot.final_no)} reopened`);
    } else if (action === 'main' || action === 'condition') {
      if (act({ kind: 'classify', session_id: view.id, photo_id: id, to: action })) toast(action === 'main' ? TEXT.movedToMain : TEXT.sentToCondition);
    } else if (act({ kind: 'delete', session_id: view.id, photo_id: id })) toast(TEXT.imageDeleted);
  };

  /** Plan point P11: in the Preview's strip a photo is shown; an empty shot or Free shot becomes current and the Preview closes. */
  const selectInPreview = (tile: DockTile) => {
    const image = tileImage(tile);
    if (image) {
      if (image.photo_id !== state.preview) buzz(HAPTIC.select);
      return dispatch({ type: 'preview', photo_id: image.photo_id });
    }
    dispatch({ type: 'preview', photo_id: null });
    choose(tile.kind === 'shot' ? tile.shot.container_id : null);
  };

  // ---- CR23 PS1, PS2: the target and what shows for it ----
  const sessionsOn = state.hello?.features.includes('sessions') ?? false;
  const macId = state.mac?.id ?? null;
  const target = sessionsOn ? targetOf(macId, state.pending) : macId;
  /** PS2: the phone is going to a session the Mac has not opened: its cached view or a skeleton; nothing acts. */
  const away = sessionsOn && isConnected && target !== null && target !== macId;
  const awayView = away && target !== null ? viewCache.current.get(target) : null;
  const leave = (session_id: number) => {
    buzz(HAPTIC.menu);
    actSession({ kind: 'leave', session_id });
  };
  const open = (row: SessionRow) => {
    buzz(HAPTIC.select);
    actSession({ kind: 'open', session_id: row.id, sku: row.sku });
  };
  // ---- MT4 (book 10I §The phone): the Fill item properties page measures when the Mac has the `measuring` feature ----
  const measuringOn = state.hello?.features.includes('measuring') ?? false;
  /** MC-MT6: back (or a run that ended elsewhere) → the item drawer; Done → the session's photos. */
  const closeMeasuring = useCallback((to: CloseTo) => {
    dispatch({ type: 'props', open: false });
    if (to === 'photos') dispatch({ type: 'menu', open: false });
  }, []);
  // ---- CR24 PS9, PS10: starting a session ----
  const startingOn = sessionsOn && (state.hello?.features.includes('start_session') ?? false);
  /** PS9: a tap on an item (or New item's Start shooting): `start` on the lane; at once the skeleton with "‹ <SKU>". */
  const start = (from: StartFrom, sku: string, title: string) => {
    buzz(HAPTIC.select);
    setStep(null);
    actSession({ kind: 'start', session_id: STARTING, from, sku, title });
  };
  /** PS10: a set field changed: shown at once, sent as a `field` action (the set in use is the Mac's answer). */
  const changeField = (key: string, value: unknown) => {
    if (!step) return;
    setStep({ ...step, fields: step.fields.map(field => (field.key === key ? { ...field, value } : field)) });
    actSession({ kind: 'field', session_id: step.session_id, key, value });
  };
  /** PS10: Start shooting: `open` after the field actions before it. */
  const startShooting = () => {
    if (!step) return;
    buzz(HAPTIC.select);
    const { session_id, sku } = step;
    setStep(null);
    actSession({ kind: 'open', session_id, sku });
  };
  // The step belongs to the Sessions screen: any session to go to ends it.
  useEffect(() => {
    if (target !== null && step !== null) setStep(null);
  }, [target, step]);
  const backSku = away && target !== null ? awayView?.item.sku ?? targetSku(target, state.pending) ?? '' : view?.item.sku ?? '';
  // CR24: while a start has no answer there is no session to leave (‹ does nothing until it has).
  const back = sessionsOn && target !== null ? { sku: backSku, onBack: () => (target === STARTING ? undefined : leave(target)) } : null;

  const next: NextStep = away ? { enabled: false, label: 'Next shot', container_id: null } : nextStep(view, sessionsOn);
  /**
   * CR23 PS7, PS8: Done and Menu → Arranged — next: `finish` on the lane (after the captures of this session report,
   * PS3) and at once the Sessions screen, its box focused in this tap (so the phone's keyboard opens).
   */
  const finish = () => {
    if (!view) return;
    buzz(HAPTIC.select);
    const session_id = view.id;
    flushSync(() => {
      dispatch({ type: 'menu', open: false });
      actSession({ kind: 'finish', session_id });
    });
    searchBox.current?.focus();
  };
  // ---- SC10 (book 10L SR17, N14; 10M MC-SR7 §1, §5): the set's wide plate in the item drawer ----
  const platesOn = state.hello?.features.includes('plates') ?? false;
  /**
   * Take / Retake wide plate (`plateArm`) or Cancel (`plateCancel`): one request; the row changes only when the Mac's view
   * says so (the answer's session, or the read a `session` message starts), never by guessing here.
   */
  const plateAction = (arm: boolean) => {
    if (!view) return;
    buzz(HAPTIC.select);
    const session_id = view.id;
    const id = nextRequestId();
    sync.act(() => (arm ? plateArm(token, session_id, id) : plateCancel(token, id))).catch(error => {
      if (error instanceof Unpaired) return onRemoved();
      toast(error instanceof ApiError ? refusalNotice(error.code) : TEXT.failed);
    });
  };
  const widePlate = platesOn && view?.wide_plate
    ? { plate: view.wide_plate, onArm: () => plateAction(true), onCancel: () => plateAction(false) }
    : null;
  /** PL1: while anything is pending nothing lifts (swipes stay allowed). */
  const busy = state.pending.length > 0;
  const shownState = away ? { ...state, view: awayView, focus: null } : state;
  const rotated = isRotated(stageRatio(shownState));
  const free = isConnected && !away && !subject && !state.menuOpen && confirming === null;
  if (isConnected && sessionsOn && target === null) {
    // PS2, PS5: no session to go to: the Sessions screen replaces the stage, the dock and the control bar.
    return <div className="ph-app">
      <div className="ph-safe-top" />
      {step !== null
        ? <StartStep key={step.session_id} sku={step.sku} title={step.title} fields={step.fields} setInUse={step.set_in_use}
          onField={changeField} onStart={startShooting} onBack={() => setStep(null)} />
        : <SessionsScreen token={token} stamp={sessionsStamp} box={searchBox} onOpen={open} starting={startingOn} onStart={start} onNotice={toast} onError={error => {
          if (error instanceof Unpaired) onRemoved();
        }} />}
      <Toast toast={state.toast} />
    </div>;
  }
  if (isConnected && !sessionsOn && !view) {
    return <div className="ph-app">
      <p className="ph-pairing">{TEXT.noSession}</p>
    </div>;
  }
  return <div className="ph-app">
    <div className="ph-safe-top" />
    <FullscreenButton />
    <Stage token={token} state={shownState} dispatch={dispatch} guides={liveGuides} simple={simpleView} enabled={free} back={back} canvas={canvas}
      isCurrentGen={gen => socket.current?.gen === gen} onFrameDrawn={(ms, capturedAtMs) => socket.current?.frameDrawn(ms, capturedAtMs)} onFocus={(mark, point) => void onFocus(mark, point)} onClearFocus={() => {
        buzz(HAPTIC.clearFocus);
        clearFocus();
      }} />
    {away ? awayView ? <Dock token={token} view={awayView} rotated={rotated} enabled={false} onSelect={() => undefined} onDrop={() => undefined} pending={false} />
      : <DockSkeleton />
      : view && <Dock token={token} view={view} rotated={rotated} enabled={free} onSelect={select} onDrop={drop} pending={busy} onReframeQuick={reframeQuick} />}
    <ControlBar rotated={rotated} next={next} capture={!away} onCapture={onCapture} onNext={() => (next.done ? finish() : choose(next.container_id))} onMenu={() => {
      if (away) return;
      buzz(HAPTIC.menu);
      dispatch({ type: 'menu', open: true });
    }} />
    <Toast toast={state.toast} />
    {!away && view && subject && <Preview token={token} subject={subject} ratio={previewRatio(state, subject)} overlay={state.overlay} simple={simpleView} dispatch={dispatch}
      enabled={!state.detailsOpen && confirming === null && reframed === null} onClose={() => dispatch({ type: 'preview', photo_id: null })} onDetails={() => {
        buzz(HAPTIC.menu);
        dispatch({ type: 'details', open: true });
      }} onSwipe={action => (action === 'main_confirm' ? setConfirming({ photo_id: subject.image.photo_id, dropped: false }) : swipe(action))}
      strip={<Dock token={token} view={view} rotated={isRotated(previewRatio(state, subject))} enabled={!state.detailsOpen && confirming === null && reframed === null}
        onSelect={selectInPreview} onDrop={drop} pending={busy} testId="preview-strip"
        marked={subject.image.photo_id} onReframeQuick={reframeQuick} />} />}
    {view && subject && <PhotoDrawer open={state.detailsOpen} {...previewHeader(subject, previewRatio(state, subject))} hasTemplate={subject.kind === 'shot'}
      canReframe={!!subject.image.composition} onClose={() => dispatch({ type: 'details', open: false })} onRetake={() => void retakeShot()} onReframe={() => {
        buzz(HAPTIC.select);
        dispatch({ type: 'details', open: false });
        setReframing({ kind: 'photo', photo_id: subject.image.photo_id, revision: subject.image.revision });
      }} />}
    {view && reframed && <ReframeEditor key={reframed.photo_id} token={token} image={reframed} defaultShape={view.default_shape ?? '1:1'}
      src={reframing?.kind === 'quick' ? reframing.src : undefined}
      onCancel={() => setReframing(null)} onDone={saveFraming} />}
    {!away && view && <ItemDrawer open={state.menuOpen} itemName={view.item.name} macName={state.hello?.mac_name ?? ''} rows={itemRows(state, view)} guides={liveGuides} onGuides={chooseGuides}
      simpleView={simpleView} onSimpleView={chooseSimpleView}
      sessions={sessionsOn ? { onArranged: finish, onSessions: () => {
        dispatch({ type: 'menu', open: false });
        leave(view.id);
      } } : null}
      widePlate={widePlate}
      onClose={() => dispatch({ type: 'menu', open: false })} onProperties={() => {
        buzz(HAPTIC.menu);
        dispatch({ type: 'props', open: true });
      }} />}
    <ConfirmSheet open={asksStill} text={TEXT.confirmMain} confirmLabel="Move" onCancel={() => setConfirming(null)} onConfirm={() => {
      setConfirming(null);
      if (!confirming) return;
      if (confirming.dropped) drop(confirming.photo_id, { kind: 'to_main' });
      else if (subject?.image.photo_id === confirming.photo_id) swipe('main');
    }} />
    {state.propsOpen && (!measuringOn || view) && <PropertiesPage onBack={() => dispatch({ type: 'props', open: false })}
      measuring={measuringOn && view ? { token, sessionId: view.id, stamp: socketOpens, onNotice: toast, onClose: closeMeasuring } : null} />}
    <ConnectingOverlay connected={isConnected} macName={state.hello?.mac_name ?? null} itemName={view?.item.name ?? null} />
  </div>;
}
