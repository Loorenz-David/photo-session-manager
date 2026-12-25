import { useEffect, useRef, useState, type MouseEvent as ReactMouseEvent } from 'react';
import { createPortal } from 'react-dom';
import { X } from 'lucide-react';
import { isTyping } from '@/lib/keyboard';
import { illustrationTapPiece, illustrationUrl, type IllustrationCard, type Point } from '@/services/illustrations';
import { PlacePoints, toNormalised } from './PlacePoints';
import { CORRECTION_LIMIT } from './SendBackPopover';
import { cardWords, CardWords, DimensionActions, DimensionPill, fadedOf, isWaiting, LeftOutLines, ShotChosenLine, type DimensionHandlers } from './DimensionCard';
import { DrawingFrameEditor } from './DrawingFrameEditor';
import { busyWords, FRAME_WORDS, useDrawingNote } from './drawingWords';

/** Where the large view mounts: over the photo stage (`Stage` renders the root), else over the window. */
export const DIMENSION_STAGE_ROOT = 'dimension-stage-root';
/** The workspace's own keys (useWorkspaceKeyboard): held back while the large view is open, so "A" does not approve the photo under it. */
const WORKSPACE_KEYS = new Set(['a', 'c', 'backspace', 'delete', ' ', 'f', 'i']);
/** UCe (FR.1): the states whose drawing can be framed (the engine's `illustration_frame_set` takes these). */
const FRAMEABLE = new Set(['to_check', 'needs_check', 'needs_points']);

type DimensionStageProps = {
  card: IllustrationCard;
  /** The card's place in the strip ("Front · 1 of 2"). */
  index: number;
  total: number;
  /** The source photo's preview, when the session still has it. */
  photoUrl: string | null;
  handlers: DimensionHandlers;
  /** Place points is open on this drawing (08D §7.2). */
  placing: boolean;
  onPlacing: (placing: boolean) => void;
  onClose: () => void;
  /** IC4 (TP4): opened from Send back's "Tap the piece on the photo" — Photo in tap mode, with this note. */
  tapRequest?: { note: string | null } | null;
  /** UCd (RV.4): where the view mounts (the product form's media column); absent → the strip's root, else the window. */
  container?: HTMLElement | null;
};

/** The words of a refused tap: the day's limit as Send back says it, a busy run as the card says it (RT.3), else the engine's message. */
function refusal(cause: unknown): string {
  const failure = cause as { code?: string; message?: string };
  return failure.code === 'correction_limit' ? CORRECTION_LIMIT : busyWords(cause) ?? (cause instanceof Error ? cause.message : failure.message ?? String(cause));
}

/**
 * ID3 (08D §7.1, design page §1): one view's drawing large over the photo stage, on a light checkerboard. "Photo"
 * switches to the photo it was drawn from; the state's reason and "Drawn without style — …" sit under it; the
 * state's actions below, Approve the only dark button.
 */
export function DimensionStage({ card, index, total, photoUrl, handlers, placing, onPlacing, onClose, tapRequest = null, container = null }: DimensionStageProps) {
  const [showing, setShowing] = useState<'drawing' | 'photo'>(tapRequest ? 'photo' : 'drawing');
  /** IC4 (TP4): tap mode on the photo, the point marked, and the note that goes with it. */
  const [tapping, setTapping] = useState(tapRequest !== null);
  const [tapped, setTapped] = useState<Point | null>(null);
  const [tapNote, setTapNote] = useState<string | null>(tapRequest?.note ?? null);
  const [tapBusy, setTapBusy] = useState(false);
  const [tapError, setTapError] = useState<string | null>(null);
  const photoImage = useRef<HTMLImageElement>(null);
  useEffect(() => {
    if (!tapRequest) return;
    setShowing('photo');
    setTapping(true);
    setTapped(null);
    setTapNote(tapRequest.note);
    setTapError(null);
  }, [tapRequest]);
  /** UCe (08D §28.5): the framing tool is open in place of the drawing. */
  const [framing, setFraming] = useState(false);
  const root = useRef<HTMLElement>(null);
  const stopTapping = () => { setTapping(false); setTapped(null); setTapError(null); };
  // Esc leaves Place points, the framing tool (as Cancel) or tap mode first, then the large view.
  const close = useRef(onClose);
  close.current = placing ? () => onPlacing(false) : framing ? () => setFraming(false) : tapping ? stopTapping : onClose;

  useEffect(() => { root.current?.focus(); }, []);
  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      // A dialog or popover opened from here (Remove, Send back) owns the keys while it is open. UCd (RV.4): the dialog the
      // view is mounted in (the product form) does not count.
      const above = document.querySelectorAll('[data-slot="dialog-content"], [data-slot="popover-content"]');
      if (Array.from(above).some(element => !element.contains(root.current))) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        close.current();
      } else if (!isTyping(event.target) && !event.metaKey && !event.ctrlKey && !event.altKey && WORKSPACE_KEYS.has(event.key.toLowerCase())) {
        event.stopPropagation();
      }
    }
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, []);

  const note = useDrawingNote(handlers.sessionId, card.view_id);
  const said = cardWords(card, note);
  const words = said.text;
  const drawn = card.webp_path !== null && card.state !== 'removed';
  const photo = showing === 'photo' && photoUrl !== null;
  // TP2 / IS9: a drawing can be redrawn from a tapped piece where Send back can (not removed, not while drawing; DS10: not while the view waits, MC-DI12).
  const tappable = card.illustration_id !== null && drawn && card.state !== 'drawing' && card.state !== 'queued' && !isWaiting(card);
  // UCe: Frame where the card has a drawing the engine can frame (not drawing, queued or removed).
  const frameable = card.illustration_id !== null && card.webp_path !== null && FRAMEABLE.has(card.state);
  const atLimit = card.corrections_today >= card.max_corrections;
  // TP3: the stored tap of the source photo, shown on Photo without tap mode.
  const stored = card.piece_tap;
  const storedTap: Point | null = stored && stored.x !== null && stored.y !== null ? { x: stored.x, y: stored.y } : null;
  const marker = tapping ? tapped : storedTap;
  const onPhotoClick = (event: ReactMouseEvent) => {
    const image = photoImage.current;
    if (!tapping || !image) return;
    setTapped(toNormalised(event.clientX, event.clientY, image.getBoundingClientRect(), { width: image.naturalWidth, height: image.naturalHeight }));
  };
  const redrawFromPiece = async () => {
    if (!tapped || card.illustration_id === null) return;
    setTapBusy(true);
    setTapError(null);
    const id = card.illustration_id;
    const tap = () => illustrationTapPiece(id, tapped.x, tapped.y, tapNote);
    try {
      // UCb (RT.4): through the strip's drawings lane the card says "Waiting…" at once and the lane reads the list again.
      if (handlers.queue) await handlers.queue(card.view_id, tap);
      else await tap();
      stopTapping();
      setShowing('drawing');
      if (!handlers.queue) handlers.reload();
    } catch (cause) {
      setTapError(refusal(cause));
    } finally {
      setTapBusy(false);
    }
  };
  return createPortal(
    <section ref={root} className="dimension-stage" role="dialog" aria-label={`${card.name} drawing`} tabIndex={-1} data-state={card.state}>
      <div className="stage-bar">
        <span className="stage-place"><strong>{card.name}</strong> · {index} of {total}</span>
        <DimensionPill card={card} />
        {!placing && !framing && <span className="dimension-switch" role="group" aria-label="Show">
          <button type="button" aria-pressed={!photo} onClick={() => { stopTapping(); setShowing('drawing'); }}>Drawing</button>
          <button type="button" aria-pressed={photo} disabled={photoUrl === null} onClick={() => setShowing('photo')}>Photo</button>
        </span>}
        <button type="button" className="stage-icon-button" aria-label="Close" onClick={onClose}><X /></button>
      </div>
      {placing && card.illustration_id !== null
        ? <PlacePoints card={card} photoUrl={photoUrl} onCancel={() => onPlacing(false)} onDone={() => { onPlacing(false); handlers.reload(); }} />
        : framing && card.illustration_id !== null
        ? <DrawingFrameEditor id={card.illustration_id} name={card.name} onCancel={() => setFraming(false)} onDone={() => { setFraming(false); handlers.reload(); }} />
        : <>
      <div className="dimension-stage-body">
        {photo
          ? <div className="tap-surface" data-tapping={tapping || undefined} onClick={onPhotoClick}>
              <img ref={photoImage} src={photoUrl} alt={`${card.name} photo`} draggable={false} />
              {marker && <span className="tap-marker" role="img" aria-label="The piece you tapped" style={{ left: `${marker.x * 100}%`, top: `${marker.y * 100}%` }} />}
            </div>
          : drawn
            ? <img className="checker" src={illustrationUrl(card.webp_path!)} alt={`${card.name} drawing, large`} data-faded={fadedOf(card) || undefined} />
            : <p className="dimension-stage-empty">{card.state === 'removed' ? 'No drawing' : <CardWords card={card} said={said} handlers={handlers} />}</p>}
      </div>
      <div className="dimension-stage-notes">
        {words && (drawn || photo) && <p className="dimension-stage-reason" data-state={card.state}><CardWords card={card} said={said} handlers={handlers} /></p>}
        <ShotChosenLine card={card} />
        <LeftOutLines card={card} handlers={handlers} />
        {card.style_note && <p className="dimension-stage-style">{card.style_note}</p>}
        {photo && tapping && <p className="dimension-stage-tap">{tapped ? 'Redraw from the piece you tapped.' : 'Tap the piece to draw on the photo.'}</p>}
        {photo && tapping && atLimit && <p className="dimension-stage-tap-limit">{CORRECTION_LIMIT}</p>}
        {tapError && <p role="alert">{tapError}</p>}
      </div>
      {photo && tapping
        ? <div className="dimension-stage-actions">
            <button type="button" disabled={tapBusy} onClick={stopTapping}>Cancel</button>
            <button type="button" data-primary disabled={tapBusy || tapped === null || atLimit} onClick={() => void redrawFromPiece()}>Redraw from this piece</button>
          </div>
        : <>
            {!photo && frameable && <div className="dimension-stage-actions dimension-stage-frame-actions">
              <button type="button" disabled={handlers.busy} onClick={() => { stopTapping(); setFraming(true); }}>{FRAME_WORDS.frame}</button>
            </div>}
            {photo && tappable && <div className="dimension-stage-actions dimension-stage-tap-actions">
              <button type="button" disabled={handlers.busy} onClick={() => { setTapping(true); setTapped(null); setTapNote(null); setTapError(null); }}>Tap the piece</button>
            </div>}
            <DimensionActions card={card} handlers={handlers} primary className="dimension-stage-actions" />
          </>}
        </>}
    </section>,
    container ?? document.getElementById(DIMENSION_STAGE_ROOT) ?? document.body,
  );
}
