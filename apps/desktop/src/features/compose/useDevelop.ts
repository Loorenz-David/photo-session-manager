import { useRef } from 'react';
import { reads, useWindowQuery } from '@/lib/query';
import type { DevelopControl, DevelopView } from '@/services/develop';
import type { SourceTag } from '@/features/workspace/useWorkspaceState';

let gestures = 0;

/**
 * NE9 (book `05A` MC-30, 10K §What the photographer gets 2): a new gesture's id. Every `developAdjust` of one drag or
 * one key-repeat run carries the same id, so the Mac keeps them as one undo step; two gestures never share one.
 */
export function gestureId(): string {
  gestures += 1;
  const random = typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function' ? crypto.randomUUID() : Math.random().toString(36).slice(2);
  return `g${gestures}-${random}`;
}

export type ThrottleLatest<T> = {
  /** Sends `value` now when nothing is in flight; otherwise keeps it as the next one (replacing an older waiting value). */
  push: (value: T) => void;
  /** Forgets the waiting value (the one in flight still finishes). */
  drop: () => void;
};

/**
 * NE9 (MC-ND15 §2 "the newest wins"): at most one `send` in flight; values pushed meanwhile replace each other and only
 * the newest is sent when the flight lands (a failed flight lands too).
 */
export function throttleLatest<T>(send: (value: T) => Promise<unknown>): ThrottleLatest<T> {
  let flying = false;
  let waiting: { value: T } | null = null;
  const fly = (value: T) => {
    flying = true;
    let flight: Promise<unknown>;
    try {
      flight = send(value);
    } catch (error) {
      flight = Promise.reject(error);
    }
    void Promise.resolve(flight).catch(() => undefined).then(() => {
      flying = false;
      const next = waiting;
      waiting = null;
      if (next) fly(next.value);
    });
  };
  return {
    push: value => {
      if (flying) waiting = { value };
      else fly(value);
    },
    drop: () => { waiting = null; },
  };
}

/** NE9: the open photo's develop view (`qk.develop`, kept; `develop_changed` reads it again). */
export function useDevelopView(photoId: number): DevelopView | undefined {
  const { data } = useWindowQuery({ ...reads.develop(photoId), enabled: photoId > 0 });
  return data && data.photo_id === photoId ? data : undefined;
}

/** NE9: the control registry (`qk.developControls`), so no slider hard-codes a range. */
export function useDevelopControls(enabled: boolean): DevelopControl[] | undefined {
  const { data } = useWindowQuery({ ...reads.developControls(), enabled });
  return data;
}

/**
 * NE9 Task 6 (PC-2, 10K §Design 3): whether the editor shows the photo's native rendering. The tag says so; while a
 * change makes the native preview stale (the window then falls back to Capture One's picture until the new one is
 * saved) the editor stays on Native for the photo it was on Native for, so the section does not flicker away.
 */
export function useNativeShown(photoId: number, view: DevelopView | undefined, tag: SourceTag | null): boolean {
  const remembered = useRef<number | null>(null);
  if (tag?.label === 'Native') {
    remembered.current = photoId;
    return true;
  }
  if (remembered.current === photoId && view?.stale) return true;
  if (tag !== null || remembered.current !== photoId) remembered.current = null;
  return false;
}
