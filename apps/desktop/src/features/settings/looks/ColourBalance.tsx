import { useEffect, useRef, useState } from 'react';

type RangeProps = {
  id: string;
  label: string;
  min: number;
  max: number;
  value: number;
  /** Once per gesture, when the slider is let go (pointer up, key up, or a change made without a pointer). */
  onRelease: (value: number) => void;
  disabled?: boolean;
};

/**
 * A kit range (`sk-range`) that follows the pointer and reports its value once, on release: a look edit is saved on
 * release (NE11 delegated choice), as the editor's sliders do.
 */
export function ReleaseRange({ id, label, min, max, value, onRelease, disabled }: RangeProps) {
  const [draft, setDraft] = useState<number | null>(null);
  const moving = useRef(false);
  const draftRef = useRef<number | null>(null);
  useEffect(() => { if (!moving.current) { setDraft(null); draftRef.current = null; } }, [value]);
  const shown = draft ?? value;
  const release = () => {
    if (!moving.current) return;
    moving.current = false;
    const to = draftRef.current;
    if (to === null || to === value) { setDraft(null); draftRef.current = null; return; }
    onRelease(to);
  };
  useEffect(() => {
    const up = () => release();
    window.addEventListener('pointerup', up);
    window.addEventListener('pointercancel', up);
    return () => { window.removeEventListener('pointerup', up); window.removeEventListener('pointercancel', up); };
  });
  return <div className="sk-range">
    <label htmlFor={id} className="sk-item-sub">{label}</label>
    <input id={id} type="range" min={min} max={max} step={1} value={shown} disabled={disabled}
      onPointerDown={() => { moving.current = true; }}
      onChange={event => {
        const alone = !moving.current;
        moving.current = true;
        const to = Math.max(min, Math.min(max, Math.round(Number(event.target.value))));
        draftRef.current = to;
        setDraft(to);
        if (alone) release();
      }}
      onKeyDown={event => { if (event.key.startsWith('Arrow')) moving.current = true; }}
      onKeyUp={() => release()}
      onBlur={() => release()} />
    <output htmlFor={id}>{shown}</output>
  </div>;
}

/** The colour balance's zones, in the registry's order. */
const ZONES = [
  { key: 'shadows', label: 'Shadows' },
  { key: 'midtones', label: 'Midtones' },
  { key: 'highlights', label: 'Highlights' },
] as const;

type Zone = typeof ZONES[number]['key'];
/** The registry's value (master plan §4.3): per zone an `[r, g, b]` shift, −100…100. */
export type Balance = Record<Zone, [number, number, number]>;

const NEUTRAL: Balance = { shadows: [0, 0, 0], midtones: [0, 0, 0], highlights: [0, 0, 0] };
const RAD = Math.PI / 180;
const clampStep = (value: number) => Math.max(-100, Math.min(100, Math.round(value)));

/** A hue (0…359°) and an amount (0…100) as the zone's `[r, g, b]` shift: r at 0°, g at 120°, b at 240°. */
export function shiftOf(hue: number, amount: number): [number, number, number] {
  return [0, 120, 240].map(at => clampStep(amount * Math.cos((hue - at) * RAD))) as [number, number, number];
}

/** A zone's `[r, g, b]` shift read back as a hue and an amount (the inverse of `shiftOf` for its own values). */
export function hueAmountOf([r, g, b]: readonly number[]): { hue: number; amount: number } {
  const x = r - (g + b) / 2;
  const y = (Math.sqrt(3) / 2) * (g - b);
  const amount = Math.min(100, Math.round(Math.hypot(x, y) / 1.5));
  if (amount === 0) return { hue: 0, amount: 0 };
  return { hue: (Math.round(Math.atan2(y, x) / RAD) + 360) % 360, amount };
}

/** The registry's value as a balance (anything else reads neutral). */
export function balanceOf(value: unknown): Balance {
  const source = (value ?? {}) as Partial<Record<Zone, unknown>>;
  const zone = (key: Zone): [number, number, number] => {
    const entry = source[key];
    return Array.isArray(entry) && entry.length === 3 && entry.every(n => typeof n === 'number') ? [entry[0], entry[1], entry[2]] : [...NEUTRAL[key]];
  };
  return { shadows: zone('shadows'), midtones: zone('midtones'), highlights: zone('highlights') };
}

/**
 * NE11 Task 3 (10K §The adjustment set "three-way colour balance"; delegated choice: three hue + amount pairs): per
 * zone, the hue it leans to and how far. A release saves the whole balance (the registry replaces it as a whole).
 */
export function ColourBalance({ idPrefix, value, onSave, disabled }: { idPrefix: string; value: unknown; onSave: (balance: Balance) => void; disabled?: boolean }) {
  const balance = balanceOf(value);
  return <div role="group" aria-label="Colour balance" data-control="colour_balance" className="sk-card">
    <span className="sk-item-title">Colour balance</span>
    {ZONES.map(zone => {
      const { hue, amount } = hueAmountOf(balance[zone.key]);
      const save = (next: { hue: number; amount: number }) => onSave({ ...balance, [zone.key]: shiftOf(next.hue, next.amount) });
      return <div key={zone.key} role="group" aria-label={`Colour balance, ${zone.label}`}>
        <ReleaseRange id={`${idPrefix}-balance-${zone.key}-hue`} label={`${zone.label} hue`} min={0} max={359} value={hue} disabled={disabled}
          onRelease={to => save({ hue: to, amount })} />
        <ReleaseRange id={`${idPrefix}-balance-${zone.key}-amount`} label={`${zone.label} amount`} min={0} max={100} value={amount} disabled={disabled}
          onRelease={to => save({ hue, amount: to })} />
      </div>;
    })}
  </div>;
}
