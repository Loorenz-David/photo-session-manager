import { useEffect, useRef, useState } from 'react';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { illustrationRemove, type IllustrationCard } from '@/services/illustrations';
import type { Photo } from '@/services/photos';
import { previewUrl } from '@/services/sessions';
import { TapeButton } from '@/features/measuring/TapeButton';
import { DimensionCard, type DimensionHandlers } from './DimensionCard';
import { DimensionStage } from './DimensionStage';
import { useIllustrations } from './useIllustrations';
import { useDrawingNotes } from './drawingWords';

/**
 * ID3 (08D §7.1): the Dimensions section below Condition, one card per guide view of the session's item type in
 * the guide's order, each in its state. Shown only when the list has cards. A card opens the large view over the
 * photo stage; the view stays open while the cards reload on `illustrations_changed`.
 */
export function DimensionsStrip({ sessionId, photos = [], photoChoice = 0 }: { sessionId: number; photos?: readonly Photo[]; photoChoice?: number }) {
  const { view, reload } = useIllustrations(sessionId);
  const [removing, setRemoving] = useState<IllustrationCard | null>(null);
  const [openView, setOpenView] = useState<number | null>(null);
  const [placing, setPlacing] = useState(false);
  /** IC4 (TP4): Send back asked to tap the piece on the photo (a new object each time, so the large view re-enters tap mode). */
  const [tapRequest, setTapRequest] = useState<{ note: string | null } | null>(null);
  const [busy, setBusy] = useState(false);
  // UCb (RT.3–RT.4): Draw, Redraw, Use other, Send back and Tap the piece say "Waiting…" at once and answer a refusal.
  const { queue } = useDrawingNotes(sessionId, reload);
  const previousChoice = useRef(photoChoice);
  useEffect(() => {
    if (previousChoice.current !== photoChoice) {
      previousChoice.current = photoChoice;
      setOpenView(null);
      setPlacing(false);
      setTapRequest(null);
    }
  }, [photoChoice]);
  if (!view || view.cards.length === 0) return null;

  const run = (action: () => Promise<unknown>) => {
    setBusy(true);
    void action()
      // The refusal leaves the card as it is; the reload shows the current state.
      .catch(() => undefined)
      .finally(() => { setBusy(false); return reload(); });
  };
  const open = (card: IllustrationCard) => { setOpenView(card.view_id); setPlacing(false); setTapRequest(null); };
  const handlers: DimensionHandlers = {
    sessionId, needsApproval: view.needs_approval, busy, run, queue, reload: () => void reload(), onRemove: setRemoving,
    // Points are placed on the large drawing: the card's button opens it there.
    onPlace: card => { setOpenView(card.view_id); setPlacing(true); },
    onTapPiece: (card, note) => { setOpenView(card.view_id); setPlacing(false); setTapRequest({ note }); },
  };

  const toCheck = view.cards.filter(card => !card.approved && (card.state === 'to_check' || card.state === 'needs_check')).length;
  const openIndex = view.cards.findIndex(card => card.view_id === openView);
  const opened = openIndex < 0 ? null : view.cards[openIndex];
  const source = opened ? photos.find(photo => photo.id === opened.source_photo_id) : undefined;
  const sourcePath = source?.adjusted_preview_path ?? source?.original_preview_path ?? null;

  return (
    <section className="panel-section dimensions-strip" aria-label="Dimensions">
      <h3 className="section-caps">
        Dimensions <span>{view.cards.length}</span>
        {toCheck > 0 && <em className="dimensions-to-check">{toCheck} to check</em>}
        {/* MT2 (master_plan_tape.md §6): the same tape button as the product form's header. */}
        <TapeButton sessionId={sessionId} itemType={view.item_type} className="dimensions-measure" />
      </h3>
      <div className="dimensions-cards">
        {/* MTC2·C5: a card's key holds its place too, so a view listed twice never repeats a key (the owner's "same key" warning). */}
        {view.cards.map((card, at) => <DimensionCard key={`${card.view_id}:${card.shot}:${at}`} card={card} handlers={handlers} onOpen={open} />)}
      </div>
      {opened && (
        <DimensionStage key={opened.view_id} card={opened} index={openIndex + 1} total={view.cards.length} photoUrl={sourcePath ? previewUrl(sourcePath) : null}
          handlers={handlers} placing={placing} onPlacing={setPlacing} tapRequest={tapRequest}
          onClose={() => { setOpenView(null); setPlacing(false); setTapRequest(null); }} />
      )}
      <Dialog open={removing !== null} onOpenChange={next => { if (!next) setRemoving(null); }}>
        <DialogContent>
          <DialogTitle>Remove the {removing?.name} drawing?</DialogTitle>
          <DialogDescription>The drawing is deleted. It is not drawn again until you press Draw.</DialogDescription>
          <DialogFooter>
            <button type="button" onClick={() => setRemoving(null)}>Keep it</button>
            <button
              type="button"
              onClick={() => {
                const id = removing?.illustration_id;
                setRemoving(null);
                if (id != null) run(() => illustrationRemove(id));
              }}
            >
              Remove
            </button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </section>
  );
}
