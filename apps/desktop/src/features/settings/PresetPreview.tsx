import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent as ReactMouseEvent, type PointerEvent as ReactPointerEvent } from 'react';
import { defaultRect } from '@/features/compose/geometry';
import type { Frame, Rect } from '@/services/compositions';
import { previewUrl } from '@/services/sessions';
import type { Presets } from '@/services/templates';

type Position = Presets['frame_position'];
/** CR7 FP5: below this many px a press on the crop is still a click (Replace photo). */
const DRAG_PX = 3;
/** CR17 TK1: the arrows' moves are saved once no arrow was pressed for this long (the zoom slider's rest, CR10 ZD). */
export const SAVE_REST_MS = 300;
/** CR17 TK1: the arrows move the crop in their own direction, as the session's re-framing (`useComposeKeys`). */
const ARROWS: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

/** `mechanisms::template::zoomed` (CR7 FP2): the rect shrunk by `zoom` %, placed at `at` (% of the room it leaves). */
export function zoomedRect(rect: Rect, zoom: number, at: Position): Rect {
  const factor = 1 - zoom / 100;
  const w = rect.w * factor;
  const h = rect.h * factor;
  return { x: rect.x + (rect.w - w) * at.x / 100, y: rect.y + (rect.h - h) * at.y / 100, w, h };
}

/** The presets' default rect before the zoom (`preset_values`; no shape = the whole photo). */
function baseRect(presets: Presets, frame: Frame): Rect {
  return defaultRect(presets.split ? 'split' : 'normal', presets.shape ?? 'original', 'named', frame);
}

/** The frame a container's presets give a photo shaped like its example (`preset_values`). */
export function presetRect(presets: Presets, frame: Frame): Rect {
  return zoomedRect(baseRect(presets, frame), presets.zoom, presets.frame_position);
}

const pct = (v: number) => `${v * 100}%`;
const clampPct = (v: number) => Math.max(0, Math.min(100, Math.round(v)));
/** The whole example placed so that `part` fills its box (the session's output preview, CSS only). */
const frameStyle = (part: Rect): CSSProperties => ({
  width: pct(1 / part.w), height: pct(1 / part.h), left: pct(-part.x / part.w), top: pct(-part.y / part.h),
});

type Drag = { pointerId: number; x: number; y: number; start: Position; room: { x: number; y: number }; moved: boolean; next: Position };

/**
 * CR7 FP5: dragging the crop. The preview follows the pointer at once; the release reports the new
 * position once (when it changed). A drag that moved never reaches the Replace button's click.
 */
function useCropDrag(presets: Presets, frame: Frame, onPosition: ((position: Position) => void) | undefined, onNudge?: () => void) {
  const drag = useRef<Drag | null>(null);
  const dragged = useRef(false);
  const [draft, setDraft] = useState<Position | null>(null);
  // A stored template replaced (saved, or read again after a failure) ends the draft.
  useEffect(() => { setDraft(null); }, [presets.frame_position]);
  const enabled = presets.zoom > 0 && onPosition !== undefined;
  // CR17 TK1: where the crop is shown now and what is stored, read by the arrows' save when it fires.
  const shown = useRef<Position>(presets.frame_position);
  shown.current = draft ?? presets.frame_position;
  const stored = useRef(presets.frame_position);
  stored.current = presets.frame_position;
  const save = useRef(onPosition);
  save.current = onPosition;
  const keyTimer = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(keyTimer.current), []);
  const down = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (!enabled) return;
    event.stopPropagation();
    // TK1: a press on the crop gives it the keys.
    event.currentTarget.focus?.();
    event.currentTarget.setPointerCapture?.(event.pointerId);
    const box = (event.currentTarget.parentElement ?? event.currentTarget).getBoundingClientRect();
    const base = baseRect(presets, frame);
    const crop = zoomedRect(base, presets.zoom, presets.frame_position);
    const start = draft ?? presets.frame_position;
    dragged.current = false;
    drag.current = {
      pointerId: event.pointerId, x: event.clientX, y: event.clientY, start,
      room: { x: box.width * (base.w - crop.w), y: box.height * (base.h - crop.h) }, moved: false, next: start,
    };
  };
  const move = (event: ReactPointerEvent<HTMLDivElement>) => {
    const now = drag.current;
    if (!now || now.pointerId !== event.pointerId) return;
    const dx = event.clientX - now.x;
    const dy = event.clientY - now.y;
    if (!now.moved && Math.hypot(dx, dy) < DRAG_PX) return;
    now.moved = true;
    now.next = {
      x: now.room.x > 0 ? clampPct(now.start.x + dx / now.room.x * 100) : now.start.x,
      y: now.room.y > 0 ? clampPct(now.start.y + dy / now.room.y * 100) : now.start.y,
    };
    setDraft(now.next);
  };
  const up = (event: ReactPointerEvent<HTMLDivElement>) => {
    const now = drag.current;
    if (!now || now.pointerId !== event.pointerId) return;
    drag.current = null;
    event.stopPropagation();
    dragged.current = now.moved;
    if (!now.moved) return;
    const stored = presets.frame_position;
    if (now.next.x !== stored.x || now.next.y !== stored.y) onPosition?.(now.next);
    else setDraft(null);
  };
  /**
   * CR17 TK1: an arrow moves the focused crop one screen pixel (Shift ten) in its direction: in FP1's unit, max(1,
   * round(px × 100 / room_px)) on that axis, clamped to 0–100. The crop follows at once; the save goes through the
   * drag's path once no arrow was pressed for `SAVE_REST_MS`. A key that moves nothing is not swallowed.
   */
  const key = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    const arrow = ARROWS[event.key];
    if (!enabled || !arrow || event.metaKey || event.ctrlKey || event.altKey) return;
    const box = (event.currentTarget.parentElement ?? event.currentTarget).getBoundingClientRect();
    const base = baseRect(presets, frame);
    const crop = zoomedRect(base, presets.zoom, presets.frame_position);
    const room = { x: box.width * (base.w - crop.w), y: box.height * (base.h - crop.h) };
    const px = event.shiftKey ? 10 : 1;
    const step = (roomPx: number) => Math.max(1, Math.round(px * 100 / roomPx));
    const from = shown.current;
    const next = {
      x: arrow[0] !== 0 && room.x > 0 ? clampPct(from.x + arrow[0] * step(room.x)) : from.x,
      y: arrow[1] !== 0 && room.y > 0 ? clampPct(from.y + arrow[1] * step(room.y)) : from.y,
    };
    if (next.x === from.x && next.y === from.y) return;
    event.preventDefault();
    event.stopPropagation();
    onNudge?.();
    shown.current = next;
    setDraft(next);
    window.clearTimeout(keyTimer.current);
    keyTimer.current = window.setTimeout(() => {
      keyTimer.current = undefined;
      const at = shown.current;
      if (at.x !== stored.current.x || at.y !== stored.current.y) save.current?.(at);
      else setDraft(null);
    }, SAVE_REST_MS);
  };
  /** The click that ends a drag stays on the crop (no Replace photo); a plain click goes on. */
  const click = (event: ReactMouseEvent<HTMLDivElement>) => {
    if (!dragged.current) return;
    dragged.current = false;
    event.stopPropagation();
    event.preventDefault();
  };
  return { enabled, dragging: draft !== null, position: draft ?? presets.frame_position, handlers: enabled ? { onPointerDown: down, onPointerMove: move, onPointerUp: up, onPointerCancel: up, onClick: click, onKeyDown: key, tabIndex: 0 } : {} };
}

/** What a preview shows now: the example's frame and where its crop sits (a drag's draft included). */
export type PresetShown = { frame: Frame; position: Position };

/**
 * The "Result" block: the example cropped as the session shows it, one picture or the two square halves of a Split.
 * CR12 CP5a: also drawn on its own, under two compared pictures, from what each preview shows (`PresetShown`).
 */
export function PresetResult({ path, presets, shown }: { path: string | null; presets: Presets; shown: PresetShown }) {
  if (!path) return <div className="preset-result preset-result-empty" />;
  const src = previewUrl(path);
  const { frame } = shown;
  const rect = presetRect({ ...presets, frame_position: shown.position }, frame);
  const halves: Rect[] = presets.split
    ? [{ ...rect, w: rect.w / 2 }, { ...rect, x: rect.x + rect.w / 2, w: rect.w / 2 }]
    : [rect];
  const resultRatio = (rect.w * frame.w) / (rect.h * frame.h);
  return <div className="preset-result" aria-label={presets.split ? 'Result: Left and Right' : 'Result'}>
    {halves.map((part, index) => <div key={index} className="preset-result-picture"
      style={{ aspectRatio: presets.split ? '1 / 1' : `${resultRatio}` }} data-side={presets.split ? (index === 0 ? 'left' : 'right') : undefined}>
      <div className="preset-result-frame" style={frameStyle(part)}><img src={src} alt="" draggable={false} /></div>
    </div>)}
  </div>;
}

/** The frame a preview starts with, before its example's size is known. */
export const INITIAL_FRAME: Frame = { w: 3, h: 2 };

/**
 * The container's example with its presets applied (owner 2026-11-16): the crop drawn on the example (dimmed outside,
 * the split's middle dashed) and the result as the session shows it, one picture or the two square halves of a Split.
 * CR7 FP5: while zoomed, the crop is dragged to where the shot is framed (`onPosition` at release); CR17 TK1: or
 * moved with the arrow keys once pressed (`onPosition` once they rest).
 * CR12 CP5a: `result` false leaves the result out (drawn elsewhere with `PresetResult`); `onShown` tells what it shows.
 */
export function PresetPreview({ path, presets, onPosition, onNudge, result = true, onShown }: {
  path: string | null; presets: Presets; onPosition?: (position: Position) => void;
  /** CR17 TK1: an arrow moved the crop (its save follows at rest; a pending zoom save is dropped now). */
  onNudge?: () => void;
  result?: boolean; onShown?: (shown: PresetShown) => void;
}) {
  const [frame, setFrame] = useState<Frame>(INITIAL_FRAME);
  const crop = useCropDrag(presets, frame, onPosition, onNudge);
  const shownX = crop.position.x;
  const shownY = crop.position.y;
  useEffect(() => { onShown?.({ frame, position: { x: shownX, y: shownY } }); }, [onShown, frame, shownX, shownY]);
  if (!path) return <div className="template-example preset-preview-empty" data-bw="true"><span>No example photo</span></div>;
  const src = previewUrl(path);
  const rect = presetRect({ ...presets, frame_position: crop.position }, frame);
  return <div className="preset-preview" data-bw="true">
    {/* A fixed-height stage (owner 2026-11-16: every card the same height); the photo fits inside it. */}
    <div className="preset-stage">
      <div className="preset-source" style={{ '--ratio': frame.w / frame.h } as CSSProperties}>
        <img src={src} alt="Example angle" draggable={false}
          onLoad={event => { const img = event.currentTarget; if (img.naturalWidth && img.naturalHeight) setFrame({ w: img.naturalWidth, h: img.naturalHeight }); }} />
        <div className="preset-crop" data-split={presets.split || undefined} data-movable={crop.enabled || undefined} data-dragging={crop.dragging || undefined}
          style={{ left: pct(rect.x), top: pct(rect.y), width: pct(rect.w), height: pct(rect.h) }} {...crop.handlers} />
      </div>
    </div>
    {result && <PresetResult path={path} presets={presets} shown={{ frame, position: crop.position }} />}
  </div>;
}
