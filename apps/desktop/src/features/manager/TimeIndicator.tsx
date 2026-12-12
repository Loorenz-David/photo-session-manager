import { useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';
import { QuietButton, StatusPill } from '@/components/settings-kit';
import { reads, useWindowQuery } from '@/lib/query';
import { openSettingsSection } from '@/features/settings/SettingsNav';
import { workContinue, workWakeRetry, type WorkState } from '@/services/work';
import { stateView, type IndicatorAction } from './texts';
import './manager.css';

/** How long "Tracking resumed" stays before the state that follows it (D5). The indicator's only timer. */
const RESUMED_MS = 4000;
const RESUMED: WorkState = { state: 'resumed', sku: null, kind: null, note: null, phase: null, needs_operator: false, photographer: null };

function failed(what: string) {
  return (error: unknown) => { toast.error(`${what}: ${(error as Error)?.message ?? String(error)}`); };
}

/** What a state's action does. Continue and Track here are one command (D3); the Mac only records them. */
function run(action: IndicatorAction): void {
  if (action.kind === 'continue') workContinue().catch(failed('Could not continue tracking'));
  else if (action.kind === 'retry') workWakeRetry().catch(failed('Could not start Manager'));
  else openSettingsSection('manager');
}

/**
 * The header's time indicator (book 09D §6.4, §6.7, card 7; MG5): what Manager is being told, in words, as the kit's
 * status pill, with the one action the state offers. It follows the kept `work_state` (`work_changed` reads it
 * again) and shows nothing while idle or with no tracked item. The window computes and shows no time: the words come
 * from `stateView`, and the only timer keeps "Tracking resumed" on screen for 4 s.
 */
export function TimeIndicator() {
  const state = useWindowQuery(reads.workState()).data;
  const [resumed, setResumed] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const isResumed = state?.state === 'resumed';
  useEffect(() => {
    if (!isResumed || timer.current !== null) return;
    setResumed(true);
    timer.current = setTimeout(() => { timer.current = null; setResumed(false); }, RESUMED_MS);
  }, [isResumed]);
  useEffect(() => () => { if (timer.current !== null) clearTimeout(timer.current); }, []);

  const view = state ? stateView(resumed ? RESUMED : state) : null;
  if (!view) return null;
  const { action } = view;
  if (action?.kind === 'link') {
    return <span className="mg-indicator" title={view.text}>
      <QuietButton className="mg-indicator-link" onClick={() => run(action)}>
        <StatusPill tone={view.tone} detail={view.detail}>{view.text}</StatusPill>
      </QuietButton>
    </span>;
  }
  return <span className="mg-indicator" title={view.text}>
    <StatusPill tone={view.tone} detail={view.detail} action={action && { label: action.label, onClick: () => run(action) }}>{view.text}</StatusPill>
  </span>;
}
