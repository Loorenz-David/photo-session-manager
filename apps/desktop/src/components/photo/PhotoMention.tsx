import { Fragment } from 'react';
import { ImageIcon } from 'lucide-react';
import { photoNumbers } from '@/features/form/photoNumbers';
import { useFormPhotos } from '@/features/form/FormPhotos';
import type { Photo } from '@/services/photos';
import { PhotoPeek } from './PhotoPeek';

/** PM1: the stored form of a photo mention. */
const TOKEN = /\[\[photo:(\d+)\]\]/g;

/** PM5: what a mention of a photo that is not among the form's photos reads. */
export const REMOVED_PHOTO = 'a removed photo';

/**
 * PM5: a photo the AI mentioned, as a chip with its **current** form number (never its id); hovering it shows the photo
 * (`PhotoPeek`). A photo no longer among the form's photos (deleted, moved) is the words "a removed photo".
 */
export function PhotoChip({ photoId, photos }: { photoId: number; photos?: Photo[] }) {
  const formPhotos = useFormPhotos();
  const all = photos ?? formPhotos;
  const label = photoNumbers(all).get(photoId);
  const photo = all.find(p => p.id === photoId);
  if (label === undefined || !photo) return <>{REMOVED_PHOTO}</>;
  return (
    <PhotoPeek photo={photo} label={label}>
      <button
        type="button"
        aria-label={`Photo ${label}`}
        data-photo-chip={label}
        className="mx-0.5 inline-flex h-[18px] items-center gap-0.5 rounded-full border bg-background px-1.5 align-baseline text-[11px] leading-none font-semibold text-foreground tabular-nums hover:bg-muted"
      >
        <ImageIcon className="size-2.5 text-muted-foreground" aria-hidden />
        {label}
      </button>
    </PhotoPeek>
  );
}

/** PM5: `text` with every `[[photo:<id>]]` shown as a [`PhotoChip`]; the rest as it is. */
export function MentionText({ text, photos }: { text: string; photos?: Photo[] }) {
  const parts: Array<string | number> = [];
  let last = 0;
  for (const match of text.matchAll(TOKEN)) {
    parts.push(text.slice(last, match.index), Number(match[1]));
    last = match.index + match[0].length;
  }
  parts.push(text.slice(last));
  return (
    <>
      {parts.map((part, index) => (typeof part === 'number'
        ? <PhotoChip key={index} photoId={part} photos={photos} />
        : <Fragment key={index}>{part}</Fragment>))}
    </>
  );
}

/** A mention text as plain words (for an accessible name): each token as "photo <number>" or "a removed photo". */
export function mentionPlainText(text: string, photos: Photo[]): string {
  const labels = photoNumbers(photos);
  return text.replace(TOKEN, (_, id: string) => {
    const label = labels.get(Number(id));
    return label === undefined ? REMOVED_PHOTO : `photo ${label}`;
  });
}
