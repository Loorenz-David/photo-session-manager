import { createContext, useContext, useEffect, useMemo, useState, type MouseEvent } from 'react';
import { toast } from 'sonner';
import { Crop } from 'lucide-react';
import { useSortable } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { ComposedPicture } from '@/features/compose/ComposedPicture';
import { composedLayout, leavesFrameOut } from '@/features/compose/composed';
import { usePendingCompositions } from '@/features/compose/useCompositionSaves';
import { valuesOf } from '@/services/compositions';
import { previewUrl } from '@/services/sessions';
import type { Photo } from '@/services/photos';
import { orientationTransform } from './StageImage';
import { outputLabel } from './outputs';
import { PhotoUploadBadge } from '@/features/publish/PhotoUploadBadge';
import { developNatively } from '@/services/develop';
import { onExportProgress } from '@/services/export';
import { useDevelopViews } from './PhotoMenu';
import { reasonLabel, useCleanupView } from '@/features/compose/useCleanup';

export const photoDragId = (photoId: number) => `photo:${photoId}`;
export const PublishFailedContext = createContext(false);
/** NE15 (10M MC-ND14 §4): the error code of each photo whose render failed (photo id → code, e.g. `capture_one_needed`). */
export const RenderErrorsContext = createContext<ReadonlyMap<number, string>>(new Map());

export const CAPTURE_ONE_NEEDED = 'capture_one_needed';
/** The sentence of `Error::CaptureOneNeeded` (master plan §4.8). */
export const CAPTURE_ONE_NEEDED_TEXT = 'Capture One is needed to render this photo';

/**
 * NE15 Task 5: the render errors of a session's tiles. No read carries a per-photo render error; what the window learns
 * is the session's run that failed with `capture_one_needed` (an export's `export_progress` reason, or the publish
 * run's error). Then each of its Capture One-sourced photos is the one that needs Capture One (a native photo never
 * does, MC-ND14 §3). A later export run of the session clears it; the develop views are read only while it holds.
 */
export function useRenderErrors(sessionId: number, photos: readonly Photo[], publishError: string | null | undefined): ReadonlyMap<number, string> {
  const [exportNeeded, setExportNeeded] = useState(false);
  useEffect(() => {
    setExportNeeded(false);
    let unlisten: (() => void) | null = null;
    let gone = false;
    void onExportProgress(progress => {
      if (progress.session_id !== sessionId) return;
      setExportNeeded(progress.state === 'failed' && progress.reason === CAPTURE_ONE_NEEDED);
    }).then(stop => { if (gone) stop(); else unlisten = stop; })
      // No event bridge (outside the app window): nothing to listen to, so no export reason is learned.
      .catch(() => undefined);
    return () => { gone = true; unlisten?.(); };
  }, [sessionId]);
  const publishNeeded = Boolean(publishError && (publishError.includes(CAPTURE_ONE_NEEDED) || publishError.includes(CAPTURE_ONE_NEEDED_TEXT)));
  const needed = exportNeeded || publishNeeded;
  const views = useDevelopViews(needed ? photos.map(photo => photo.id) : []);
  const key = views.filter(view => view.source === 'capture_one').map(view => view.photo_id).join(',');
  return useMemo(() => new Map(key === '' ? [] : key.split(',').map(id => [Number(id), CAPTURE_ONE_NEEDED] as const)), [key]);
}

/** MC-ND14 §4: the tile of a photo that cannot render without Capture One says so and offers Develop natively. */
function CaptureOneNeeded({ photoId }: { photoId: number }) {
  return <span className="tile-render-error" role="note">
    <span>{CAPTURE_ONE_NEEDED_TEXT}</span>
    <button type="button" onPointerDown={event => event.stopPropagation()}
      onClick={event => { event.stopPropagation(); developNatively([photoId]).catch(error => { toast.error(`Develop natively failed: ${(error as Error).message ?? String(error)}`); }); }}>
      Develop natively
    </button>
  </span>;
}

/**
 * SC9 Task 4 (book `10L` §What the photographer gets 3, MC-SR12): a photo marked Check clean-up carries a small mark with
 * its reasons as the title. It never blocks anything (SR10).
 */
function CheckCleanupMark({ photoId }: { photoId: number }) {
  const cleanup = useCleanupView(photoId);
  if (cleanup?.status !== 'check') return null;
  return <span className="tile-cleanup-check" role="note" title={cleanup.reasons.map(reasonLabel).join(' · ')}>Check clean-up</span>;
}

/** The photos that differ from the session's template (10G §6.2); their tiles carry a small mark. */
export const TemplateDiffersContext = createContext<ReadonlySet<number>>(new Set());

type ThumbProps = { photo: Photo; transform?: string; swapped?: boolean };

/** CR14 QP4: the photo shows its quick picture (the live frame at the exposure): Capture One's picture is not there yet. */
export function showsQuick(photo: Photo): boolean {
  return !(photo.thumbnail_path ?? photo.adjusted_preview_path) && Boolean(photo.quick_preview_path);
}

/** CR14 QP8: the loading sweep over a quick picture (`over`, no base) or alone on a waiting tile. */
export function PhotoWait({ over }: { over: boolean }) {
  return <span className="photo-wait" data-over={over ? '' : undefined} aria-hidden />;
}

/**
 * Thumbnail: the 640 px thumbnail (MC-28) or the adjusted preview when it exists, else (CR14 QP4) the quick picture,
 * else the camera original with its orientation (MC-20). The quick picture is the live frame: no EXIF orientation.
 */
export function Thumb({ photo, transform, swapped }: ThumbProps) {
  const developed = photo.thumbnail_path ?? photo.adjusted_preview_path ?? photo.quick_preview_path;
  if (developed) {
    return <img className="thumb-image" src={previewUrl(developed)} alt="" draggable={false} data-swapped={swapped || undefined} style={transform ? { transform } : undefined} />;
  }
  if (photo.original_preview_path) {
    return (
      <img
        className="thumb-image"
        src={previewUrl(photo.original_preview_path)}
        alt=""
        draggable={false}
        data-swapped={(Number(swapped) + Number(photo.orientation !== null && photo.orientation >= 5 && photo.orientation <= 8)) % 2 === 1 || undefined}
        style={{ transform: `${transform ? `${transform} ` : ''}${orientationTransform(photo.orientation) ?? ''}` }}
      />
    );
  }
  return <span className="thumb-empty" aria-hidden />;
}

/**
 * The thumbnail in its turned frame with the composition drawn over it in CSS (MC-28 §Thumbnail); a split photo also
 * shows a hairline at the middle of its rect (10D: "In the grid a split photo shows a middle hairline").
 */
function TileComposition({ photo }: { photo: Photo }) {
  const values = valuesOf(photo.composition);
  const frame = photo.composition.frame;
  if (!values || !frame) return <Thumb photo={photo} />;
  const layout = composedLayout(values, frame);
  return <ComposedPicture className="tile-composed" values={values} frame={frame} perspective={photo.composition.perspective}>
    <Thumb photo={photo} transform={layout.imageTransform} swapped={layout.swapped} />
  </ComposedPicture>;
}

type PhotoTileProps = {
  photo: Photo;
  /** Display number in its section (01 = cover in Main): the first place the photo fills. */
  number: number;
  /** The last place it fills (`number + 1` for a split photo; defaults to `number`). */
  last?: number;
  active: boolean;
  selected: boolean;
  variant: 'grid' | 'strip';
  onOpen: (photoId: number) => void;
  onToggleSelected: (photoId: number) => void;
};

/** The same visible tile contents in the grid and in its drag overlay; the number reads the places the photo fills (`03` or `03–04`). */
export function PhotoTileFace({ photo, number, last = number, variant }: Pick<PhotoTileProps, 'photo' | 'number' | 'last' | 'variant'>) {
  const pending = usePendingCompositions().has(photo.id);
  const unreviewed = photo.classification === 'unreviewed';
  const isCover = photo.classification === 'main' && number === 1;
  const failed = useContext(PublishFailedContext);
  const renderError = useContext(RenderErrorsContext).get(photo.id);
  const composed = photo.composition.rect !== null && photo.composition.frame !== null;
  const values = valuesOf(photo.composition);
  return <>
    {composed ? <TileComposition photo={photo} /> : <Thumb photo={photo} />}
    {showsQuick(photo) && <PhotoWait over />}
    {variant === 'grid' && <>
      <span className="tile-number">{outputLabel(number, last)}</span>
      {isCover && <span className="tile-cover">Cover</span>}
      {!photo.adjusted_preview_path && <span className="tile-processing">Processing</span>}
      {(photo.upload_state || failed) && <PhotoUploadBadge state={photo.upload_state ?? 'none'} />}
      {photo.composition.state === 'needs_review' && <span className="tile-review">Re-frame</span>}
      {values && photo.composition.frame && leavesFrameOut(values, photo.composition.frame) && <span className="tile-crop-mark" aria-label="Part of the frame is left out"><Crop aria-hidden /></span>}
      {renderError === CAPTURE_ONE_NEEDED && <CaptureOneNeeded photoId={photo.id} />}
      <CheckCleanupMark photoId={photo.id} />
    </>}
    {unreviewed && <span className="tile-unreviewed" aria-hidden />}
    {pending && <span className="tile-unsaved" aria-label="Unsaved composition" />}
  </>;
}

/** One sortable photo in the grid or the folded strip. ⌘-click adds it to the selection. */
export function PhotoTile({ photo, number, last = number, active, selected, variant, onOpen, onToggleSelected }: PhotoTileProps) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({ id: photoDragId(photo.id) });
  const unreviewed = photo.classification === 'unreviewed';
  const differs = useContext(TemplateDiffersContext).has(photo.id);

  function onClick(event: MouseEvent) {
    if (event.metaKey || event.shiftKey) onToggleSelected(photo.id);
    else onOpen(photo.id);
  }

  return (
    <div
      ref={setNodeRef}
      className={`photo-tile tile-${variant}`}
      data-photo-id={photo.id}
      data-active={active || undefined}
      data-selected={selected || undefined}
      data-dragging={isDragging || undefined}
      data-differs={differs || undefined}
      aria-current={active ? 'true' : undefined}
      aria-label={`Photo ${outputLabel(number, last)}${unreviewed ? ', to review' : ''}`}
      style={{ transform: CSS.Transform.toString(transform), transition, opacity: isDragging ? 0 : 1 }}
      onClick={onClick}
      {...attributes}
      {...listeners}
      role="button"
    >
      <PhotoTileFace photo={photo} number={number} last={last} variant={variant} />
      {differs && <span className="tile-differs" aria-label="Differs from the template" />}
    </div>
  );
}
