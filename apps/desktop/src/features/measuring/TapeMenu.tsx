import { Popover } from 'radix-ui';
import { toast } from 'sonner';
import { reads, useWindowQuery } from '@/lib/query';
import { statusLine } from '@/lib/measuring/words';
import { tapeReconnect, type RunView } from '@/services/measuring';
import { errorText } from './runAction';

/**
 * MT2·U1 (book 10I §What the photographer gets item 1, MC-MT5; the design's small menu): the ⋯ button and its menu —
 * TAPE, the tape's name, its status line, battery and Reconnect tape. The button carries a mark only while the tape
 * needs action. The tape's state is the window's kept answer (`tape_changed` writes it whole).
 */
export function TapeMenu({ views }: { views: RunView['views'] }) {
  const tape = useWindowQuery(reads.tape()).data;
  const needsAction = tape?.status === 'needs_action';
  const reconnect = () => { tapeReconnect().catch(error => toast.error(errorText(error))); };
  return <Popover.Root>
    <Popover.Trigger asChild>
      <button type="button" className="mt-icon-button" aria-label="More options" data-needs-action={needsAction ? 'true' : undefined}>
        <svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><circle cx="5" cy="12" r="1.8" /><circle cx="12" cy="12" r="1.8" /><circle cx="19" cy="12" r="1.8" /></svg>
      </button>
    </Popover.Trigger>
    <Popover.Portal>
      <Popover.Content className="mt-menu" aria-label="More options" align="end" sideOffset={6}>
        <div className="mt-caps">Tape</div>
        <div className="mt-menu-tape">
          <span className="mt-menu-dot" data-status={tape?.status ?? 'unknown'} aria-hidden="true" />
          <div className="mt-menu-text">
            {tape?.name && <div className="mt-menu-name">{tape.name}</div>}
            <div className="mt-menu-status">{statusLine(tape, views)}</div>
          </div>
          {tape?.battery != null && <span className="mt-mono mt-menu-battery">{tape.battery}%</span>}
        </div>
        <button type="button" className="mt-menu-button" onClick={reconnect}>Reconnect tape</button>
      </Popover.Content>
    </Popover.Portal>
  </Popover.Root>;
}
