import type { CSSProperties } from 'react';
import type { Allowance } from './geometry';

/** The caption of the widest band (book `10L` §What the photographer gets 5: the outside is continued from the wide plate). */
export const OUTSIDE_CAPTION = 'Continued from the set';

type Side = keyof Allowance;
export const SIDES: readonly Side[] = ['left', 'right', 'top', 'bottom'];

const pct = (fraction: number) => `${Number((fraction * 100).toFixed(4))}%`;

/** Where a side's band sits around the picture's box (inline: the phone has no editor styles). */
export function bandStyle(side: Side, fraction: number): CSSProperties {
  switch (side) {
    case 'left':
      return { position: 'absolute', right: '100%', top: 0, width: pct(fraction), height: '100%' };
    case 'right':
      return { position: 'absolute', left: '100%', top: 0, width: pct(fraction), height: '100%' };
    case 'top':
      return { position: 'absolute', bottom: '100%', left: 0, width: '100%', height: pct(fraction) };
    case 'bottom':
      return { position: 'absolute', top: '100%', left: 0, width: '100%', height: pct(fraction) };
  }
}

type Props = {
  /** The room beyond each side of the turned frame (fractions of it), as it applies to the framing on screen. */
  allowance: Allowance;
};

/**
 * SC12 (book `10L` §Owed 2, `10M` MC-SR13 §2): the region past the photo's edge a framing may reach on a shot that allows
 * it, drawn in the editors (the Mac's stage and the phone's reframe editor) as a hatched light band beside each side with
 * an allowance, sized as a fraction of the picture, with the caption "Continued from the set" once, on the widest band.
 * It is a child of the picture's box (the element the editor moves and straightens), so it moves with the photo; the
 * picture itself is unchanged. The frame's outline and dimming lie above it, so the part of a band inside the frame shows
 * as any framed area. Without an allowance nothing is drawn.
 */
export function OutsideRegion({ allowance }: Props) {
  const sides = SIDES.filter(side => allowance[side] > 0);
  if (sides.length === 0) return null;
  // The widest band: a band's area is its fraction of the whole picture whichever side it is on (the first on a tie).
  const widest = sides.reduce((best, side) => (allowance[side] > allowance[best] ? side : best));
  return <>
    {sides.map(side => (
      <div key={side} className="outside-band" data-side={side} style={bandStyle(side, allowance[side])}>
        {side === widest && <span className="outside-caption">{OUTSIDE_CAPTION}</span>}
      </div>
    ))}
  </>;
}
