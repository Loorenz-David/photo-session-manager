import { useEffect, useState } from 'react';
import { ChevronDown, ChevronLeft, ChevronRight, GripVertical, X } from 'lucide-react';
import { DndContext, KeyboardSensor, PointerSensor, closestCenter, useSensor, useSensors, type DragEndEvent } from '@dnd-kit/core';
import { SortableContext, sortableKeyboardCoordinates, useSortable, verticalListSortingStrategy } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import {
  templateRuleAdd, templateRuleConditionUnitSet, templateRuleConditionsSet, templateRuleDelete, templateRuleNameSet, templateRulesReorder,
  type Rule, type RuleField,
} from '@/services/templateRules';
import { RuleConditions } from './RuleConditions';
import { moved, type WriteOptions } from './TemplatesSection';
import { freshRead, reads } from '@/lib/query';

// CR10 RE5 (book 10G §12 rules 1–2): the set bar above the cards. The Original first, then the
// template's sets (code: rules) in priority order; the open set's name, conditions and delete are
// edited here. Every write is saved at once and the sets it returns replace the list.

const ORIGINAL_SENTENCE = 'Used when no set matches';

/** How many shots a set changes (changed, added or left out), as the bar says it. */
export function changeCount(set: Rule): string {
  const n = set.shots.filter(s => s.mark !== 'template').length;
  if (n === 0) return 'No changes';
  return n === 1 ? '1 shot changed' : `${n} shots changed`;
}

function DeleteSetButton({ name, onDelete }: { name: string; onDelete: () => void }) {
  const [open, setOpen] = useState(false);
  return <Popover open={open} onOpenChange={setOpen}>
    <PopoverTrigger asChild>
      <button type="button" className="template-icon-button" aria-label={`Delete set ${name}`}><X aria-hidden /></button>
    </PopoverTrigger>
    <PopoverContent align="end" className="w-64">
      <p>Delete the set “{name}”?</p>
      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" size="sm" onClick={() => setOpen(false)}>Keep</Button>
        <Button type="button" size="sm" onClick={() => { setOpen(false); onDelete(); }}>Delete</Button>
      </div>
    </PopoverContent>
  </Popover>;
}

/** One row of the list: a button that opens the set (its name, sentence and count), and for a set a drag handle. */
function SetRow({ set, current, onOpen }: { set: Rule; current: boolean; onOpen: () => void }) {
  const sortable = useSortable({ id: set.id });
  return <li ref={sortable.setNodeRef} className="set-row" data-testid={`set-row-${set.id}`}
    style={{ transform: CSS.Translate.toString(sortable.transform), transition: sortable.transition }}>
    <button type="button" className="template-drag-handle" aria-label={`Drag set ${set.display_name}`} {...sortable.attributes} {...sortable.listeners}><GripVertical aria-hidden /></button>
    <button type="button" className="set-row-open" aria-label={set.display_name} aria-current={current || undefined} onClick={onOpen}>
      <span className="set-name">{set.display_name}</span>
      <span className="set-sentence">{set.sentence}</span>
      <span className="set-count">{changeCount(set)}</span>
    </button>
  </li>;
}

/**
 * CR22: every write goes through `change`, the template's lane (`TemplatesSection`): one at a time, the answer becoming
 * the stored sets; the new priority is shown at once (predicted) while its write waits.
 */
export function SetBar({ templateId, itemType, sets, failed, open, onOpen, change }:
  { templateId: number; itemType: string; sets: Rule[] | null; failed: boolean; open: number | null;
    onOpen: (id: number | null) => void;
    change: (op: (requestId: string) => Promise<Rule[]>, options?: WriteOptions<Rule[]>) => Promise<Rule[] | null> }) {
  const [fields, setFields] = useState<RuleField[]>([]);
  const [fieldsFailed, setFieldsFailed] = useState(false);
  const [listOpen, setListOpen] = useState(false);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );
  useEffect(() => {
    let live = true;
    setFieldsFailed(false);
    // CR30: through the window's client (`qk.ruleFields(type)`), fresh at each type (the shop's fields may change).
    void freshRead(reads.ruleFields(itemType)).then(found => { if (live) setFields(found); })
      .catch(() => { if (live) { setFields([]); setFieldsFailed(true); } });
    return () => { live = false; };
  }, [itemType]);

  const list = sets ?? [];
  const current = list.find(s => s.id === open) ?? null;
  // Previous / next step through the Original, then the sets in priority order; they stop at the ends.
  const steps: (number | null)[] = [null, ...list.map(s => s.id)];
  const at = Math.max(0, steps.indexOf(current?.id ?? null));
  const choose = (id: number | null) => { onOpen(id); setListOpen(false); };
  const add = async () => {
    const before = new Set(list.map(s => s.id));
    const next = await change(() => templateRuleAdd(templateId));
    const added = next?.find(s => !before.has(s.id)) ?? next?.[next.length - 1];
    if (added) onOpen(added.id);
  };
  const dragEnd = (event: DragEndEvent) => {
    if (!sets || !event.over) return;
    const ids = moved(sets.map(s => s.id), Number(event.active.id), Number(event.over.id));
    if (!ids) return;
    // Shown at once; the stored sets replace it when the write is answered.
    void change(() => templateRulesReorder(templateId, ids), {
      key: 'sets-order',
      predict: stored => [...ids.flatMap(id => stored.filter(s => s.id === id)), ...stored.filter(s => !ids.includes(s.id))],
    });
  };
  const saveName = (set: Rule, value: string) => { if (value.trim() !== (set.name ?? '')) void change(() => templateRuleNameSet(set.id, value)); };

  return <section className="set-bar" aria-label="Set bar" data-open-set={current ? current.id : 'original'}>
    <div className="set-bar-row">
      <Button type="button" variant="outline" size="sm" aria-label="Previous set" disabled={at === 0} onClick={() => onOpen(steps[at - 1] ?? null)}><ChevronLeft aria-hidden /></Button>
      <div className="set-current" data-testid="set-current">
        <span className="set-name">{current ? current.display_name : 'Original'}</span>
        <span className="set-sentence">{current ? current.sentence : ORIGINAL_SENTENCE}</span>
        {current && <span className="set-count">{changeCount(current)}</span>}
      </div>
      <Button type="button" variant="outline" size="sm" aria-label="Next set" disabled={at >= steps.length - 1} onClick={() => onOpen(steps[at + 1] ?? null)}><ChevronRight aria-hidden /></Button>
      <Popover open={listOpen} onOpenChange={setListOpen}>
        <PopoverTrigger asChild>
          <Button type="button" variant="outline" size="sm">Choose set <ChevronDown aria-hidden /></Button>
        </PopoverTrigger>
        <PopoverContent align="start" className="set-list-popover w-96">
          <ul className="set-list" aria-label="Sets">
            <li className="set-row" data-testid="set-row-original">
              <span className="set-row-spacer" aria-hidden />
              <button type="button" className="set-row-open" aria-label="Original" aria-current={current === null || undefined} onClick={() => choose(null)}>
                <span className="set-name">Original</span>
                <span className="set-sentence">{ORIGINAL_SENTENCE}</span>
              </button>
            </li>
            {list.length > 0 && <DndContext id="template-sets" sensors={sensors} collisionDetection={closestCenter} onDragEnd={dragEnd}>
              <SortableContext items={list.map(s => s.id)} strategy={verticalListSortingStrategy}>
                {list.map(set => <SetRow key={set.id} set={set} current={set.id === current?.id} onOpen={() => choose(set.id)} />)}
              </SortableContext>
            </DndContext>}
          </ul>
        </PopoverContent>
      </Popover>
      {!failed && sets && <Button type="button" variant="outline" size="sm" onClick={() => void add()}>+ Set</Button>}
    </div>
    {failed && <p className="health-detail">Sets could not be read.</p>}
    {current
      ? <div className="set-panel">
        <div className="set-panel-heading">
          <Input key={`${current.id}-${current.name ?? ''}`} className="set-name-input h-8 w-56" aria-label="Name of set"
            placeholder={current.display_name} defaultValue={current.name ?? ''} maxLength={60}
            onBlur={event => saveName(current, event.target.value)}
            onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); if (event.key === 'Escape') { event.currentTarget.value = current.name ?? ''; event.currentTarget.blur(); } }} />
          <DeleteSetButton name={current.display_name} onDelete={() => void change(() => templateRuleDelete(current.id))} />
        </div>
        <RuleConditions key={current.id} rule={current} itemType={itemType} fields={fields} fieldsFailed={fieldsFailed}
          onSave={conditions => void change(() => templateRuleConditionsSet(current.id, conditions))}
          onUnit={(index, condition, fromUnit) => void change(() => templateRuleConditionUnitSet(current.id, index, condition, fromUnit))} />
      </div>
      : <p className="health-detail">A set changes the shots for items with given properties. Items that match no set use the Original.</p>}
  </section>;
}
