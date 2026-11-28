import { displayOrder, type Orderable } from '@/features/workspace/order';

/** PN1: current form numbers; deleted photos never receive one. */
export function photoNumbers(photos: readonly Orderable[]): Map<number, string> {
  const { main, unreviewed, condition } = displayOrder(photos);
  const labels = new Map<number, string>();
  [...main, ...unreviewed].forEach((photo, index) => labels.set(photo.id, String(index + 1)));
  condition.forEach((photo, index) => labels.set(photo.id, `C${index + 1}`));
  return labels;
}
