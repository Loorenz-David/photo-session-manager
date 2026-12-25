import type { IllustrationCard } from '@/services/illustrations';
import { previewUrl } from '@/services/sessions';
import { DimensionCard } from '@/features/workspace/DimensionCard';
import { DimensionStage } from '@/features/workspace/DimensionStage';
import { RemoveDrawingDialog } from '@/features/workspace/DimensionsStrip';
import { ShotPicker } from '@/features/workspace/ShotPicker';
import { useDimensionStage } from '@/features/workspace/useDimensionStage';
import { useIllustrations } from '@/features/workspace/useIllustrations';
import { useFormPhotos } from './FormPhotos';

/** The section's words (UCd; master plan uc-illustrator §4.4). */
export const REVIEW_DRAWINGS_WORDS = {
  heading: 'Drawings',
} as const;

/**
 * RV.1 (08D §29): the drawings that need the owner, in the list's order: needs points; needs check not approved;
 * failed; to check not approved, only while drawings are approved before publishing (`needsApproval`). Queued, drawing,
 * waiting (for its shot, its set-up or its measurements: MC-DI12), removed, out of date and approved drawings are not listed.
 */
export function reviewDrawings(cards: readonly IllustrationCard[], needsApproval: boolean): IllustrationCard[] {
  return cards.filter(card => {
    switch (card.state) {
      case 'needs_points':
      case 'failed': return true;
      case 'needs_check': return !card.approved;
      case 'to_check': return needsApproval && !card.approved;
      default: return false;
    }
  });
}

/** RV.3: how many drawings the AI review lists (the form's badge, "n to review" and its landing count them). */
export function useReviewDrawingsCount(sessionId: number | undefined): number {
  const { view } = useIllustrations(sessionId);
  return view ? reviewDrawings(view.cards, view.needs_approval).length : 0;
}

/**
 * UCd (RV.2, RV.4; 08D §29): the AI review tab's last section — the listed drawings as the strip's cards with the
 * strip's actions. The large view and Place points open in `container` (over the form's media column). Absent when
 * nothing is listed.
 */
export function ReviewDrawings({ sessionId, container }: { sessionId: number | undefined; container?: HTMLElement | null }) {
  const stage = useDimensionStage(sessionId);
  const photos = useFormPhotos();
  const { view, handlers, opened } = stage;
  if (!view || !handlers) return null;
  const listed = reviewDrawings(view.cards, view.needs_approval);
  // The large view stays open after its drawing leaves the list (Place points done), until it is closed.
  if (listed.length === 0 && !opened) return null;
  const source = opened ? photos.find(photo => photo.id === opened.source_photo_id) : undefined;
  const sourcePath = source?.adjusted_preview_path ?? source?.original_preview_path ?? null;
  return (
    <section className="flex flex-col" aria-label={REVIEW_DRAWINGS_WORDS.heading} data-review-drawings>
      {listed.length > 0 && <>
        <h3 className="section-caps">{REVIEW_DRAWINGS_WORDS.heading}</h3>
        <div className="dimensions-cards">
          {listed.map((card, at) => <DimensionCard key={`${card.view_id}:${card.shot}:${at}`} card={card} handlers={handlers} onOpen={stage.open} />)}
        </div>
      </>}
      {opened && (
        <DimensionStage key={opened.view_id} card={opened} index={stage.index} total={stage.total} photoUrl={sourcePath ? previewUrl(sourcePath) : null}
          handlers={handlers} placing={stage.placing} onPlacing={stage.setPlacing} tapRequest={stage.tapRequest} onClose={stage.close} container={container} />
      )}
      <RemoveDrawingDialog stage={stage} />
      <ShotPicker stage={stage} />
    </section>
  );
}
