import type { ReactNode } from 'react';
import type { TapeState } from '../../api';

/**
 * MT4·U1 (book 10I §The design "Phone", MC-MT5): the ⋯'s drawer from the bottom — MEASURING TAPE, the tape's status (a
 * dot and the tape's own text, the same wording as the Mac's), its battery (hidden while unknown) and Reconnect tape.
 * The dimmed page behind it closes it ("Close menu"). MTC3: the page adds its own rows under it (`children`: Start over…).
 */
export function TapeDrawer({ open, tape, onReconnect, onClose, children }: { open: boolean; tape: TapeState | undefined; onReconnect: () => void; onClose: () => void; children?: ReactNode }) {
  if (!open) return null;
  return <>
    <button type="button" className="pm-drawer-backdrop" aria-label="Close menu" onClick={onClose} />
    <div className="pm-drawer" role="dialog" aria-label="More options" data-testid="tape-drawer">
      <div className="pm-grab" />
      <div className="pm-caps pm-drawer-caps">Measuring tape</div>
      <div className="pm-drawer-row">
        <span>Status</span>
        <span className="pm-drawer-status"><span className="pm-dot" data-status={tape?.status ?? 'unknown'} aria-hidden="true" /><span data-testid="tape-status">{tape?.text ?? ''}</span></span>
      </div>
      {tape?.battery != null && <div className="pm-drawer-row">
        <span>Battery</span>
        <span className="pm-mono pm-drawer-value" data-testid="tape-battery">{tape.battery}%</span>
      </div>}
      <button type="button" className="pm-drawer-row pm-drawer-button" onClick={onReconnect}>
        <span>Reconnect tape</span>
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d="M9 18l6-6-6-6" /></svg>
      </button>
      {children}
    </div>
  </>;
}
