/** A point of a drawing, 0…1 of its width and height (the illustrator's normalised points). */
export type Point = { x: number; y: number };

/** The square frame's transform: scale first, then the offset in px (`transform-origin: 0 0`). */
export type Zoom = { scale: number; x: number; y: number };

/** No zoom: the whole drawing in the square. */
export const WHOLE: Zoom = { scale: 1, x: 0, y: 0 };

/**
 * MT2 (book 10I §The design: "the frame zooms to the area of the line being measured"): the line's box, plus `margin` px
 * on every side, fitted in the `size` square and centred; the scale is never below 1 (the drawing never shrinks), and
 * the drawing always covers the square (no empty band at an edge).
 */
export function zoomTo(line: { a: Point; b: Point }, size: number, margin: number): Zoom {
  const left = Math.min(line.a.x, line.b.x) * size;
  const right = Math.max(line.a.x, line.b.x) * size;
  const top = Math.min(line.a.y, line.b.y) * size;
  const bottom = Math.max(line.a.y, line.b.y) * size;
  const width = right - left + 2 * margin;
  const height = bottom - top + 2 * margin;
  const scale = Math.max(1, Math.min(size / width, size / height));
  const centre = { x: (left + right) / 2, y: (top + bottom) / 2 };
  const fit = (offset: number) => Math.min(0, Math.max(size - size * scale, offset));
  return { scale, x: fit(size / 2 - centre.x * scale), y: fit(size / 2 - centre.y * scale) };
}

/** The CSS transform of a zoom. */
export function zoomTransform(zoom: Zoom): string {
  return `translate(${zoom.x}px, ${zoom.y}px) scale(${zoom.scale})`;
}
