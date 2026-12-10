import { useState, type PointerEvent as ReactPointerEvent, type ReactNode } from 'react';
import { CanvasStage, Menu, PrimaryButton, QuietButton, Segmented } from '@/components/settings-kit';
import type { GuideShot } from '@/services/dimensionGuide';
import { illustrationUrl } from '@/services/illustrations';
import { previewUrl } from '@/services/sessions';
import type { ExampleSource, Outline, ViewExample } from '@/services/viewSetup';
import type { Ends } from './lineModel';
import { SNAP_DISPLAY_PX, snapEnd, type Point } from './snap';
import { useStageSize } from './useStageSize';
import { assistantOff, exampleReason, shotLabel, sourceWords, type GuideView, type LineState } from './words';

/** What the stage shows of a ready example: the drawing with its lines, or the shot's photo (VA-D8 (b)). */
export type Showing = 'drawing' | 'shot';

const HINT = 'Drag across the drawing where a measurement belongs. Rough is fine.';

/** A line on the drawing: where it lies (normalised) and how it is coloured. */
export type CanvasLine = { id: string; name: string; state: LineState; ends: Ends };

/** VA-D10: a drag shorter than this many display px is not a line. */
const MIN_DRAG_PX = 16;

type Place = { clientX: number; clientY: number; altKey?: boolean };

/** Follows the pointer from a press to its release, wherever it goes in the window. */
function follow(onMove: (event: PointerEvent) => void, onUp: (event: PointerEvent) => void) {
  const up = (event: PointerEvent) => {
    window.removeEventListener('pointermove', onMove);
    window.removeEventListener('pointerup', up);
    window.removeEventListener('pointercancel', up);
    onUp(event);
  };
  window.addEventListener('pointermove', onMove);
  window.addEventListener('pointerup', up);
  window.addEventListener('pointercancel', up);
}

/**
 * The Views page's stage (book 08E VA-D7–VA-D9, VA-D19; master_plan_settings.md §4.9, §5 EX): the view's example
 * drawing in each of its states. Making: the spinner with what it costs. Failed: the reason and "Try again". Ready:
 * the drawing in a box of exactly its shape (`aspect`) with the view's lines over it, and the tools:
 * what the check noted, "Redraw example · about 3¢", the page's own tools, "Drawing / Shot". No example yet (a view
 * made before example drawings, or a shot never drawn): the shot's photo with "Make the example drawing (about 3¢)"
 * and the free drawings on offer; nothing is made by itself (EX.6).
 *
 * The lines (VA-D10, MC-VA4): each lies between its two ends; the selected one has a handle on each. While `editable`,
 * a drag across the drawing is a new line (`onDraw`), a press on a line selects it, a drag of a handle moves that end
 * (`onMoveEnd`); ends snap to the piece's outline (`snapEnd`) unless ⌥ is held. `published` replaces the drawing with
 * the picture as it will be published (VA-D14): no lines, no editing. A line that waits for the owner's answer carries
 * a "?" at its middle; a line the assistant reads, and one that could not be placed, are dashed (the design's state
 * colours).
 *
 * `off` (VA-D17): the assistant cannot run, and why. The hint says so, and the paid buttons ("Make the example
 * drawing", "Redraw example") are disabled with the reason as their title; the free drawings stay on offer.
 */
export function ViewCanvas({ view, shot, example, sources, outline = null, showing, onShowing, onMake, onUse, tools, lines = [], selected = null, editable = false, published = null,
  off = null, onSelect, onDraw, onMoveEnd }: {
  view: GuideView;
  /** The view's shot, or `null` when it has none. */
  shot: GuideShot | null;
  /** The example of the view's shot: `undefined` while it is read, `null` when there is none. */
  example: ViewExample | null | undefined;
  /** EX.2: the free drawings this view could use (asked only while it has no example). */
  sources: readonly ExampleSource[];
  /** SN.1: the ready drawing's outline: its shape, and what a line's end snaps to. */
  outline?: Outline | null;
  showing: Showing;
  onShowing: (showing: Showing) => void;
  /** Make, Redraw and Try again: the paid call (EX.4). */
  onMake: () => void;
  onUse: (source: ExampleSource) => void;
  /** The page's own tools, between Redraw and Drawing / Shot ("As published"). */
  tools?: ReactNode;
  lines?: readonly CanvasLine[];
  selected?: string | null;
  /** The drawing takes new lines and moved ends. */
  editable?: boolean;
  /** The picture as it will be published (a file's URL), shown instead of the drawing and its lines. */
  published?: string | null;
  /** AV's reason while the assistant is off (`no_key`, `day_limit`, `offline`, `no_research`), else `null`. */
  off?: string | null;
  onSelect?: (id: string | null) => void;
  /** A new line was dragged: its snapped ends, and whether it runs more across than down. */
  onDraw?: (ends: Ends, horizontal: boolean) => void;
  /** An end of a line was dragged to another place. */
  onMoveEnd?: (id: string, which: 'a' | 'b', point: Point) => void;
}) {
  const [box, setBox] = useState<HTMLDivElement | null>(null);
  const size = useStageSize(box);
  // A new line while it is dragged, in the box's display px.
  const [live, setLive] = useState<{ a: Point; b: Point } | null>(null);
  // An end while it is dragged: where it would land (normalised).
  const [moving, setMoving] = useState<{ id: string; which: 'a' | 'b'; at: Point } | null>(null);
  const aspect = outline ? outline.width / outline.height : undefined;

  /** A pointer position inside the box, in display px. */
  const local = (at: Place): Point => {
    const rect = box?.getBoundingClientRect();
    if (!rect) return { x: 0, y: 0 };
    return { x: Math.min(Math.max(at.clientX - rect.left, 0), rect.width), y: Math.min(Math.max(at.clientY - rect.top, 0), rect.height) };
  };
  /** SN.3, DR.7: a pointer position as a line's end: snapped to the outline (not with ⌥) and normalised. */
  const endAt = (at: Place, alt: boolean): Point => {
    const rect = box?.getBoundingClientRect();
    const { x, y } = local(at);
    if (!rect || rect.width === 0 || rect.height === 0) return { x: 0, y: 0 };
    if (!outline) return { x: x / rect.width, y: y / rect.height };
    const scale = rect.width / outline.width;
    return snapEnd({ x: x * outline.width / rect.width, y: y * outline.height / rect.height }, outline, SNAP_DISPLAY_PX / scale, alt);
  };
  const startLine = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (!editable || event.button !== 0) return;
    const start: Place = { clientX: event.clientX, clientY: event.clientY };
    setLive({ a: local(start), b: local(start) });
    follow(
      moved => setLive({ a: local(start), b: local(moved) }),
      released => {
        setLive(null);
        const [dx, dy] = [released.clientX - start.clientX, released.clientY - start.clientY];
        // A press that goes nowhere is a click on the drawing: it lets the selected line go.
        if (Math.hypot(dx, dy) < MIN_DRAG_PX) { if (dx === 0 && dy === 0) onSelect?.(null); return; }
        onDraw?.({ a: endAt(start, released.altKey), b: endAt(released, released.altKey) }, Math.abs(dx) >= Math.abs(dy));
      },
    );
  };
  const startEnd = (event: ReactPointerEvent<SVGCircleElement>, id: string, which: 'a' | 'b') => {
    event.stopPropagation();
    if (!editable || event.button !== 0) return;
    const start: Place = { clientX: event.clientX, clientY: event.clientY };
    follow(
      moved => setMoving({ id, which, at: endAt(moved, moved.altKey) }),
      released => {
        setMoving(null);
        if (released.clientX === start.clientX && released.clientY === start.clientY) return;
        onMoveEnd?.(id, which, endAt(released, released.altKey));
      },
    );
  };

  // The photo's own shape, when the photo is what the box holds.
  const [photoAspect, setPhotoAspect] = useState<number | undefined>(undefined);
  const photo = shot?.example_path
    ? <img className="sk-views-drawing sk-views-photo" src={previewUrl(shot.example_path)} alt={`${shotLabel(shot)} example photo`} draggable={false}
      onLoad={event => { const image = event.currentTarget; if (image.naturalWidth > 0 && image.naturalHeight > 0) setPhotoAspect(image.naturalWidth / image.naturalHeight); }} />
    : null;

  const offTitle = off === null ? undefined : assistantOff(off);
  if (!shot) return <CanvasStage state="empty" hint="This view has no shot yet. Choose its shot in the header." />;
  if (example === undefined) return <CanvasStage state="empty" />;
  if (example === null) return <CanvasStage state="ready" aspect={photoAspect}
    tools={<>
      <PrimaryButton onClick={onMake} disabled={off !== null} title={offTitle}>Make the example drawing (about 3¢)</PrimaryButton>
      <Menu trigger="Use a drawing from a recent piece" items={sources.map((source, index) => ({ id: String(index), label: sourceWords(source) }))}
        onSelect={id => { const source = sources[Number(id)]; if (source) onUse(source); }}
        caption={sources.length === 0 ? 'No recent piece has a drawing from this shot yet.' : undefined} />
    </>}>
    <div className="sk-views-box">{photo}</div>
  </CanvasStage>;
  if (example.state === 'generating') return <CanvasStage state="generating" title="Making the example drawing…" costLine="About 3¢" />;
  if (example.state !== 'ready') return <CanvasStage state="failed" reason={`The example drawing could not be made: ${exampleReason(example.reason)}`} onRetry={onMake} />;

  const drawing = showing === 'drawing';
  const layer = <svg className="sk-lines" viewBox={`0 0 ${size.width} ${size.height}`} role="group" aria-label="Lines on the drawing">
    {lines.map(line => {
      const ends = moving?.id === line.id ? { ...line.ends, [moving.which]: moving.at } : line.ends;
      const [x1, y1, x2, y2] = [ends.a.x * size.width, ends.a.y * size.height, ends.b.x * size.width, ends.b.y * size.height];
      const chosen = line.id === selected;
      return <g key={line.id} data-line={line.id} data-state={line.state} data-selected={chosen ? 'true' : undefined}>
        <line className="sk-line-hit" x1={x1} y1={y1} x2={x2} y2={y2} onPointerDown={event => { event.stopPropagation(); onSelect?.(line.id); }}><title>{line.name}</title></line>
        <line className="sk-line" x1={x1} y1={y1} x2={x2} y2={y2} />
        {chosen && editable
          ? <>
            <circle className="sk-line-handle" data-handle="a" cx={x1} cy={y1} r={6} onPointerDown={event => startEnd(event, line.id, 'a')} />
            <circle className="sk-line-handle" data-handle="b" cx={x2} cy={y2} r={6} onPointerDown={event => startEnd(event, line.id, 'b')} />
          </>
          : <><circle className="sk-line-end" cx={x1} cy={y1} r={2.5} /><circle className="sk-line-end" cx={x2} cy={y2} r={2.5} /></>}
        {line.state === 'question' && <g className="sk-line-badge" data-testid="line-question-badge" transform={`translate(${(x1 + x2) / 2} ${(y1 + y2) / 2})`}>
          <circle r={8} />
          <text textAnchor="middle" dominantBaseline="central">?</text>
        </g>}
      </g>;
    })}
    {live && <line className="sk-line sk-line-live" x1={live.a.x} y1={live.a.y} x2={live.b.x} y2={live.b.y} />}
  </svg>;
  if (published) return <CanvasStage state="ready" aspect={aspect} tools={tools}>
    <div className="sk-views-box"><img className="sk-views-drawing" src={published} alt={`${view.name} as published`} draggable={false} /></div>
  </CanvasStage>;
  return <CanvasStage state="ready" aspect={drawing ? aspect : photoAspect ?? aspect} hint={!drawing ? undefined : off === null ? HINT : `${assistantOff(off)}. Draw a line, then pick what it measures.`}
    tools={<>
      {example.reason && <span className="sk-canvas-note">The check noted: {example.reason}</span>}
      <QuietButton onClick={onMake} disabled={off !== null} title={offTitle}>Redraw example · about 3¢</QuietButton>
      {tools}
      <Segmented aria-label="Show" value={showing} options={[{ value: 'drawing', label: 'Drawing' }, { value: 'shot', label: 'Shot' }]} onChange={onShowing} />
    </>}>
    {drawing
      ? <div className="sk-views-box" ref={setBox} data-testid="view-canvas" data-drawable={editable ? 'true' : undefined} onPointerDown={startLine}>
        {example.drawing_path && <img className="sk-views-drawing" src={illustrationUrl(example.drawing_path)} alt={`${view.name} example drawing`} draggable={false} />}
        {layer}
      </div>
      : <div className="sk-views-box">{photo}</div>}
  </CanvasStage>;
}
