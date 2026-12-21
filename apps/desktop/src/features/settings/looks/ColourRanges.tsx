import { QuietButton } from '@/components/settings-kit';
import { ReleaseRange } from './ColourBalance';

/** One range of the colour editor (master plan §4.3, owner N15): its hue and the hue / saturation / lightness shifts. */
export type ColourRange = { hue: number; shift: number; saturation: number; lightness: number };

const FIELDS = [
  { key: 'hue', label: 'Hue', min: 0, max: 359 },
  { key: 'shift', label: 'Hue shift', min: -180, max: 180 },
  { key: 'saturation', label: 'Saturation', min: -100, max: 100 },
  { key: 'lightness', label: 'Lightness', min: -100, max: 100 },
] as const;

/** The registry's value as ranges (anything else reads as none). */
export function rangesOf(value: unknown): ColourRange[] {
  if (!Array.isArray(value)) return [];
  return value.filter((r): r is ColourRange => FIELDS.every(field => typeof r?.[field.key] === 'number'))
    .map(r => ({ hue: r.hue, shift: r.shift, saturation: r.saturation, lightness: r.lightness }));
}

/**
 * NE11 Task 3 (10K §The adjustment set "colour editor (hue ranges: hue / hue shift / saturation / lightness)", owner
 * N15; delegated choice: a list of ranges). Each range picks a hue and shifts it; Add range and Remove change the list.
 * A release saves the whole list (the registry replaces it as a whole).
 */
export function ColourRanges({ idPrefix, value, onSave, disabled }: { idPrefix: string; value: unknown; onSave: (ranges: ColourRange[]) => void; disabled?: boolean }) {
  const ranges = rangesOf(value);
  const replace = (index: number, next: ColourRange | null) =>
    onSave(next === null ? ranges.filter((_, i) => i !== index) : ranges.map((range, i) => (i === index ? next : range)));
  return <div role="group" aria-label="Colour ranges" data-control="colour_editor" className="sk-card">
    <span className="sk-item-title">Colour ranges</span>
    {ranges.length === 0 && <span className="sk-item-sub">No colour range yet.</span>}
    {ranges.map((range, index) => <div key={index} role="group" aria-label={`Colour range ${index + 1}`}>
      {FIELDS.map(field => <ReleaseRange key={field.key} id={`${idPrefix}-range-${index}-${field.key}`} label={field.label}
        min={field.min} max={field.max} value={range[field.key]} disabled={disabled}
        onRelease={to => replace(index, { ...range, [field.key]: to })} />)}
      <QuietButton disabled={disabled} onClick={() => replace(index, null)}>Remove range</QuietButton>
    </div>)}
    <QuietButton disabled={disabled} onClick={() => onSave([...ranges, { hue: 0, shift: 0, saturation: 0, lightness: 0 }])}>Add range</QuietButton>
  </div>;
}
