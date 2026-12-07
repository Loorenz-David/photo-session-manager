import { useState } from 'react';
import { buzz, HAPTIC } from '../gestures';

type Props = {
  /** Long shots turn the viewport; the menu and next buttons turn with it. */
  rotated: boolean;
  /** CR23 PS7: `done` draws Done (a check in the arrow's 20 px box) on the same button. */
  next: { enabled: boolean; label: string; done?: boolean };
  /** CR23 PS2: the shutter takes presses (off while the phone goes to a session the Mac has not opened). */
  capture?: boolean;
  onMenu: () => void;
  onCapture: () => void;
  onNext: () => void;
};

/** Design §2 control bar: menu · shutter · next. It never moves, whatever the image's shape. */
export function ControlBar({ rotated, next, capture = true, onMenu, onCapture, onNext }: Props) {
  const [pressing, setPressing] = useState(false);
  const turn = { transform: `rotate(${rotated ? 90 : 0}deg)` };
  return <div className="ph-controls">
    <button type="button" className="ph-round ph-menu" aria-label="Item" style={turn} onClick={onMenu}>
      <span /><span /><span />
    </button>
    <div className="ph-shutter" role="button" aria-label="Capture" aria-disabled={capture ? undefined : true} style={capture ? undefined : { opacity: 0.3 }}
      onPointerDown={() => {
        if (!capture) return;
        buzz(HAPTIC.shutterPress);
        setPressing(true);
      }}
      onPointerUp={() => {
        if (!pressing || !capture) return;
        setPressing(false);
        onCapture();
      }}
      // Design: sliding off the button cancels.
      onPointerLeave={() => setPressing(false)} onPointerCancel={() => setPressing(false)} onContextMenu={event => event.preventDefault()}>
      <div className="ph-shutter-disc" data-testid="shutter-disc" style={{ transform: `scale(${pressing ? 0.86 : 1})` }} />
    </div>
    <div className="ph-next" style={turn}>
      <button type="button" className="ph-round" aria-label={next.label} data-testid="next" style={{ opacity: next.enabled ? 1 : 0.3 }}
        onClick={() => {
          if (next.enabled) onNext();
        }}>
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
          <path d={next.done ? 'M5 12.5l4.5 4.5L19 7.5' : 'M5 12h14M13 6l6 6-6 6'} />
        </svg>
      </button>
      <span className="ph-next-label">{next.label}</span>
    </div>
  </div>;
}
