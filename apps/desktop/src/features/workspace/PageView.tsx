import { useEffect, useMemo, useState } from 'react';
import { ComposedPicture } from '@/features/compose/ComposedPicture';
import { composedLayout } from '@/features/compose/composed';
import { pixelRect, splitHalves, turnedFrame } from '@/features/compose/geometry';
import { valuesOf, type CompositionValues, type Frame } from '@/services/compositions';
import type { Photo } from '@/services/photos';
import { publishPagePhotos } from '@/services/publish';
import { Thumb } from './PhotoTile';

type PageViewProps = {
  sessionId: number;
  /** The workspace's photos: what each cell draws (never their order: that is `publishPagePhotos`'s). */
  photos: readonly Photo[];
  /** PV6: a click makes the photo the active one (the stage shows it), as a click on its tile does. */
  onOpen: (photoId: number) => void;
};

/** One picture the shop gets: a photo, or one half of a split photo. */
type Cell = { photo: Photo; half: 1 | 2 | null; values: CompositionValues | null; frame: Frame | null };

/** CR27 C3(d): the two halves of a split photo as composition values (10D: a split is two pictures). */
function halvesOf(values: CompositionValues, frame: Frame): [CompositionValues, CompositionValues] {
  const turned = turnedFrame(frame, values.quarter_turns);
  const toValues = (half: ReturnType<typeof splitHalves>[number]): CompositionValues => ({
    ...values,
    kind: 'normal',
    rect: { x: half.left / turned.w, y: half.top / turned.h, w: half.width / turned.w, h: half.height / turned.h },
  });
  const [first, second] = splitHalves(pixelRect(values.rect, turned));
  return [toValues(first), toValues(second)];
}

function cellsOf(ids: readonly number[], photos: readonly Photo[]): Cell[] {
  const byId = new Map(photos.map(photo => [photo.id, photo]));
  return ids.flatMap(id => {
    const photo = byId.get(id);
    if (!photo) return [];
    const values = valuesOf(photo.composition);
    const frame = photo.composition.frame;
    if (values && frame && values.kind === 'split') {
      const [first, second] = halvesOf(values, frame);
      return [{ photo, half: 1, values: first, frame }, { photo, half: 2, values: second, frame }] as Cell[];
    }
    return [{ photo, half: null, values: values && frame ? values : null, frame }];
  });
}

/** The picture as it will be published: the framed thumbnail (MC-28 §Thumbnail), else the plain thumbnail. */
function CellPicture({ cell }: { cell: Cell }) {
  if (!cell.values || !cell.frame) return <Thumb photo={cell.photo} />;
  const layout = composedLayout(cell.values, cell.frame);
  return <ComposedPicture className="tile-composed" values={cell.values} frame={cell.frame}>
    <Thumb photo={cell.photo} transform={layout.imageTransform} swapped={layout.swapped} />
  </ComposedPicture>;
}

/** What makes the published list change: a photo added, removed, classified or moved. */
function orderSignature(photos: readonly Photo[]): string {
  return photos.map(photo => `${photo.id}:${photo.classification}:${photo.position ?? ''}`).join(',');
}

/**
 * The page view (PV3, book 06 §Page view): the pictures the shop page's gallery will show, in publish order, two per
 * row, nothing but the pictures. The list is `publishPagePhotos` (PV1), read when shown and when the photos change.
 */
export function PageView({ sessionId, photos, onOpen }: PageViewProps) {
  const [ids, setIds] = useState<number[] | null>(null);
  const [failed, setFailed] = useState(false);
  const signature = orderSignature(photos);
  useEffect(() => {
    let current = true;
    publishPagePhotos(sessionId).then(
      answer => { if (current) { setIds(answer); setFailed(false); } },
      () => { if (current) { setIds(null); setFailed(true); } },
    );
    return () => { current = false; };
  }, [sessionId, signature]);
  const cells = useMemo(() => cellsOf(ids ?? [], photos), [ids, photos]);
  return (
    <div className="panel-scroll page-view-scroll">
      <div className="page-view" data-testid="page-view" style={{ gridTemplateColumns: 'repeat(2, minmax(0, 1fr))' }}>
        {cells.map(cell => (
          <div
            key={`${cell.photo.id}-${cell.half ?? 0}`}
            className="page-cell"
            data-photo-id={cell.photo.id}
            data-half={cell.half ?? undefined}
            onClick={() => onOpen(cell.photo.id)}
          >
            <CellPicture cell={cell} />
          </div>
        ))}
        {failed ? <p className="page-view-note" role="alert">The page could not be read.</p>
          : ids !== null && ids.length === 0 && <p className="page-view-note">Nothing will be published yet.</p>}
      </div>
    </div>
  );
}
