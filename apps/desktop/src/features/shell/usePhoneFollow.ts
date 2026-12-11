import { useEffect, useRef } from 'react';
import { toast } from 'sonner';
import { leaveThen } from '@/lib/routes';
import { onPhoneOpenedSession } from '@/services/events';
import { freshRead, reads } from '@/lib/query/reads';

export const OPENED_ON_THE_PHONE_TEXT = 'Opened on the phone';
export const OPENED_ON_THE_PHONE_TOAST_ID = 'opened-on-the-phone';

/** What `useCaptureTarget` offers the follower (CR23 MF2): the window's own switches and the followed target. */
export type CaptureTargetControl = {
  /** MF2 (c): `target` (a session id or `null`) counts as already switched: no second activate or deactivate. */
  follow: (target: number | null) => void;
  /** MF2 (b): resolves once none of the window's own switches (`activateSession` / `deactivateSession`) is unanswered. */
  whenIdle: () => Promise<void>;
  /** Whether one of the window's own switches is unanswered now. */
  busy: () => boolean;
};

type Options = {
  /** The window's capture target now (`captureTarget(nav)`; `undefined` = none). */
  target: number | undefined;
  capture: CaptureTargetControl;
  /** An ordinary navigation (`undefined` = the Sessions page; a visit ends). */
  navigate: (sessionId?: number) => void;
  /** MF4: closes what acts on the target being left (the New session and assign dialogs). */
  onFollow: () => void;
};

/** A session id, or `null` for no session (Unassigned counts as none). */
function asTarget(sessionId: number | undefined): number | null {
  return sessionId === undefined || sessionId === 1 ? null : sessionId;
}

/**
 * CR23 MF1–MF4 (book 10J LV-D26 (6)): the Mac window follows a session the phone opened or left (`phone_opened_session`).
 * The phone already switched (one action, one switch), so the target is marked switched before the navigation and the
 * window never activates or deactivates it again. While one of the window's own switches is answering, it waits for
 * them and follows what the Mac then says is active (the last switch made wins). Subscribed through a promise with a
 * `catch` (`CaptureToasts`' pattern), so a test that mocks the events module without this listener keeps rendering.
 */
export function usePhoneFollow({ target, capture, navigate, onFollow }: Options) {
  const latest = useRef({ target, capture, navigate, onFollow });
  latest.current = { target, capture, navigate, onFollow };

  useEffect(() => {
    let alive = true;
    let off: (() => void) | undefined;

    const followTo = (to: number | null) => {
      const { target: now, capture: control, navigate: go, onFollow: close } = latest.current;
      const current = asTarget(now);
      // MF2 (a): already there.
      if (current === to) return;
      // MF2 (c): leaving when the window shows no session changes nothing.
      if (to === null && current === null) return;
      control.follow(to);
      close();
      if (to === null) {
        leaveThen('#/', () => go(undefined));
        return;
      }
      leaveThen(`#/session/${to}`, () => go(to));
      // MF2 (d): one toast id, for a session only.
      toast(OPENED_ON_THE_PHONE_TEXT, { id: OPENED_ON_THE_PHONE_TOAST_ID });
    };

    const handle = (to: number | null) => {
      if (!alive) return;
      const control = latest.current.capture;
      if (!control.busy()) {
        followTo(to);
        return;
      }
      // MF2 (b): the window's own switch is answering: wait, then follow what the Mac says is active.
      control
        .whenIdle()
        // CR30 (QC7): what the Mac says is active now (fresh: the window's own switches just answered), kept under its key.
        .then(() => freshRead(reads.activeSession()))
        .then(session => {
          if (alive) followTo(session ? asTarget(session.id) : null);
        })
        .catch(() => undefined);
    };

    Promise.resolve()
      .then(() => onPhoneOpenedSession(event => handle(event.session_id)))
      .then(stop => {
        if (alive) off = stop;
        else stop();
      })
      .catch(() => undefined);
    return () => {
      alive = false;
      off?.();
    };
  }, []);
}
