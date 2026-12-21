import { useState } from 'react';
import { toast } from 'sonner';
import { Dialog, FormGrid, PrimaryButton, QuietButton, Switch } from '@/components/settings-kit';
import { Input } from '@/components/ui/input';
import { referenceWhiteMeasure, studioSetEvenBackground, studioSetReferenceWhite, type StudioView } from '@/services/studio';
import { STUDIO_TEXTS, hexToLinear, linearToHex, refusalText, studioAnswered } from './useStudio';

/** Set…: the reference white typed as a screen colour ("#F2F1EE"), sent as the linear RGB the set keeps. */
function SetWhiteDialog({ open, onOpenChange, current }: { open: boolean; onOpenChange: (open: boolean) => void; current: string }) {
  const [text, setText] = useState(current);
  const [error, setError] = useState<string | null>(null);
  const value = hexToLinear(text);
  const save = () => {
    if (!value) { setError(STUDIO_TEXTS.whiteInvalid); return; }
    studioSetReferenceWhite(value).then(view => { studioAnswered(view); onOpenChange(false); }, cause => { setError(refusalText(cause)); });
  };
  return <Dialog open={open} onOpenChange={onOpenChange} title={STUDIO_TEXTS.setWhiteTitle}
    footer={<>
      <QuietButton onClick={() => onOpenChange(false)}>{STUDIO_TEXTS.cancel}</QuietButton>
      <PrimaryButton onClick={save}>{STUDIO_TEXTS.save}</PrimaryButton>
    </>}>
    <FormGrid rows={[{ label: STUDIO_TEXTS.whiteField, id: 'reference-white-value', control: <Input id="reference-white-value" value={text} maxLength={7}
      onChange={event => { setText(event.target.value); setError(null); }} /> }]} />
    <span className="sk-dialog-note">{STUDIO_TEXTS.whiteHint}</span>
    {error && <p className="sk-dialog-note" role="alert">{error}</p>}
  </Dialog>;
}

/**
 * SC8 Task 5 (book `10L` SR14, MC-SR5, N14): **Even background**, the set's remembered switch
 * (`studioSetEvenBackground`), with its note; the reference white as a swatch, **Measure from the wide plate**
 * (`referenceWhiteMeasure`; disabled while the set has no wide plate) and **Set…** (a colour value).
 */
export function EveningCard({ studio }: { studio: StudioView }) {
  const [setting, setSetting] = useState(false);
  const hasPlate = studio.wide_plate.state === 'present';
  const white = linearToHex(studio.set.reference_white);
  const write = (op: () => Promise<StudioView>) => { op().then(studioAnswered, cause => { toast.error(refusalText(cause)); }); };
  return <section className="sk-card" aria-label={STUDIO_TEXTS.background}>
    <span className="sk-item-list-title">{STUDIO_TEXTS.background}</span>
    <Switch label={STUDIO_TEXTS.evenBackground} checked={studio.set.even_background} onChange={on => write(() => studioSetEvenBackground(on))} />
    <span className="sk-dialog-note">{STUDIO_TEXTS.evenNote}</span>
    <span style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
      <span className="sk-item-title">{STUDIO_TEXTS.referenceWhite}</span>
      <span aria-label={`Reference white ${white}`} role="img"
        style={{ width: 20, height: 20, borderRadius: 4, border: '1px solid var(--sk-line, rgba(32,30,29,.22))', background: white, display: 'inline-block' }} />
      <span className="sk-item-sub">{white}</span>
      <QuietButton onClick={() => write(referenceWhiteMeasure)} disabled={!hasPlate}>{STUDIO_TEXTS.measure}</QuietButton>
      <QuietButton onClick={() => setSetting(true)}>{STUDIO_TEXTS.setWhite}</QuietButton>
    </span>
    {setting && <SetWhiteDialog open onOpenChange={setSetting} current={white} />}
  </section>;
}
