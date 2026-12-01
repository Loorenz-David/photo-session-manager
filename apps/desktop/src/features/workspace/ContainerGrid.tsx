import { useDroppable } from '@dnd-kit/core';
import { Info } from 'lucide-react';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { SortableContext, rectSortingStrategy } from '@dnd-kit/sortable';
import { TemplateExample } from '@/features/settings/TemplateExample';
import type { Photo } from '@/services/photos';
import type { TemplateView } from '@/services/templates';
import { outputNumbers } from './outputs';
import { groupDropId, type IncomingShot, type TileHandlers } from './PhotoGrid';
import { previewUrl } from '@/services/sessions';
import { PhotoContextMenu } from './PhotoMenu';
import { PhotoTile, PhotoWait, photoDragId } from './PhotoTile';
import { containerDropId } from './templateDrop';

type Props = TileHandlers & { photos: Photo[]; view: TemplateView };

type ContainerView = TemplateView['containers'][number];

/**
 * A faded numbered empty container; a photo dropped on it goes into that container (10G §6.1). It shows its example
 * (black and white) and its place in the shooting order; the container the next shot goes to is outlined ("Next").
 * CR14 QP3, QP8: while a shutter bound to it is on its way it shows that shot's quick picture under the sweep (or the
 * sweep alone) instead of the example.
 */
function Placeholder({ container, next, incoming, onOpenIncoming }: { container: ContainerView; next: boolean; incoming?: IncomingShot; onOpenIncoming?: (entry: IncomingShot) => void }) {
  const number = container.final_no;
  const { setNodeRef, isOver } = useDroppable({ id: containerDropId(number) });
  // CR16 QF8: a click on a container whose shot is on its way with a framing on its quick picture opens Compose on it.
  const open = incoming?.framing && incoming.quick_preview_path && onOpenIncoming ? () => onOpenIncoming(incoming) : undefined;
  return (
    <div
      ref={setNodeRef}
      onClick={open}
      data-composable={open ? 'true' : undefined}
      className="container-placeholder"
      data-container={number}
      data-empty="true"
      data-next={next || undefined}
      data-over={isOver || undefined}
      data-incoming={incoming ? 'true' : undefined}
      aria-label={`${incoming ? 'Photo on its way in container' : 'Empty container'} ${number}${container.name ? ` (${container.name})` : ''}, shot ${container.shoot_no}${next ? ', next to shoot' : ''}`}
    >
      {incoming ? <>
        {incoming.quick_preview_path && <img className="container-quick thumb-image" src={previewUrl(incoming.quick_preview_path)} alt="" draggable={false} />}
        <PhotoWait over={Boolean(incoming.quick_preview_path)} />
      </> : container.example_path && <TemplateExample path={container.example_path} />}
      <span className="container-number">{number}</span>
      {container.name && <span className="container-name">{container.name}</span>}
      <span className="container-shot">{next ? `Next · Shot ${container.shoot_no}` : `Shot ${container.shoot_no}`}</span>
      {container.description && <Popover>
        <PopoverTrigger asChild>
          <button type="button" className="container-info" aria-label={`How to take shot ${container.shoot_no}`}><Info aria-hidden /></button>
        </PopoverTrigger>
        <PopoverContent align="end" className="container-info-text">
          <strong>{container.name ?? `Container ${number}`}</strong>
          <p>{container.description}</p>
        </PopoverContent>
      </Popover>}
    </div>
  );
}

type Cell = { kind: 'photo'; photo: Photo; slot: number | null } | { kind: 'empty'; container: ContainerView };

/**
 * The Main area of a templated session (10G §5): the containers in final order, each with its Main photos (today's
 * tiles) or, when none, a faded numbered placeholder; then the Main photos without a container and the unreviewed
 * ones. Placeholders exist only here: they are not photos, not selectable, not counted and never exported.
 */
export function ContainerGrid({ photos, view, activeId, selection, onOpen, onToggleSelected, onMenu, onOpenIncoming }: Props) {
  const { setNodeRef, isOver } = useDroppable({ id: groupDropId('main') });
  const slots = new Map(view.photos.map(entry => [entry.photo_id, entry.slot]));
  const main = photos.filter(photo => photo.classification === 'main');
  const slotOf = (photo: Photo) => slots.get(photo.id) ?? null;
  const cells: Cell[] = view.containers.flatMap((container): Cell[] => {
    const filled = main.filter(photo => slotOf(photo) === container.final_no);
    return filled.length ? filled.map(photo => ({ kind: 'photo', photo, slot: container.final_no })) : [{ kind: 'empty', container }];
  });
  const containerNumbers = new Set(view.containers.map(container => container.final_no));
  const rest = photos.filter(photo => photo.classification !== 'main' || !containerNumbers.has(slotOf(photo) ?? -1));
  cells.push(...rest.map(photo => ({ kind: 'photo' as const, photo, slot: null })));
  // The container the next shot goes to (10G §5 guidance); none once every container has had its shot.
  const nextFinal = view.containers.find(container => container.shoot_no === view.next_shot)?.final_no ?? null;
  const ordered = cells.flatMap(cell => (cell.kind === 'photo' ? [cell.photo] : []));
  const numbers = outputNumbers(ordered);
  return (
    <SortableContext id="main" items={ordered.map(photo => photoDragId(photo.id))} strategy={rectSortingStrategy}>
      <div ref={setNodeRef} className="photo-group group-grid container-grid" data-group="main" data-over={isOver || undefined}>
        {cells.map((cell, index) => cell.kind === 'empty' ? (
          <Placeholder key={`empty-${cell.container.final_no}`} container={cell.container} next={cell.container.final_no === nextFinal} incoming={view.incoming.find(entry => entry.container_id === cell.container.id)} onOpenIncoming={onOpenIncoming} />
        ) : (
          <PhotoContextMenu key={cell.photo.id} photo={cell.photo} onAction={onMenu} canApply={selection.size > 0}>
            <div className="tile-wrap" data-next={(cell.slot !== null && cell.slot === nextFinal) || undefined}>
              <PhotoTile
                photo={cell.photo}
                number={numbers.get(cell.photo.id)?.first ?? index + 1}
                last={numbers.get(cell.photo.id)?.last ?? index + 1}
                active={cell.photo.id === activeId}
                selected={selection.has(cell.photo.id)}
                variant="grid"
                onOpen={onOpen}
                onToggleSelected={onToggleSelected}
              />
            </div>
          </PhotoContextMenu>
        ))}
      </div>
    </SortableContext>
  );
}
