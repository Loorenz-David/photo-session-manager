import { useId } from 'react';
import { Switch as SwitchPrimitive } from 'radix-ui';

/** The kit's on/off control (Radix Switch); its label sits to its right. Inside a `FormGrid` row pass the row's `id`
 *  and no `label` (the row's label names it). `title` says why a disabled one cannot be changed here. */
export function Switch({ label, checked, onChange, disabled, id, title, 'aria-label': ariaLabel }: {
  label?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
  id?: string;
  title?: string;
  'aria-label'?: string;
}) {
  const own = useId();
  const switchId = id ?? own;
  return <span className="sk-switch">
    <SwitchPrimitive.Root id={switchId} className="sk-switch-track" checked={checked} onCheckedChange={onChange} disabled={disabled} title={title} aria-label={ariaLabel}>
      <SwitchPrimitive.Thumb className="sk-switch-knob" />
    </SwitchPrimitive.Root>
    {label !== undefined && <label htmlFor={switchId}>{label}</label>}
  </span>;
}
