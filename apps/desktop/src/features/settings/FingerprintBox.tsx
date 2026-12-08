import { useEffect, useState } from 'react';
import { toast } from 'sonner';
import { Button } from '@/components/ui/button';
import { cameraFingerprintConfirm, cameraFingerprintReject } from '@/services/camera';
import { useWindowQuery, windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { reads } from '@/lib/query/reads';

/** The camera fingerprint to compare and confirm (P50/P51; P68: shared by Settings → Camera and the header's
 *  "Confirm the camera's fingerprint"). Shown while a fingerprint waits for confirmation, or when `needed`. */
export function FingerprintBox({ needed = false, changed: changedAtOpen = false, onDone }: { needed?: boolean; changed?: boolean; onDone?: () => void }) {
  const [fingerprint, setFingerprint] = useState<string | null>(null);
  const [changed, setChanged] = useState(changedAtOpen);
  const [needsAction, setNeedsAction] = useState(needed);
  // CR30 (QC2, QC3): the camera status key (the header's) and the waiting fingerprint's key, which the bridge reads
  // again at `camera_fingerprint_pending`; P68: a fingerprint reported before this box opened is shown too.
  const status = useWindowQuery(reads.cameraStatus()).data;
  const pending = useWindowQuery(reads.fingerprint()).data;
  useEffect(() => {
    if (status?.kind !== 'needs_action') return;
    if (status.reason === 'fingerprint_mismatch' || status.reason === 'fingerprint_unconfirmed') {
      setChanged(status.reason === 'fingerprint_mismatch');
      setNeedsAction(true);
    }
  }, [status]);
  useEffect(() => {
    if (!pending) return;
    setFingerprint(pending.fingerprint);
    setChanged(pending.replace);
    setNeedsAction(true);
  }, [pending]);
  const run = async (task: () => Promise<void>) => {
    try {
      await task();
      // QC7: the fingerprint was answered: none waits any more.
      windowClient().setQueryData(qk.fingerprint(), null);
      setFingerprint(null); setNeedsAction(false); onDone?.();
    } catch (error) {
      const e = error as { code?: string; message?: string };
      toast.error(e.code === 'fingerprint_changed' ? 'The camera shows a different fingerprint now. Compare the new one.' : e.message ?? String(error));
    }
  };
  if (!fingerprint && !needsAction) return null;
  return <div className="rounded border p-3"><h4>{changed ? 'Fingerprint changed' : 'Confirm camera fingerprint'}</h4><p>Compare with the camera: MENU › Network › Network Option › Access Authen. Info</p>
    {fingerprint ? <><code>{fingerprint}</code><div className="flex gap-2">
      <Button type="button" onClick={() => void run(() => cameraFingerprintConfirm(fingerprint))}>Confirm</Button>
      <Button type="button" variant="outline" onClick={() => void run(cameraFingerprintReject)}>Not mine</Button>
    </div></> : <p>The fingerprint will appear when the camera reports it.</p>}
  </div>;
}
