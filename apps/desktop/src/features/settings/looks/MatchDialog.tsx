import { useEffect, useState } from 'react';
import { Dialog, PrimaryButton, QuietButton } from '@/components/settings-kit';
import { lookMatch, type LookView } from '@/services/looks';
import { LOOKS_TEXTS, lookAnswered, pickApprovedPicture } from './useLooks';

/** A refusal's code (`ServiceError.code`), when it has one. */
function codeOf(error: unknown): string | null {
  const code = (error as { code?: unknown } | null)?.code;
  return typeof code === 'string' ? code : null;
}

/**
 * NE11 Task 4 (10K MC-ND7; `10M` MC-ND17 §1): **Match to an approved photo…**. The person chooses an approved picture
 * of the look's reference photo (an export they liked); `lookMatch` fits the look to it and the dialog closes. A picture
 * of another photo is refused (`not_same_photo`): the dialog says "This picture is not of the same photo" and stays
 * open, so another picture can be chosen.
 */
export function MatchDialog({ look, open, onOpenChange }: { look: LookView; open: boolean; onOpenChange: (open: boolean) => void }) {
  const [refusal, setRefusal] = useState<string | null>(null);
  const [working, setWorking] = useState(false);
  useEffect(() => { if (open) setRefusal(null); }, [open]);
  const choose = async () => {
    setRefusal(null);
    let path: string | null;
    try { path = await pickApprovedPicture(); } catch (error) { setRefusal((error as Error).message); return; }
    if (path === null) return;
    setWorking(true);
    try {
      const answer = await lookMatch(look.id, path);
      lookAnswered(answer);
      onOpenChange(false);
    } catch (error) {
      setRefusal(codeOf(error) === 'not_same_photo' ? LOOKS_TEXTS.notSamePhoto : (error as Error).message);
    } finally {
      setWorking(false);
    }
  };
  return <Dialog open={open} onOpenChange={onOpenChange} title="Match to an approved photo"
    footer={<>
      <QuietButton onClick={() => onOpenChange(false)}>Cancel</QuietButton>
      <PrimaryButton disabled={working} onClick={() => { void choose(); }}>Choose picture…</PrimaryButton>
    </>}>
    <p className="sk-dialog-note">
      Choose an export of this look's reference photo that you approved (from Capture One, for example). The look is
      fitted so the reference photo comes out like it.
    </p>
    {refusal && <p role="alert" className="sk-page-alert">{refusal}</p>}
  </Dialog>;
}
