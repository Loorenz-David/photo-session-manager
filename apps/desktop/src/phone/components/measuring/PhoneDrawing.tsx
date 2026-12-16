import { useEffect, useState } from 'react';
import { drawingTarget, endsOf, type DrawingTarget } from '@/lib/measuring/drawing';
import { WHOLE, inFrame, letterbox, zoomToLine, zoomTransform, type Point, type Zoom } from '@/lib/measuring/zoom';
import { measuringViewDrawingUrl, type MeasuringStep } from '../../api';
import { useMeasuringDrawings } from '../../query';

/** The square stage (the design's 358 px); a drawing keeps its own aspect inside it (letterboxed). */
export const STAGE = 358;
/** What a view without a ready example drawing says (book 10I §Corrections 1; the Mac's words). */
export const NO_DRAWING = 'No drawing for this view yet — make one in Settings › Views';
/** Half the length of the ticks at a line's ends, stage px before the zoom (the Mac's 7 of 520, at the phone's size). */
const TICK = 5;

type Shown = DrawingTarget & { src: string | null };

/**
 * MTC3·U1 (book 10I §Corrections after the hardware check 1–3; the same rules as the Mac's `StepDrawing`, MTC2): the run's
 * view drawings, read once per run (`GET /measuring/drawings`) and every file preloaded (the file's address carries its
 * sha, so the browser keeps it), so moving between steps never waits. The current step's view drawing is shown with
 * the view's placed lines drawn over it (SVG): the current one highlighted with ticks and its value at its side, the
 * others faint. The stage glides (0.6 s) to the design's context box (`zoomToLine`, shared with the Mac). The previous
 * drawing stays until the next one has loaded (never an empty square); a step without a line, and Done, show the first
 * view whole without a highlight; a view without a drawing says so. The view's name sits in the top-left corner.
 */
export function PhoneDrawing({ token, runId, ruleId = null, drawingsRev = 0, step, label }: { token: string; runId: number; ruleId?: number | null; drawingsRev?: number; step: MeasuringStep | null; label: string | null }) {
  const drawings = useMeasuringDrawings(token, runId, ruleId, drawingsRev);
  const views = drawings?.views ?? [];

  // Every view's file preloaded once per read; a file counts as ready once it loaded (or failed: never wait forever).
  const [ready, setReady] = useState<ReadonlySet<string>>(() => new Set());
  useEffect(() => {
    let alive = true;
    for (const view of drawings?.views ?? []) {
      if (!view.drawing) continue;
      const src = measuringViewDrawingUrl(token, view.drawing.path);
      const image = new Image();
      const settle = () => { if (alive) setReady(previous => (previous.has(src) ? previous : new Set(previous).add(src))); };
      image.addEventListener('load', settle);
      image.addEventListener('error', settle);
      image.src = src;
    }
    return () => { alive = false; };
  }, [drawings, token]);

  // The stage keeps what it shows until the next drawing is ready (the first one shows at once).
  const found = drawingTarget(views, step);
  const target: Shown | null = found ? { ...found, src: found.view.drawing ? measuringViewDrawingUrl(token, found.view.drawing.path) : null } : null;
  const [kept, setKept] = useState<Shown | null>(null);
  const showable = (candidate: Shown) => candidate.src === null || ready.has(candidate.src);
  const shown = target && (kept === null || showable(target)) ? target : kept;
  if (shown !== kept && (shown?.key !== kept?.key || shown?.src !== kept?.src)) setKept(shown);

  const size = shown?.view.drawing ?? null;
  const box = size ? letterbox(size, STAGE) : null;
  const zoom: Zoom = shown?.line && size ? zoomToLine(shown.line, size, STAGE) : WHOLE;
  const name = shown?.view.view_name ?? step?.drawing?.view_name ?? null;

  return <div className="pm-stage" data-testid="measuring-stage">
    {shown && shown.src !== null && box && <div className="pm-stage-layer" data-zoom={`${zoom.scale},${zoom.x},${zoom.y}`} style={{ transform: zoomTransform(zoom) }}>
      <img className="pm-stage-image" src={shown.src} alt={`${shown.view.view_name} drawing`} draggable={false} />
      <svg className="pm-stage-lines" width={STAGE} height={STAGE} viewBox={`0 0 ${STAGE} ${STAGE}`} aria-hidden="true">
        {shown.view.lines.map(placed => {
          const ends = endsOf(placed);
          if (!ends || placed.line_id === shown.lineId) return null;
          return <LineMark key={placed.line_id} id={placed.line_id} a={inFrame(ends.a, box)} b={inFrame(ends.b, box)} current={false} />;
        })}
        {shown.line && shown.lineId !== null && <LineMark id={shown.lineId} a={inFrame(shown.line.a, box)} b={inFrame(shown.line.b, box)} current
          label={shown.key === target?.key ? label : null} scale={zoom.scale} />}
      </svg>
    </div>}
    {(shown ? shown.src === null : drawings !== undefined) && <div className="pm-stage-missing">{NO_DRAWING}</div>}
    {name && <div className="pm-caps pm-stage-name">{name}</div>}
  </div>;
}

/** One placed line over the drawing (the Mac's look at the phone's size): the current one highlighted with its value. */
function LineMark({ id, a, b, current, label = null, scale = 1 }: { id: number; a: Point; b: Point; current: boolean; label?: string | null; scale?: number }) {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const length = Math.hypot(dx, dy) || 1;
  const n = { x: (-dy / length) * TICK, y: (dx / length) * TICK };
  const lying = Math.abs(dx) >= Math.abs(dy);
  const middle = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  return <g className={current ? 'pm-line pm-line-current' : 'pm-line pm-line-other'} data-line={id} data-current={current ? 'true' : undefined}>
    <line x1={a.x} y1={a.y} x2={b.x} y2={b.y} />
    {current && <>
      <line x1={a.x - n.x} y1={a.y - n.y} x2={a.x + n.x} y2={a.y + n.y} />
      <line x1={b.x - n.x} y1={b.y - n.y} x2={b.x + n.x} y2={b.y + n.y} />
    </>}
    {current && label !== null && <text className="pm-line-value pm-mono" textAnchor={lying ? 'middle' : 'start'} dominantBaseline={lying ? 'auto' : 'middle'}
      x={lying ? middle.x : middle.x + 10 / scale} y={lying ? middle.y - 9 / scale : middle.y}
      style={{ fontSize: 15 / scale, strokeWidth: 5 / scale }}>{label}</text>}
  </g>;
}
