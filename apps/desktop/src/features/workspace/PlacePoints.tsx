import { useCallback, useEffect, useLayoutEffect, useRef, useState, type MouseEvent as ReactMouseEvent } from 'react';
import { useWindowQuery, windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { reads } from '@/lib/query/reads';
import { illustrationPointsReset, illustrationPointsSet, illustrationUrl, type IllustrationCard, type PlaceLine, type PlaceView, type Point } from '@/services/illustrations';

type Box = { left: number; top: number; width: number; height: number };
type Ends = { a: Point | null; b: Point | null };
type End = 'a' | 'b';

const clamp = (value: number) => Math.min(1, Math.max(0, value));

/**
 * A pointer position on the displayed drawing as a point in the drawing's own frame, 0..1 each way (the frame
 * `illustration_points_set` takes). The drawing is shown whole inside `box` (letterboxed when the box has another
 * shape); a position outside the drawing lands on its nearest edge.
 */
export function shownRect(box: { width: number; height: number }, natural: { width: number; height: number }): Box {
  if (box.width <= 0 || box.height <= 0 || natural.width <= 0 || natural.height <= 0) return { left: 0, top: 0, width: 0, height: 0 };
  const scale = Math.min(box.width / natural.width, box.height / natural.height);
  const width = natural.width * scale;
  const height = natural.height * scale;
  return { left: (box.width - width) / 2, top: (box.height - height) / 2, width, height };
}

export function toNormalised(clientX: number, clientY: number, box: Box, natural: { width: number; height: number }): Point {
  const rect = shownRect(box, natural);
  if (rect.width <= 0 || rect.height <= 0) return { x: 0, y: 0 };
  return { x: clamp((clientX - box.left - rect.left) / rect.width), y: clamp((clientY - box.top - rect.top) / rect.height) };
}

/** The line as it is drawn between its ends: a straight line keeps its side's axis, an aligned one joins the ends. */
function drawn(line: PlaceLine, ends: Ends): { x1: number; y1: number; x2: number; y2: number } | null {
  if (!ends.a || !ends.b) return null;
  if (line.direction !== 'straight') return { x1: ends.a.x, y1: ends.a.y, x2: ends.b.x, y2: ends.b.y };
  return line.side === 'left' || line.side === 'right'
    ? { x1: ends.a.x, y1: ends.a.y, x2: ends.a.x, y2: ends.b.y }
    : { x1: ends.a.x, y1: ends.a.y, x2: ends.b.x, y2: ends.a.y };
}
/** One entry of the list: a line, or one part of a repeated-parts line (LC7 (b)). */
const keyOf = (line: PlaceLine) => (line.part ? `${line.line_id}:${line.part}` : String(line.line_id));
const same = (one: Point | null, other: Point | null) => one === other || (one !== null && other !== null && one.x === other.x && one.y === other.y);
const NUDGE: Record<string, [number, number]> = { ArrowLeft: [-0.005, 0], ArrowRight: [0.005, 0], ArrowUp: [0, -0.005], ArrowDown: [0, 0.005] };

type PlacePointsProps = {
  card: IllustrationCard;
  /** The source photo, shown for reference while "Photo" is on (points are placed on the drawing only). */
  photoUrl: string | null;
  onCancel: () => void;
  /** After Done stored the points (the drawing's lines are redrawn by the engine). */
  onDone: () => void;
};

/**
 * ID3 (08D §7.2): show where a line's two ends are, on the drawing. Drag an end, or click where each end goes
 * (end 1, then end 2). Names only, never a value. Done stores each changed line as the photographer's points.
 * IC4 (PP1–PP4; 08D §17 item 3): every line of the view is listed by its dimension's name ("· not placed" while it
 * has no ends); the picked line is drawn highlighted and is the only one that moves; the other placed lines are drawn
 * plain.
 */
export function PlacePoints({ card, photoUrl, onCancel, onDone }: PlacePointsProps) {
  const id = card.illustration_id!;
  // CR30 (QC2): the drawing's points key, shown at once when kept and read at each open (the engine moves them).
  const pointsQuery = useWindowQuery({ ...reads.points(id), refetchOnMount: 'always' });
  const view: PlaceView | null = pointsQuery.data ?? null;
  const [draft, setDraft] = useState<Record<string, Ends>>({});
  /** The picked line (or part): on open the first unplaced line, else the first line (PP2). */
  const [chosen, setPicked] = useState<string | null>(null);
  /** The end the next click places; until one is clicked, the line's first missing end. */
  const [clicked, setClicked] = useState<End | null>(null);
  const [showing, setShowing] = useState<'drawing' | 'photo'>('drawing');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [told, setTold] = useState(false);
  const [status, setStatus] = useState<string | null>(null);
  const [frame, setFrame] = useState<Box>({ left: 0, top: 0, width: 0, height: 0 });
  const surface = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const node = surface.current;
    if (!node || !view) return;
    const measure = () => setFrame(shownRect(node.getBoundingClientRect(), view));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    return () => observer.disconnect();
  }, [view?.width, view?.height, !!view]);
  const dragging = useRef<End | null>(null);
  const dragged = useRef(false);

  // PP2: until a line is picked, the first unplaced line of the points as they first came (else the first line).
  const firstView = useRef<PlaceView | null>(null);
  if (firstView.current === null && view) firstView.current = view;
  const first = firstView.current ? (firstView.current.lines.find(line => !line.a || !line.b) ?? firstView.current.lines[0]) : undefined;
  const picked = chosen ?? (first ? keyOf(first) : null);
  const readError = pointsQuery.error;
  useEffect(() => {
    if (readError) setError(readError instanceof Error ? readError.message : (readError as { message?: string }).message ?? String(readError));
  }, [readError]);

  const lines = view?.lines ?? [];
  const endsOf = (shown: PlaceLine): Ends => draft[keyOf(shown)] ?? { a: shown.a, b: shown.b };
  const line = lines.find(shown => keyOf(shown) === picked);
  const ends: Ends = line ? endsOf(line) : { a: null, b: null };
  const next: End = clicked ?? (ends.a && !ends.b ? 'b' : 'a');
  const state = useRef({ line, ends, view });
  state.current = { line, ends, view };

  const setEnd = useCallback((end: End, point: Point) => {
    const { line: current, ends: now } = state.current;
    if (!current) return;
    const key = keyOf(current);
    setDraft(all => ({ ...all, [key]: { ...now, ...all[key], [end]: point } }));
  }, []);
  const at = useCallback((clientX: number, clientY: number): Point | null => {
    const node = surface.current;
    const shown = state.current.view;
    return node && shown ? toNormalised(clientX, clientY, node.getBoundingClientRect(), shown) : null;
  }, []);

  useEffect(() => {
    function onMove(event: MouseEvent) {
      if (!dragging.current) return;
      const point = at(event.clientX, event.clientY);
      if (!point) return;
      dragged.current = true;
      setEnd(dragging.current, point);
    }
    function onUp() { dragging.current = null; }
    function onKey(event: KeyboardEvent) {
      const end = (document.activeElement as HTMLElement | null)?.dataset.end as End | undefined;
      const step = NUDGE[event.key];
      const from = end && state.current.ends[end];
      if (!step || !from) return;
      event.preventDefault();
      event.stopPropagation();
      setEnd(end, { x: clamp(from.x + step[0]), y: clamp(from.y + step[1]) });
    }
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
    window.addEventListener('keydown', onKey, true);
    return () => { window.removeEventListener('mousemove', onMove); window.removeEventListener('mouseup', onUp); window.removeEventListener('keydown', onKey, true); };
  }, [at, setEnd]);

  const pick = (key: string) => { setPicked(key); setClicked(null); };
  const onSurfaceClick = (event: ReactMouseEvent) => {
    if (dragged.current) { dragged.current = false; return; }
    if ((event.target as HTMLElement).closest('.place-handle')) return;
    const point = at(event.clientX, event.clientY);
    if (!point || !line) return;
    setEnd(next, point);
    setClicked(next === 'a' ? 'b' : 'a');
  };
  const done = async () => {
    if (!view) return onCancel();
    setBusy(true);
    setError(null);
    try {
      const storedKeys: string[] = [];
      for (const stored of view.lines) {
        const key = keyOf(stored);
        const moved = draft[key];
        if (!moved || !moved.a || !moved.b || (same(moved.a, stored.a) && same(moved.b, stored.b))) continue;
        if (stored.part) await illustrationPointsSet(id, stored.line_id, stored.part, moved.a, moved.b);
        else await illustrationPointsSet(id, stored.line_id, moved.a, moved.b);
        storedKeys.push(key);
      }
      if (storedKeys.length === 0 || told) { onDone(); return; }
      const fresh = await windowClient().fetchQuery({ ...reads.points(id), staleTime: 0 });
      const missing = fresh.lines.filter(shown => !shown.a || !shown.b);
      if (missing.length === 0) { onDone(); return; }
      setDraft(all => Object.fromEntries(Object.entries(all).filter(([key]) => !storedKeys.includes(key))));
      setPicked(keyOf(missing[0]));
      setClicked(missing[0].a ? 'b' : 'a');
      setStatus(missing.length === 1
        ? `Saved. ${missing[0].name} still needs its points.`
        : `Saved. ${missing[0].name} and ${missing.length - 1} more still need their points.`);
      setTold(true);
      setBusy(false);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : (cause as { message?: string }).message ?? String(cause));
      setBusy(false);
    }
  };
  const reset = async () => {
    if (!line) return;
    setBusy(true);
    setError(null);
    try {
      if (line.part) await illustrationPointsReset(id, line.line_id, line.part);
      else await illustrationPointsReset(id, line.line_id);
      const key = keyOf(line);
      setDraft(({ [key]: _gone, ...rest }) => rest);
      setClicked(null);
      // QC7: the reset changed the stored points: read again now (shown).
      await windowClient().invalidateQueries({ queryKey: qk.points(id), exact: true, refetchType: 'active' });
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : (cause as { message?: string }).message ?? String(cause));
    } finally {
      setBusy(false);
    }
  };

  const segment = line ? drawn(line, ends) : null;
  const photo = showing === 'photo' && photoUrl !== null;
  return (
    <div className="place-points" role="group" aria-label="Place points">
      <div className="place-bar">
        {lines.length > 0 && (
          <span className="place-list" role="group" aria-label="Lines">
            {lines.map(shown => {
              const now = endsOf(shown);
              return (
                <button key={keyOf(shown)} type="button" aria-pressed={keyOf(shown) === picked} onClick={() => pick(keyOf(shown))}>
                  {now.a && now.b ? shown.name : `${shown.name} · not placed`}
                </button>
              );
            })}
          </span>
        )}
        <strong className="place-title">Place points</strong>
        {line && <span className="place-line-name">{card.name} · {line.name}</span>}
        <span className="dimension-switch" role="group" aria-label="Show">
          <button type="button" aria-pressed={photo} disabled={photoUrl === null} onClick={() => setShowing('photo')}>Photo</button>
          <button type="button" aria-pressed={!photo} onClick={() => setShowing('drawing')}>Drawing</button>
        </span>
      </div>
      <div className={`dimension-stage-body${photo ? '' : ' checker'}`}>
        {photo && <img src={photoUrl} alt={`${card.name} photo`} />}
        {/* The drawing stays mounted under the photo so the ends keep their place. */}
        {view && (
          <div ref={surface} className="place-surface" hidden={photo} onClick={onSurfaceClick}>
            <div className="place-frame" style={{ left: `${frame.left}px`, top: `${frame.top}px`, width: `${frame.width}px`, height: `${frame.height}px` }}>
            <img src={illustrationUrl(view.drawing_path)} alt={`${card.name} drawing`} draggable={false} />
            <svg className="place-lines" viewBox="0 0 1 1" preserveAspectRatio="none" aria-hidden>
              {lines.filter(shown => keyOf(shown) !== picked).map(shown => {
                const other = drawn(shown, endsOf(shown));
                return other && <line key={keyOf(shown)} className="place-line-other" data-testid="place-line-other" x1={other.x1} y1={other.y1} x2={other.x2} y2={other.y2} />;
              })}
              {segment && <line data-testid="place-line" data-picked x1={segment.x1} y1={segment.y1} x2={segment.x2} y2={segment.y2} />}
            </svg>
            {line && (['a', 'b'] as const).map((end, order) => {
              const point = ends[end];
              return point && (
                <button key={end} type="button" className="place-handle" data-end={end} data-next={next === end || undefined} aria-label={line.part ? `${line.name} · ${order === 0 ? 'start' : 'end'}` : `End ${order + 1} of ${line.name}`}
                  style={{ left: `${point.x * 100}%`, top: `${point.y * 100}%` }}
                  onMouseDown={event => { event.preventDefault(); event.currentTarget.focus(); dragging.current = end; dragged.current = false; }} />
              );
            })}
            </div>
          </div>
        )}
        {!view && !error && <p className="dimension-stage-empty" role="status">Loading…</p>}
      </div>
      <div className="dimension-stage-notes">
        <p>Drag the two ends, or click where each end goes.</p>
        {status && <p role="status">{status}</p>}
        {error && <p role="alert">{error}</p>}
      </div>
      <div className="dimension-stage-actions">
        <button type="button" disabled={busy || line?.origin !== 'human'} onClick={() => void reset()}>Reset points</button>
        <button type="button" disabled={busy} onClick={onCancel}>Cancel</button>
        <button type="button" data-primary disabled={busy} onClick={() => void done()}>Done</button>
      </div>
    </div>
  );
}
