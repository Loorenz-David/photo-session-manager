import { useEffect, useRef } from 'react';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { illustrationRemove } from '@/services/illustrations';
import type { Photo } from '@/services/photos';
import { previewUrl } from '@/services/sessions';
import { TapeButton } from '@/features/measuring/TapeButton';
import { DimensionCard } from './DimensionCard';
import { DimensionStage } from './DimensionStage';
import { ShotPicker } from './ShotPicker';
import { useDimensionStage, type DimensionStageState } from './useDimensionStage';

/**
 * ID3 (08D §7.1): the Dimensions section below Condition, one card per guide view of the session's item type in
 * the guide's order, each in its state. Shown only when the list has cards. A card opens the large view over the
 * photo stage; the view stays open while the cards reload on `illustrations_changed`.
 */
export function DimensionsStrip({ sessionId, photos = [], photoChoice = 0 }: { sessionId: number; photos?: readonly Photo[]; photoChoice?: number }) {
  const stage = useDimensionStage(sessionId);
  const { view, handlers, opened, close } = stage;
  const previousChoice = useRef(photoChoice);
  useEffect(() => {
    if (previousChoice.current !== photoChoice) {
      previousChoice.current = photoChoice;
      close();
    }
  }, [photoChoice]);
  if (!view || !handlers || view.cards.length === 0) return null;

  const toCheck = view.cards.filter(card => !card.approved && (card.state === 'to_check' || card.state === 'needs_check')).length;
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
        {view.cards.map((card, at) => <DimensionCard key={`${card.view_id}:${card.shot}:${at}`} card={card} handlers={handlers} onOpen={stage.open} />)}
      </div>
      {opened && (
        <DimensionStage key={opened.view_id} card={opened} index={stage.index} total={stage.total} photoUrl={sourcePath ? previewUrl(sourcePath) : null}
          handlers={handlers} placing={stage.placing} onPlacing={stage.setPlacing} tapRequest={stage.tapRequest} onClose={close} />
      )}
      <RemoveDrawingDialog stage={stage} />
      <ShotPicker stage={stage} />
    </section>
  );
}

/** The strip's "Remove the … drawing?" dialog (UCd: also the AI review's Drawings section's). */
export function RemoveDrawingDialog({ stage }: { stage: DimensionStageState }) {
  const { removing, setRemoving, run } = stage;
  return (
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
  );
}
