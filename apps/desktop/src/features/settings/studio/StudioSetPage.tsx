import { useEffect, useState } from 'react';
import { toast } from 'sonner';
import { Disclosure, FormGrid, PageHeader, QuietButton } from '@/components/settings-kit';
import { Input } from '@/components/ui/input';
import { qk, reads, useWindowQuery, writeAnswer } from '@/lib/query';
import { saveSettings, type Settings } from '@/services/settings';
import { EveningCard } from './EveningCard';
import { MethodsCard } from './MethodsCard';
import { RollerKindsCard } from './RollerKindsCard';
import { WidePlateCard } from './WidePlateCard';
import { STUDIO_TEXTS, refusalText, useStudio } from './useStudio';

/** Master plan §4.7 (MC-SR8 §2; the surround limit a first value): what "Reset to defaults" saves. */
export const STUDIO_DEFAULTS = {
  registration: { min_features: 40, min_inliers: 40, min_inlier_ratio: 0.5, max_rms_px: 1.0, reproj_px: 2.0, iterations: 2000 },
  surround: { max_texture: 0.015 },
};

type Block = 'registration' | 'surround';
/** `whole`: an integer above 0; `ratio`: above 0, at most 1; `number`: any finite number above 0. */
type Kind = 'whole' | 'ratio' | 'number';

/** The Advanced fields, in plain words (SC8 delegated choice), each with the setting it saves. */
const ADVANCED_FIELDS: { block: Block; key: string; label: string; kind: Kind }[] = [
  { block: 'registration', key: 'max_rms_px', label: 'Largest alignment error (px)', kind: 'number' },
  { block: 'registration', key: 'reproj_px', label: 'Match tolerance (px)', kind: 'number' },
  { block: 'registration', key: 'min_features', label: 'Fewest details to align on', kind: 'whole' },
  { block: 'registration', key: 'min_inliers', label: 'Fewest matching details', kind: 'whole' },
  { block: 'registration', key: 'min_inlier_ratio', label: 'Smallest share of matches that agree (0–1)', kind: 'ratio' },
  { block: 'registration', key: 'iterations', label: 'Alignment attempts', kind: 'whole' },
  { block: 'surround', key: 'max_texture', label: 'Floor texture limit', kind: 'number' },
];

/** The typed value as the setting takes it, or the sentence that refuses it. */
function parsed(text: string, kind: Kind): { value: number } | { error: string } {
  const value = Number(text.trim().replace(',', '.'));
  if (text.trim() === '' || !Number.isFinite(value) || value <= 0) {
    return { error: kind === 'whole' ? STUDIO_TEXTS.wholeInvalid : kind === 'ratio' ? STUDIO_TEXTS.ratioInvalid : STUDIO_TEXTS.numberInvalid };
  }
  if (kind === 'whole' && !Number.isInteger(value)) return { error: STUDIO_TEXTS.wholeInvalid };
  if (kind === 'ratio' && value > 1) return { error: STUDIO_TEXTS.ratioInvalid };
  return { value };
}

function save(patch: NonNullable<Parameters<typeof saveSettings>[0]['studio']>) {
  return saveSettings({ studio: patch }).then(saved => { writeAnswer(qk.settings(), saved); return saved; });
}

/** One Advanced number field: saved when left (or on Enter) if it changed and is valid; a wrong value is not sent. */
function AdvancedField({ id, field, stored }: { id: string; field: (typeof ADVANCED_FIELDS)[number]; stored: number | null }) {
  const [text, setText] = useState(stored === null ? '' : String(stored));
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { setText(stored === null ? '' : String(stored)); setError(null); }, [stored]);
  const commit = () => {
    const result = parsed(text, field.kind);
    if ('error' in result) { setError(result.error); return; }
    if (result.value === stored) return;
    save({ [field.block]: { [field.key]: result.value } }).catch(cause => { setError(refusalText(cause)); });
  };
  return <span style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
    <Input id={id} inputMode="decimal" value={text} aria-invalid={error !== null || undefined}
      onChange={event => { setText(event.target.value); setError(null); }}
      onBlur={commit} onKeyDown={event => { if (event.key === 'Enter') commit(); }} />
    {error && <span className="sk-dialog-note" role="alert">{error}</span>}
  </span>;
}

/**
 * SC8 Task 7 (MC-SR8 §2; master plan §4.7; `10L` §White studio, day 1): **Advanced**, folded — the registration
 * thresholds (`studio.registration.*`) and the surrounding-floor texture limit (`studio.surround.max_texture`), each a
 * number field saved through `settingsSet`, and **Reset to defaults** (the values of master plan §4.7).
 */
export function StudioAdvanced({ studio }: { studio: NonNullable<Settings['studio']> }) {
  const stored = (block: Block, key: string) => (studio[block] as Record<string, number | null>)[key] ?? null;
  return <Disclosure label={STUDIO_TEXTS.advanced}>
    <span className="sk-dialog-note">{STUDIO_TEXTS.advancedNote}</span>
    <FormGrid rows={ADVANCED_FIELDS.map(field => {
      const id = `studio-${field.block}-${field.key}`;
      return { label: field.label, id, control: <AdvancedField id={id} field={field} stored={stored(field.block, field.key)} /> };
    })} />
    <QuietButton onClick={() => { save(STUDIO_DEFAULTS).catch(cause => { toast.error(refusalText(cause)); }); }}>{STUDIO_TEXTS.resetDefaults}</QuietButton>
  </Disclosure>;
}

/**
 * SC8 (book `10L` §Design "Settings › Studio set", SR17; `08E` kit rules): where the studio is set up, once — the set's
 * wide plate and its outline, the roller kinds and their calibration, the removal methods with the contact shadow, and
 * the Background card (Even background, the reference white); Advanced (folded) holds the first-day tuning values.
 * Every card reads the one studio answer (`qk.studio()`); Advanced reads the settings (`qk.settings()`).
 */
export function StudioSetPage() {
  const { studio, error, sessionId } = useStudio();
  const settings = useWindowQuery(reads.settings()).data;
  return <div className="sk-page">
    <PageHeader title={STUDIO_TEXTS.page} />
    <div className="sk-page-body">
      <p className="sk-page-lead">{STUDIO_TEXTS.lead}</p>
      {error && !studio && <p className="sk-page-alert" role="alert">{refusalText(error)}</p>}
      {studio && <>
        <WidePlateCard studio={studio} sessionId={sessionId} />
        <RollerKindsCard kinds={studio.roller_kinds} />
        <MethodsCard methods={studio.set.methods} contactShadow={studio.contact_shadow} />
        <EveningCard studio={studio} />
      </>}
      {settings?.studio && <StudioAdvanced studio={settings.studio} />}
    </div>
  </div>;
}
