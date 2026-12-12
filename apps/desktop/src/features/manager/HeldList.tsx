import { ItemList } from '@/components/settings-kit';
import type { WorkSettings } from '@/services/work';
import { HELD, heldLine } from './texts';

/**
 * MG8 (book 09D §7, MC-MG12 §7): the completions Manager refused, on Settings → Manager: one line per completion with
 * why it waits. Nothing is shown when none waits. Any save of the page sends them again (the Mac does that; the list
 * only says so).
 */
export function HeldList({ held }: { held: WorkSettings['held'] }) {
  if (held.length === 0) return null;
  return <div className="mg-people">
    <ItemList title={HELD.section} selected={null} onSelect={() => undefined}
      rows={held.map((row, index) => ({ id: String(index), title: heldLine(row) }))} />
    <p className="mg-note">{HELD.footnote}</p>
  </div>;
}
