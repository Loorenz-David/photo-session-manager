import { useLayoutEffect, useState, type RefObject } from 'react';
import { createPortal } from 'react-dom';
import { ArrowLeft, ArrowRight, X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { ZoomablePhoto } from '@/components/zoom/ZoomablePhoto';
import { displaySequence } from '@/features/workspace/order';
import { orientationTransform } from '@/features/workspace/StageImage';
import { previewUrl } from '@/services/sessions';
import type { Photo } from '@/services/photos';
import { photoNumbers } from './photoNumbers';

/**
 * A photo's preview at a size worth looking at: the adjusted preview, else the camera original turned upright (as the
 * search window's pinned photo and `Thumb` choose), else the thumbnail.
 */
export function PhotoPreviewImage({ photo }: { photo: Photo }) {
  if (photo.adjusted_preview_path) {
    return <img src={previewUrl(photo.adjusted_preview_path)} alt="" className="max-h-full max-w-full object-contain" draggable={false} />;
  }
  if (photo.original_preview_path) {
    return (
      <img
        src={previewUrl(photo.original_preview_path)}
        alt=""
        className="max-h-full max-w-full object-contain"
        style={{ transform: orientationTransform(photo.orientation) }}
        draggable={false}
      />
    );
  }
  if (photo.thumbnail_path) {
    return <img src={previewUrl(photo.thumbnail_path)} alt="" className="max-h-full max-w-full object-contain" draggable={false} />;
  }
  return <p className="text-xs text-muted-foreground">No preview yet</p>;
}

type Rect = { left: number; width: number; top: number; height: number };

/**
 * A35 (4): the form's large photo. It sits from the window's left edge to the fields' left edge, over the dialog's
 * height: the photo column's place and the free space outside the form, never over the fields. Portalled to the body
 * (the dialog is centred by a transform and clips its overflow), measured at open and on every window resize.
 * Previous / Next step through the form's order (Main → unreviewed → Condition) and stop at the ends.
 */
export function LargePhoto({ photoId, photos, fields, dialog, onPhoto, onClose }: {
  photoId: number;
  photos: Photo[];
  fields: RefObject<HTMLElement | null>;
  dialog: RefObject<HTMLElement | null>;
  onPhoto: (id: number) => void;
  onClose: () => void;
}) {
  const [rect, setRect] = useState<Rect | null>(null);
  useLayoutEffect(() => {
    const measure = () => {
      const fieldRect = fields.current?.getBoundingClientRect();
      const dialogRect = dialog.current?.getBoundingClientRect();
      if (fieldRect && dialogRect) {
        setRect({ left: 0, width: fieldRect.left, top: dialogRect.top, height: dialogRect.bottom - dialogRect.top });
      }
    };
    measure();
    window.addEventListener('resize', measure);
    return () => window.removeEventListener('resize', measure);
  }, [fields, dialog]);
  const ordered = displaySequence(photos);
  const index = ordered.findIndex(photo => photo.id === photoId);
  const photo = ordered[index];
  if (!photo) return null;
  const label = photoNumbers(photos).get(photo.id);
  return createPortal(
    <div
      role="region"
      aria-label="Large photo"
      data-large-photo
      className="z-[60] flex flex-col overflow-hidden rounded-r-lg border bg-popover text-popover-foreground shadow-xl"
      // The modal form turns pointer events off outside itself; the large view takes them back.
      style={{ position: 'fixed', pointerEvents: 'auto', ...(rect ?? { left: 0, top: 0, width: 0, height: 0 }) }}
    >
      <div className="flex items-center gap-1 border-b px-3 py-2">
        <strong className="mr-auto text-sm">Photo {label}</strong>
        <Button type="button" variant="ghost" size="icon-sm" aria-label="Previous photo" disabled={index <= 0} onClick={() => onPhoto(ordered[index - 1].id)}><ArrowLeft /></Button>
        <Button type="button" variant="ghost" size="icon-sm" aria-label="Next photo" disabled={index >= ordered.length - 1} onClick={() => onPhoto(ordered[index + 1].id)}><ArrowRight /></Button>
        <Button type="button" variant="ghost" size="icon-sm" aria-label="Close large photo" onClick={onClose}><X /></Button>
      </div>
      <div className="min-h-0 flex-1 bg-muted">
        <ZoomablePhoto photoKey={photo.id}>
          <PhotoPreviewImage photo={photo} />
        </ZoomablePhoto>
      </div>
    </div>,
    document.body,
  );
}
