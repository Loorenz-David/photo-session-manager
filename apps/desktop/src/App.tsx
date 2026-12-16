import { useCallback, useEffect, useMemo, useReducer, useRef, useState, type ReactNode } from 'react';
import { toast } from 'sonner';
import { Toaster } from './components/ui/sonner';
import { Header } from './features/shell/Header';
import { useTheme } from './features/shell/ThemeToggle';
import { HealthPage } from './features/health/HealthPage';
import { SettingsPage } from './features/settings/SettingsPage';
import { NewSessionDialog } from './features/sessions/NewSessionDialog';
import { SessionsPage } from './features/sessions/SessionsPage';
import { ArrivalToasts } from './features/shell/ArrivalToasts';
import { CaptureToasts } from './features/shell/CaptureToasts';
import { usePhoneFollow, type CaptureTargetControl } from './features/shell/usePhoneFollow';
import { IllustratorToasts, WriterToasts } from './features/sessions/ResearchPill';
import { WorkspacePage } from './features/workspace/WorkspacePage';
import { MeasuringHost, measuringWindowLoadedOnce } from './features/measuring/MeasuringHost';
import { REVIEW_STEP, type Step } from './features/form/StepTabs';
import type { FormFieldJump } from './features/form/FormDialog';
import { useHistory } from './features/history/useHistory';
import { useHistoryKeys } from './features/history/useHistoryKeys';
import { useKeyboard } from './lib/keyboard';
import { leaveThen } from './lib/routes';
export { parentRoute, routeLabel } from './lib/routes';
import { activateSession, deactivateSession } from './services/sessions';
import { workTargetReport } from './services/work';
import { useWorkInput } from './features/manager/useWorkInput';
import { activeSessionSwitched, keptOrRead, reads } from './lib/query/reads';
import { useReviewFromSearch } from './features/search/useReviewFromSearch';
import { useReviewQueue } from './features/sessions/reviewQueue';
import { ConversationsContext, useConversations } from './features/conversations/useConversations';
import { ConversationsPanel } from './features/conversations/ConversationsPanel';
import { ConversationToasts } from './features/conversations/ConversationToasts';
import { VisitBar } from './features/conversations/VisitBar';
import { Assistant, AssistantProvider } from './components/settings-kit';
import { RemoteItemContext, activatable, useRemoteItem } from './features/workspace/remote/useRemoteItem';
import {
  captureTarget,
  hashOf,
  routeOf,
  routeSession,
  sameRoute,
  sessionRoute,
  visitStep,
  type VisitAction,
  type VisitState,
} from './features/conversations/visit';

/** Routes: `#/` sessions, `#/session/:id` session view, `#/health` health screen, `#/settings` settings (hash routing works for the bundled app's file URLs). */
export function sessionPath(sessionId?: number): string {
  return sessionId === undefined ? '#/' : `#/session/${sessionId}`;
}

type Nav = {
  state: VisitState;
  /** Ordinary navigation (ends a visit; opening a session this way points the camera at it, as before C4). */
  navigate: (sessionId?: number) => void;
  openSession: (sessionId: number) => void;
  visitBack: () => void;
  shootHere: () => void;
};

/**
 * C4 (MC-C3.4): route and visit are one state, changed by `visitStep` only. A step computes the new state from a ref of
 * the current one, writes its hash, then dispatches, so the hash already equals the route when it renders (`PageHeader`
 * reads it during render). The `hashchange` handler reads the hash when it runs: one that only confirms the state's
 * route does nothing; any other is an ordinary navigation (`route-changed`). No hash is written at mount.
 */
function useNav(): Nav {
  const [state, dispatch] = useReducer(visitStep, undefined, () => ({ route: routeOf(window.location.hash), visit: null }));
  const current = useRef<VisitState>(state);
  const step = useCallback((action: VisitAction) => {
    const next = visitStep(current.current, action);
    if (!sameRoute(routeOf(window.location.hash), next.route)) window.location.hash = hashOf(next.route);
    if (next === current.current) return;
    current.current = next;
    dispatch(action);
  }, []);
  useEffect(() => {
    const follow = () => {
      const route = routeOf(window.location.hash);
      if (!sameRoute(route, current.current.route)) step({ type: 'route-changed', route });
    };
    window.addEventListener('hashchange', follow);
    return () => window.removeEventListener('hashchange', follow);
  }, [step]);
  const navigate = useCallback(
    (sessionId?: number) => step({ type: 'route-changed', route: sessionId === undefined ? { kind: 'sessions' } : sessionRoute(sessionId) }),
    [step],
  );
  // The jump asks the page being left first (Settings with unsaved changes), which runs it from Discard / Save.
  const openSession = useCallback(
    (sessionId: number) => leaveThen(sessionPath(sessionId), () => step({ type: 'open-session', sessionId })),
    [step],
  );
  const visitBack = useCallback(() => step({ type: 'back' }), [step]);
  const shootHere = useCallback(() => step({ type: 'shoot-here' }), [step]);
  return { state, navigate, openSession, visitBack, shootHere };
}

/**
 * Opening a session points the editing provider's capture folder at it (ch04 S-B, P04 `session_activate`);
 * back on the Sessions page new captures go to Unassigned (S-E, `session_deactivate`).
 * H4 (MC-H3.4): only once the target's remote state is known and allows it (`activatable`: `local`, or `unknown`
 * whose first read failed); an archived or shop-only product is never the capture folder, and the call is made once
 * when the state becomes activatable while the session is still the target (after bring back).
 */
function useCaptureTarget(sessionId: number | undefined, canActivate: boolean): CaptureTargetControl {
  const active = useRef(false);
  // The target this hook already activated: a state that is read again (or read by another instance during a visit)
  // never activates the same target twice.
  const activated = useRef<number | undefined>(undefined);
  const previous = useRef(sessionId);
  // CR23 MF2 (c): a target the phone already switched to (`null`: no session), consumed by the next target change.
  const followed = useRef<{ target: number | null } | null>(null);
  // MG3 (WR.1): the first target after mount is reported too.
  const reported = useRef(false);
  // CR23 MF2 (b): the window's own unanswered switches, and who waits for none.
  const inFlight = useRef(0);
  const waiters = useRef<(() => void)[]>([]);
  const track = useCallback(<T,>(call: Promise<T>): Promise<T> => {
    inFlight.current += 1;
    return call.finally(() => {
      inFlight.current -= 1;
      if (inFlight.current === 0) waiters.current.splice(0).forEach(wake => wake());
    });
  }, []);
  useEffect(() => {
    const target = sessionId === undefined || sessionId === 1 ? null : sessionId;
    if (previous.current !== sessionId) {
      previous.current = sessionId;
      activated.current = undefined;
      const marked = followed.current;
      followed.current = null;
      if (marked !== null && marked.target === target) {
        // CR23 MF2 (c): the phone already switched to this target; the window only follows (and reports nothing:
        // the phone's action already told the tracker, MC-MG8 §3).
        activated.current = target ?? undefined;
        active.current = target !== null;
        reported.current = true;
        return;
      }
      reportWorkTarget(target);
    } else if (!reported.current) {
      reportWorkTarget(target);
    }
    reported.current = true;
    if (sessionId !== undefined && sessionId !== 1) {
      if (!canActivate || activated.current === sessionId) return;
      activated.current = sessionId;
      track(activateSession(sessionId))
        .then(() => {
          active.current = true;
          // CR30 (QC7): the switch's answer is the active session the window keeps (no read).
          activeSessionSwitched(sessionId);
        })
        .catch(error => toast.error(`Captures will not reach this session: ${(error as Error).message}`));
      return;
    }
    if (active.current) {
      active.current = false;
      track(deactivateSession())
        .then(() => activeSessionSwitched(null))
        .catch(error => toast.error(`Could not switch captures to Unassigned: ${(error as Error).message}`));
    }
  }, [sessionId, canActivate, track]);
  const follow = useCallback((target: number | null) => {
    followed.current = { target };
    // CR30 (QC7): the phone already switched; the Mac's active session is the followed target.
    activeSessionSwitched(target);
  }, []);
  const whenIdle = useCallback(
    () => (inFlight.current === 0 ? Promise.resolve() : new Promise<void>(resolve => waiters.current.push(resolve))),
    [],
  );
  const busy = useCallback(() => inFlight.current > 0, []);
  return useMemo(() => ({ follow, whenIdle, busy }), [follow, whenIdle, busy]);
}

/**
 * MG3 (WR.1, MC-MG8 §3): the window's own capture target goes to the time tracker before the activatable gate, so an
 * archived or shop-only item on screen is reported too. It is only recorded: nothing here waits on Manager, and a
 * failure never reaches the photographer (the tracker is never in photography's way, 09D §1).
 */
function reportWorkTarget(target: number | null) {
  workTargetReport(target).catch(() => undefined);
}

/**
 * At launch the backend re-applies the capture folder of the session that was active last time (P04 startup), so the
 * window must show that session; otherwise shots would land in a session the screen does not show (ch04 S-E).
 * Reading the stored id (not writing it) leaves nothing to race with the startup re-apply. A route the user has
 * already moved to (a session, the health page) is left alone.
 */
function useResumeActiveSession(navigate: (sessionId?: number) => void) {
  useEffect(() => {
    let cancelled = false;
    // CR30 (QC2): the active session's key (the visit bar reads the same one).
    keptOrRead(reads.activeSession())
      .then(session => {
        const atDefaultRoute = window.location.hash === '' || window.location.hash === '#/';
        if (!cancelled && session && atDefaultRoute) navigate(session.id);
      })
      .catch(error => toast.error(`Could not tell which session captures go to: ${(error as Error).message}`));
    return () => {
      cancelled = true;
    };
  }, [navigate]);
}

/** VA1 (AS.1): toasts stay above the Assistant's 48 px circle (fixed at the bottom right) on every route. */
const TOAST_OFFSET = { bottom: 80 };

export default function App() {
  const { state: nav, navigate, openSession, visitBack, shootHere } = useNav();
  const sessionId = routeSession(nav.route);
  const health = nav.route.kind === 'health';
  const settings = nav.route.kind === 'settings';
  useResumeActiveSession(navigate);
  // MC-MT6: a loaded window drops a Mac view of the run left by an earlier load (once per load).
  useEffect(() => { measuringWindowLoadedOnce(); }, []);
  // MG3 (WR.2): the photographer's input in the window is the time tracker's activity signal.
  useWorkInput();
  const [theme, setTheme] = useTheme();
  const [newSessionOpen, setNewSessionOpen] = useState(false);
  const [assignOpen, setAssignOpen] = useState(false);
  const [detailsOpen, setDetailsOpen] = useState(false);
  // A11: the tab the details form opens on; reset whenever the form closes.
  const [detailsStep, setDetailsStep] = useState<Step | null>(null);
  // C4 (09B §7 quote chip jump): the field the details form opens at; `n` counts the requests so each one jumps.
  const [detailsField, setDetailsField] = useState<FormFieldJump | null>(null);
  const changeDetailsOpen = useCallback((open: boolean) => {
    setDetailsOpen(open);
    if (!open) {
      setDetailsStep(null);
      setDetailsField(null);
    }
  }, []);
  const openField = useCallback((key: string) => {
    setDetailsField(current => ({ key, n: (current?.n ?? 0) + 1 }));
    setDetailsOpen(true);
  }, []);
  useEffect(() => { changeDetailsOpen(false); }, [sessionId, changeDetailsOpen]);
  // A14: "Open AI review" in a search window (declared after the reset above, so it opens after it).
  useReviewFromSearch(sessionId, navigate, useCallback(() => { setDetailsStep(REVIEW_STEP); setDetailsOpen(true); }, []));
  // C4 (MC-C3.2): a visit keeps the capture folder where it was; only this value moves it.
  // H4 (MC-H3.4, L9): the gate reads the remote state of the capture target, keyed by session id; when the target is
  // the session on screen, the workspace shares that one instance.
  const target = captureTarget(nav);
  const screenRemote = useRemoteItem(sessionId);
  const otherRemote = useRemoteItem(target !== sessionId ? target : undefined);
  const capture = useCaptureTarget(target, activatable(target === sessionId ? screenRemote : otherRemote));
  // CR23 MF1–MF4: the window follows a session the phone opened or left (the dialogs acting on the old target close).
  const closeTargetDialogs = useCallback(() => {
    setNewSessionOpen(false);
    setAssignOpen(false);
  }, []);
  usePhoneFollow({ target, capture, navigate, onFollow: closeTargetDialogs });
  useHistory(sessionId);
  useHistoryKeys(sessionId);
  // C2 (09B §6, §7, §9): one conversations state for every route (header icon, panel, toasts).
  const conversations = useConversations(sessionId, { visit: nav.visit, openSession, visitBack, shootHere, openField });
  const withConversations = (page: ReactNode) => (
    <ConversationsContext.Provider value={conversations}>
      <RemoteItemContext.Provider value={screenRemote}>
        {/* VA1 (AS.1, MC-VA5): one Assistant for the window; it shows only while a page below has registered. */}
        <AssistantProvider>
          {page}
          <Assistant />
        </AssistantProvider>
        <ConversationsPanel />
        <ConversationToasts />
        {/* MT2 (MC-MT6): the measuring popup, shown while the backend holds the Mac's view of the run. */}
        <MeasuringHost />
      </RemoteItemContext.Provider>
    </ConversationsContext.Provider>
  );

  useKeyboard({ n: () => setNewSessionOpen(true) }, sessionId === undefined && !health && !settings && !newSessionOpen);

  // A19: the review queue (sessions whose AI suggestions wait, in the sessions list's order).
  const queue = useReviewQueue(sessionId);
  const nextToReview = queue.next;
  const goNextToReview = useCallback(() => {
    changeDetailsOpen(false);
    if (nextToReview !== null) {
      navigate(nextToReview);
    } else {
      navigate(undefined);
      toast.success('All reviewed');
    }
  }, [changeDetailsOpen, navigate, nextToReview]);

  // Health (ch12) and settings screens: plain pages reached from the header gear.
  if (health) return withConversations(<><HealthPage /><Toaster theme={theme} position="bottom-right" offset={TOAST_OFFSET} visibleToasts={3} closeButton /></>);
  if (settings) return withConversations(<><SettingsPage /><Toaster theme={theme} position="bottom-right" offset={TOAST_OFFSET} visibleToasts={3} closeButton /></>);

  return withConversations(
    <>
      <Header
        sessionId={sessionId}
        theme={theme}
        onThemeChange={setTheme}
        onNewSession={() => setNewSessionOpen(true)}
        onAssignProduct={() => setAssignOpen(true)}
        onDetails={() => { setDetailsStep(null); setDetailsOpen(true); }}
        onReview={() => { setDetailsStep(REVIEW_STEP); setDetailsOpen(true); }}
        reviewQueue={{ left: queue.left, onNext: goNextToReview }}
      />
      <VisitBar />
      {sessionId === undefined ? (
        <SessionsPage navigate={navigate} />
      ) : (
        <WorkspacePage
          key={sessionId}
          sessionId={sessionId}
          assignOpen={assignOpen}
          onAssignOpenChange={setAssignOpen}
          detailsOpen={detailsOpen}
          onDetailsOpenChange={changeDetailsOpen}
          detailsStep={detailsStep}
          detailsField={detailsField}
          navigate={navigate}
          reviewQueue={{ left: queue.left, onNext: goNextToReview }}
        />
      )}
      <ArrivalToasts sessionId={sessionId} navigate={navigate} />
      <CaptureToasts />
      <WriterToasts />
      <IllustratorToasts />
      <NewSessionDialog
        open={newSessionOpen}
        onOpenChange={setNewSessionOpen}
        onOpened={id => {
          setNewSessionOpen(false);
          navigate(id);
        }}
      />
      <Toaster theme={theme} position="bottom-right" offset={TOAST_OFFSET} visibleToasts={3} closeButton />
    </>
  );
}
