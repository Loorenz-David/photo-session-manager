import { useEffect, useState, type ReactNode } from 'react';
import { X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { ChoiceSelect } from '@/components/ui/select';
import type { ConditionInput, Rule, RuleCondition, RuleField, RuleTest } from '@/services/templateRules';

// CR9 RE3 (book 10G §11 rule 6): a rule's conditions, each three pickers in a row —
// property → condition → value. Every pick, tick and chip saves the whole list; a number once it parses.
// CR11 RE3 (v7; 10G §12 rule 5): every field, "is any of" for every kind (numbers keep is / at least / at most /
// between first), the field's own values as ticks plus typed values, a comma as the decimal sign.

// CR19 NC6 (10G §14): number tests for number fields and for choice / text fields whose values are numbers.
// CR25 CU1–CU2 (10G §16 decision 1): a measured condition's unit is a picker; a new one starts in the field's default
// unit. Changing the unit sends the numbers typed with the unit they were typed in: the core converts them (CU3).

const TEST_LABELS: Record<RuleTest, string> = {
  any_of: 'is any of', yes: 'is yes', no: 'is no', is: 'is', at_least: 'at least', at_most: 'at most', between: 'between',
  greater_than: 'greater than', less_than: 'less than',
};
const NUMBER_KINDS = ['integer', 'decimal', 'decimal_list', 'rating', 'dimension', 'weight'];
const MEASURE_KINDS = ['dimension', 'weight'];

/**
 * PR1 (v7), NC6 (CR19): the tests the editor offers for a kind, the first being the one a new condition starts with.
 * `numeric`: a choice or text field whose values are all numbers (the field's `numeric`).
 */
export function testsOf(kind: string, numeric = false): RuleTest[] {
  if (NUMBER_KINDS.includes(kind)) return ['is', 'greater_than', 'less_than', 'at_least', 'at_most', 'between', 'any_of'];
  if (numeric && (kind === 'choice' || kind === 'text')) return ['any_of', 'is', 'greater_than', 'less_than', 'at_least', 'at_most', 'between'];
  return ['any_of'];
}
/** A typed number with a dot or one comma as the decimal sign, sent with a dot; `null` when it is not a number. */
export function numberText(text: string): string | null {
  const trimmed = text.trim();
  const dotted = (trimmed.match(/,/g) ?? []).length === 1 ? trimmed.replace(',', '.') : trimmed;
  return /^-?\d+(\.\d+)?$/.test(dotted) ? dotted : null;
}
const isNumber = (text: string) => numberText(text) !== null;
const input = (c: Pick<RuleCondition, 'key' | 'test' | 'values' | 'unit'>): ConditionInput =>
  ({ key: c.key, test: c.test as RuleTest, values: c.values, unit: c.unit ?? null });
/** A stored CR9 `yes` / `no` condition shows as "is any of" with that tick (RE3 v7). */
const shown = (c: Pick<RuleCondition, 'test' | 'values'>): Draft =>
  c.test === 'yes' || c.test === 'no' ? { test: 'any_of', values: [c.test] } : { test: c.test as RuleTest, values: c.values };

/** CU2 (CR25): the unit a new condition on `field` starts in (`null` for a field that is not measured). */
const startUnit = (field: RuleField): string | null =>
  MEASURE_KINDS.includes(field.kind) ? field.default_unit ?? field.units[0]?.code ?? null : null;

/** Whether the values are enough for the test (PR4's count; numbers must parse). */
function complete(test: RuleTest, values: string[]): boolean {
  if (test === 'yes' || test === 'no') return true;
  if (test === 'any_of') return values.length > 0;
  const needed = test === 'between' ? 2 : 1;
  return values.length === needed && values.every(isNumber);
}

type Draft = { test: RuleTest; values: string[] };

function ConditionRow({ index, condition, itemType, fields, onSave, onUnit, onRemove }:
  { index: number; condition: RuleCondition; itemType: string; fields: RuleField[];
    onSave: (next: ConditionInput) => void; onUnit: (next: ConditionInput, fromUnit: string) => void; onRemove: () => void }) {
  const k = index + 1;
  const field = fields.find(f => f.key === condition.key);
  const kind = condition.state === 'unavailable' ? condition.kind : field?.kind ?? condition.kind;
  const [draft, setDraft] = useState<Draft>(shown(condition));
  const [typed, setTyped] = useState('');
  const [notNumber, setNotNumber] = useState(false);
  useEffect(() => { setDraft(shown(condition)); }, [condition.test, condition.values]);
  const unit = condition.unit ?? field?.units[0]?.code ?? null;
  const unitShort = unit ? field?.units.find(u => u.code === unit)?.short ?? unit : null;
  // CU1: the unit as a picker of the field's units (a field that is unavailable, or has no units, keeps the text).
  const unitChoices = condition.state !== 'unavailable' && field && MEASURE_KINDS.includes(kind)
    ? field.units.map(u => ({ value: u.code, label: u.short })) : [];
  const unitOf = () => unitChoices.length > 0 && unit
    ? <ChoiceSelect className="rule-condition-unit h-8 w-20" aria-label={`Unit of condition ${k}`} value={unit} choices={unitChoices}
      onValueChange={next => {
        if (!next || next === unit) return;
        // CU3: the values that parse, typed in the unit shown until now; the core converts them.
        const values = draft.values.map(v => numberText(v ?? '')).filter((v): v is string => v !== null);
        onUnit({ key: condition.key, test: draft.test, values, unit: next }, unit);
      }} />
    : unitShort && <span className="rule-condition-unit text-sm">{unitShort}</span>;
  const save = (next: Draft) => {
    setDraft(next);
    // Ticks and chips always save, even down to no value (RE1 stores it incomplete); numbers wait until they parse.
    if (next.test === 'any_of' || complete(next.test, next.values)) onSave({ key: condition.key, test: next.test, values: next.values, unit: MEASURE_KINDS.includes(kind) ? unit : null });
  };
  const properties = fields.map(f => ({ value: f.key, label: f.label }));
  if (!field) properties.push({ value: condition.key, label: condition.label });
  // NC6: the condition's own stored test is always offered (a field that stopped being numeric still shows it).
  const offered = testsOf(kind, field?.numeric ?? false);
  const own = shown(condition).test;
  const tests = (offered.includes(own) ? offered : [...offered, own]).map(test => ({ value: test, label: TEST_LABELS[test] ?? test }));
  const incomplete = condition.state === 'incomplete' || !complete(draft.test, draft.values);

  const changeTest = (value: string) => {
    const test = value as RuleTest;
    const values = test === 'yes' || test === 'no' ? [] : test === 'between' ? [draft.values[0] ?? '', draft.values[1] ?? ''] : draft.values.slice(0, 1);
    save({ test, values });
  };
  const numberField = (position: number, label: string) => <Input className="rule-condition-number h-8 w-20" aria-label={label} inputMode="decimal"
    value={draft.values[position] ?? ''}
    onChange={event => { const values = draft.values.slice(); values[position] = event.target.value; setDraft({ ...draft, values }); }}
    onBlur={() => save({ ...draft, values: Array.from(draft.values, v => numberText(v ?? '') ?? (v ?? '').trim()) })}
    onKeyDown={event => { if (event.key === 'Enter') event.currentTarget.blur(); }} />;
  const numbers = NUMBER_KINDS.includes(kind);
  const choices = kind === 'choice' || kind === 'multi_choice' ? field?.choices ?? [] : [];
  // A typed value adds a chip (a number only when it parses, sent with a dot); a choice's own option is ticked instead.
  const addTyped = () => {
    const text = typed.trim();
    if (!text) { setNotNumber(false); return; }
    let next = text;
    if (numbers) {
      const parsed = numberText(text);
      if (parsed === null) { setNotNumber(true); return; }
      next = parsed;
    } else {
      next = choices.find(option => option.toLowerCase() === text.toLowerCase()) ?? text;
    }
    setTyped('');
    setNotNumber(false);
    if (!draft.values.some(v => v.toLowerCase() === next.toLowerCase())) save({ ...draft, values: [...draft.values, next] });
  };
  const tick = (option: string, checked: boolean) =>
    save({ ...draft, values: checked ? [...draft.values, option] : draft.values.filter(v => v !== option) });

  let value: ReactNode = null;
  if (draft.test === 'any_of' && kind === 'boolean') {
    value = <div className="rule-condition-options flex flex-wrap items-center gap-3" role="group" aria-label={`Value of condition ${k}`}>
      {([['yes', 'Yes'], ['no', 'No']] as const).map(([option, label]) => <label key={option} className="rule-condition-option flex items-center gap-1 text-sm">
        <Checkbox aria-label={label} checked={draft.values.includes(option)} onCheckedChange={checked => tick(option, checked === true)} />
        {label}
      </label>)}
    </div>;
  } else if (draft.test === 'any_of') {
    const chips = draft.values.filter(v => !choices.includes(v));
    value = <div className="rule-condition-values flex flex-wrap items-center gap-3">
      {choices.length > 0 && <div className="rule-condition-options flex flex-wrap items-center gap-3" role="group" aria-label={`Options of condition ${k}`}>
        {choices.map(option => <label key={option} className="rule-condition-option flex items-center gap-1 text-sm">
          <Checkbox aria-label={option} checked={draft.values.includes(option)} onCheckedChange={checked => tick(option, checked === true)} />
          {option}
        </label>)}
      </div>}
      <div className="rule-condition-chips flex flex-wrap items-center gap-2">
        {chips.map(text => <span key={text} className="rule-condition-chip inline-flex items-center gap-1 rounded-md border px-2 text-sm">{text}
          <button type="button" aria-label={`Remove ${text}`} onClick={() => save({ ...draft, values: draft.values.filter(v => v !== text) })}><X aria-hidden /></button>
        </span>)}
        <Input className="h-8 w-32" aria-label={`Value of condition ${k}`} placeholder="Type a value" value={typed}
          inputMode={numbers ? 'decimal' : undefined}
          onChange={event => { setTyped(event.target.value); if (!event.target.value.trim()) setNotNumber(false); }}
          onBlur={addTyped} onKeyDown={event => { if (event.key === 'Enter') { event.preventDefault(); addTyped(); } }} />
        {MEASURE_KINDS.includes(kind) && unitOf()}
      </div>
    </div>;
  } else if (draft.test === 'between') {
    value = <div className="rule-condition-numbers flex items-center gap-2">{numberField(0, 'From')}<span aria-hidden>–</span>{numberField(1, 'To')}
      {unitOf()}</div>;
  } else if (draft.test !== 'yes' && draft.test !== 'no') {
    value = <div className="rule-condition-numbers flex items-center gap-2">{numberField(0, `Value of condition ${k}`)}
      {unitOf()}</div>;
  }

  return <li className="rule-condition" data-testid={`rule-condition-${k}`}>
    <div className="rule-condition-pickers flex flex-wrap items-center gap-2">
      <ChoiceSelect aria-label={`Property of condition ${k}`} value={condition.key} choices={properties}
        onValueChange={key => {
          const next = fields.find(f => f.key === key);
          if (!next || key === condition.key) return;
          onSave({ key, test: testsOf(next.kind, next.numeric)[0], values: [], unit: startUnit(next) });
        }} />
      <ChoiceSelect aria-label={`Condition ${k}`} value={draft.test} choices={tests} onValueChange={changeTest} />
      {value}
      <button type="button" className="template-icon-button" aria-label={`Remove condition ${k}`} onClick={onRemove}><X aria-hidden /></button>
    </div>
    {notNumber && <p className="health-detail">Not a number</p>}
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

export function RuleConditions({ rule, itemType, fields, fieldsFailed = false, onSave, onUnit }:
  { rule: Rule; itemType: string; fields: RuleField[]; fieldsFailed?: boolean; onSave: (conditions: ConditionInput[]) => void;
    /** CU1, CU3 (CR25): condition `index` in another unit; its values were typed in `fromUnit`. */
    onUnit: (index: number, condition: ConditionInput, fromUnit: string) => void }) {
  // A new rule shows one empty row at once.
  const [extra, setExtra] = useState(rule.conditions.length === 0 ? 1 : 0);
  const stored = rule.conditions.map(input);
  return <div className="rule-conditions flex flex-col items-start gap-2 pl-8">
    <ul className="rule-condition-list flex flex-col gap-2">
      {rule.conditions.map((condition, index) => <ConditionRow key={`${index}-${condition.key}`} index={index} condition={condition}
        itemType={itemType} fields={fields}
        onSave={next => onSave(stored.map((c, i) => i === index ? next : c))}
        onUnit={(next, fromUnit) => onUnit(index, next, fromUnit)}
        onRemove={() => onSave(stored.filter((_, i) => i !== index))} />)}
      {Array.from({ length: extra }, (_, n) => <NewConditionRow key={`new-${n}`} index={rule.conditions.length + n} fields={fields}
        onChoose={field => {
          setExtra(count => Math.max(0, count - 1));
          onSave([...stored, { key: field.key, test: testsOf(field.kind, field.numeric)[0], values: [], unit: startUnit(field) }]);
        }}
        onRemove={() => setExtra(count => Math.max(0, count - 1))} />)}
    </ul>
    {fieldsFailed && <p className="health-detail">Fields could not be read</p>}
    <Button type="button" variant="outline" size="sm" disabled={fieldsFailed} onClick={() => setExtra(count => count + 1)}>+ condition</Button>
  </div>;
}
