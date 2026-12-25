import { Ruler } from 'lucide-react';
import { toast } from 'sonner';
import { Hint } from '@/components/ui/tooltip';
import { reads, useWindowQuery } from '@/lib/query';
import { measuringChanged } from '@/lib/query/bridge';
import { DIMENSIONS_TO_TAKE, stillNeeded } from '@/lib/measuring/words';
import { sessionSequenceBegin } from '@/services/measuring';
import { errorText } from '@/features/measuring/runAction';

/**
 * DS13 (book 10I rule 21, MC-MT20): "Dimensions to take" on the session's header while the Mac names required dimensions
 * still missing (`SessionViewResponse.dimensions_to_take`, derived by the Mac, never stored here). It goes by itself
 * when the session's view no longer names any. Pressing it starts New session's sequence again on Dimensions
 * (`session_sequence_begin` with `dimensions_to_take`); the popup follows the run it arms (`MeasuringHost`). Its
 * tooltip names what is missing.
 */
export function DimensionsToTake({ sessionId }: { sessionId: number }) {
  // The workspace reads and keeps the session's view; this only follows the kept one (no read of its own).
  const missing = useWindowQuery({ ...reads.sessionView(sessionId), enabled: false }).data?.dimensions_to_take ?? [];
  if (missing.length === 0) return null;
  const begin = () => {
    sessionSequenceBegin(sessionId, 'dimensions_to_take').then(
      sequence => measuringChanged(sequence.measuring),
      error => { toast.error(errorText(error)); },
    );
  };
  return <Hint text={stillNeeded(missing)}>
    <button type="button" className="pill pill-action dimensions-to-take" onClick={begin}>
      <Ruler aria-hidden /> {DIMENSIONS_TO_TAKE}
    </button>
  </Hint>;
}
