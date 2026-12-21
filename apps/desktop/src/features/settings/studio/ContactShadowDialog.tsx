import { useState } from 'react';
import { Dialog, PrimaryButton, QuietButton } from '@/components/settings-kit';
import { contactShadowCalibrate, type StudioView } from '@/services/studio';
import { SessionPhotos } from './RollerKindDialog';
import { STUDIO_TEXTS, refusalText, studioAnswered } from './useStudio';

/** MC-SR5: the contact shadow is fitted from three or more shots. */
const LEAST = 3;

/**
 * SC8 Task 4 (book `10L` MC-SR5 "Calibrate contact shadow"): choose three or more photos of the open session (pieces on
 * the floor without rollers); the confirm stays disabled with "Choose at least three" until then, and sends
 * `contactShadowCalibrate(ids)` in the order chosen. A refusal's sentence is shown here.
 */
export function ContactShadowDialog({ open, onOpenChange, onDone }: { open: boolean; onOpenChange: (open: boolean) => void; onDone: (view: StudioView) => void }) {
  const [chosen, setChosen] = useState<number[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const enough = chosen.length >= LEAST;
  const confirm = () => {
    setBusy(true);
    setError(null);
    contactShadowCalibrate(chosen).then(view => { studioAnswered(view); onDone(view); onOpenChange(false); }, cause => { setError(refusalText(cause)); })
      .finally(() => setBusy(false));
  };
  return <Dialog open={open} onOpenChange={onOpenChange} title={STUDIO_TEXTS.shadowTitle}
    footer={<>
      {!enough && <span className="sk-dialog-note">{STUDIO_TEXTS.atLeastThree}</span>}
      <QuietButton onClick={() => onOpenChange(false)}>{STUDIO_TEXTS.cancel}</QuietButton>
      <PrimaryButton onClick={confirm} disabled={!enough || busy}>Calibrate</PrimaryButton>
    </>}>
    <p className="sk-dialog-note">{STUDIO_TEXTS.chooseShadowShots}</p>
    <SessionPhotos chosen={chosen} onToggle={id => setChosen(list => (list.includes(id) ? list.filter(other => other !== id) : [...list, id]))} />
    {error && <p className="sk-dialog-note" role="alert">{error}</p>}
  </Dialog>;
}
