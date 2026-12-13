import { Ruler } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Hint } from '@/components/ui/tooltip';
import { reads, useWindowQuery } from '@/lib/query';
import { MEASURE, MEASURE_ARIA, noGuide } from '@/lib/measuring/words';
import { measuringOpen } from '@/services/measuring';
import { runAction } from './runAction';

/**
 * MT2·U1 (book 10I §What the photographer gets item 2, MC-MT6; `master_plan_tape.md` §6): the tape button of the product
 * form's header and of the Dimensions strip's heading. It opens the measuring popup for the session's item (the Mac
 * view attaches; a run is armed or joined); a refusal is a toast and no popup. An item type with no guide keeps the
 * button usable (Properties are still useful) and says so in its tooltip.
 */
export function TapeButton({ sessionId, itemType, className }: { sessionId: number; itemType: string; className?: string }) {
  const type = itemType.trim();
  const guide = useWindowQuery({ ...reads.dimensionGuide(type), enabled: type !== '' });
  const missing = type === '' || (guide.data !== undefined && guide.data.dimensions.length === 0);
  return <Hint text={missing ? noGuide(type) : MEASURE_ARIA}>
    <Button type="button" variant="ghost" size="sm" className={className} aria-label={MEASURE_ARIA}
      onClick={() => { void runAction(() => measuringOpen(sessionId)); }}>
      <Ruler aria-hidden="true" /> {MEASURE}
    </Button>
  </Hint>;
}
