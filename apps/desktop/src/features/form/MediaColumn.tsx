import { ContextMenu } from 'radix-ui';
import { toast } from 'sonner';
import { cn } from '@/lib/utils';
import type { Group } from '@/services/attributes';
import type { Photo } from '@/services/photos';
import { openSearchWindow } from '@/services/search';
import { Thumb } from '@/features/workspace/PhotoTile';
import { displayOrder } from '@/features/workspace/order';
import { photoNumbers } from './photoNumbers';

/** A12: "Search this photo" (the photo's right-click menu, A35 (4)) opens the search window pinned on it. */
async function search(photo: Photo) {
  try {
    await openSearchWindow(photo.session_id, photo.id);
  } catch (error) {
    toast.error(`Could not open the search window: ${(error as Error).message}`);
  }
}

function Grid({ title, photos, large, coverLabel, labels, onView }: { title: string; photos: Photo[]; large: boolean; coverLabel: string; labels: Map<number, string>; onView: (id: number) => void }) {
  return (
    <section className="flex flex-col gap-2">
      <h4 className="flex justify-between text-[11px] font-extrabold tracking-widest uppercase">
        {title} <span className="font-normal tracking-normal text-muted-foreground normal-case">{photos.length} {photos.length === 1 ? 'photo' : 'photos'}</span>
      </h4>
      {photos.length === 0 ? (
        <p className="text-xs text-muted-foreground">None yet.</p>
      ) : (
        <div className={cn('grid gap-1.5', large ? 'grid-cols-3' : 'grid-cols-5')}>
          {photos.map((photo, index) => (
            <ContextMenu.Root key={photo.id} modal={false}>
              <ContextMenu.Trigger asChild>
                <button
                  type="button"
                  aria-label={`Photo ${labels.get(photo.id)}`}
                  onClick={() => onView(photo.id)}
                  className={cn('relative aspect-square overflow-hidden rounded-md bg-muted [&_img]:size-full [&_img]:object-cover', large && index === 0 && 'col-span-2 row-span-2')}
                >
                  <Thumb photo={photo} />
                  {large && index === 0 && <span className="absolute top-1.5 left-1.5 rounded bg-background px-1.5 py-0.5 text-[10px] font-semibold">{coverLabel}</span>}
                  <span data-photo-number className="absolute right-1 bottom-1 rounded bg-background/90 px-1.5 py-0.5 text-[10px] font-semibold tabular-nums shadow-sm">{labels.get(photo.id)}</span>
                </button>
              </ContextMenu.Trigger>
              <ContextMenu.Portal>
                <ContextMenu.Content className="photo-menu">
                  <ContextMenu.Item className="photo-menu-item" onSelect={() => onView(photo.id)}>View larger</ContextMenu.Item>
                  <ContextMenu.Item className="photo-menu-item" onSelect={() => void search(photo)}>Search this photo</ContextMenu.Item>
                </ContextMenu.Content>
              </ContextMenu.Portal>
            </ContextMenu.Root>
          ))}
        </div>
      )}
    </section>
  );
}

/**
 * The photos that will be uploaded (NOTES §Screens 6): on Details and Product the main images with the cover 2×2
 * (unreviewed photos follow Main, as they publish in Main), condition photos smaller below; on Condition the
 * other way round. Thumbnails: adjusted preview, else the camera original. A35 (4): each carries its PN1 number
 * (Main 1…n, Condition C1…Cn, the numbers the AI uses); a click opens it large (`onView`), the right-click menu offers
 * "View larger" and "Search this photo".
 */
export function MediaColumn({ photos, step, onView }: { photos: Photo[]; step: Group; onView: (id: number) => void }) {
  const order = displayOrder(photos);
  const labels = photoNumbers(photos);
  const main = [...order.main, ...order.unreviewed];
  const condition = order.condition;
  return (
    <div className="flex w-[300px] shrink-0 flex-col gap-5 overflow-y-auto border-r p-4">
      {step === 'condition' ? (
        <>
          <Grid title="Condition photos" photos={condition} large coverLabel="01" labels={labels} onView={onView} />
          <Grid title="Main images" photos={main} large={false} coverLabel="Cover" labels={labels} onView={onView} />
        </>
      ) : (
        <>
          <Grid title="Media" photos={main} large coverLabel="Cover" labels={labels} onView={onView} />
          <Grid title="Condition photos" photos={condition} large={false} coverLabel="01" labels={labels} onView={onView} />
        </>
      )}
    </div>
  );
}
