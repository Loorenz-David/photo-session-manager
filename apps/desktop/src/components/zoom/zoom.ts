export const PHOTO_MIN_ZOOM = 1;
export const PHOTO_MAX_ZOOM = 6;
export const PHOTO_CLICK_ZOOM = 2.5;
export const PINCH_PER_PX = 0.01;

export type View = { scale: number; x: number; y: number };
export const FIT: View = { scale: 1, x: 0, y: 0 };
export type Box = { width: number; height: number };

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

export function zoomAround(view: View, scale: number, at: { x: number; y: number }, box: Box): View {
  const next = clamp(scale, PHOTO_MIN_ZOOM, PHOTO_MAX_ZOOM);
  if (next <= PHOTO_MIN_ZOOM + 0.001) return FIT;
  const ratio = next / view.scale;
  return keepInside({ scale: next, x: at.x - (at.x - view.x) * ratio, y: at.y - (at.y - view.y) * ratio }, box);
}

export function keepInside(view: View, box: Box): View {
  const maxX = (box.width * (view.scale - 1)) / 2;
  const maxY = (box.height * (view.scale - 1)) / 2;
  return { scale: view.scale, x: clamp(view.x, -maxX, maxX), y: clamp(view.y, -maxY, maxY) };
}

export function panBy(view: View, dx: number, dy: number, box: Box): View {
  return keepInside({ scale: view.scale, x: view.x - dx, y: view.y - dy }, box);
}

export type WheelAction =
  | { kind: 'swallow' }
  | { kind: 'zoom'; factor: number }
  | { kind: 'pan'; view: View }
  | { kind: 'pass' };

export function wheelAction(
  event: { dx: number; dy: number; ctrlKey?: boolean; metaKey?: boolean },
  view: View,
  gestureActive: boolean,
  box: Box,
): WheelAction {
  if (gestureActive) return { kind: 'swallow' };
  if (event.ctrlKey || event.metaKey) return { kind: 'zoom', factor: Math.exp(-event.dy * PINCH_PER_PX) };
  if (view.scale > 1.001) return { kind: 'pan', view: panBy(view, event.dx, event.dy, box) };
  return { kind: 'pass' };
}
