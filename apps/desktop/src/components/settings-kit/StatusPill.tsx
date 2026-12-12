import type { ReactNode } from 'react';
import { QuietButton } from './buttons';

export type StatusTone = 'neutral' | 'ok' | 'warn' | 'error' | 'busy';

/** The kit's status pill: one short state ("Connected") with its tone as a dot, or the kit's spinner while `busy`.
 *  `action` is the one thing to do about it ("Try again"), beside the pill; `detail` a quiet line under it (what is
 *  happening, or why). The pill itself is the `role="status"` element, so a change of its text is announced. */
export function StatusPill({ tone, children, action, detail }: {
  tone: StatusTone;
  children: ReactNode;
  action?: { label: string; onClick: () => void };
  detail?: string;
}) {
  return <span className="sk-status">
    <span className="sk-status-line">
      <span className="sk-status-pill" role="status" aria-live="polite" data-tone={tone}>
        {tone === 'busy' ? <span className="sk-spinner" aria-hidden="true" /> : <span className="sk-status-dot" aria-hidden="true" />}
        <span className="sk-status-text">{children}</span>
      </span>
      {action && <QuietButton onClick={action.onClick}>{action.label}</QuietButton>}
    </span>
    {detail && <span className="sk-status-detail">{detail}</span>}
  </span>;
}
