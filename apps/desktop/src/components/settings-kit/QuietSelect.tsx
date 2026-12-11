import type { ReactNode } from 'react';
import { cn } from 'cn';
import { SELECT_NONE, Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

export type SelectOption = { value: string; label: string; leading?: ReactNode };

export type KitSelectProps = {
  value: string;
  options: SelectOption[];
  onChange: (value: string) => void;
  'aria-label'?: string;
  disabled?: boolean;
  /** For a `FormGrid` row's label (`htmlFor`). */
  id?: string;
  className?: string;
};

/** The one select behind `QuietSelect` and `FieldSelect` (KT.4: Radix Select, `role="combobox"`). An option's `leading`
 *  (a shot's photo, VA-D8 (a)) is drawn in the trigger and in the list. An empty string is a valid value. */
export function KitSelect({ kind, value, options, onChange, disabled, id, className, 'aria-label': ariaLabel }: KitSelectProps & { kind: 'quiet' | 'field' }) {
  const current = options.find(option => option.value === value);
  return <Select value={current ? value || SELECT_NONE : ''} onValueChange={next => onChange(next === SELECT_NONE ? '' : next)} disabled={disabled}>
    <SelectTrigger id={id} aria-label={ariaLabel} className={cn('sk-select', `sk-select-${kind}`, className)}>
      <SelectValue placeholder="Choose…">
        {current && <span className="sk-select-option">{current.leading && <span className="sk-select-leading">{current.leading}</span>}<span className="sk-select-label">{current.label}</span></span>}
      </SelectValue>
    </SelectTrigger>
    <SelectContent className="sk-select-content">
      {options.map(option => <SelectItem key={option.value || SELECT_NONE} value={option.value || SELECT_NONE} className="sk-select-item" textValue={option.label}>
        <span className="sk-select-option">{option.leading && <span className="sk-select-leading">{option.leading}</span>}<span className="sk-select-label">{option.label}</span></span>
      </SelectItem>)}
    </SelectContent>
  </Select>;
}

/** The borderless select of page headers and the nav: `tone="muted"` for secondary information (a view's shot),
 *  `tone="scope"` (the default) for a scope value (item type, set). */
export function QuietSelect({ tone = 'scope', className, ...props }: KitSelectProps & { tone?: 'muted' | 'scope' }) {
  return <KitSelect kind="quiet" {...props} className={[tone === 'muted' ? 'sk-select-muted' : '', className ?? ''].join(' ').trim() || undefined} />;
}
