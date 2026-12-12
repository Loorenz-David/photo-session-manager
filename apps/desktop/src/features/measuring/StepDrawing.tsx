import { useEffect, useRef, useState, type MouseEvent } from 'react';
import { toast } from 'sonner';
import { reads, useWindowQuery } from '@/lib/query';
import { WHOLE, inFrame, letterbox, zoomToLine, zoomTransform, type Point, type Zoom } from '@/lib/measuring/zoom';
import { illustrationUrl } from '@/services/illustrations';
import { tapeDevPress, type MeasuringViewDrawing, type RunView } from '@/services/measuring';
import { errorText } from './runAction';

/** The square frame (the design's 520 px); a drawing keeps its own aspect inside it (letterboxed). */
export const DRAWING_SIZE = 520;
/** The development button's presses, in turn (the plan's delegated choice), µm. */
export const DEV_PRESSES = [1_205_000, 455_000, 760_000, 600_000];
/** What a view without a ready example drawing says (book 10I §Corrections 1). */
export const NO_DRAWING = 'No drawing for this view yet — make one in Settings › Views';
/** Half the length of the ticks at a line's ends, frame px before the zoom (the design's 7). */
const TICK = 7;

type Step = RunView['steps'][number];
type Line = { a: Point; b: Point };
/** What the frame shows: a view's drawing (or its missing-drawing words), and the line to zoom to and highlight. */
type Shown = { key: string; view: MeasuringViewDrawing; src: string | null; lineId: number | null; line: Line | null };

/** A placed line's two ends, when both are placed. */
function endsOf(line: MeasuringViewDrawing['lines'][number] | undefined): Line | null {
  const { a, b } = line ?? {};
  if (!a || !b || a.x == null || a.y == null || b.x == null || b.y == null) return null;
  return { a: { x: a.x, y: a.y }, b: { x: b.x, y: b.y } };
}

/**
 * What the current step shows: the drawing of the view holding its line, zoomed to that line; a step with no line on
 * any view (and Done, `step = null`) shows the first view that has a drawing, whole, with nothing highlighted.
 */
function targetOf(views: MeasuringViewDrawing[], step: Step | null): Shown | null {
  const drawing = step?.drawing ?? null;
  const own = drawing ? views.find(view => view.view_id === drawing.view_id) : undefined;
  const view = own ?? views.find(v => v.drawing) ?? null;
  if (!view) return null;
  const lineId = own && drawing ? drawing.line_id : null;
  const line = lineId === null ? null : endsOf(view.lines.find(l => l.line_id === lineId));
  return { key: `${view.view_id}:${lineId ?? ''}`, view, src: view.drawing ? illustrationUrl(view.drawing.path) : null, lineId, line };
}

/**
 * MTC2·U1 (book 10I §Corrections after the hardware check 1–3; the design's `renderVals`): the run's view drawings,
 * read once (`reads.measuringDrawings`) and every file preloaded, so moving between steps never waits on a render. The
 * current step's view drawing is shown with **all** of the view's placed lines drawn over it (SVG): the current one
 * highlighted with ticks and its value typing in at its side, the others faint. The frame glides to the design's
 * context box (`zoomToLine`). The previous drawing stays until the next one has loaded (never an empty frame). The view's
 * name sits in the top-left corner. In development builds a dashed "Press tape" button presses the development tape
 * (MC-MT14; ⇧ sends a stored reading).
 */
export function StepDrawing({ run, step, label }: { run: RunView; step: Step | null; label: string | null }) {
  const drawings = useWindowQuery(reads.measuringDrawings(run.run_id)).data;
  const views = drawings?.views ?? [];

  // Every view's file preloaded once per read; a file counts as ready once it loaded (or failed: never wait forever).
  const [ready, setReady] = useState<ReadonlySet<string>>(() => new Set());
  const preloads = useRef<HTMLImageElement[]>([]);
  useEffect(() => {
    let alive = true;
    preloads.current = [];
    for (const view of drawings?.views ?? []) {
      if (!view.drawing) continue;
      const src = illustrationUrl(view.drawing.path);
      const image = new Image();
      const settle = () => { if (alive) setReady(previous => (previous.has(src) ? previous : new Set(previous).add(src))); };
      image.addEventListener('load', settle);
      image.addEventListener('error', settle);
      image.src = src;
      preloads.current.push(image);
    }
    return () => { alive = false; };
  }, [drawings]);

  // The frame keeps what it shows until the next drawing is ready (the first one shows at once).
  const target = targetOf(views, step);
  const [kept, setKept] = useState<Shown | null>(null);
  const showable = (shown: Shown) => shown.src === null || ready.has(shown.src);
  const shown = target && (kept === null || showable(target)) ? target : kept;
  if (shown !== kept && (shown?.key !== kept?.key || shown?.src !== kept?.src)) setKept(shown);

  const size = shown?.view.drawing ?? null;
  const box = size ? letterbox(size, DRAWING_SIZE) : null;
  const zoom: Zoom = shown?.line && size ? zoomToLine(shown.line, size, DRAWING_SIZE) : WHOLE;
  const name = shown?.view.view_name ?? step?.drawing?.view_name ?? null;

  const press = useRef(0);
  const devPress = (event: MouseEvent) => {
    const length = DEV_PRESSES[press.current % DEV_PRESSES.length];
    press.current += 1;
    tapeDevPress(length, event.shiftKey).catch(error => toast.error(errorText(error)));
  };

  return <div className="mt-drawing">
    {shown && shown.src !== null && box && <div className="mt-drawing-layer" data-zoom={`${zoom.scale},${zoom.x},${zoom.y}`} style={{ transform: zoomTransform(zoom) }}>
      <img className="mt-drawing-image" src={shown.src} alt={`${shown.view.view_name} drawing`} draggable={false} />
      <svg className="mt-drawing-lines" width={DRAWING_SIZE} height={DRAWING_SIZE} viewBox={`0 0 ${DRAWING_SIZE} ${DRAWING_SIZE}`} aria-hidden="true">
        {shown.view.lines.map(placed => {
          const ends = endsOf(placed);
          if (!ends || placed.line_id === shown.lineId) return null;
          return <LineMark key={placed.line_id} id={placed.line_id} a={inFrame(ends.a, box)} b={inFrame(ends.b, box)} current={false} />;
        })}
        {shown.line && shown.lineId !== null && <LineMark id={shown.lineId} a={inFrame(shown.line.a, box)} b={inFrame(shown.line.b, box)} current
          label={shown.key === target?.key ? label : null} scale={zoom.scale} />}
      </svg>
    </div>}
    {(shown ? shown.src === null : drawings !== undefined) && <div className="mt-drawing-missing">{NO_DRAWING}</div>}
    {name && <div className="mt-caps mt-drawing-name">{name}</div>}
    {import.meta.env.DEV && <button type="button" className="mt-press" onClick={devPress} title="Development tape: ⇧ sends a stored reading">Press tape</button>}
  </div>;
}

/**
 * One placed line over the drawing (the design's look): the current one in the highlight colour, thicker, with ticks at
 * both ends and its value beside it (above a lying line, to the right of a standing one); the others faint, no value.
 */
function LineMark({ id, a, b, current, label = null, scale = 1 }: { id: number; a: Point; b: Point; current: boolean; label?: string | null; scale?: number }) {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const length = Math.hypot(dx, dy) || 1;
  const n = { x: (-dy / length) * TICK, y: (dx / length) * TICK };
  const lying = Math.abs(dx) >= Math.abs(dy);
  const middle = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  return <g className={current ? 'mt-line mt-line-current' : 'mt-line mt-line-other'} data-line={id} data-current={current ? 'true' : undefined}>
    <line x1={a.x} y1={a.y} x2={b.x} y2={b.y} />
    {current && <>
      <line x1={a.x - n.x} y1={a.y - n.y} x2={a.x + n.x} y2={a.y + n.y} />
      <line x1={b.x - n.x} y1={b.y - n.y} x2={b.x + n.x} y2={b.y + n.y} />
    </>}
    {current && label !== null && <text className="mt-line-value mt-mono" textAnchor={lying ? 'middle' : 'start'} dominantBaseline={lying ? 'auto' : 'middle'}
      x={lying ? middle.x : middle.x + 14 / scale} y={lying ? middle.y - 12 / scale : middle.y}
      style={{ fontSize: 20 / scale, strokeWidth: 6 / scale }}>{label}</text>}
  </g>;
}
