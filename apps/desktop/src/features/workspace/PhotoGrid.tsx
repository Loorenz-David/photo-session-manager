import { useDroppable } from '@dnd-kit/core';
import { SortableContext, rectSortingStrategy, verticalListSortingStrategy } from '@dnd-kit/sortable';
import type { Photo } from '@/services/photos';
import { outputNumbers } from './outputs';
import { PhotoContextMenu, type PhotoMenuAction } from './PhotoMenu';
import { PhotoTile, PhotoWait, photoDragId } from './PhotoTile';
import { previewUrl } from '@/services/sessions';
import type { TemplateView } from '@/services/templates';

/** CR14 QP3: a shutter on its way (the Mac's template view). */
export type IncomingShot = TemplateView['incoming'][number];

/**
 * CR14 QP3, QP8: a photo on its way: its quick picture under the sweep, or the sweep alone. CR16 QF8: a click opens
 * Compose on its quick picture when it has a framing (`onOpen`); otherwise it takes no click.
 */
export function WaitingTile({ entry, variant, onOpen }: { entry: IncomingShot; variant: 'grid' | 'strip'; onOpen?: (entry: IncomingShot) => void }) {
  const quick = entry.quick_preview_path ?? null;
  const open = entry.framing && quick && onOpen ? () => onOpen(entry) : undefined;
  return (
    <div className={`photo-tile tile-${variant} waiting-tile`} data-exposure-id={entry.exposure_id} aria-label="Photo on its way" data-composable={open ? 'true' : undefined} onClick={open}>
      {quick && <img className="thumb-image" src={previewUrl(quick)} alt="" draggable={false} />}
      <PhotoWait over={Boolean(quick)} />
    </div>
  );
}

export type Group = 'main' | 'condition';
export const groupDropId = (group: Group) => `group:${group}`;

export type TileHandlers = {
  activeId: number | null;
  selection: ReadonlySet<number>;
  onOpen: (photoId: number) => void;
  onToggleSelected: (photoId: number) => void;
  onMenu: (action: PhotoMenuAction, photo: Photo) => void;
  /** CR16 QF8: a shot on its way with a framing on its quick picture was clicked (Compose opens on it). */
  onOpenIncoming?: (entry: IncomingShot) => void;
};

type PhotoGridProps = TileHandlers & {
  group: Group;
  photos: Photo[];
  variant: 'grid' | 'strip';
  /** CR14 QP3: the shutters on their way that join this group (shown after its photos). */
  incoming?: readonly IncomingShot[];
};

/**
 * One sortable group (Main with its unreviewed photos after it, or Condition). The group itself is a drop target,
 * so a photo can be dropped into an empty group. Tiles are numbered per output (MC-29): a split photo fills two places.
 */
export function PhotoGrid({ group, photos, variant, incoming = [], activeId, selection, onOpen, onToggleSelected, onMenu, onOpenIncoming }: PhotoGridProps) {
  const { setNodeRef, isOver } = useDroppable({ id: groupDropId(group) });
  const numbers = outputNumbers(photos);
  return (
    <SortableContext
      id={group}
      items={photos.map(photo => photoDragId(photo.id))}
      strategy={variant === 'grid' ? rectSortingStrategy : verticalListSortingStrategy}
    >
      <div ref={setNodeRef} className={`photo-group group-${variant}`} data-group={group} data-over={isOver || undefined}>
        {photos.map((photo, index) => (
          <PhotoContextMenu key={photo.id} photo={photo} onAction={onMenu} canApply={selection.size > 0}>
            <div className="tile-wrap">
              <PhotoTile
                photo={photo}
                number={numbers.get(photo.id)?.first ?? index + 1}
                last={numbers.get(photo.id)?.last ?? index + 1}
                active={photo.id === activeId}
                selected={selection.has(photo.id)}
                variant={variant}
                onOpen={onOpen}
                onToggleSelected={onToggleSelected}
              />
            </div>
          </PhotoContextMenu>
        ))}
        {incoming.map(entry => (
          <div key={`incoming-${entry.exposure_id}`} className="tile-wrap">
            <WaitingTile entry={entry} variant={variant} onOpen={onOpenIncoming} />
          </div>
        ))}
      </div>
    </SortableContext>
  );
}
