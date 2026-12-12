import { useEffect } from 'react';
import { workInput } from '@/services/work';

/** WR.2: at most one `workInput` per this many milliseconds (leading edge). */
export const WORK_INPUT_EVERY_MS = 15_000;

/**
 * MG3 (`master_plan_manager.md` §5 WR.2, MC-MG9 §1 (a)): a key-down, pointer-down or wheel event anywhere in the window
 * tells the time tracker the photographer is here. One capture-phase listener each on `window`; the first event calls
 * `workInput()` at once, later ones at most once per 15 s. Mounted once, in `App`. Only recorded: nothing waits on
 * Manager, and a failure is never shown (09D §1).
 */
export function useWorkInput(): void {
  useEffect(() => {
    let last: number | null = null;
    const signal = () => {
      const now = Date.now();
      if (last !== null && now - last < WORK_INPUT_EVERY_MS) return;
      last = now;
      workInput().catch(() => undefined);
    };
    const events = ['keydown', 'pointerdown', 'wheel'] as const;
    events.forEach(name => window.addEventListener(name, signal, { capture: true, passive: true }));
    return () => events.forEach(name => window.removeEventListener(name, signal, { capture: true }));
  }, []);
}
