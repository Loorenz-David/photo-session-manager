import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { useWindowQuery } from '@/lib/query/client';
import { reads } from '@/lib/query/reads';
import { illustrationShotChoose } from '@/services/illustrations';
import type { Photo } from '@/services/photos';
import { queueAction } from './DimensionCard';
import { SHOT_WORDS } from './drawingWords';
import { Thumb } from './PhotoTile';
import type { DimensionStageState } from './useDimensionStage';

const GROUPS = ['main', 'condition', 'unreviewed'] as const;

/**
 * UCm (SC.6, D12): the photos the picker offers — `main`, then `condition`, then `unreviewed`, each in the session's
 * order (its position; photos without one keep the view's order, after those with one); `deleted` never.
 */
export function pickerPhotos(photos: readonly Photo[]): Photo[] {
  const order = (photo: Photo) => photo.position ?? Number.POSITIVE_INFINITY;
  return GROUPS.flatMap(group => photos
    .map((photo, at) => ({ photo, at }))
    .filter(({ photo }) => photo.classification === group)
    .sort((a, b) => order(a.photo) - order(b.photo) || a.at - b.at)
    .map(({ photo }) => photo));
}

/**
 * UCm (08D §30.4; SC.6): "Use another shot for <view>" — the session's photos from the kept session view, the card's
 * photo marked "In use". Picking one asks for it through the drawings lane ("Waiting…" at once, "Already …" on a busy
 * refusal, RT.3–RT.4) and closes. Mounted beside the strip's and the AI review's cards (`useDimensionStage`).
 */
export function ShotPicker({ stage }: { stage: DimensionStageState }) {
  const { picking: card, setPicking, handlers } = stage;
  const sessionId = handlers?.sessionId;
  const view = useWindowQuery({ ...reads.sessionView(sessionId ?? -1), enabled: sessionId !== undefined && card !== null }).data;
  const photos = pickerPhotos(view?.photos ?? []);
  const pick = (photo: Photo) => {
    if (!card || !handlers) return;
    setPicking(null);
    queueAction(handlers, card, () => illustrationShotChoose(handlers.sessionId, card.view_id, photo.id));
  };
  return (
    <Dialog open={card !== null && handlers !== null} onOpenChange={next => { if (!next) setPicking(null); }}>
      <DialogContent data-shot-picker>
        <DialogTitle>{SHOT_WORDS.pickerTitle(card?.name ?? '')}</DialogTitle>
        <DialogDescription>{SHOT_WORDS.pickerNote}</DialogDescription>
        {photos.length === 0
          ? <p className="text-sm text-muted-foreground">{SHOT_WORDS.noPhotos}</p>
          : <div className="grid grid-cols-4 gap-2 max-h-[60vh] overflow-y-auto">
              {photos.map((photo, at) => {
                const inUse = photo.id === card?.source_photo_id;
                return (
                  <button key={photo.id} type="button" className="relative aspect-square overflow-hidden rounded-md border" aria-label={SHOT_WORDS.photo(at + 1)}
                    data-photo-id={photo.id} data-in-use={inUse || undefined} disabled={handlers?.busy} onClick={() => pick(photo)}>
                    <Thumb photo={photo} />
                    {inUse && <span className="absolute bottom-1 left-1 rounded bg-background/90 px-1 text-xs">{SHOT_WORDS.inUse}</span>}
                  </button>
                );
              })}
            </div>}
        <DialogFooter>
          <button type="button" onClick={() => setPicking(null)}>{SHOT_WORDS.close}</button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
