import { useCallback, useEffect, useRef, useState, type PointerEvent as ReactPointerEvent, type ReactNode } from 'react';
import { motion } from 'motion/react';
import { ScanSearch, ZoomIn } from 'lucide-react';
import { FIT, PHOTO_CLICK_ZOOM, keepInside, wheelAction, zoomAround, type View } from './zoom';
export { FIT, PHOTO_CLICK_ZOOM, PHOTO_MAX_ZOOM, PHOTO_MIN_ZOOM, keepInside, zoomAround } from './zoom';

/** The pinned photo's zoom limits and the zoom a click goes to. */
/** How long a click waits to see whether it is the first of a double-click (ms). */
const CLICK_WAIT_MS = 220;

/**
 * A18 (owner 2026-11-18): the pinned photo, zoomable. Scroll or pinch zooms around the pointer, a click zooms in on
 * the spot, drag pans, double-click fits it again. On hover it offers "Search this photo" (a new search tab), so
 * pinning another photo never searches by itself.
 */
export function ZoomablePhoto({ photoKey, children, onSearch }: { photoKey: string | number; children: ReactNode; onSearch?: () => void }) {
  const box = useRef<HTMLDivElement>(null);
  const [view, setView] = useState<View>(FIT);
  const currentView = useRef(view);
  currentView.current = view;
  const [dragging, setDragging] = useState(false);
  const press = useRef<{ x: number; y: number; view: View; moved: boolean } | null>(null);
  const clickTimer = useRef<number | undefined>(undefined);
  const gesture = useRef<{ view: View; at: { x: number; y: number } } | null>(null);

  // Another photo starts fitted.
  useEffect(() => { setView(FIT); }, [photoKey]);
  useEffect(() => () => window.clearTimeout(clickTimer.current), []);

  const size = () => {
    const rect = box.current?.getBoundingClientRect();
    return { rect, box: { width: rect?.width || 1, height: rect?.height || 1 } };
  };
  const pointAt = useCallback((clientX: number, clientY: number) => {
    const rect = box.current?.getBoundingClientRect();
    if (!rect) return { x: 0, y: 0 };
    return { x: clientX - rect.left - rect.width / 2, y: clientY - rect.top - rect.height / 2 };
  }, []);

  // A wheel without a modifier pans a zoomed photo; at fit it may scroll its parent.
  useEffect(() => {
    const element = box.current;
    if (!element) return;
    const onWheel = (event: WheelEvent) => {
      const rect = element.getBoundingClientRect();
      const dimensions = { width: rect.width || 1, height: rect.height || 1 };
      const action = wheelAction({ dx: event.deltaX, dy: event.deltaY, ctrlKey: event.ctrlKey, metaKey: event.metaKey },
        currentView.current, !!gesture.current, dimensions);
      if (action.kind === 'pass') return;
      event.preventDefault();
      if (action.kind === 'pan') setView(action.view);
      if (action.kind === 'zoom') setView(current => zoomAround(current, current.scale * action.factor,
        pointAt(event.clientX, event.clientY), dimensions));
    };
    const onGestureStart = (event: Event) => {
      event.preventDefault();
      const e = event as Event & { clientX?: number; clientY?: number };
      gesture.current = { view: currentView.current, at: pointAt(e.clientX ?? 0, e.clientY ?? 0) };
    };
    const onGestureChange = (event: Event) => {
      event.preventDefault();
      const e = event as Event & { scale?: number };
      const start = gesture.current;
      if (!start) return;
      const rect = element.getBoundingClientRect();
      setView(zoomAround(start.view, start.view.scale * (e.scale ?? 1), start.at,
        { width: rect.width || 1, height: rect.height || 1 }));
    };
    const onGestureEnd = (event: Event) => { event.preventDefault(); gesture.current = null; };
    element.addEventListener('wheel', onWheel, { passive: false });
    element.addEventListener('gesturestart', onGestureStart);
    element.addEventListener('gesturechange', onGestureChange);
    element.addEventListener('gestureend', onGestureEnd);
    return () => {
      element.removeEventListener('wheel', onWheel);
      element.removeEventListener('gesturestart', onGestureStart);
      element.removeEventListener('gesturechange', onGestureChange);
      element.removeEventListener('gestureend', onGestureEnd);
    };
  }, [pointAt]);

  function onPointerDown(event: ReactPointerEvent<HTMLDivElement>) {
    if (event.button !== 0 || (event.target as HTMLElement).closest('button')) return;
    press.current = { x: event.clientX, y: event.clientY, view, moved: false };
    event.currentTarget.setPointerCapture?.(event.pointerId);
  }
  function onPointerMove(event: ReactPointerEvent<HTMLDivElement>) {
    const start = press.current;
    if (!start) return;
    const dx = event.clientX - start.x;
    const dy = event.clientY - start.y;
    if (!start.moved && Math.hypot(dx, dy) < 4) return;
    start.moved = true;
    if (start.view.scale <= 1) return;
    setDragging(true);
    setView(keepInside({ scale: start.view.scale, x: start.view.x + dx, y: start.view.y + dy }, size().box));
  }
  function onPointerUp(event: ReactPointerEvent<HTMLDivElement>) {
    const start = press.current;
    press.current = null;
    setDragging(false);
    if (!start || start.moved) return;
    // A click: zoom in on the spot, unless it turns out to be a double-click.
    if (view.scale > 1) return;
    const at = pointAt(event.clientX, event.clientY);
    window.clearTimeout(clickTimer.current);
    clickTimer.current = window.setTimeout(() => {
      setView(current => (current.scale > 1 ? current : zoomAround(current, PHOTO_CLICK_ZOOM, at, size().box)));
    }, CLICK_WAIT_MS);
  }
  function onDoubleClick() {
    window.clearTimeout(clickTimer.current);
    setView(FIT);
  }

  const zoomed = view.scale > 1.001;
  return (
    <div
      ref={box}
      className="group relative flex size-full items-center justify-center overflow-hidden select-none"
      style={{ cursor: zoomed ? (dragging ? 'grabbing' : 'grab') : 'zoom-in', touchAction: 'none' }}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={() => { press.current = null; setDragging(false); }}
      onDoubleClick={onDoubleClick}
      data-testid="zoomable-photo"
      data-zoom={view.scale.toFixed(2)}
      data-view={`${view.scale.toFixed(2)},${view.x.toFixed(2)},${view.y.toFixed(2)}`}
    >
      <motion.div
        className="flex size-full items-center justify-center"
        animate={{ scale: view.scale, x: view.x, y: view.y }}
        transition={dragging ? { duration: 0 } : { type: 'spring', stiffness: 420, damping: 42, mass: 0.6 }}
      >
        {children}
      </motion.div>
      {zoomed ? (
        <button
          type="button"
          className="absolute top-2 right-2 flex items-center gap-1 rounded-full bg-background/90 px-2 py-0.5 text-[11px] font-semibold shadow-(--shadow-sm) backdrop-blur hover:bg-background"
          title="Fit the photo (double-click)"
          aria-label="Fit the photo"
          onClick={() => setView(FIT)}
        >
          <ZoomIn className="size-3" aria-hidden /> {Math.round(view.scale * 100)}% · Fit
        </button>
      ) : null}
      {onSearch ? <button
        type="button"
        onClick={onSearch}
        title="Search Google for this photo in a new tab"
        className="absolute bottom-3 left-1/2 flex -translate-x-1/2 items-center gap-1.5 rounded-full bg-background/95 px-3 py-1.5 text-xs font-semibold opacity-0 shadow-(--shadow-md) backdrop-blur transition-opacity group-hover:opacity-100 focus-visible:opacity-100"
      >
        <ScanSearch className="size-3.5" aria-hidden /> Search this photo
      </button> : null}
    </div>
  );
}
