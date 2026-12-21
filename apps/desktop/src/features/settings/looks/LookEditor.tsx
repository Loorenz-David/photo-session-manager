import { useState } from 'react';
import { toast } from 'sonner';
import { QuietButton, Segmented } from '@/components/settings-kit';
import { ADJUST_LAYERS } from '@/features/compose/AdjustPanel';
import { AdjustSlider, type ControlValue } from '@/features/compose/AdjustSlider';
import { useDevelopControls } from '@/features/compose/useDevelop';
import '@/features/compose/compose.css';
import type { DevelopChanges, DevelopControl, DevelopLayer } from '@/services/develop';
import { lookClearMatch, lookSave, type LookView } from '@/services/looks';
import { ColourBalance } from './ColourBalance';
import { ColourRanges } from './ColourRanges';
import { CurveEditor, curveOf } from './CurveEditor';
import { LookPreview } from './LookPreview';
import { MatchDialog } from './MatchDialog';
import { LOOKS_TEXTS, lookAnswered } from './useLooks';

/** One entry of a group: a slider of one control, or one of the compound controls. */
type Entry = { kind: 'slider'; id: string; label: string } | { kind: 'balance' } | { kind: 'ranges' } | { kind: 'curves' };
const slider = (id: string, label: string): Entry => ({ kind: 'slider', id, label });

/**
 * NE11 Task 3 (10K §The adjustment set, §Design 4): the groups in order, with the registry's controls (MC-ND8 §2). Lens
 * holds no control: lens corrections are always on. Vibrance (the registry has it; 10K "only if cheap") sits after
 * Saturation.
 */
export const LOOK_GROUPS: readonly { title: string; entries: readonly Entry[] }[] = [
  { title: 'Light', entries: [slider('exposure', 'Exposure'), slider('contrast', 'Contrast'), slider('brightness', 'Brightness'),
    slider('highlights', 'Highlights'), slider('shadows', 'Shadows'), slider('black', 'Black level'), slider('white', 'White level')] },
  { title: 'Colour', entries: [slider('temperature', 'Temperature'), slider('tint', 'Tint'), slider('saturation', 'Saturation'),
    slider('vibrance', 'Vibrance'), { kind: 'balance' }, { kind: 'ranges' }, { kind: 'curves' }] },
  { title: 'Detail', entries: [slider('sharpening_amount', 'Sharpening amount'), slider('sharpening_radius', 'Sharpening radius'),
    slider('sharpening_threshold', 'Sharpening threshold'), slider('noise_luma', 'Noise luma'), slider('noise_colour', 'Noise colour'),
    slider('noise_detail', 'Noise detail'), slider('moire', 'Moiré')] },
  { title: 'Lens', entries: [] },
];

/** The five curves, in the book's order (RGB, R, G, B, luma). */
export const CURVES = [
  { id: 'curve_rgb', label: 'RGB' }, { id: 'curve_r', label: 'Red' }, { id: 'curve_g', label: 'Green' },
  { id: 'curve_b', label: 'Blue' }, { id: 'curve_luma', label: 'Luma' },
] as const;

/** Controls a Subject or Background layer cannot hold (master plan §4.3: those layers hold the tonal controls, colour
 *  balance and the colour editor); shown there, disabled. */
const WHOLE_PHOTO_ONLY = new Set(['vibrance', 'sharpening_amount', 'sharpening_radius', 'sharpening_threshold', 'noise_luma', 'noise_colour', 'noise_detail', 'moire']);

/** The look layer's own value of a control, else the registry's default; `held` while the look sets it. */
function valueIn(look: LookView, layer: DevelopLayer, spec: DevelopControl): { value: unknown; held: boolean } {
  const values = look.revision[layer] as Record<string, unknown>;
  return spec.id in values ? { value: values[spec.id], held: true } : { value: spec.default, held: false };
}

const numberOrNull = (value: unknown): ControlValue => (typeof value === 'number' ? value : null);

/** The Matched line (MC-ND17 §4): fitted, or fitted on an earlier version of this look (Fit again). */
function MatchedState({ look, onFitAgain }: { look: LookView; onFitAgain: () => void }) {
  if (look.matched !== 'fitted' && look.matched !== 'fitted_on_earlier_version') return null;
  const clear = () => { lookClearMatch(look.id).then(lookAnswered, error => { toast.error(`Match not removed: ${(error as Error).message}`); }); };
  return <div className="sk-status-line" role="status">
    <span className="sk-item-title">{look.matched === 'fitted' ? LOOKS_TEXTS.matched : LOOKS_TEXTS.earlier}</span>
    {look.matched === 'fitted_on_earlier_version' && <QuietButton onClick={onFitAgain}>{LOOKS_TEXTS.fitAgain}</QuietButton>}
    <QuietButton onClick={clear}>{LOOKS_TEXTS.removeMatch}</QuietButton>
  </div>;
}

/**
 * NE11 Task 3, 4 (book `10K` §Design 4): the selected look. Its reference photo with Before / After, Match to an
 * approved photo, then Global | Subject | Background and the groups Light, Colour, Detail and Lens. Every control of
 * the registry is shown once per layer; a release saves it with `lookSave` (one revision), and the After picture is
 * read again (`lookGet`).
 */
export function LookEditor({ look }: { look: LookView }) {
  const [layer, setLayer] = useState<DevelopLayer>('global');
  const [matching, setMatching] = useState(false);
  const [curve, setCurve] = useState<typeof CURVES[number]['id']>('curve_rgb');
  const controls = useDevelopControls(true);
  const save = (on: DevelopLayer, changes: DevelopChanges) =>
    lookSave(look.id, on, changes).then(lookAnswered, error => { toast.error(`Look not saved: ${(error as Error).message}`); });
  const specOf = (id: string) => controls?.find(spec => spec.id === id);
  const prefix = `look-${look.id}-${layer}`;
  const subjectOrBackground = layer !== 'global';

  const entry = (item: Entry) => {
    switch (item.kind) {
      case 'slider': {
        const spec = specOf(item.id);
        if (!spec) return null;
        const { value, held } = valueIn(look, layer, spec);
        return <AdjustSlider key={`${layer}-${item.id}`} photoId={look.reference_photo_id ?? 0} layer={layer} spec={spec} label={item.label}
          value={numberOrNull(value)} held={held} live={false} disabled={subjectOrBackground && WHOLE_PHOTO_ONLY.has(item.id)}
          onSave={(on, id, to) => save(on, { [id]: to })} />;
      }
      case 'balance': {
        const spec = specOf('colour_balance');
        return spec ? <ColourBalance key={`${layer}-balance`} idPrefix={prefix} value={valueIn(look, layer, spec).value}
          onSave={balance => { void save(layer, { colour_balance: balance }); }} /> : null;
      }
      case 'ranges': {
        const spec = specOf('colour_editor');
        return spec ? <ColourRanges key={`${layer}-ranges`} idPrefix={prefix} value={valueIn(look, layer, spec).value}
          onSave={ranges => { void save(layer, { colour_editor: ranges }); }} /> : null;
      }
      case 'curves': {
        const shown = CURVES.filter(entry => specOf(entry.id));
        if (shown.length === 0) return null;
        const spec = specOf(curve) ?? specOf(shown[0].id)!;
        const label = CURVES.find(entry => entry.id === spec.id)?.label ?? spec.id;
        return <div key={`${layer}-curves`} className="sk-card" role="group" aria-label="Curves">
          <span className="sk-item-title">Curves</span>
          <div className="sk-segmented" role="group" aria-label="Curve">
            {shown.map(entry => <button key={entry.id} type="button" data-control={entry.id} aria-pressed={entry.id === spec.id}
              onClick={() => setCurve(entry.id)}>{entry.label}</button>)}
          </div>
          <CurveEditor key={`${layer}-${spec.id}`} label={label} points={curveOf(valueIn(look, layer, spec).value)}
            onSave={points => { void save(layer, { [spec.id]: points }); }} />
        </div>;
      }
    }
  };

  return <div className="sk-card" aria-label={`Look ${look.name}`} role="region">
    <LookPreview look={look} />
    <div className="sk-card-choices">
      <QuietButton disabled={look.reference_photo_id === null} title={look.reference_photo_id === null ? 'Choose a reference photo first' : undefined}
        onClick={() => setMatching(true)}>{LOOKS_TEXTS.match}</QuietButton>
    </div>
    <MatchedState look={look} onFitAgain={() => setMatching(true)} />
    <p className="sk-dialog-note">{LOOKS_TEXTS.followNote}</p>
    <MatchDialog look={look} open={matching} onOpenChange={setMatching} />
    <Segmented<DevelopLayer> aria-label="Apply to" value={layer} onChange={setLayer}
      options={ADJUST_LAYERS.map(entry => ({ value: entry.id, label: entry.label }))} />
    {controls && LOOK_GROUPS.map(group => <div key={group.title} className="adjust-group" role="group" aria-label={group.title}>
      <span className="adjust-group-title">{group.title}</span>
      {group.title === 'Lens' && <p className="sk-dialog-note">{LOOKS_TEXTS.lens}</p>}
      {group.title === 'Detail' && subjectOrBackground && <p className="sk-dialog-note">{LOOKS_TEXTS.wholePhoto}</p>}
      {group.entries.map(entry)}
    </div>)}
  </div>;
}
