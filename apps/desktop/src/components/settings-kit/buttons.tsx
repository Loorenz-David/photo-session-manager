import { forwardRef, type ButtonHTMLAttributes } from 'react';
import { cn } from 'cn';

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement>;

function kitButton(name: string, kitClass: string) {
  const Component = forwardRef<HTMLButtonElement, ButtonProps>(function KitButton({ className, type = 'button', ...props }, ref) {
    return <button ref={ref} type={type} {...props} className={cn(kitClass, className)} />;
  });
  Component.displayName = name;
  return Component;
}

/** The kit's text button (KT): every secondary action of a Settings page. */
export const QuietButton = kitButton('QuietButton', 'sk-quiet-button');
/** The kit's filled button (KT.5): at most one per page or card. */
export const PrimaryButton = kitButton('PrimaryButton', 'sk-primary-button');
/** The kit's red text button: a removal ("Delete line", "Leave out of this set"). */
export const DangerTextButton = kitButton('DangerTextButton', 'sk-danger-button');
