import { useState } from 'react';
import type { DevelopControl, DevelopLayer, DevelopView } from '@/services/develop';
import { AdjustSlider, type ControlValue } from './AdjustSlider';

/** The layer tabs, in the design's order. */
export const ADJUST_LAYERS: readonly { id: DevelopLayer; label: string }[] = [
  { id: 'global', label: 'Global' },
  { id: 'subject', label: 'Subject' },
  { id: 'background', label: 'Background' },
];

/** A group of sliders: its title and its controls (registry id, label), in order. */
export type AdjustGroup = { title: string; controls: readonly { id: string; label: string }[] };

/** The two groups and their controls, in the design's order (10K §Design 2). */
export const ADJUST_GROUPS: readonly AdjustGroup[] = [
  { title: 'Light', controls: [{ id: 'exposure', label: 'Exposure' }, { id: 'contrast', label: 'Contrast' }, { id: 'highlights', label: 'Highlights' }, { id: 'shadows', label: 'Shadows' }] },
  { title: 'Colour', controls: [{ id: 'temperature', label: 'Temperature' }, { id: 'tint', label: 'Tint' }, { id: 'saturation', label: 'Saturation' }] },
];

type Props = {
  view: DevelopView;
  controls: readonly DevelopControl[];
  /** The other selected photos' count, for "Copy to N selected" (0: disabled). */
  copyCount: number;
  onBackToLook: () => void;
  onCopy: () => void;
  onSaveAsLook: (name: string) => void;
  /** NE11: the slider groups shown (default the editor's Light and Colour). */
  groups?: readonly AdjustGroup[];
  /** NE11 (master plan §6): "Colour ranges, curves, detail ›" opens Settings › Looks on the photo's look. */
  onMore?: () => void;
};

function valueOf(raw: unknown): ControlValue {
  return typeof raw === 'number' ? raw : null;
}

/** NE9 Task 3: the disclosure's content: layer tabs, Light and Colour, and the row of the photo's actions. */
export function AdjustPanel({ view, controls, copyCount, onBackToLook, onCopy, onSaveAsLook, groups = ADJUST_GROUPS, onMore }: Props) {
  const [layer, setLayer] = useState<DevelopLayer>('global');
  const [naming, setNaming] = useState<string | null>(null);
  const confirmName = () => {
    const name = (naming ?? '').trim();
    if (!name) return;
    setNaming(null);
    onSaveAsLook(name);
  };
  return (
    <div className="adjust-panel">
      <div className="compose-kind adjust-layers" role="group" aria-label="Apply to">
        {ADJUST_LAYERS.map(entry => (
          <button key={entry.id} type="button" className="compose-segment" aria-pressed={layer === entry.id} onClick={() => setLayer(entry.id)}>{entry.label}</button>
        ))}
      </div>
      {groups.map(group => (
        <div key={group.title} className="adjust-group" role="group" aria-label={group.title}>
          <span className="adjust-group-title">{group.title}</span>
          {group.controls.map(control => {
            const spec = controls.find(entry => entry.id === control.id);
            if (!spec) return null;
            const resolved = view.controls[layer][control.id];
            return (
              <AdjustSlider
                key={`${layer}-${control.id}`}
                photoId={view.photo_id}
                layer={layer}
                spec={spec}
                label={control.label}
                value={resolved ? valueOf(resolved.value) : valueOf(spec.default)}
                held={resolved?.held_by_photo ?? false}
              />
            );
          })}
        </div>
      ))}
      {/* "Colour ranges, curves, detail ›" opens Settings › Looks on this look (master plan §6). */}
      {onMore && <button type="button" className="compose-tool" onClick={onMore}>Colour ranges, curves, detail ›</button>}
      <div className="adjust-actions">
        <button type="button" className="compose-tool" disabled={!view.by_hand} onClick={onBackToLook}>Back to look</button>
        <button type="button" className="compose-tool" disabled={copyCount === 0} onClick={onCopy}>{copyCount > 0 ? `Copy to ${copyCount} selected` : 'Copy to selected'}</button>
        <button type="button" className="compose-tool" aria-expanded={naming !== null} onClick={() => setNaming(current => (current === null ? '' : null))}>Save as look…</button>
      </div>
      {naming !== null && (
        <form className="adjust-save-as" onSubmit={event => { event.preventDefault(); confirmName(); }}>
          <input
            aria-label="New look name"
            placeholder="Look name"
            autoFocus
            value={naming}
            onChange={event => setNaming(event.target.value)}
            onKeyDown={event => {
              event.stopPropagation();
              if (event.key === 'Enter') { event.preventDefault(); confirmName(); }
              else if (event.key === 'Escape') { event.preventDefault(); setNaming(null); }
            }}
          />
          <button type="submit" className="compose-tool" disabled={naming.trim() === ''}>Save</button>
          <button type="button" className="compose-tool" onClick={() => setNaming(null)}>Cancel</button>
        </form>
      )}
    </div>
  );
}
