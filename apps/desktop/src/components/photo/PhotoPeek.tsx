import type { ReactNode } from 'react';
import { HoverCard, HoverCardContent, HoverCardTrigger } from '@/components/ui/hover-card';
import { ZoomablePhoto } from '@/components/zoom/ZoomablePhoto';
import { orientationTransform } from '@/features/workspace/StageImage';
import { previewUrl } from '@/services/sessions';
import type { Photo } from '@/services/photos';

/**
 * A photo's preview at a size worth looking at (QP4 v9): the adjusted preview, else the quick picture (the live frame at
 * the exposure: no EXIF orientation, no sweep: a peek is a glance), else the camera original turned upright (as the search
 * window's pinned photo and `Thumb` choose), else the thumbnail.
 */
export function PhotoPreviewImage({ photo }: { photo: Photo }) {
  if (photo.adjusted_preview_path) {
    return <img src={previewUrl(photo.adjusted_preview_path)} alt="" className="max-h-full max-w-full object-contain" draggable={false} />;
  }
  if (photo.quick_preview_path) {
    return <img src={previewUrl(photo.quick_preview_path)} alt="" className="max-h-full max-w-full object-contain" draggable={false} />;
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

/**
 * PM5 (A35 (5)): hovering `children` shows `photo` beside it in a card like the session list's (`HoverPreview`: radix
 * HoverCard, 350 ms in, 80 ms out, to the right), in a `ZoomablePhoto` with the shared trackpad zoom (ZM1).
 */
export function PhotoPeek({ photo, label, children }: { photo: Photo; label: string; children: ReactNode }) {
  return (
    <HoverCard openDelay={350} closeDelay={80}>
      <HoverCardTrigger asChild>{children}</HoverCardTrigger>
      <HoverCardContent side="right" align="start" sideOffset={12} collisionPadding={16} className="flex w-[400px] flex-col gap-1.5 p-2" aria-label={`Photo ${label}`} data-photo-peek>
        <div className="h-[300px] overflow-hidden rounded-md bg-muted">
          <ZoomablePhoto photoKey={photo.id}>
            <PhotoPreviewImage photo={photo} />
          </ZoomablePhoto>
        </div>
        <span className="text-xs font-semibold">Photo {label}</span>
      </HoverCardContent>
    </HoverCard>
  );
}
