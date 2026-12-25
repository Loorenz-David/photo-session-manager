import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useNotice } from '@/features/measuring/useNotice';
import { requestIds } from '@/lib/instant/lane';
import type { RunAction } from '@/lib/measuring/run';
import { type RunLaneTransport, useRunLane } from '@/lib/measuring/useRunLane';
import { INVALID_NUMBER, START_OVER, START_OVER_ENTRY, START_OVER_QUESTION, STEP_GONE } from '@/lib/measuring/words';
import {
  ApiError, type MeasuringAnswer, measuringBack, measuringChoose, measuringContinue, measuringCount, measuringDone, measuringLeave, measuringOpen,
  type MeasuringRun, type MeasuringSnapshot, measuringStartOver, measuringType, type PropertiesAnswer, tapeReconnect,
} from '../api';
import { keepMeasuring, keepProperties, measuringSessionChanged, readMeasuring, readTape, useMeasuring, useTape } from '../query';
import { TEXT } from '../state';
import { ConfirmSheet } from './ConfirmSheet';
import { PhoneDimensions } from './measuring/PhoneDimensions';
import { PhoneProperties } from './measuring/PhoneProperties';
import { TapeDrawer } from './measuring/TapeDrawer';
import './measuring/measuring.css';

/**
 * Where the page closes to: the item drawer (the run ended elsewhere, or could not be joined) or the session's photos
 * (Done / Open session, and DS14: ‹ on any page, 10I MC-MT15 "Leaving with ‹ … at any page opens the session").
 */
export type CloseTo = 'drawer' | 'photos';

/** MT4: the measuring page's facts from the app (the Mac has the `measuring` feature). */
export type MeasuringPageProps = {
  token: string;
  /** The session the page measures (the phone follows the Mac's open session, 10J LV-D18). */
  sessionId: number;
  /**
   * DS14 (10I MC-MT15, MC-MT20): the run the sequence armed and this phone already views (`sessions/start`,
   * `sessions/<id>/sequence`); the page shows it without asking to join. Absent: the page joins at open (`measuring/open`).
   */
  run?: number | null;
  /** Counts the socket's opens: each new one reads the snapshot and the tape again (MC-MT11). */
  stamp: number;
  /** A notice in the phone's toast. */
  onNotice: (text: string) => void;
  onClose: (to: CloseTo) => void;
};

/** What the page's parts send with: the token and the two kinds of write. */
export type Measure = {
  token: string;
  /** A run action with its own request id; its snapshot answer is kept. Resolves to the refusal's code, or `null`. */
  act: (call: (requestId: string) => Promise<MeasuringAnswer>) => Promise<string | null>;
  /**
   * MTC3 (10I §Corrections 7): a run action through the run's lane (`measuring:<run_id>`): shown at once (`predictRun`),
   * sent in order with its own request id, replaced by the Mac's answer; a refusal puts the stored state back.
   */
  lane: (action: RunAction) => void;
  /** A Properties write of session `s` with its own request id; its answer is kept (a refusal reads the page again). */
  write: (s: number, call: (requestId: string) => Promise<PropertiesAnswer>) => void;
  /** DS14 (MC-MT19): the names of an Open session the Mac refused (`values_missing`), until the next snapshot; else `null`. */
  refused: string | null;
};

/** DS14: ‹ on the measuring page opens the session (10I MC-MT15). */
export const BACK_TO_SESSION = 'Back to the session';

/**
 * DS14 (10I MC-MT19): the names a refused Open session gives (`values_missing`; the Mac's sentence is `stillNeeded`'s,
 * "Still needed: <names>"), or `null` for any other refusal.
 */
function missingNames(error: unknown): string | null {
  if (!(error instanceof ApiError) || error.code !== 'values_missing') return null;
  const names = error.text.replace(/^Still needed:\s*/, '').trim();
  return names === '' ? null : names;
}

/** RQ1: this page's request ids for the measuring actions (one per action). */
const nextId = requestIds();

/** MC-MT6 refusals the phone words itself (the wire carries only the code). */
const RUN_CHANGED = 'The measuring changed on another screen';
const NOTHING_TO_MEASURE = 'This session has no item to measure';

function refusalText(code: string): string {
  if (code === 'run_changed') return RUN_CHANGED;
  if (code === 'nothing_to_measure') return NOTHING_TO_MEASURE;
  if (code === 'step_gone') return STEP_GONE;
  if (code === 'session_changed') return TEXT.sessionChanged;
  return TEXT.failed;
}

/** MTC3: one run action sent to the Mac with the lane's request id; answers the snapshot it carries. */
function sendRunAction(token: string, runId: number, action: RunAction, id: string): Promise<MeasuringAnswer> {
  switch (action.kind) {
    case 'choose': return measuringChoose(token, runId, action.key, action.entry, id);
    case 'type': return measuringType(token, runId, action.key, action.entry, action.text, id);
    case 'count': return measuringCount(token, runId, action.key, action.count, id);
    case 'continue': return measuringContinue(token, runId, id);
    case 'back': return measuringBack(token, runId, id);
    case 'done': return measuringDone(token, runId, id);
    case 'start_over': return measuringStartOver(token, runId, id);
  }
}

/** Whether any dimension of the run holds a value (a list counts with one entry): Start over has something to clear. */
function anyMeasured(run: MeasuringRun): boolean {
  return run.steps.some(step => step.available && (step.value != null || (step.entries ?? []).some(entry => entry.value != null)));
}

/**
 * LV-D17, MT4 (book 10I §The phone, §The design "Phone"): the Fill item properties page. With a Mac that measures
 * (`hello.features` has `measuring`) it is the measuring page; an older Mac gets the empty container it always had.
 */
export function PropertiesPage({ measuring, onBack }: { measuring: MeasuringPageProps | null; onBack: () => void }) {
  if (measuring) return <MeasuringPage {...measuring} />;
  return <div className="ph-page" role="dialog" aria-label="Item properties" data-testid="properties-page">
    <div className="ph-safe-top" />
    <div className="ph-page-head">
      <button type="button" className="ph-round ph-page-back" aria-label="Back" onClick={onBack}>
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M19 12H5M11 6l-6 6 6 6" /></svg>
      </button>
      <span className="ph-sheet-title">Item properties</span>
    </div>
    <div className="ph-page-body" data-testid="properties-container" />
  </div>;
}

/**
 * MT4·U1 (MC-MT6, MC-MT11): the page attaches this phone's view at open (arm or join) and shows the run it joined, as
 * the kept snapshot (the highest `rev`) says: Properties, then Dimensions, as `run.page` says. It closes when that run
 * is no longer the snapshot's: to the session's photos after Done, else to the item drawer. Back on Properties leaves
 * the run (this phone's view detaches; the readings stay). The ⋯ opens the tape drawer.
 */
function MeasuringPage({ token, sessionId, run: armed = null, stamp, onNotice, onClose }: MeasuringPageProps) {
  const snapshot = useMeasuring();
  const tape = useTape();
  const [joined, setJoined] = useState<number | null>(armed);
  const [menu, setMenu] = useState(false);
  const closed = useRef(false);
  const close = useCallback((to: CloseTo) => {
    if (closed.current) return;
    closed.current = true;
    onClose(to);
  }, [onClose]);

  // MC-MT6: attach at open, once (DS14: not for a run the sequence armed, which this phone views already). Left before the
  // answer came: the view joined is left at once.
  const opened = useRef(armed !== null);
  const leftEarly = useRef(false);
  useEffect(() => {
    if (opened.current) return;
    opened.current = true;
    measuringOpen(token, sessionId, nextId()).then(answer => {
      keepMeasuring(answer.measuring);
      const run = answer.measuring?.run ?? null;
      if (run && leftEarly.current) {
        void measuringLeave(token, run.run_id, nextId()).then(left => keepMeasuring(left.measuring), () => undefined);
        return;
      }
      if (run) setJoined(run.run_id);
      else close('drawer');
    }, error => {
      onNotice(refusalText(error instanceof ApiError ? error.code : ''));
      close('drawer');
    });
  }, [token, sessionId, onNotice, close]);

  // MC-MT11: the snapshot and the tape are read at the page's open and at every socket (re)open.
  useEffect(() => {
    void readMeasuring(token).catch(() => undefined);
    void readTape(token).catch(() => undefined);
  }, [token, stamp]);

  // The page follows the snapshot: the run it joined ended (Done, the session switched, …) → it closes.
  useEffect(() => {
    if (joined === null || !snapshot || snapshot.run?.run_id === joined) return;
    close(snapshot.closed?.run_id === joined && snapshot.closed.why === 'done' ? 'photos' : 'drawer');
  }, [snapshot, joined, close]);

  // DS14 (10I MC-MT19): an Open session the Mac refused (`values_missing`): the page stays and names what is missing (the
  // Mac's sentence), until the next snapshot.
  const rev = snapshot?.rev ?? 0;
  const revNow = useRef(rev);
  revNow.current = rev;
  const [refusal, setRefusal] = useState<{ rev: number; names: string } | null>(null);
  const refused = refusal !== null && refusal.rev === rev ? refusal.names : null;

  const act = useCallback<Measure['act']>(async call => {
    try {
      keepMeasuring((await call(nextId())).measuring);
      return null;
    } catch (error) {
      const code = error instanceof ApiError ? error.code : 'failed';
      // A typed value's refusal is shown in the card's notice slot by the card itself.
      if (code !== 'invalid_number') onNotice(refusalText(code));
      if (code === 'run_changed') void readMeasuring(token).catch(() => undefined);
      return code;
    }
  }, [token, onNotice]);
  const write = useCallback<Measure['write']>((s, call) => {
    call(nextId()).then(answer => keepProperties(s, answer.properties), error => {
      onNotice(refusalText(error instanceof ApiError ? error.code : ''));
      measuringSessionChanged(s);
    });
  }, [onNotice]);

  // MTC3: the joined run's lane; the page shows the kept run with the pending actions folded in.
  const stored = snapshot?.run && snapshot.run.run_id === joined ? snapshot : null;
  const flash = useRef<(text: string) => void>(() => undefined);
  const transport = useMemo<RunLaneTransport>(() => ({
    send: async (action, id) => {
      const answer = await sendRunAction(token, joined ?? 0, action, id);
      return answer.measuring as MeasuringSnapshot;
    },
    keep: answer => { keepMeasuring(answer); },
    refused: (action, error) => {
      const code = error instanceof ApiError ? error.code : 'failed';
      const names = action.kind === 'done' ? missingNames(error) : null;
      // A typed value's refusal for its number is said in the card's notice slot.
      if (code === 'invalid_number' && action.kind === 'type') flash.current(INVALID_NUMBER);
      else if (names !== null) setRefusal({ rev: revNow.current, names });
      else onNotice(refusalText(code));
      void readMeasuring(token).catch(() => undefined);
    },
  }), [token, joined, onNotice]);
  const { shown: run, act: lane } = useRunLane(stored, transport);
  const measure: Measure = { token, act, lane, write, refused };

  const notice = useNotice(run?.notice);
  flash.current = notice.flash;
  const onDimensions = run?.page === 'dimensions';
  const [confirm, setConfirm] = useState(false);
  // DS14 (10I MC-MT15, MC-MT19 "Closing"): ‹ on any page leaves the run (this phone's view detaches, never refused; every
  // value written stays) and opens the session (shown at once, D31).
  const back = () => {
    if (run) void act(id => measuringLeave(token, run.run_id, id));
    else leftEarly.current = true;
    close('photos');
  };
  const needsAction = tape?.status === 'needs_action';

  return <div className="ph-page pm-page" role="dialog" aria-label="Fill item properties" data-testid="properties-page">
    <div className="ph-safe-top" />
    <header className="pm-head">
      <button type="button" className="pm-icon" aria-label={BACK_TO_SESSION} onClick={back}>
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d="M15 18l-6-6 6-6" /></svg>
      </button>
      <div className="pm-head-text">
        <div className="pm-head-type" data-testid="measuring-type">{run?.header.item_type ?? ''}</div>
        <div className="pm-mono pm-head-id" data-testid="measuring-id">{run?.header.id_line ?? ''}</div>
      </div>
      <button type="button" className="pm-icon" aria-label="More options" data-needs-action={needsAction ? 'true' : undefined} onClick={() => setMenu(true)}>
        <svg width="22" height="22" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><circle cx="12" cy="5" r="1.8" /><circle cx="12" cy="12" r="1.8" /><circle cx="12" cy="19" r="1.8" /></svg>
      </button>
    </header>
    {run && (onDimensions
      ? <PhoneDimensions measure={measure} run={run} notice={notice} />
      : <PhoneProperties measure={measure} run={run} notice={notice.text} />)}
    <TapeDrawer open={menu} tape={tape} onClose={() => setMenu(false)} onReconnect={() => {
      setMenu(false);
      tapeReconnect(token, nextId()).catch(() => onNotice(TEXT.failed));
    }}>
      {/* MTC3 (10I §Corrections 8): Start over, on the Dimensions page, asked first; disabled while nothing is measured. */}
      {run && onDimensions && <button type="button" className="pm-drawer-row pm-drawer-button" disabled={!anyMeasured(run)}
        onClick={() => { setMenu(false); setConfirm(true); }}>
        <span>{START_OVER_ENTRY}</span>
      </button>}
    </TapeDrawer>
    <ConfirmSheet open={confirm} text={START_OVER_QUESTION} confirmLabel={START_OVER} onCancel={() => setConfirm(false)} onConfirm={() => {
      setConfirm(false);
      lane({ kind: 'start_over' });
    }} />
  </div>;
}
