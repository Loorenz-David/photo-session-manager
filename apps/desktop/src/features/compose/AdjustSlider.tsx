import { useEffect, useMemo, useRef, useState } from 'react';
import { toast } from 'sonner';
import { developAdjust, developInteractive, type DevelopControl, type DevelopLayer } from '@/services/develop';
import { gestureId, throttleLatest } from './useDevelop';

/** A control's value in its unit (`null` = not set: as shot for white balance). */
export type ControlValue = number | null;

type Props = {
  photoId: number;
  layer: DevelopLayer;
  /** The registry entry (unit, range). */
  spec: DevelopControl;
  label: string;
  /** The resolved value. */
  value: ControlValue;
  /** The photo layer holds it (its reset mark shows). */
  held: boolean;
  /** NE11: where a released value goes instead of the photo (Settings › Looks saves the look); `null` = not held. */
  onSave?: (layer: DevelopLayer, id: string, value: ControlValue, gestureId: string) => Promise<unknown>;
  /** NE11: whether a drag shows the photo live (`developInteractive`); off where there is no photo (a look). */
  live?: boolean;
  disabled?: boolean;
};

/** Where an unset white-balance control sits on its track (its text reads "As shot"). */
const AS_SHOT_POSITION: Record<string, number> = { temperature: 5500 };

/** Exposure is stored in 1/100 EV and shown in EV with two decimals; temperature in K; the rest as integers. */
function scale(spec: DevelopControl): number {
  return spec.id === 'exposure' ? 100 : 1;
}

export function formatValue(spec: DevelopControl, value: ControlValue): string {
  if (value === null) return 'As shot';
  return spec.id === 'exposure' ? (value / 100).toFixed(2) : String(Math.round(value));
}

function unitText(spec: DevelopControl): string | null {
  if (spec.id === 'exposure') return 'EV';
  if (spec.id === 'temperature') return 'K';
  return null;
}

const clamp = (spec: DevelopControl, value: number) => Math.max(spec.min, Math.min(spec.max, Math.round(value)));

function parseTyped(spec: DevelopControl, text: string): number | null {
  const cleaned = text.trim().replace('−', '-').replace(',', '.').replace(/\s*(ev|k)$/i, '');
  if (cleaned === '') return null;
  const parsed = Number(cleaned);
  return Number.isFinite(parsed) ? clamp(spec, parsed * scale(spec)) : null;
}

function position(spec: DevelopControl, value: ControlValue): number {
  if (value !== null) return value;
  return clamp(spec, AS_SHOT_POSITION[spec.id] ?? 0);
}

const STEP_KEYS: Record<string, 1 | -1> = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 };

/**
 * NE9 Task 4 (10K §What the photographer gets 2, MC-ND15 §2, `05A` MC-30): one adjustment control. A drag shows the
 * picture live through `developInteractive` (one in flight, the newest value wins) and, on release, saves once with
 * `developAdjust` under the drag's gesture id (one undo step). Arrow keys step one unit; a key-repeat run is one gesture,
 * saved when the key is let go. A typed value saves on Enter. Double-click (or the reset mark) stops the photo holding it.
 */
export function AdjustSlider({ photoId, layer, spec, label, value, held, onSave, live: liveOn = true, disabled = false }: Props) {
  const [local, setLocal] = useState<ControlValue | undefined>(undefined);
  const shown = local === undefined ? value : local;
  const [text, setText] = useState(formatValue(spec, shown));
  const [editing, setEditing] = useState(false);
  const gesture = useRef<{ id: string; from: ControlValue; to: ControlValue; kind: 'drag' | 'keys' } | null>(null);
  const fieldRef = useRef<HTMLInputElement>(null);
  const skipBlur = useRef(false);
  const target = useRef({ photoId, layer, id: spec.id });
  target.current = { photoId, layer, id: spec.id };

  const live = useMemo(() => throttleLatest<{ photoId: number; layer: DevelopLayer; id: string; value: ControlValue }>(
    sent => (liveOn ? developInteractive(sent.photoId, sent.layer, { [sent.id]: sent.value }) : Promise.resolve()),
  ), [liveOn]);
  const saveTo = useRef(onSave);
  saveTo.current = onSave;

  // The saved value answers the gesture: the control follows the photo again.
  useEffect(() => { if (!gesture.current) setLocal(undefined); }, [value, photoId, layer]);
  useEffect(() => { if (!editing) setText(formatValue(spec, shown)); }, [spec, shown, editing]);

  const save = (changes: ControlValue, id: string) => {
    const { photoId: photo, layer: on, id: control } = target.current;
    const saving = saveTo.current ? saveTo.current(on, control, changes, id) : developAdjust(photo, on, { [control]: changes }, id);
    saving.catch(error => {
      setLocal(undefined);
      toast.error(`Not adjusted: ${(error as Error).message}`);
    });
  };

  const end = () => {
    const run = gesture.current;
    gesture.current = null;
    if (!run) return;
    if (run.to !== run.from) save(run.to, run.id);
    else setLocal(undefined);
  };

  // A drag ends wherever the pointer is let go.
  useEffect(() => {
    const release = () => { if (gesture.current?.kind === 'drag') end(); };
    window.addEventListener('pointerup', release);
    window.addEventListener('pointercancel', release);
    return () => { window.removeEventListener('pointerup', release); window.removeEventListener('pointercancel', release); };
  });

  const move = (next: number) => {
    const to = clamp(spec, next);
    if (!gesture.current) gesture.current = { id: gestureId(), from: shown, to: shown, kind: 'drag' };
    gesture.current.to = to;
    setLocal(to);
    live.push({ ...target.current, value: to });
  };

  const notHeld = () => {
    gesture.current = null;
    live.drop();
    setLocal(undefined);
    save(null, gestureId());
  };

  const commitTyped = () => {
    const parsed = parseTyped(spec, text);
    setEditing(false);
    if (parsed === null || parsed === shown) { setText(formatValue(spec, shown)); return; }
    setLocal(parsed);
    save(parsed, gestureId());
  };

  /** Enter and Escape leave the field (its blur must not save a second time). */
  const leaveField = () => {
    if (document.activeElement !== fieldRef.current) return;
    skipBlur.current = true;
    fieldRef.current?.blur();
  };

  const inputId = `adjust-${layer}-${spec.id}`;
  const unit = unitText(spec);
  return (
    <div className="adjust-slider" data-control={spec.id}>
      <label htmlFor={inputId}>{label}</label>
      <input
        id={inputId}
        type="range"
        min={spec.min}
        max={spec.max}
        step={1}
        disabled={disabled}
        value={position(spec, shown)}
        onPointerDown={() => { gesture.current = { id: gestureId(), from: shown, to: shown, kind: 'drag' }; }}
        onChange={event => {
          // A change with no pointer down (assistive input) is a gesture of its own, saved at once.
          const alone = gesture.current === null;
          move(Number(event.target.value));
          if (alone) end();
        }}
        onDoubleClick={notHeld}
        onKeyDown={event => {
          const step = STEP_KEYS[event.key];
          if (!step) return;
          event.preventDefault();
          if (!gesture.current || gesture.current.kind !== 'keys' || !event.repeat) {
            if (gesture.current) end();
            gesture.current = { id: gestureId(), from: shown, to: shown, kind: 'keys' };
          }
          const to = clamp(spec, position(spec, gesture.current.to) + step);
          gesture.current.to = to;
          setLocal(to);
          live.push({ ...target.current, value: to });
        }}
        onKeyUp={event => { if (STEP_KEYS[event.key] && gesture.current?.kind === 'keys') end(); }}
        onBlur={() => { if (gesture.current?.kind === 'keys') end(); }}
      />
      <input
        ref={fieldRef}
        className="adjust-value"
        aria-label={`${label} value`}
        disabled={disabled}
        inputMode="decimal"
        value={text}
        onChange={event => { setEditing(true); setText(event.target.value); }}
        onFocus={() => setEditing(true)}
        onBlur={() => { if (!skipBlur.current) commitTyped(); skipBlur.current = false; setEditing(false); }}
        onKeyDown={event => {
          event.stopPropagation();
          if (event.key === 'Enter') { event.preventDefault(); commitTyped(); leaveField(); }
          else if (event.key === 'Escape') { event.preventDefault(); setEditing(false); setText(formatValue(spec, shown)); leaveField(); }
        }}
      />
      {unit && <span className="adjust-unit" aria-hidden>{unit}</span>}
      {held && !disabled
        ? <button type="button" className="adjust-reset" aria-label={`Reset ${label}`} title="This photo's own value; click to follow the look" onClick={notHeld} />
        : <span className="adjust-reset-space" aria-hidden />}
    </div>
  );
}
