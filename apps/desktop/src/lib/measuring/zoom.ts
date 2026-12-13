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

/** MTC2 (book 10I §Corrections 3, the design's `renderVals`): the frame fills this much of itself with the context box. */
export const ZOOM_FILL = 0.86;
/** The zoom never goes past this (the design's cap); never below 1 (the drawing never shrinks). */
export const ZOOM_MAX = 2.5;
/** The context box reaches this much of the line's length past each of its ends. */
export const ZOOM_END = 0.15;
/** Across the line the box is at least this much of the line's length… */
export const ZOOM_ACROSS_LINE = 0.4;
/** …and at least this much of the drawing's shorter side. */
export const ZOOM_ACROSS_SIDE = 0.2;

/** Where a drawing of its own aspect sits in the square frame (letterboxed), px. */
export type Letterbox = { x: number; y: number; width: number; height: number };
/** A box in the square frame, px (left, top, width, height). */
export type Box = { x: number; y: number; width: number; height: number };

/** The drawing (`width` × `height` px) letterboxed in the `size` square: its own aspect, centred, as `object-fit: contain`. */
export function letterbox(drawing: { width: number; height: number }, size: number): Letterbox {
  const k = drawing.width > 0 && drawing.height > 0 ? size / Math.max(drawing.width, drawing.height) : 0;
  const width = k > 0 ? drawing.width * k : size;
  const height = k > 0 ? drawing.height * k : size;
  return { x: (size - width) / 2, y: (size - height) / 2, width, height };
}

/** A point of the drawing (0…1 of its width and height) in the square frame, through the letterbox, px. */
export function inFrame(point: Point, box: Letterbox): Point {
  return { x: box.x + point.x * box.width, y: box.y + point.y * box.height };
}

/**
 * The design's context box around a line (frame px): the line's own box, reaching 15 % of the line's length past each
 * end, and across the line at least 40 % of the line's length and at least 20 % of the drawing's shorter side, centred
 * on the line.
 */
export function contextBox(a: Point, b: Point, box: Letterbox): Box {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const length = Math.hypot(dx, dy);
  const along = { x: length > 0 ? Math.abs(dx) / length : 0, y: length > 0 ? Math.abs(dy) / length : 0 };
  const across = Math.max(ZOOM_ACROSS_LINE * length, ZOOM_ACROSS_SIDE * Math.min(box.width, box.height));
  // Along the line: its extent plus 15 % of its length at each end; across it: at least `across` (the normal's share).
  const width = Math.max(Math.abs(dx) + 2 * ZOOM_END * length * along.x, across * along.y);
  const height = Math.max(Math.abs(dy) + 2 * ZOOM_END * length * along.y, across * along.x);
  const centre = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  return { x: centre.x - width / 2, y: centre.y - height / 2, width, height };
}

/**
 * MTC2 (book 10I §Corrections 3): the frame's zoom onto a line of a drawing of its own aspect in the `size` square.
 * Scale `min(W/bw, H/bh) × 0.86` of the context box, clamped to [1, 2.5]; centred on the line; then moved only as far as
 * needed so no empty band shows at an edge where the drawing can cover it (and a drawing smaller than the frame on an
 * axis stays whole).
 */
export function zoomToLine(line: { a: Point; b: Point }, drawing: { width: number; height: number }, size: number): Zoom {
  const frame = letterbox(drawing, size);
  const a = inFrame(line.a, frame);
  const b = inFrame(line.b, frame);
  const context = contextBox(a, b, frame);
  const fit = Math.min(size / Math.max(context.width, 1e-6), size / Math.max(context.height, 1e-6)) * ZOOM_FILL;
  const scale = Math.min(ZOOM_MAX, Math.max(1, fit));
  const centre = { x: context.x + context.width / 2, y: context.y + context.height / 2 };
  // Offsets that put the drawing's near edge at the frame's edge and its far edge at the other one.
  const keep = (offset: number, start: number, extent: number) => {
    const one = -start * scale;
    const other = size - (start + extent) * scale;
    return Math.min(Math.max(one, other), Math.max(Math.min(one, other), offset));
  };
  return {
    scale,
    x: keep(size / 2 - centre.x * scale, frame.x, frame.width),
    y: keep(size / 2 - centre.y * scale, frame.y, frame.height),
  };
}
