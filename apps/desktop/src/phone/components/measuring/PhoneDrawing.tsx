import { useEffect, useState } from 'react';
import { WHOLE, zoomTo, zoomTransform, type Zoom } from '@/lib/measuring/zoom';
import { type MeasuringLine, measuringDrawingUrl, measuringLines, type MeasuringStep } from '../../api';

/** The square stage (the drawings are 1:1, 08D §20; the design's 358 px). */
export const STAGE = 358;
/** The room kept around the line when the stage zooms to it, px (the Mac's 60 of 520, at the phone's size). */
export const PHONE_ZOOM_MARGIN = 40;

/**
 * MT4·U2 (`master_plan_tape.md` §4.6, §6; MC-MT11 `drawing`): the current step's drawing in the square stage, zoomed to
 * its line, the view's name in the top-left corner. The image is the Mac's (`GET /measuring/drawing`: the session's
 * drawing of that view with the line highlighted, else the view's kept reference drawing); the line's place comes
 * from `GET /measuring/lines` (asked once per view). A drawing the Mac cannot serve (404) leaves a plain square with
 * the view's name. The value is drawn over the line's middle, typing in step with the card.
 */
export function PhoneDrawing({ token, step, label }: { token: string; step: MeasuringStep | null; label: string | null }) {
  const drawing = step?.drawing ?? null;
  const viewId = drawing?.view_id ?? null;
  const key = drawing ? `${drawing.view_id}:${drawing.line_id}` : '';
  const [failed, setFailed] = useState<string | null>(null);
  const [lines, setLines] = useState<{ view: number; lines: MeasuringLine[] } | null>(null);
  useEffect(() => {
    if (viewId === null) return;
    let alive = true;
    measuringLines(token, viewId).then(
      list => { if (alive) setLines({ view: viewId, lines: Array.isArray(list) ? list : [] }); },
      () => { if (alive) setLines({ view: viewId, lines: [] }); },
    );
    return () => { alive = false; };
  }, [token, viewId]);
  const line = drawing && lines?.view === drawing.view_id ? lines.lines.find(candidate => candidate.line_id === drawing.line_id) ?? null : null;
  const zoom: Zoom = line ? zoomTo(line, STAGE, PHONE_ZOOM_MARGIN) : WHOLE;
  const middle = line ? { x: (line.a.x + line.b.x) / 2, y: (line.a.y + line.b.y) / 2 } : null;
  const src = drawing && failed !== key ? measuringDrawingUrl(token, drawing.view_id, drawing.line_id) : null;

  return <div className="pm-stage" data-testid="measuring-stage">
    <div className="pm-stage-layer" data-zoom={`${zoom.scale},${zoom.x},${zoom.y}`} style={{ transform: zoomTransform(zoom) }}>
      {src && <img className="pm-stage-image" src={src} alt={`${drawing?.view_name ?? ''} drawing`} draggable={false} onError={() => setFailed(key)} />}
      {middle && label !== null && <span className="pm-line-value pm-mono" aria-hidden="true"
        style={{ left: middle.x * STAGE, top: middle.y * STAGE, fontSize: 15 / zoom.scale }}>{label}</span>}
    </div>
    {drawing && <div className="pm-caps pm-stage-name">{drawing.view_name}</div>}
  </div>;
}
