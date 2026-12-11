import type { Photo, SessionView } from '@/services/photos';
import { previewUrl } from '@/services/sessions';
import { displaySequence } from './order';

const loaded = new Set<string>();

function tilePath(photo: Photo): string | null {
  return photo.thumbnail_path ?? photo.adjusted_preview_path ?? photo.quick_preview_path ?? photo.original_preview_path;
}
function stagePath(photo: Photo): string | null {
  return photo.adjusted_preview_path ?? photo.quick_preview_path ?? photo.original_preview_path;
}
function load(path: string | null) {
  if (!path) return;
  const url = previewUrl(path);
  if (loaded.has(url)) return;
  loaded.add(url);
  const image = new Image();
  image.src = url;
}

/** Load the same URLs the tiles and the likely next stage photo will display. */
export function preloadSession(view: SessionView): void {
  const sequence = displaySequence(view.photos);
  sequence.forEach(photo => load(tilePath(photo)));
  const active = sequence.find(photo => photo.classification === 'unreviewed') ?? sequence[0];
  if (!active) return;
  load(stagePath(active));
  const next = sequence[sequence.indexOf(active) + 1];
  if (next) load(stagePath(next));
}
