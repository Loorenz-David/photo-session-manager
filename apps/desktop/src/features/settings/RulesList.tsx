import { useEffect, useState } from 'react';
import { GripVertical, X } from 'lucide-react';
import { DndContext, KeyboardSensor, PointerSensor, closestCenter, useSensor, useSensors, type DragEndEvent } from '@dnd-kit/core';
import { SortableContext, sortableKeyboardCoordinates, useSortable, verticalListSortingStrategy } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import {
  templateRuleAdd, templateRuleConditionsSet, templateRuleDelete, templateRuleFields, templateRuleNameSet, templateRulesReorder,
  type Rule, type RuleField,
} from '@/services/templateRules';
import { RuleConditions } from './RuleConditions';
import { moved } from './TemplatesSection';

// CR9 RE3 (book 10G §11 rule 6): the type's property rules, under its cards. Every change is saved
// at once; the rules each write returns replace the list.

function DeleteRuleButton({ name, onDelete }: { name: string; onDelete: () => void }) {
  const [open, setOpen] = useState(false);
  return <Popover open={open} onOpenChange={setOpen}>
    <PopoverTrigger asChild>
      <button type="button" className="template-icon-button" aria-label={`Delete rule ${name}`}><X aria-hidden /></button>
    </PopoverTrigger>
    <PopoverContent align="end" className="w-64">
      <p>Delete the rule “{name}”?</p>
      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" size="sm" onClick={() => setOpen(false)}>Keep</Button>
        <Button type="button" size="sm" onClick={() => { setOpen(false); onDelete(); }}>Delete</Button>
      </div>
    </PopoverContent>
  </Popover>;
}

function RuleRow({ rule, index, selected, itemType, fields, onSelect, change }:
  { rule: Rule; index: number; selected: boolean; itemType: string; fields: RuleField[];
    onSelect: () => void; change: (op: () => Promise<Rule[]>) => void }) {
  const sortable = useSortable({ id: rule.id });
  const saveName = (value: string) => { if (value.trim() !== (rule.name ?? '')) change(() => templateRuleNameSet(rule.id, value)); };
  return <li ref={sortable.setNodeRef} className="rule-row flex flex-col gap-2" data-testid={`rule-row-${rule.id}`} data-selected={selected || undefined}
    style={{ transform: CSS.Translate.toString(sortable.transform), transition: sortable.transition }}>
    <div className="rule-row-heading flex items-center gap-2">
      <button type="button" className="template-drag-handle" aria-label={`Drag rule ${rule.display_name}`} {...sortable.attributes} {...sortable.listeners}><GripVertical aria-hidden /></button>
      <Input key={`${rule.id}-${rule.name ?? ''}`} className="rule-name h-8 w-48" aria-label={`Name of rule ${index + 1}`}
        placeholder={rule.display_name} defaultValue={rule.name ?? ''} maxLength={60}
        onBlur={event => saveName(event.target.value)}
        onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); if (event.key === 'Escape') { event.currentTarget.value = rule.name ?? ''; event.currentTarget.blur(); } }} />
      <button type="button" className="rule-sentence flex-1 rounded-md px-2 py-1 text-left text-sm aria-pressed:bg-[var(--color-surface)] aria-pressed:font-semibold" aria-pressed={selected} onClick={onSelect}>{rule.sentence}</button>
      <DeleteRuleButton name={rule.display_name} onDelete={() => change(() => templateRuleDelete(rule.id))} />
    </div>
    {selected && <RuleConditions key={rule.id} rule={rule} itemType={itemType} fields={fields}
      onSave={conditions => change(() => templateRuleConditionsSet(rule.id, conditions))} />}
  </li>;
}

export function RulesList({ templateId, itemType, rules, failed, selected, onSelect, onRules, change }:
  { templateId: number; itemType: string; rules: Rule[] | null; failed: boolean; selected: number | null;
    onSelect: (id: number | null) => void; onRules: (rules: Rule[]) => void;
    change: (op: () => Promise<Rule[]>) => Promise<Rule[] | null> }) {
  const [fields, setFields] = useState<RuleField[]>([]);
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );
  useEffect(() => {
    let live = true;
    void templateRuleFields(itemType).then(found => { if (live) setFields(found); }).catch(() => { if (live) setFields([]); });
    return () => { live = false; };
  }, [itemType]);
  const add = async () => {
    const before = new Set((rules ?? []).map(r => r.id));
    const next = await change(() => templateRuleAdd(templateId));
    const added = next?.find(r => !before.has(r.id)) ?? next?.[next.length - 1];
    if (added) onSelect(added.id);
  };
  const dragEnd = (event: DragEndEvent) => {
    if (!rules || !event.over) return;
    const ids = moved(rules.map(r => r.id), Number(event.active.id), Number(event.over.id));
    if (!ids) return;
    // Show the new order at once; the stored rules replace it when the write returns.
    onRules(ids.map(id => rules.find(r => r.id === id)!));
    void change(() => templateRulesReorder(templateId, ids));
  };

  return <section className="template-rules mt-6 flex flex-col items-start gap-2" aria-label="Rules">
    <h3>Rules</h3>
    <p className="health-detail">A rule changes the shots for items with given properties. Items that match no rule use the template above.</p>
    {failed && <p className="health-detail">Rules could not be read.</p>}
    {rules && rules.length > 0 && <DndContext id="template-rules" sensors={sensors} collisionDetection={closestCenter} onDragEnd={dragEnd}>
      <SortableContext items={rules.map(r => r.id)} strategy={verticalListSortingStrategy}>
        <ul className="rule-list flex w-full flex-col gap-3">
          {rules.map((rule, index) => <RuleRow key={rule.id} rule={rule} index={index} selected={rule.id === selected} itemType={itemType}
            fields={fields} onSelect={() => onSelect(rule.id === selected ? null : rule.id)} change={op => { void change(op); }} />)}
        </ul>
      </SortableContext>
    </DndContext>}
    {!failed && rules && <Button type="button" variant="outline" size="sm" onClick={() => void add()}>+ Rule</Button>}
  </section>;
}
