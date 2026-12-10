import { useState, type MouseEvent as ReactMouseEvent } from 'react';
import { PrimaryButton, QuietButton, Switch } from '@/components/settings-kit';
import { reads, useWindowQuery } from '@/lib/query';
import { illustrationUrl } from '@/services/illustrations';
import type { Crossing, TryCandidate, TryResult } from '@/services/viewSetup';
import { CROSSINGS_NOTE, assistantOff, refusalWords, tryCrossingNote } from './words';

/** A line marked as landed wrong on one piece's drawing, and where it was clicked (a share of the drawing, 0..1). */
export type TryMark = { illustrationId: number; lineId: number; at: { x: number; y: number } };

/**
 * XG9 (c) (CR40): the pairs that cross over the tried pieces. A pair is the unordered `{first, second}`; `n` the results
 * holding it; its names and order are the ones it has on most of those results (a tie: the earliest result's); its side
 * the one every one of those results gives with that same `first`, else none. Rows by `n`, then by first appearance.
 */
export function crossingRows(tried: readonly TryResult[]): { crossing: Crossing; n: number }[] {
  type Row = { seen: Crossing[]; order: number };
  const rows = new Map<string, Row>();
  let order = 0;
  for (const result of tried) {
    const counted = new Set<string>();
    for (const crossing of result.crossings) {
      const key = [crossing.first, crossing.second].sort((a, b) => a - b).join(':');
      if (counted.has(key)) continue;
      counted.add(key);
      const row = rows.get(key) ?? { seen: [], order: order++ };
      row.seen.push(crossing);
      rows.set(key, row);
    }
  }
  const variant = (c: Crossing) => JSON.stringify([c.first, c.second, c.first_name, c.second_name]);
  return [...rows.values()]
    .map(({ seen, order: at }) => {
      const counts = new Map<string, number>();
      for (const c of seen) counts.set(variant(c), (counts.get(variant(c)) ?? 0) + 1);
      const chosen = seen.reduce((best, c) => ((counts.get(variant(c)) ?? 0) > (counts.get(variant(best)) ?? 0) ? c : best), seen[0]);
      const side = seen.every(c => c.first === chosen.first && (c.side ?? null) !== null && c.side === seen[0].side) ? seen[0].side ?? null : null;
      return { crossing: { ...chosen, side }, n: seen.length, at };
    })
    .sort((a, b) => b.n - a.n || a.at - b.at)
    .map(({ crossing, n }) => ({ crossing, n }));
}

/** One piece the lines were tried on: what the Mac answered and the piece it is of. */
type Tried = { piece: TryCandidate; result: TryResult };
type TryLine = TryResult['lines'][number];

const NONE = 'No recent piece of this type has a drawing from this shot yet.';
const COST = 'Uses the assistant · about ½¢ per drawing';
/** The overlay's own units: a line's ends are shares of the drawing, drawn on a 1000 × 1000 grid stretched over it. */
const GRID = 1000;

const message = (cause: unknown) => (cause instanceof Error ? cause.message : (cause as { message?: string }).message ?? String(cause));
const pieceName = (piece: TryCandidate) => piece.name.trim() || piece.sku;
const share = (value: number) => Math.round(Math.min(1, Math.max(0, value)) * 10_000) / 10_000;

/** One result: the piece's drawing with the view's lines where they landed (each a click target), or the picture as
 *  it would be published. The lines' ends are places on the drawing itself, so the box has exactly its shape. */
function TriedCard({ tried, marks, published, onToggle }: {
  tried: Tried;
  marks: readonly TryMark[];
  published: boolean;
  onToggle: (line: TryLine, at: { x: number; y: number }) => void;
}) {
  const { piece, result } = tried;
  const [aspect, setAspect] = useState<number | undefined>(undefined);
  const name = pieceName(piece);
  const wrong = marks.filter(mark => mark.illustrationId === result.illustration_id);
  const missing = result.lines.filter(line => !line.found || !line.a || !line.b);
  const toggle = (event: ReactMouseEvent<SVGLineElement>, line: TryLine) => {
    const rect = event.currentTarget.closest('svg')?.getBoundingClientRect();
    const at = rect && rect.width > 0 && rect.height > 0
      ? { x: share((event.clientX - rect.left) / rect.width), y: share((event.clientY - rect.top) / rect.height) } : { x: 0, y: 0 };
    onToggle(line, at);
  };
  return <li className="sk-try-card" aria-label={piece.sku}>
    <div className="sk-try-card-head">
      <strong>{name}</strong>
      <span data-wrong={wrong.length > 0 ? 'true' : undefined}>{wrong.length > 0 ? `${wrong.length} marked wrong` : piece.sku}</span>
    </div>
    {published
      ? <img className="sk-try-render" src={illustrationUrl(result.path)} alt={`${name} as published`} draggable={false} />
      : <div className="sk-try-box" style={aspect ? { aspectRatio: String(aspect) } : undefined}>
        <img className="sk-views-drawing" src={illustrationUrl(piece.drawing)} alt={`${name} drawing`} draggable={false}
          onLoad={event => { const image = event.currentTarget; if (image.naturalWidth > 0 && image.naturalHeight > 0) setAspect(image.naturalWidth / image.naturalHeight); }} />
        <svg className="sk-lines sk-try-lines" viewBox={`0 0 ${GRID} ${GRID}`} preserveAspectRatio="none" role="group" aria-label={`Lines on ${name}`}>
          {result.lines.map(line => {
            if (!line.found || !line.a || !line.b) return null;
            const [x1, y1, x2, y2] = [(line.a.x ?? 0) * GRID, (line.a.y ?? 0) * GRID, (line.b.x ?? 0) * GRID, (line.b.y ?? 0) * GRID];
            const marked = wrong.some(mark => mark.lineId === line.line_id);
            return <g key={line.line_id} data-line={line.line_id} data-marked={marked ? 'true' : undefined}>
              <line className="sk-line-hit" x1={x1} y1={y1} x2={x2} y2={y2} onClick={event => toggle(event, line)}><title>{line.name}</title></line>
              <line className="sk-line" x1={x1} y1={y1} x2={x2} y2={y2} />
              <line className="sk-try-end" x1={x1} y1={y1} x2={x1} y2={y1} />
              <line className="sk-try-end" x1={x2} y1={y2} x2={x2} y2={y2} />
            </g>;
          })}
        </svg>
        {result.lines.map(line => (line.found && line.a && line.b
          ? <span key={line.line_id} className="sk-try-name" data-marked={wrong.some(mark => mark.lineId === line.line_id) ? 'true' : undefined} aria-hidden="true"
            style={{ left: `${((line.a.x ?? 0) + (line.b.x ?? 0)) * 50}%`, top: `${((line.a.y ?? 0) + (line.b.y ?? 0)) * 50}%` }}>{line.name}</span>
          : null))}
      </div>}
    {missing.length > 0 && <p className="sk-try-note">Not found on this piece: {missing.map(line => line.name).join(', ')}</p>}
  </li>;
}

/**
 * "Try on recent pieces" (book 08E VA-D15, VA-D17; master_plan_settings.md §4.9, §5 TO, KT.5): in place of the Views
 * page's canvas. The pick: one checkbox card per recent piece that has a drawing of this view (its drawing, SKU,
 * name), then the panel's one primary button "Try on <n> drawings" with what it costs beside it (the paid call starts
 * here). The results: a grid of the pieces' drawings with the view's lines where they landed; a click on a line marks
 * it as landed wrong (red), another click takes the mark back; each mark is a row "<line> landed wrong on <piece>"
 * with "Fix on the example". "As published" shows each result as the picture that would be published instead (no
 * marking there). Nothing is written to a piece (TO.2). The ticks, the results and the marks are this panel's state
 * only (TO.3): the page keeps the panel while it shows the same view, so they are still there after "← Back to the
 * drawing" and gone when the page is left. A refused run says why and keeps the ticks.
 */
export function TryOnPanel({ open, viewId, setId, off, onRun, onFix }: {
  /** The panel is shown; closed, it keeps what it holds and shows nothing. */
  open: boolean;
  viewId: number;
  setId: number | null;
  /** AV's reason while the assistant is off, else `null`: the paid buttons are disabled with it as their title. */
  off: string | null;
  /** The paid run: the view's lines tried on these drawings (`viewTryOn`), by the page (it clears its undo stack). */
  onRun: (illustrationIds: number[]) => Promise<TryResult[]>;
  /** "Fix on the example": the page goes back to the drawing and tells the assistant where the line landed wrong. */
  onFix: (mark: TryMark) => void;
}) {
  const read = useWindowQuery({ ...reads.viewTryCandidates(viewId, setId), enabled: open, staleTime: 0 });
  const [ticked, setTicked] = useState<number[]>([]);
  const [running, setRunning] = useState(0);
  const [tried, setTried] = useState<Tried[] | null>(null);
  const [marks, setMarks] = useState<TryMark[]>([]);
  const [refused, setRefused] = useState<string | null>(null);
  const [published, setPublished] = useState(false);
  if (!open) return null;

  const pieces = read.data;
  const chosen = (pieces ?? []).filter(piece => ticked.includes(piece.illustration_id));
  const offTitle = off === null ? undefined : assistantOff(off);
  const run = () => {
    const picked = chosen;
    setRunning(picked.length);
    setRefused(null);
    onRun(picked.map(piece => piece.illustration_id)).then(
      answers => {
        setTried(answers.flatMap(result => {
          const piece = picked.find(candidate => candidate.illustration_id === result.illustration_id);
          return piece ? [{ piece, result }] : [];
        }));
        // The marks were of the lines as they landed before.
        setMarks([]);
      },
      cause => setRefused(refusalWords(message(cause))),
    ).finally(() => setRunning(0));
  };
  const toggle = (illustrationId: number, line: TryLine, at: { x: number; y: number }) => setMarks(current => (
    current.some(mark => mark.illustrationId === illustrationId && mark.lineId === line.line_id)
      ? current.filter(mark => !(mark.illustrationId === illustrationId && mark.lineId === line.line_id))
      : [...current, { illustrationId, lineId: line.line_id, at }]));
  // XG9 (b): the pairs that cross over the pieces tried, counted over all of them.
  const crossed = tried ? crossingRows(tried.map(entry => entry.result)) : [];
  const markRows = marks.flatMap(mark => {
    const of = tried?.find(entry => entry.result.illustration_id === mark.illustrationId);
    const line = of?.result.lines.find(candidate => candidate.line_id === mark.lineId);
    return of && line ? [{ mark, text: `${line.name} landed wrong on ${pieceName(of.piece)}` }] : [];
  });

  return <div className="sk-try" role="region" aria-label="Try on recent pieces">
    {read.error && <p role="alert" className="sk-page-alert">{message(read.error)}</p>}
    {pieces && pieces.length === 0 && <p className="sk-page-lead">{NONE}</p>}
    {pieces && pieces.length > 0 && <>
      <div className="sk-try-pieces">
        {pieces.map(piece => {
          const on = ticked.includes(piece.illustration_id);
          return <label key={piece.illustration_id} className="sk-try-piece" data-ticked={on ? 'true' : undefined}>
            <input type="checkbox" checked={on}
              onChange={event => setTicked(current => (event.target.checked ? [...current, piece.illustration_id] : current.filter(id => id !== piece.illustration_id)))} />
            <img src={illustrationUrl(piece.drawing)} alt="" draggable={false} />
            <span className="sk-try-piece-text">
              <span className="sk-try-piece-sku">{piece.sku}</span>
              {piece.name.trim() !== '' && <span className="sk-try-piece-name">{piece.name}</span>}
            </span>
          </label>;
        })}
      </div>
      <div className="sk-try-run">
        <PrimaryButton onClick={run} disabled={chosen.length === 0 || running > 0 || off !== null} title={offTitle}>
          {`Try on ${chosen.length} drawing${chosen.length === 1 ? '' : 's'}`}
        </PrimaryButton>
        <span className="sk-try-note">{COST}</span>
      </div>
    </>}
    {refused && <p role="alert" className="sk-page-alert">{refused}</p>}
    {running > 0 && <p className="sk-try-status" role="status">
      <span className="sk-canvas-spinner" aria-hidden="true" />
      {`Placing the lines on ${running} drawing${running === 1 ? '' : 's'}…`}
    </p>}
    {tried && tried.length > 0 && <>
      {markRows.map(({ mark, text }) => <div key={`${mark.illustrationId}:${mark.lineId}`} className="sk-try-mark">
        <span>{text}</span>
        <QuietButton onClick={() => onFix(mark)} disabled={off !== null} title={offTitle}>Fix on the example</QuietButton>
      </div>)}
      <div className="sk-try-run">
        <span className="sk-try-note">{published ? 'Each drawing as it would be published.' : 'Click a line that landed in the wrong place to mark it.'}</span>
        <Switch label="As published" checked={published} onChange={setPublished} />
      </div>
      {crossed.length > 0 && <div className="sk-views-banner" role="note" aria-label={CROSSINGS_NOTE}>
        {crossed.map(({ crossing, n }) => <p key={`${crossing.first}:${crossing.second}`}>{tryCrossingNote(crossing, n, tried.length)}</p>)}
      </div>}
      <ul className="sk-try-grid" aria-label="Results">
        {tried.map(entry => <TriedCard key={entry.result.illustration_id} tried={entry} marks={marks} published={published}
          onToggle={(line, at) => toggle(entry.result.illustration_id, line, at)} />)}
      </ul>
    </>}
  </div>;
}
