import type { ReactNode } from 'react';
import { Collapsible } from 'radix-ui';

/** "▸ Fine placement": advanced settings always sit behind one of these (closed until asked for). */
export function Disclosure({ label, children, open, onOpenChange, defaultOpen = false }: {
  label: string;
  children: ReactNode;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  defaultOpen?: boolean;
}) {
  return <Collapsible.Root className="sk-disclosure" open={open} onOpenChange={onOpenChange} defaultOpen={defaultOpen}>
    <Collapsible.Trigger className="sk-disclosure-trigger">{label}</Collapsible.Trigger>
    <Collapsible.Content className="sk-disclosure-body">{children}</Collapsible.Content>
  </Collapsible.Root>;
}
