/** 2–3 short, mutually exclusive options inside a form (Across / Outside). Never navigation (KT.4). */
export function Segmented<T extends string>({ value, options, onChange, disabled, id, 'aria-label': ariaLabel }: {
  value: T;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
  'aria-label'?: string;
  disabled?: boolean;
  id?: string;
}) {
  return <div id={id} role="group" aria-label={ariaLabel} className="sk-segmented">
    {options.map(option => <button key={option.value} type="button" disabled={disabled} aria-pressed={option.value === value}
      onClick={() => { if (option.value !== value) onChange(option.value); }}>{option.label}</button>)}
  </div>;
}
