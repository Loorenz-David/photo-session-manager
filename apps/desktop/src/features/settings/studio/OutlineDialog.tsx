import { useCallback, useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent as ReactMouseEvent } from 'react';
import { Dialog, PrimaryButton, QuietButton } from '@/components/settings-kit';
import { FourPointHandles, movedPoint } from '@/features/compose/FourPointHandles';
import type { Box } from '@/features/compose/geometry';
import type { Point } from '@/features/compose/perspective';
import '@/features/compose/compose.css';
import { previewUrl } from '@/services/sessions';
import { studioSetOutline } from '@/services/studio';
import { STUDIO_TEXTS, refusalText, studioAnswered } from './useStudio';

/** The outline shown while the set has none of the person's own: the wide plate's whole frame. */
const WHOLE_FRAME: Point[] = [[0, 0], [1, 0], [1, 1], [0, 1]];
/** A click this close to an edge (stage pixels) adds a point there. */
const EDGE_REACH_PX = 10;
/** An outline keeps at least three points (the service refuses fewer). */
const MIN_POINTS = 3;
/** The stage's shape until the plate's picture has loaded (the camera's 3 : 2). */
const DEFAULT_ASPECT = 3 / 2;

/** The distance from `p` to the segment `a`–`b` (all in stage pixels). */
function distanceToSegment(p: { x: number; y: number }, a: { x: number; y: number }, b: { x: number; y: number }): number {
  const [dx, dy] = [b.x - a.x, b.y - a.y];
  const length2 = dx * dx + dy * dy;
  const t = length2 === 0 ? 0 : Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / length2));
  return Math.hypot(p.x - (a.x + t * dx), p.y - (a.y + t * dy));
}

/**
 * The outline with a point added at `at` (stage pixels) on the nearest edge, when the click is within reach of one;
 * `null` otherwise.
 */
export function withPointOnEdge(points: readonly Point[], at: { x: number; y: number }, box: Box): Point[] | null {
  const px = (point: Point) => ({ x: box.left + point[0] * box.width, y: box.top + point[1] * box.height });
  let best = -1;
  let bestDistance = Infinity;
  points.forEach((point, i) => {
    const distance = distanceToSegment(at, px(point), px(points[(i + 1) % points.length]));
    if (distance < bestDistance) { best = i; bestDistance = distance; }
  });
  if (best < 0 || bestDistance > EDGE_REACH_PX) return null;
  const added: Point = [Math.min(1, Math.max(0, (at.x - box.left) / box.width)), Math.min(1, Math.max(0, (at.y - box.top) / box.height))];
  return [...points.slice(0, best + 1), added, ...points.slice(best + 1)];
}

/**
 * SC8 Task 2 (book `10L` MC-SR6a, §Design "Edit outline…"): the set's outline as draggable points over the wide plate's
 * picture (its analysis rendition, `previewPath`; the stage takes the picture's shape so fractions of the stage are
 * fractions of the plate). A point follows the pointer (NE17's handles); a click on an edge adds a point there; Backspace removes the
 * selected point (three stay at least); the arrow keys move it by a pixel (Shift: ten). Save sends the polygon as
 * fractions of the wide plate (`studioSetOutline`).
 */
export function OutlineDialog({ open, onOpenChange, region, previewPath = null }: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** The wide plate's picture on disk; `null` when there is none (a plain stage). */
  previewPath?: string | null;
  /** The set's outline (fractions of the wide plate), `null` while it follows the automatic one. */
  region: readonly (readonly (number | null)[])[] | null;
}) {
  const [points, setPoints] = useState<Point[]>(() => (region && region.length >= MIN_POINTS ? region.map(([x, y]) => [x ?? 0, y ?? 0] as Point) : WHOLE_FRAME));
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [aspect, setAspect] = useState(DEFAULT_ASPECT);
  const stageRef = useRef<HTMLDivElement | null>(null);
  const [stage, setStage] = useState<{ left: number; top: number; width: number; height: number } | null>(null);
  const measure = useCallback(() => {
    const rect = stageRef.current?.getBoundingClientRect();
    if (rect) setStage({ left: rect.left, top: rect.top, width: rect.width, height: rect.height });
  }, []);
  useEffect(() => {
    if (!open) return;
    const frame = window.requestAnimationFrame(measure);
    measure();
    window.addEventListener('resize', measure);
    return () => { window.cancelAnimationFrame(frame); window.removeEventListener('resize', measure); };
  }, [measure, open, aspect]);
  const box: Box | null = stage && stage.width > 0 && stage.height > 0 ? { left: 0, top: 0, width: stage.width, height: stage.height } : null;

  const focused = () => Number((document.activeElement as HTMLElement | null)?.dataset.index);
  const keys = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    const index = focused();
    if (!Number.isInteger(index) || index < 0 || index >= points.length) return;
    if (event.key === 'Backspace' || event.key === 'Delete') {
      event.preventDefault();
      if (points.length > MIN_POINTS) setPoints(points.filter((_, i) => i !== index));
      return;
    }
    if (!box) return;
    const step = event.shiftKey ? 10 : 1;
    const delta = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[event.key];
    if (!delta) return;
    event.preventDefault();
    setPoints(movedPoint(points, index, delta[0], delta[1], box));
  };
  const click = (event: ReactMouseEvent<HTMLDivElement>) => {
    if (!box || !stage || (event.target as HTMLElement).closest('.perspective-handle')) return;
    const added = withPointOnEdge(points, { x: event.clientX - stage.left, y: event.clientY - stage.top }, box);
    if (added) setPoints(added);
  };
  const save = () => {
    setSaving(true);
    setError(null);
    studioSetOutline(points.map(([x, y]) => [x, y])).then(view => {
      studioAnswered(view);
      onOpenChange(false);
    }, cause => { setError(refusalText(cause)); }).finally(() => setSaving(false));
  };

  return <Dialog open={open} onOpenChange={onOpenChange} title={STUDIO_TEXTS.outlineTitle}
    footer={<>
      <QuietButton onClick={() => onOpenChange(false)}>{STUDIO_TEXTS.cancel}</QuietButton>
      <PrimaryButton onClick={save} disabled={saving}>{STUDIO_TEXTS.save}</PrimaryButton>
    </>}>
    <p className="sk-dialog-note">{STUDIO_TEXTS.outlineNote}</p>
    <p className="sk-dialog-note">{STUDIO_TEXTS.outlineHint}</p>
    <div ref={stageRef} className="outline-stage" aria-label="Wide plate" onKeyDown={keys} onClick={click}
      style={{ position: 'relative', width: '100%', aspectRatio: String(aspect), maxHeight: '60vh', overflow: 'hidden', borderRadius: 8, background: 'var(--sk-stage)', touchAction: 'none', userSelect: 'none' }}>
      {previewPath && <img src={previewUrl(previewPath)} alt={STUDIO_TEXTS.widePlate} draggable={false}
        onLoad={event => { const { naturalWidth: w, naturalHeight: h } = event.currentTarget; if (w > 0 && h > 0) setAspect(w / h); }}
        style={{ position: 'absolute', inset: 0, width: '100%', height: '100%', objectFit: 'fill', pointerEvents: 'none' }} />}
      {box && stage && <FourPointHandles box={box} points={points} onChange={setPoints} origin={{ left: stage.left, top: stage.top }} />}
    </div>
    {error && <p className="sk-dialog-note" role="alert">{error}</p>}
  </Dialog>;
}
