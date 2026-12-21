import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from 'react';

/** One curve point in the registry's unit: 0…1000 on both axes (MC-ND8 §2). */
export type CurvePoint = { x: number; y: number };

/** A curve holds at most five points (MC-ND8 §2). */
export const MAX_CURVE_POINTS = 5;
const FULL = 1000;

const clamp = (value: number, min: number, max: number) => Math.max(min, Math.min(max, Math.round(value)));

/**
 * NE11 core mechanism (MC-ND8 §2): point `index` moved towards `to`. The points keep x strictly increasing: a point stops
 * one unit before its neighbours (and at 0 / 1000 at the ends); y stays within 0…1000. At most five points. A list
 * that is not changed (an index out of range) comes back as given.
 */
export function movePoint(points: readonly CurvePoint[], index: number, to: CurvePoint): CurvePoint[] {
  if (index < 0 || index >= points.length) return points.slice(0, MAX_CURVE_POINTS);
  const low = index === 0 ? 0 : points[index - 1].x + 1;
  const high = index === points.length - 1 ? FULL : points[index + 1].x - 1;
  const next = points.slice();
  next[index] = { x: clamp(to.x, low, Math.max(low, high)), y: clamp(to.y, 0, FULL) };
  return next.slice(0, MAX_CURVE_POINTS);
}

/** A point added at `at` in x order, or `null` when the curve is full or a point already sits at that x. */
export function addPoint(points: readonly CurvePoint[], at: CurvePoint): { points: CurvePoint[]; index: number } | null {
  if (points.length >= MAX_CURVE_POINTS) return null;
  const point = { x: clamp(at.x, 0, FULL), y: clamp(at.y, 0, FULL) };
  if (points.some(other => other.x === point.x)) return null;
  const index = points.filter(other => other.x < point.x).length;
  const next = points.slice();
  next.splice(index, 0, point);
  return { points: next, index };
}

/** The registry's value as points (anything else reads as the straight curve). */
export function curveOf(value: unknown): CurvePoint[] {
  if (!Array.isArray(value)) return [];
  return value.filter((p): p is CurvePoint => typeof p?.x === 'number' && typeof p?.y === 'number').map(p => ({ x: p.x, y: p.y }));
}

const same = (a: readonly CurvePoint[], b: readonly CurvePoint[]) => a.length === b.length && a.every((p, i) => p.x === b[i].x && p.y === b[i].y);

type Props = {
  /** The curve's name ("RGB", "Red", …): the editor's accessible name reads "Curve, <label>". */
  label: string;
  points: readonly CurvePoint[];
  /** One save per gesture, on release (a point added, dragged or removed). */
  onSave: (points: CurvePoint[]) => void;
  disabled?: boolean;
};

/**
 * NE11 Task 3 (10K §The adjustment set "curves (RGB, R, G, B, luma; up to 5 points)"): one curve. A press on the curve's
 * square adds a point there (not past five) and drags it; a press on a point drags it; a double-click on a point removes
 * it. The point never passes its neighbours (`movePoint`). The curve is saved once, when the pointer is let go.
 */
export function CurveEditor({ label, points, onSave, disabled = false }: Props) {
  const [draft, setDraft] = useState<CurvePoint[] | null>(null);
  const shown = draft ?? points;
  const box = useRef<SVGSVGElement>(null);
  const drag = useRef<{ index: number; points: CurvePoint[]; from: readonly CurvePoint[] } | null>(null);
  // The saved curve answers the gesture.
  const saved = JSON.stringify(points);
  useEffect(() => { if (!drag.current) setDraft(null); }, [saved]);

  /** Where the pointer is on the curve's square, or `null` when that cannot be told (no size, no position). */
  const at = (event: { clientX: number; clientY: number }): CurvePoint | null => {
    const rect = box.current?.getBoundingClientRect();
    if (!rect || rect.width === 0 || rect.height === 0) return null;
    const point = { x: ((event.clientX - rect.left) / rect.width) * FULL, y: (1 - (event.clientY - rect.top) / rect.height) * FULL };
    return Number.isFinite(point.x) && Number.isFinite(point.y) ? point : null;
  };

  // The window's move / release listeners live for one gesture; they read the latest props through `latest`.
  const latest = useRef({ onSave, at });
  latest.current = { onSave, at };
  const listeners = useRef<{ follow: (event: PointerEvent) => void; finish: () => void } | null>(null);
  if (listeners.current === null) {
    const follow = (event: PointerEvent) => {
      const run = drag.current;
      const to = latest.current.at(event);
      if (!run || !to) return;
      run.points = movePoint(run.points, run.index, to);
      setDraft(run.points);
    };
    const finish = () => {
      const run = drag.current;
      drag.current = null;
      window.removeEventListener('pointermove', follow);
      window.removeEventListener('pointerup', finish);
      window.removeEventListener('pointercancel', finish);
      if (!run) return;
      if (same(run.points, run.from)) { setDraft(null); return; }
      latest.current.onSave(run.points);
    };
    listeners.current = { follow, finish };
  }
  useEffect(() => () => {
    const { follow, finish } = listeners.current!;
    window.removeEventListener('pointermove', follow);
    window.removeEventListener('pointerup', finish);
    window.removeEventListener('pointercancel', finish);
  }, []);

  const start = (index: number, next: CurvePoint[]) => {
    drag.current = { index, points: next, from: points };
    setDraft(next);
    const { follow, finish } = listeners.current!;
    window.addEventListener('pointermove', follow);
    window.addEventListener('pointerup', finish);
    window.addEventListener('pointercancel', finish);
  };

  const pressBox = (event: ReactPointerEvent<SVGSVGElement>) => {
    if (disabled || drag.current) return;
    const where = at(event);
    const added = where ? addPoint(shown, where) : null;
    if (added) start(added.index, added.points);
  };

  const remove = (index: number) => {
    if (disabled) return;
    const next = shown.filter((_, i) => i !== index);
    drag.current = null;
    setDraft(next);
    onSave(next);
  };

  // The straight ends are drawn unless a point already sits at 0 or at 1000.
  const ends = [...(shown[0]?.x === 0 ? [] : [{ x: 0, y: 0 }]), ...shown, ...(shown[shown.length - 1]?.x === FULL ? [] : [{ x: FULL, y: FULL }])];
  const line = ends.map(point => `${point.x},${FULL - point.y}`).join(' ');
  return <svg ref={box} className="sk-views-box" role="group" aria-label={`Curve, ${label}`} data-points={shown.length}
    viewBox={`0 0 ${FULL} ${FULL}`} preserveAspectRatio="none" style={{ aspectRatio: '1 / 1' }} onPointerDown={pressBox}>
    <rect x={0} y={0} width={FULL} height={FULL} fill="none" stroke="currentColor" strokeOpacity={0.16} />
    <polyline points={line} fill="none" stroke="currentColor" strokeWidth={6} vectorEffect="non-scaling-stroke" />
    {shown.map((point, index) => <circle key={index} cx={point.x} cy={FULL - point.y} r={22} className="sk-line-handle"
      role="button" aria-label={`Point ${index + 1}: ${point.x}, ${point.y}`}
      onPointerDown={event => { event.stopPropagation(); if (!disabled && !drag.current) start(index, shown.slice()); }}
      onDoubleClick={() => remove(index)} />)}
  </svg>;
}
