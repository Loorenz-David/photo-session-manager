import { useEffect, useState } from 'react';
import { reads, useWindowQuery } from '@/lib/query';
import type { WorkState } from '@/services/work';
import { stateView, type IndicatorView } from './texts';

/** How long "Tracking resumed" stays before the state that follows it (D5). The only timer of the tracking state. */
const RESUMED_MS = 4000;
const RESUMED: WorkState = { state: 'resumed', sku: null, kind: null, note: null, phase: null, needs_operator: false, photographer: null };

/**
 * The tracker's state as the window shows it (book 09D §6.4; §12 AV): the kept `work_state` (`work_changed` reads it
 * again) and its words through `stateView`. D5: once `resumed` arrives, "Tracking resumed" stays for 4 s whatever
 * follows, then the state that followed shows; a second `resumed` inside those 4 s does not move their end. One effect
 * starts the timer and clears it, so a second run of the effects (StrictMode) starts it again instead of leaving the
 * words stuck. The window computes no time: this is the only timer.
 */
export function useTrackerView(): { state: WorkState | undefined; view: IndicatorView | null } {
  const state = useWindowQuery(reads.workState()).data;
  const isResumed = state?.state === 'resumed';
  const [holding, setHolding] = useState(false);
  useEffect(() => { if (isResumed) setHolding(true); }, [isResumed]);
  useEffect(() => {
    if (!holding) return;
    const timer = setTimeout(() => setHolding(false), RESUMED_MS);
    return () => clearTimeout(timer);
  }, [holding]);
  return { state, view: state ? stateView(holding ? RESUMED : state) : null };
}
