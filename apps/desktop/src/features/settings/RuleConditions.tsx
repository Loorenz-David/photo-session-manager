import { useEffect, useState, type ReactNode } from 'react';
import { X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { ChoiceSelect } from '@/components/ui/select';
import type { ConditionInput, Rule, RuleCondition, RuleField, RuleTest } from '@/services/templateRules';

// CR9 RE3 (book 10G §11 rule 6): a rule's conditions, each three pickers in a row —
// property → condition → value. Every pick, tick and chip saves the whole list; a number once it parses.

const TEST_LABELS: Record<RuleTest, string> = {
  any_of: 'is any of', yes: 'is yes', no: 'is no', is: 'is', at_least: 'at least', at_most: 'at most', between: 'between',
};
const NUMBER_KINDS = ['integer', 'decimal', 'rating', 'dimension', 'weight'];
const MEASURE_KINDS = ['dimension', 'weight'];

/** PR1: the tests a property kind can take, the first being the one a new condition starts with. */
export function testsOf(kind: string): RuleTest[] {
  if (kind === 'boolean') return ['yes', 'no'];
  if (NUMBER_KINDS.includes(kind)) return ['is', 'at_least', 'at_most', 'between'];
  return ['any_of'];
}
const isNumber = (text: string) => /^-?\d+(\.\d+)?$/.test(text.trim());
const input = (c: Pick<RuleCondition, 'key' | 'test' | 'values' | 'unit'>): ConditionInput =>
  ({ key: c.key, test: c.test as RuleTest, values: c.values, unit: c.unit ?? null });

/** Whether the values are enough for the test (PR4's count; numbers must parse). */
function complete(test: RuleTest, values: string[]): boolean {
  if (test === 'yes' || test === 'no') return true;
  if (test === 'any_of') return values.length > 0;
  const needed = test === 'between' ? 2 : 1;
  return values.length === needed && values.every(isNumber);
}

type Draft = { test: RuleTest; values: string[] };

function ConditionRow({ index, condition, itemType, fields, onSave, onRemove }:
  { index: number; condition: RuleCondition; itemType: string; fields: RuleField[];
    onSave: (next: ConditionInput) => void; onRemove: () => void }) {
  const k = index + 1;
  const field = fields.find(f => f.key === condition.key);
  const kind = condition.state === 'unavailable' ? condition.kind : field?.kind ?? condition.kind;
  const [draft, setDraft] = useState<Draft>({ test: condition.test as RuleTest, values: condition.values });
  const [typed, setTyped] = useState('');
  useEffect(() => { setDraft({ test: condition.test as RuleTest, values: condition.values }); },
    [condition.test, condition.values]);
  const unit = condition.unit ?? field?.units[0]?.code ?? null;
  const unitShort = unit ? field?.units.find(u => u.code === unit)?.short ?? unit : null;
  const save = (next: Draft) => {
    setDraft(next);
    // Ticks and chips always save, even down to no value (RE1 stores it incomplete); numbers wait until they parse.
    if (next.test === 'any_of' || complete(next.test, next.values)) onSave({ key: condition.key, test: next.test, values: next.values, unit: MEASURE_KINDS.includes(kind) ? unit : null });
  };
  const properties = fields.map(f => ({ value: f.key, label: f.label }));
  if (!field) properties.push({ value: condition.key, label: condition.label });
  const tests = testsOf(kind).map(test => ({ value: test, label: TEST_LABELS[test] }));
  const incomplete = condition.state === 'incomplete' || !complete(draft.test, draft.values);

  const changeTest = (value: string) => {
    const test = value as RuleTest;
    const values = test === 'yes' || test === 'no' ? [] : test === 'between' ? [draft.values[0] ?? '', draft.values[1] ?? ''] : draft.values.slice(0, 1);
    save({ test, values });
  };
  const numberField = (position: number, label: string) => <Input className="rule-condition-number h-8 w-20" aria-label={label} inputMode="decimal"
    value={draft.values[position] ?? ''}
    onChange={event => { const values = draft.values.slice(); values[position] = event.target.value; setDraft({ ...draft, values }); }}
    onBlur={() => save({ ...draft, values: draft.values.map(v => v.trim()) })}
    onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} />;
  const addTyped = () => {
    const text = typed.trim();
    setTyped('');
    if (text && !draft.values.includes(text)) save({ ...draft, values: [...draft.values, text] });
  };

  let value: ReactNode = null;
  if (draft.test === 'any_of' && (kind === 'choice' || kind === 'multi_choice')) {
    const options = [...(field?.choices ?? []), ...draft.values.filter(v => !(field?.choices ?? []).includes(v))];
    value = <div className="rule-condition-options flex flex-wrap items-center gap-3" role="group" aria-label={`Value of condition ${k}`}>
      {options.map(option => {
        const stale = !(field?.choices ?? []).includes(option);
        const label = stale ? `${option} (no longer an option)` : option;
        return <label key={option} className="rule-condition-option flex items-center gap-1 text-sm">
          <Checkbox aria-label={label} checked={draft.values.includes(option)}
            onCheckedChange={checked => save({ ...draft, values: checked === true ? [...draft.values, option] : draft.values.filter(v => v !== option) })} />
          {label}
        </label>;
      })}
    </div>;
  } else if (draft.test === 'any_of') {
    value = <div className="rule-condition-chips flex flex-wrap items-center gap-2">
      {draft.values.map(text => <span key={text} className="rule-condition-chip inline-flex items-center gap-1 rounded-md border px-2 text-sm">{text}
        <button type="button" aria-label={`Remove ${text}`} onClick={() => save({ ...draft, values: draft.values.filter(v => v !== text) })}><X aria-hidden /></button>
      </span>)}
      <Input aria-label={`Value of condition ${k}`} value={typed} onChange={event => setTyped(event.target.value)}
        onBlur={addTyped} onKeyDown={event => { if (event.key === 'Enter') { event.preventDefault(); addTyped(); } }} />
    </div>;
  } else if (draft.test === 'between') {
    value = <div className="rule-condition-numbers flex items-center gap-2">{numberField(0, 'From')}<span aria-hidden>–</span>{numberField(1, 'To')}
      {unitShort && <span className="rule-condition-unit text-sm">{unitShort}</span>}</div>;
  } else if (draft.test !== 'yes' && draft.test !== 'no') {
    value = <div className="rule-condition-numbers flex items-center gap-2">{numberField(0, `Value of condition ${k}`)}
      {unitShort && <span className="rule-condition-unit text-sm">{unitShort}</span>}</div>;
  }

  return <li className="rule-condition" data-testid={`rule-condition-${k}`}>
    <div className="rule-condition-pickers flex flex-wrap items-center gap-2">
      <ChoiceSelect aria-label={`Property of condition ${k}`} value={condition.key} choices={properties}
        onValueChange={key => {
          const next = fields.find(f => f.key === key);
          if (!next || key === condition.key) return;
          onSave({ key, test: testsOf(next.kind)[0], values: [], unit: MEASURE_KINDS.includes(next.kind) ? next.units[0]?.code ?? null : null });
        }} />
      <ChoiceSelect aria-label={`Condition ${k}`} value={draft.test} choices={tests} onValueChange={changeTest} />
      {value}
      <button type="button" className="template-icon-button" aria-label={`Remove condition ${k}`} onClick={onRemove}><X aria-hidden /></button>
    </div>
    {condition.state === 'unavailable'
      ? <p className="health-detail">No longer in the {itemType} form</p>
      : incomplete && <p className="health-detail">Pick a value</p>}
  </li>;
}

/** A row added with "+ condition": only its property picker until a property is chosen (then it is saved). */
function NewConditionRow({ index, fields, onChoose, onRemove }:
  { index: number; fields: RuleField[]; onChoose: (field: RuleField) => void; onRemove: () => void }) {
  const k = index + 1;
  return <li className="rule-condition" data-testid={`rule-condition-${k}`}>
    <div className="rule-condition-pickers flex flex-wrap items-center gap-2">
      <ChoiceSelect aria-label={`Property of condition ${k}`} value="" choices={fields.map(f => ({ value: f.key, label: f.label }))}
        placeholder="Property" onValueChange={key => { const field = fields.find(f => f.key === key); if (field) onChoose(field); }} />
      <button type="button" className="template-icon-button" aria-label={`Remove condition ${k}`} onClick={onRemove}><X aria-hidden /></button>
    </div>
  </li>;
}

export function RuleConditions({ rule, itemType, fields, onSave }:
  { rule: Rule; itemType: string; fields: RuleField[]; onSave: (conditions: ConditionInput[]) => void }) {
  // A new rule shows one empty row at once.
  const [extra, setExtra] = useState(rule.conditions.length === 0 ? 1 : 0);
  const stored = rule.conditions.map(input);
  return <div className="rule-conditions flex flex-col items-start gap-2 pl-8">
    <ul className="rule-condition-list flex flex-col gap-2">
      {rule.conditions.map((condition, index) => <ConditionRow key={`${index}-${condition.key}`} index={index} condition={condition}
        itemType={itemType} fields={fields}
        onSave={next => onSave(stored.map((c, i) => i === index ? next : c))}
        onRemove={() => onSave(stored.filter((_, i) => i !== index))} />)}
      {Array.from({ length: extra }, (_, n) => <NewConditionRow key={`new-${n}`} index={rule.conditions.length + n} fields={fields}
        onChoose={field => {
          setExtra(count => Math.max(0, count - 1));
          onSave([...stored, { key: field.key, test: testsOf(field.kind)[0], values: [], unit: MEASURE_KINDS.includes(field.kind) ? field.units[0]?.code ?? null : null }]);
        }}
        onRemove={() => setExtra(count => Math.max(0, count - 1))} />)}
    </ul>
    <Button type="button" variant="outline" size="sm" onClick={() => setExtra(count => count + 1)}>+ condition</Button>
  </div>;
}
