import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { X } from 'lucide-react';
import { isTyping } from '@/lib/keyboard';
import { illustrationUrl, type IllustrationCard } from '@/services/illustrations';
import { PlacePoints } from './PlacePoints';
import { DimensionActions, DimensionPill, ProgressDots, wordsOf, type DimensionHandlers } from './DimensionCard';

/** Where the large view mounts: over the photo stage (`Stage` renders the root), else over the window. */
export const DIMENSION_STAGE_ROOT = 'dimension-stage-root';
/** The workspace's own keys (useWorkspaceKeyboard): held back while the large view is open, so "A" does not approve the photo under it. */
const WORKSPACE_KEYS = new Set(['a', 'c', 'backspace', 'delete', 'arrowleft', 'arrowup', 'arrowright', 'arrowdown', ' ', 'f', 'i']);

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
};

/**
 * ID3 (08D §7.1, design page §1): one view's drawing large over the photo stage, on a light checkerboard. "Photo"
 * switches to the photo it was drawn from; the state's reason and "Drawn without style — …" sit under it; the
 * state's actions below, Approve the only dark button.
 */
export function DimensionStage({ card, index, total, photoUrl, handlers, placing, onPlacing, onClose }: DimensionStageProps) {
  const [showing, setShowing] = useState<'drawing' | 'photo'>('drawing');
  const root = useRef<HTMLElement>(null);
  // Esc leaves Place points first, then the large view.
  const close = useRef(onClose);
  close.current = placing ? () => onPlacing(false) : onClose;

  useEffect(() => { root.current?.focus(); }, []);
  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      // A dialog or popover opened from here (Remove, Send back) owns the keys while it is open.
      if (document.querySelector('[data-slot="dialog-content"], [data-slot="popover-content"]')) return;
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

  const words = wordsOf(card);
  const drawn = card.webp_path !== null && card.state !== 'removed';
  const photo = showing === 'photo' && photoUrl !== null;
  return createPortal(
    <section ref={root} className="dimension-stage" role="dialog" aria-label={`${card.name} drawing`} tabIndex={-1} data-state={card.state}>
      <div className="stage-bar">
        <span className="stage-place"><strong>{card.name}</strong> · {index} of {total}</span>
        <DimensionPill card={card} />
        {!placing && <span className="dimension-switch" role="group" aria-label="Show">
          <button type="button" aria-pressed={!photo} onClick={() => setShowing('drawing')}>Drawing</button>
          <button type="button" aria-pressed={photo} disabled={photoUrl === null} onClick={() => setShowing('photo')}>Photo</button>
        </span>}
        <button type="button" className="stage-icon-button" aria-label="Close" onClick={onClose}><X /></button>
      </div>
      {placing && card.illustration_id !== null
        ? <PlacePoints card={card} photoUrl={photoUrl} onCancel={() => onPlacing(false)} onDone={() => { onPlacing(false); handlers.reload(); }} />
        : <>
      <div className={`dimension-stage-body${photo ? '' : ' checker'}`}>
        {photo
          ? <img src={photoUrl} alt={`${card.name} photo`} />
          : drawn
            ? <img src={illustrationUrl(card.webp_path!)} alt={`${card.name} drawing, large`} data-faded={card.state === 'out_of_date' || card.state === 'drawing' || undefined} />
            : <p className="dimension-stage-empty">{card.state === 'removed' ? 'No drawing' : words}{card.state === 'drawing' && <ProgressDots />}</p>}
      </div>
      <div className="dimension-stage-notes">
        {words && (drawn || photo) && <p className="dimension-stage-reason" data-state={card.state}>{words}{card.state === 'drawing' && <ProgressDots />}</p>}
        {card.style_note && <p className="dimension-stage-style">{card.style_note}</p>}
      </div>
      <DimensionActions card={card} handlers={handlers} primary className="dimension-stage-actions" />
        </>}
    </section>,
    document.getElementById(DIMENSION_STAGE_ROOT) ?? document.body,
  );
}
