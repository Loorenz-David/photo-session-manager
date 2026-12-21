import { useRef, useState, type PointerEvent as ReactPointerEvent } from 'react';
import type { Frame } from '@/services/compositions';
import type { Box } from './geometry';
import type { Point } from './perspective';

/** Where a handle's fraction sits in stage pixels (`box`: where the picture is drawn). */
export function handleAt(box: Box, point: Point): { x: number; y: number } {
  return { x: box.left + point[0] * box.width, y: box.top + point[1] * box.height };
}

const clamp01 = (value: number) => Math.min(1, Math.max(0, value));

/** The points with point `index` moved by `(dx, dy)` pixels of the picture as drawn in `box` (kept on the picture). */
export function movedPoint(points: readonly Point[], index: number, dx: number, dy: number, box: Box): Point[] {
  return points.map((point, i) => (i === index ? [clamp01(point[0] + dx / box.width), clamp01(point[1] + dy / box.height)] : point));
}

type HandlesProps = {
  /** Where the picture is drawn, in the overlay's own pixels. */
  box: Box;
  /** The four points, fractions of the picture, in the order the handles were placed. */
  points: readonly Point[];
  onChange: (points: Point[]) => void;
  /** The lines' order (default: `points`); NE17 draws the quadrilateral as seen. */
  outline?: readonly Point[];
  /** False: the lines show in the warning colour. Absent: no judgement. */
  valid?: boolean;
  /** The overlay's top-left corner in client pixels (pointer positions are made local with it). */
  origin: { left: number; top: number };
  /** The handle being dragged (its index), or null when the drag ends. */
  onDrag?: (index: number | null) => void;
};

/**
 * NE17 (book `10K` §Design 1; NE19's chart dialog and SC8's outline editor reuse it): four handles over a picture with
 * the lines between them. Points in, points out: a handle follows the pointer (kept on the picture); a handle is a
 * button, so it takes the focus, and the owner of the keys moves the focused one (`movedPoint`). `valid === false`
 * draws the lines in the warning colour.
 */
export function FourPointHandles({ box, points, onChange, outline = points, valid, origin, onDrag }: HandlesProps) {
  const drag = useRef<{ index: number; pointerId: number; offset: { x: number; y: number } } | null>(null);
  const local = (event: ReactPointerEvent) => ({ x: event.clientX - origin.left, y: event.clientY - origin.top });
  const down = (index: number) => (event: ReactPointerEvent<HTMLButtonElement>) => {
    if (!event.isPrimary || event.button !== 0) return;
    event.preventDefault();
    event.currentTarget.focus();
    try {
      event.currentTarget.setPointerCapture(event.pointerId);
    } catch {
      // The pointer cannot be captured; the handle's own moves still follow it.
    }
    const at = handleAt(box, points[index]);
    const p = local(event);
    drag.current = { index, pointerId: event.pointerId, offset: { x: p.x - at.x, y: p.y - at.y } };
    onDrag?.(index);
  };
  const move = (event: ReactPointerEvent) => {
    const now = drag.current;
    if (!now || now.pointerId !== event.pointerId) return;
    const p = local(event);
    const next: Point = [clamp01((p.x - now.offset.x - box.left) / box.width), clamp01((p.y - now.offset.y - box.top) / box.height)];
    onChange(points.map((point, i) => (i === now.index ? next : point)));
  };
  const up = (event: ReactPointerEvent) => {
    if (!drag.current || drag.current.pointerId !== event.pointerId) return;
    drag.current = null;
    onDrag?.(null);
  };
  const line = outline.map(point => handleAt(box, point)).map(p => `${p.x},${p.y}`).join(' ');
  return <>
    <svg className="perspective-lines" aria-hidden>
      <polygon className={valid === false ? 'perspective-outline is-warning' : 'perspective-outline'} points={line} />
    </svg>
    {points.map((point, index) => {
      const at = handleAt(box, point);
      return <button
        key={index}
        type="button"
        className="perspective-handle"
        data-index={index}
        aria-label={`Point ${index + 1}`}
        style={{ left: at.x, top: at.y }}
        onPointerDown={down(index)}
        onPointerMove={move}
        onPointerUp={up}
        onPointerCancel={up}
        onLostPointerCapture={up}
      />;
    })}
  </>;
}

type PlaceProps = {
  /** The stage's client box (the place view covers it). */
  stage: Box;
  /** The un-warped source picture (the preview, the source frame scaled, MC-ND13 §1). */
  src: string;
  /** The source frame, when known; else the picture's own size is read when it has loaded. */
  source: Frame | null;
  onSource: (frame: Frame) => void;
  /** Where the picture is drawn in the view (null until the source is known). */
  box: Box | null;
  points: readonly Point[];
  onPoints: (points: Point[]) => void;
  outline: readonly Point[];
  valid: boolean;
  /** The loupe is held (Z) or pinned: it shows at the last handle touched. */
  loupe: boolean;
};

/**
 * NE17 task 3: placing the four points. The view covers the stage with the un-warped source picture (the photo's
 * points are fractions of it, before turns) and the four handles, with a loupe at the handle being dragged (or, while
 * the loupe is held, the last one touched) — as the framing handles have one. The framing stays where it is underneath.
 */
export function PerspectivePlace({ stage, src, source, onSource, box, points, onPoints, outline, valid, loupe }: PlaceProps) {
  const [dragging, setDragging] = useState<number | null>(null);
  const [last, setLast] = useState<number | null>(null);
  const shownAt = dragging ?? (loupe ? last : null);
  const drawn = box ?? { left: 0, top: 0, width: stage.width, height: stage.height };
  return <div className="perspective-place" aria-label="Perspective points">
    <img
      src={src}
      alt=""
      draggable={false}
      style={{ left: drawn.left, top: drawn.top, width: drawn.width, height: drawn.height, visibility: box ? undefined : 'hidden' }}
      onLoad={event => {
        const image = event.currentTarget;
        if (image.naturalWidth > 0 && image.naturalHeight > 0) onSource({ w: image.naturalWidth, h: image.naturalHeight });
      }}
    />
    {box && source && <>
      <FourPointHandles box={box} points={points} onChange={onPoints} outline={outline} valid={valid} origin={stage} onDrag={index => { setDragging(index); if (index !== null) setLast(index); }} />
      {shownAt !== null && <PointLoupe src={src} source={source} at={handleAt(box, points[shownAt])} point={points[shownAt]} />}
    </>}
  </div>;
}

/** The framing handles' loupe (240 px, the picture at the source frame's pixels) centred on a point. */
function PointLoupe({ src, source, at, point }: { src: string; source: Frame; at: { x: number; y: number }; point: Point }) {
  return <div className="compose-loupe perspective-loupe" style={{ left: at.x + 16, top: at.y + 16 }}>
    <img src={src} alt="100 percent preview" draggable={false} style={{ position: 'absolute', maxWidth: 'none', width: source.w, height: source.h, left: 120 - point[0] * source.w, top: 120 - point[1] * source.h }} />
    <span className="perspective-loupe-cross" aria-hidden />
  </div>;
}
