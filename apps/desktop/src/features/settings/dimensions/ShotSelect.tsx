import { QuietSelect } from '@/components/settings-kit';
import type { GuideShot } from '@/services/dimensionGuide';
import { previewUrl } from '@/services/sessions';
import { shotLabel } from './words';

/**
 * A view's shot, chosen by its photo (book 08E VA-D8 (a)): the header's quiet select whose trigger and options each
 * show the shot's example photo beside "Shot n · name". `allowNone` offers "No shot" (the Original; a set's view
 * always has one of the set's shots).
 */
export function ShotSelect({ shots, value, onChange, allowNone = false, disabled }: {
  shots: readonly GuideShot[];
  /** The view's shot (`container_id`), or `null`. */
  value: number | null;
  onChange: (containerId: number | null) => void;
  allowNone?: boolean;
  disabled?: boolean;
}) {
  const options = shots.map(shot => ({
    value: String(shot.container_id),
    label: shotLabel(shot),
    leading: shot.example_path ? <img src={previewUrl(shot.example_path)} alt={shotLabel(shot)} draggable={false} /> : undefined,
  }));
  if (allowNone || value === null) options.push({ value: '', label: 'No shot', leading: undefined });
  return <QuietSelect tone="muted" aria-label="Shot" disabled={disabled} value={value === null ? '' : String(value)} options={options}
    onChange={next => onChange(next === '' ? null : Number(next))} />;
}
