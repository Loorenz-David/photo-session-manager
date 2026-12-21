import { useLayoutEffect, useMemo, useRef, type CSSProperties, type ReactNode } from 'react';
import type { CompositionValues, Frame, Perspective } from '@/services/compositions';
import { composedLayout, outsideReach } from './composed';
import { bandStyle, SIDES } from './OutsideRegion';
import { drawnPerspective, layerTransform, perspectiveOf } from './perspective';

type Props = { values: CompositionValues; frame: Frame; className: string; children: ReactNode; perspective?: Perspective | null };

/**
 * A photo drawn as composed (grid tile, stage). SC12 (MC-SR13 §3): where the rect reaches past the photo's edge, that
 * part of the picture is the neutral set colour (a band beside the frame's box, turning with it).
 */
export function ComposedPicture({ values, frame, className, children, perspective }: Props) {
  const layout = composedLayout(values, frame);
  const style = { aspectRatio: layout.ratio, '--composed-ratio': String(layout.ratioValue) } as CSSProperties;
  const reach = outsideReach(values);
  return <div className={className} style={style}>
    <div className="composed-frame" style={{ ...layout.frame, transform: layout.rotate }}>
      {perspective ? <PerspectiveLayer perspective={perspective} frame={frame} turns={values.quarter_turns} flip={values.flip}>{children}</PerspectiveLayer> : children}
      {SIDES.filter(side => reach[side] > 0).map(side => <span key={side} className="composed-outside" data-side={side} style={bandStyle(side, reach[side])} aria-hidden />)}
    </div>
    {values.kind === 'split' && <span className="composed-split" style={{ left: '50%' }} aria-hidden />}
  </div>;
}

/** The layer covers its parent's box (the turned frame's) and is warped about its top-left corner (inline: the phone has no editor styles). */
const LAYER_STYLE: CSSProperties = { position: 'absolute', inset: 0, transformOrigin: '0 0' };

type LayerProps = {
  perspective: Perspective;
  /** The composition's frame: the perspective frame (MC-ND13 §4). */
  frame: Frame;
  turns: number;
  flip: string;
  children: ReactNode;
};

/**
 * NE17 (book `10M` MC-ND13 §5): the photo drawn through its perspective. The layer covers the turned frame's box and
 * holds the picture as every editor lays it out (the preview — the source frame scaled, §1 — turned and flipped into
 * that box); its `matrix3d` (`layerTransform`) warps it by `H` before the turns and the flip, so straighten and rect
 * apply to the rectified photo. The matrix is in CSS pixels of the box, so the layer measures itself (layout size,
 * which transforms do not change) when it is drawn and whenever the box changes size (a zoom on the stage), and writes
 * the transform before the next paint. A photo without a perspective has no layer.
 */
export function PerspectiveLayer({ perspective, frame, turns, flip, children }: LayerProps) {
  const ref = useRef<HTMLDivElement>(null);
  const points = perspectiveOf(perspective)?.points ?? null;
  const key = points ? JSON.stringify(points) : null;
  // `key` is the points' value (the DTO array is a new object on every read).
  const drawn = useMemo(() => (points ? drawnPerspective(points, frame) : null), [key, frame.w, frame.h]);
  useLayoutEffect(() => {
    const element = ref.current;
    if (!element || !drawn) return undefined;
    const write = () => {
      const box = { w: element.offsetWidth, h: element.offsetHeight };
      if (box.w > 0 && box.h > 0) element.style.transform = layerTransform(drawn, turns, flip, box);
    };
    write();
    const observer = typeof ResizeObserver === 'function' ? new ResizeObserver(write) : null;
    observer?.observe(element);
    return () => observer?.disconnect();
  }, [drawn, turns, flip]);
  return <div ref={ref} className="perspective-layer" style={LAYER_STYLE}>{children}</div>;
}
