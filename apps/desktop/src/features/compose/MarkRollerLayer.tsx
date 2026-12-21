import { useRef, useState, type PointerEvent as ReactPointerEvent } from 'react';
import { X } from 'lucide-react';
import type { Frame } from '@/services/compositions';
import type { CleanupMark } from '@/services/studio';
import type { Box } from './geometry';

/** A Mark roller box: fractions 0…1 of the source frame. */
export type MarkBox = { x: number; y: number; w: number; h: number };

const clamp01 = (value: number) => Math.min(1, Math.max(0, value));

/** The box between two points (fractions of the picture), whatever the drag's direction. */
export function boxBetween(a: { x: number; y: number }, b: { x: number; y: number }): MarkBox {
  return { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(b.x - a.x), h: Math.abs(b.y - a.y) };
}

type Props = {
  /** The stage's client box (the layer covers it). */
  stage: Box;
  /** The source picture (before turns and the perspective: marks are fractions of the source frame, MC-SR9 §5). */
  src: string;
  /** The source frame, when known; else read from the picture once it has loaded. */
  source: Frame | null;
  onSource: (frame: Frame) => void;
  /** Where the picture is drawn in the layer (null until the source is known). */
  box: Box | null;
  /** The roller kinds to choose from (the chooser shows when there is more than one). */
  kinds: readonly { id: number; name: string }[];
  kindId: number | null;
  onKind: (kindId: number) => void;
  /** The photo's marks, each with a remove button. */
  marks: readonly CleanupMark[];
  onMark: (box: MarkBox) => void;
  onUnmark: (index: number) => void;
  onDone: () => void;
};

/** A drag shorter than this (fraction of the picture, on either side) is a click, not a box. */
const MIN_SIDE = 0.005;

/**
 * SC9 Task 3 (book `10L` §What the photographer gets 4, MC-SR9 §5): Mark roller. The layer covers the stage with the
 * un-turned source picture; a box dragged on it becomes a mark of the chosen kind on this photo (its corners as
 * fractions of the source frame, so a turned photo marks the same pixels). The photo's marks show with a remove button.
 * Escape (the editor's keys) or Done leaves.
 */
export function MarkRollerLayer({ stage, src, source, onSource, box, kinds, kindId, onKind, marks, onMark, onUnmark, onDone }: Props) {
  const drag = useRef<{ pointerId: number; from: { x: number; y: number } } | null>(null);
  const [live, setLive] = useState<MarkBox | null>(null);
  const drawn = box ?? { left: 0, top: 0, width: stage.width, height: stage.height };
  const at = (event: ReactPointerEvent) => ({
    x: clamp01((event.clientX - stage.left - drawn.left) / drawn.width),
    y: clamp01((event.clientY - stage.top - drawn.top) / drawn.height),
  });
  const down = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (!box || !event.isPrimary || event.button !== 0 || kindId === null) return;
    event.preventDefault();
    try {
      event.currentTarget.setPointerCapture(event.pointerId);
    } catch {
      // Not capturable: the layer's own moves still follow the pointer.
    }
    drag.current = { pointerId: event.pointerId, from: at(event) };
    setLive(boxBetween(drag.current.from, drag.current.from));
  };
  const move = (event: ReactPointerEvent) => {
    const now = drag.current;
    if (now && now.pointerId === event.pointerId) setLive(boxBetween(now.from, at(event)));
  };
  const up = (event: ReactPointerEvent) => {
    const now = drag.current;
    if (!now || now.pointerId !== event.pointerId) return;
    drag.current = null;
    setLive(null);
    const result = boxBetween(now.from, at(event));
    if (result.w >= MIN_SIDE && result.h >= MIN_SIDE) onMark(result);
  };
  const cancel = () => { drag.current = null; setLive(null); };
  const place = (mark: MarkBox) => ({ left: drawn.left + mark.x * drawn.width, top: drawn.top + mark.y * drawn.height, width: mark.w * drawn.width, height: mark.h * drawn.height });
  return (
    <div className="mark-roller-layer" aria-label="Mark roller" role="group">
      <div className="mark-roller-surface" data-testid="mark-roller-surface" onPointerDown={down} onPointerMove={move} onPointerUp={up} onPointerCancel={cancel} onLostPointerCapture={cancel}>
        <img src={src} alt="" draggable={false}
          style={{ left: drawn.left, top: drawn.top, width: drawn.width, height: drawn.height, visibility: box ? undefined : 'hidden' }}
          onLoad={event => {
            const image = event.currentTarget;
            if (!source && image.naturalWidth > 0 && image.naturalHeight > 0) onSource({ w: image.naturalWidth, h: image.naturalHeight });
          }} />
        {box && marks.map((mark, index) => (
          <div key={index} className="mark-roller-mark" style={place({ x: mark.bounds.x ?? 0, y: mark.bounds.y ?? 0, w: mark.bounds.w ?? 0, h: mark.bounds.h ?? 0 })}>
            <button type="button" className="mark-roller-remove" aria-label={`Remove mark ${index + 1}`}
              onPointerDown={event => event.stopPropagation()} onClick={() => onUnmark(index)}><X aria-hidden /></button>
          </div>
        ))}
        {box && live && <div className="mark-roller-box" style={place(live)} aria-hidden />}
      </div>
      <div className="mark-roller-bar">
        {kinds.length > 1 && (
          <div className="mark-roller-kinds" role="group" aria-label="Roller kind">
            {kinds.map(kind => (
              <button key={kind.id} type="button" className="compose-tool" aria-pressed={kind.id === kindId} data-on={kind.id === kindId || undefined} onClick={() => onKind(kind.id)}>{kind.name}</button>
            ))}
          </div>
        )}
        <span className="mark-roller-hint">{kindId === null ? 'Choose the roller kind, then drag a box over the roller' : 'Drag a box over the roller · Esc to leave'}</span>
        <button type="button" className="compose-tool" onClick={onDone}>Done</button>
      </div>
    </div>
  );
}
