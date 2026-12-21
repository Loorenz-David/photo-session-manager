import { toast } from 'sonner';
import { reads, useWindowQuery } from '@/lib/query';
import { plateArmCancel } from '@/services/studio';
import { STUDIO_TEXTS, studioAnswered } from '@/features/settings/studio/useStudio';

/**
 * SC9 Task 6 (book `10L` SR17, `10M` MC-SR7 §1): while Take / Retake wide plate is armed in this session, the workspace
 * reads "Next shot is the wide plate…" with Cancel. The line goes when the arm ends (the exposure became the plate, it
 * expired, or it was cancelled): `studio_changed` reads the studio again.
 */
export function WidePlateLine({ sessionId }: { sessionId: number }) {
  const studio = useWindowQuery(reads.studio()).data;
  if (!studio?.armed || studio.armed_session_id !== sessionId) return null;
  return (
    <div className="wide-plate-line" role="status">
      <span>{STUDIO_TEXTS.armed}</span>
      <button type="button" className="wide-plate-cancel" onClick={() => {
        plateArmCancel().then(studioAnswered, error => toast.error(`Not cancelled: ${(error as Error)?.message ?? String(error)}`));
      }}>Cancel</button>
    </div>
  );
}
