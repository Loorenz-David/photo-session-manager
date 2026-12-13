/**
 * MTC3 (book 10I §Corrections after the hardware check 1–2): which view drawing a step shows, the same rule as the Mac's
 * `StepDrawing` (MTC2): the drawing of the view holding the step's line, zoomed to it; a step with no line on any view
 * (and Done, `step = null`) shows the first view that has a drawing, whole, with nothing highlighted.
 */
import type { MeasuringViewDrawing, RunView } from '@/services/measuring';
import type { Point } from './zoom';

type Step = RunView['steps'][number];
export type Line = { a: Point; b: Point };
/** What the frame shows: a view's drawing (or its missing-drawing words), and the line to zoom to and highlight. */
export type DrawingTarget = { key: string; view: MeasuringViewDrawing; lineId: number | null; line: Line | null };

/** A placed line's two ends, when both are placed. */
export function endsOf(line: MeasuringViewDrawing['lines'][number] | undefined): Line | null {
  const { a, b } = line ?? {};
  if (!a || !b || a.x == null || a.y == null || b.x == null || b.y == null) return null;
  return { a: { x: a.x, y: a.y }, b: { x: b.x, y: b.y } };
}

/** The view drawing and line `step` shows (`null`: the run has no view at all). */
export function drawingTarget(views: readonly MeasuringViewDrawing[], step: Step | null): DrawingTarget | null {
  const drawing = step?.drawing ?? null;
  const own = drawing ? views.find(view => view.view_id === drawing.view_id) : undefined;
  const view = own ?? views.find(v => v.drawing) ?? null;
  if (!view) return null;
  const lineId = own && drawing ? drawing.line_id : null;
  const line = lineId === null ? null : endsOf(view.lines.find(l => l.line_id === lineId));
  return { key: `${view.view_id}:${lineId ?? ''}`, view, lineId, line };
}
