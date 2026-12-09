import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { SaveStatusHandle } from './useSaveStatus';

export type UndoEntry = { label: string; undo: () => Promise<void> };

export type UndoStack = {
  push: (entry: UndoEntry) => void;
  undo: () => void;
  canUndo: boolean;
  clear: () => void;
};

/** UD.2: a page keeps at most this many changes to undo; one more drops the oldest. */
export const UNDO_LIMIT = 40;

/** ⌘Z inside a field is the field's own undo. */
function inField(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest('input, textarea, select, [contenteditable]:not([contenteditable="false"])') !== null;
}

/** A dialog is open: ⌘Z belongs to what is behind it only once it is closed (UD.2; as the Assistant's Esc waits). */
function dialogOpen(): boolean {
  return document.querySelector('[role="dialog"], [role="alertdialog"]') !== null;
}

/** UD.2 (MC-VA6, VA-D3): the undo stack of one always-saved page. An entry is the inverse command(s) of one change
 *  (UD.3). `undo()` pops the newest and runs it through the page's save status (`Undone`, or `Not saved` when it
 *  fails; a failed undo is not put back). ⌘Z on the page runs it, except from a field or while a dialog is open. */
export function useUndoStack(save?: Pick<SaveStatusHandle, 'track'>): UndoStack {
  const entries = useRef<UndoEntry[]>([]);
  const [count, setCount] = useState(0);
  const track = save?.track;

  const push = useCallback((entry: UndoEntry) => {
    entries.current.push(entry);
    if (entries.current.length > UNDO_LIMIT) entries.current.shift();
    setCount(entries.current.length);
  }, []);

  const undo = useCallback(() => {
    const entry = entries.current.pop();
    if (!entry) return;
    setCount(entries.current.length);
    let done: Promise<void>;
    try { done = Promise.resolve(entry.undo()); } catch (error) { done = Promise.reject(error); }
    if (track) track(done, undefined, 'undone');
    else done.catch(() => undefined);
  }, [track]);

  const clear = useCallback(() => {
    entries.current = [];
    setCount(0);
  }, []);

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (!event.metaKey || event.shiftKey || event.key.toLowerCase() !== 'z') return;
      if (inField(event.target) || dialogOpen() || entries.current.length === 0) return;
      event.preventDefault();
      undo();
    }
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [undo]);

  return useMemo(() => ({ push, undo, canUndo: count > 0, clear }), [push, undo, count, clear]);
}
