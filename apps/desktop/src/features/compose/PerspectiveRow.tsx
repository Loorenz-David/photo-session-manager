import { Hint } from '@/components/ui/tooltip';
import { ASPECT_RANGE } from './perspective';

/** NE17 (MC-ND13 §7, NE16·C5(d)): why the button is off on a photo Capture One develops. */
export const PERSPECTIVE_NEEDS_NATIVE = 'Develop this photo natively to use the perspective';

export type PerspectiveRowProps = {
  /** The photo is developed natively (only such a photo takes a perspective). */
  native: boolean;
  /** The four points are being placed. */
  placing: boolean;
  /** The photo has a perspective (Clear removes it). */
  hasPerspective: boolean;
  /** The fine tune `t` (0.5…2.0, default 1). */
  aspect: number;
  /** The placed points form a usable rectangle (Apply is on). */
  valid: boolean;
  onToggle: () => void;
  onAspect: (value: number) => void;
  onClear: () => void;
  onApply: () => void;
};

/**
 * NE17 (book `10K` §Design 1): Composition's Perspective row — "4 points" (key K) — and, while placing, the line that
 * says what to do, the Aspect fine tune and Clear / Apply.
 */
export function PerspectiveRow({ native, placing, hasPerspective, aspect, valid, onToggle, onAspect, onClear, onApply }: PerspectiveRowProps) {
  const button = (
    <button type="button" className="compose-tool" aria-pressed={placing} disabled={!native} title={native ? undefined : PERSPECTIVE_NEEDS_NATIVE} onClick={onToggle}>
      {placing ? 'Placing 4 points…' : '4 points'}
    </button>
  );
  return <>
    <div className="compose-field perspective-row">
      <span>Perspective</span>
      {native ? <Hint text={{ name: '4 points', key: 'K', description: 'Square up a surface from its four corners' }}>{button}</Hint> : button}
      <span className="perspective-key">K</span>
    </div>
    {placing && <div className="perspective-panel" role="group" aria-label="Perspective">
      <p className="perspective-note">Drag the four points onto the surface’s corners. It becomes a true rectangle.</p>
      <label className="compose-field perspective-aspect"><span>Aspect</span>
        <input type="range" aria-label="Aspect" min={ASPECT_RANGE[0]} max={ASPECT_RANGE[1]} step={0.01} value={aspect} onChange={event => onAspect(Number(event.target.value))} />
        <output>{aspect.toFixed(2)}</output>
      </label>
      <div className="compose-actions">
        <button type="button" className="compose-tool" disabled={!hasPerspective} onClick={onClear}>Clear</button>
        <button type="button" className="compose-tool" disabled={!valid} onClick={onApply}>Apply</button>
      </div>
    </div>}
  </>;
}
