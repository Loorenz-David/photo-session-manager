import { useEffect, useRef, useState, type MouseEvent } from 'react';
import { toast } from 'sonner';
import { keptOrRead, reads } from '@/lib/query';
import { WHOLE, zoomTo, zoomTransform, type Point, type Zoom } from '@/lib/measuring/zoom';
import { illustrationReferenceRender, illustrationRender, illustrationUrl } from '@/services/illustrations';
import { tapeDevPress, type RunView } from '@/services/measuring';
import { illustrationsFor, requestIllustrations } from '@/features/workspace/illustrationsCache';
import { errorText } from './runAction';

/** The square frame (the drawings are 1:1, 08D §20; the design's 520 px). */
export const DRAWING_SIZE = 520;
/** The room kept around the line when the frame zooms to it, px. */
export const ZOOM_MARGIN = 60;
/** The development button's presses, in turn (the plan's delegated choice), µm. */
export const DEV_PRESSES = [1_205_000, 455_000, 760_000, 600_000];

type Step = RunView['steps'][number];
type Shown = { key: string; src: string | null; line: { a: Point; b: Point } | null };

/**
 * MT2·U2 (`master_plan_tape.md` §6, MC-MT11 `drawing`): the current step's drawing in the square frame, zoomed to its
 * line, the view's name in the top-left corner. The session's drawing of that view with the line highlighted (no
 * numbers baked in: the value is drawn over it, typing in step with the card); without one, the view's kept reference
 * drawing; without either, a plain square with the view name. In development builds a dashed "Press tape" button
 * presses the development tape (MC-MT14; ⇧ sends a stored reading).
 */
export function StepDrawing({ sessionId, step, label }: { sessionId: number; step: Step | null; label: string | null }) {
  const drawing = step?.drawing ?? null;
  const key = drawing ? `${drawing.view_id}:${drawing.line_id}` : '';
  const [shown, setShown] = useState<Shown | null>(null);
  useEffect(() => {
    if (!drawing) return;
    let alive = true;
    const { view_id: viewId, line_id: lineId } = drawing;
    const show = (src: string | null, line: Shown['line']) => { if (alive) setShown({ key: `${viewId}:${lineId}`, src, line }); };
    void (async () => {
      const list = illustrationsFor(sessionId) ?? await requestIllustrations(sessionId);
      const card = list?.cards.find(c => c.view_id === viewId && c.illustration_id !== null);
      if (card && card.illustration_id !== null) {
        const id = card.illustration_id;
        try {
          const path = await illustrationRender(id, lineId, false);
          const points = await keptOrRead(reads.points(id)).catch(() => null);
          const line = points?.lines.find(l => l.line_id === lineId && l.a !== null && l.b !== null);
          show(illustrationUrl(path), line && line.a && line.b ? { a: line.a, b: line.b } : null);
          return;
        } catch {
          // Not drawn yet: the reference drawing below.
        }
      }
      try {
        show(illustrationUrl(await illustrationReferenceRender(viewId, lineId)), null);
      } catch {
        show(null, null);
      }
    })();
    return () => { alive = false; };
    // The drawing is asked again only when the view or the line changes (`key`), not for each snapshot.
  }, [sessionId, key]);
  const current = shown && shown.key === key ? shown : null;
  const zoom: Zoom = current?.line ? zoomTo(current.line, DRAWING_SIZE, ZOOM_MARGIN) : WHOLE;
  const middle = current?.line ? { x: (current.line.a.x + current.line.b.x) / 2, y: (current.line.a.y + current.line.b.y) / 2 } : null;

  const press = useRef(0);
  const devPress = (event: MouseEvent) => {
    const length = DEV_PRESSES[press.current % DEV_PRESSES.length];
    press.current += 1;
    tapeDevPress(length, event.shiftKey).catch(error => toast.error(errorText(error)));
  };

  return <div className="mt-drawing">
    <div className="mt-drawing-layer" data-zoom={`${zoom.scale},${zoom.x},${zoom.y}`} style={{ transform: zoomTransform(zoom) }}>
      {current?.src && <img className="mt-drawing-image" src={current.src} alt={`${drawing?.view_name ?? ''} drawing`} draggable={false} />}
      {middle && label !== null && <span className="mt-line-value mt-mono" aria-hidden="true"
        style={{ left: middle.x * DRAWING_SIZE, top: middle.y * DRAWING_SIZE, fontSize: 20 / zoom.scale, strokeWidth: 6 / zoom.scale }}>{label}</span>}
    </div>
    {drawing && <div className="mt-caps mt-drawing-name">{drawing.view_name}</div>}
    {import.meta.env.DEV && <button type="button" className="mt-press" onClick={devPress} title="Development tape: ⇧ sends a stored reading">Press tape</button>}
  </div>;
}
