import { useState } from 'react';
import { ChevronDown, ChevronLeft, ChevronRight } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import type { Rule } from '@/services/templateRules';

// IC2 GS.9 (book 08D §16 item 6, 10G §12 rule 2): the set bar of Settings → Dimensions. The Original first, then the
// template's sets in priority order, stepped with previous / next or chosen from the list, as in Shooting templates.
// Read-only: sets are made, named, ordered and deleted in Shooting templates.

const ORIGINAL_SENTENCE = 'Used when no set matches';

export function GuideSetBar({ sets, open, onOpen, onOpenTemplates }: {
  sets: readonly Rule[];
  /** The open set's id; `null` is the Original. */
  open: number | null;
  onOpen: (id: number | null) => void;
  onOpenTemplates?: () => void;
}) {
  const [listOpen, setListOpen] = useState(false);
  const current = sets.find(s => s.id === open) ?? null;
  const steps: (number | null)[] = [null, ...sets.map(s => s.id)];
  const at = Math.max(0, steps.indexOf(current?.id ?? null));
  const choose = (id: number | null) => { setListOpen(false); onOpen(id); };

  return <section className="set-bar" aria-label="Guide sets" data-open-set={current ? current.id : 'original'}>
    <div className="set-bar-row">
      <Button type="button" variant="outline" size="sm" aria-label="Previous set" disabled={at === 0} onClick={() => onOpen(steps[at - 1] ?? null)}><ChevronLeft aria-hidden /></Button>
      <div className="set-current" data-testid="guide-set-current">
        <span className="set-name">{current ? current.display_name : 'Original'}</span>
        <span className="set-sentence">{current ? current.sentence : ORIGINAL_SENTENCE}</span>
      </div>
      <Button type="button" variant="outline" size="sm" aria-label="Next set" disabled={at >= steps.length - 1} onClick={() => onOpen(steps[at + 1] ?? null)}><ChevronRight aria-hidden /></Button>
      <Popover open={listOpen} onOpenChange={setListOpen}>
        <PopoverTrigger asChild>
          <Button type="button" variant="outline" size="sm">Choose set <ChevronDown aria-hidden /></Button>
        </PopoverTrigger>
        <PopoverContent align="start" className="set-list-popover w-96">
          <ul className="set-list" aria-label="Sets">
            {[null, ...sets].map(set => <li key={set?.id ?? 'original'} className="set-row">
              <button type="button" className="set-row-open" aria-label={set ? set.display_name : 'Original'}
                aria-current={(set?.id ?? null) === (current?.id ?? null) || undefined} onClick={() => choose(set?.id ?? null)}>
                <span className="set-name">{set ? set.display_name : 'Original'}</span>
                <span className="set-sentence">{set ? set.sentence : ORIGINAL_SENTENCE}</span>
              </button>
            </li>)}
          </ul>
        </PopoverContent>
      </Popover>
    </div>
    {current
      ? <p className="guide-set-note" role="note" data-testid="guide-set-note">
        Editing set <b>{current.display_name}</b>: changes apply only to {current.sentence} ·{' '}
        <button type="button" className="guide-link" onClick={() => onOpen(null)}>Original</button>
      </p>
      : <p className="health-detail">The Original is the guide of every item that matches no set.</p>}
    <p className="health-detail">Sets are made in Shooting templates.{onOpenTemplates && <>{' '}
      <button type="button" className="guide-link" onClick={onOpenTemplates}>Shooting templates</button></>}</p>
  </section>;
}
