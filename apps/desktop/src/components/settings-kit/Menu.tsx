import type { ReactNode } from 'react';
import { DropdownMenu } from 'radix-ui';
import { QuietButton } from './buttons';

export type MenuItem = { id: string; label: string; disabled?: boolean };

/** The kit's popover menu (Radix DropdownMenu): add menus and pickers. What could be added lives here, not in the
 *  list ("hide until intent"). Esc closes it (VA-D18). */
export function Menu({ trigger, items, onSelect, caption, footnote, disabled, align = 'end', open, onOpenChange, 'aria-label': ariaLabel }: {
  trigger: ReactNode;
  /** Names a trigger that is only a sign ("⋯"). */
  'aria-label'?: string;
  /** For a page that must know whether the menu is open (its own Esc order, VA-D18). */
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  items: MenuItem[];
  onSelect: (id: string) => void;
  caption?: string;
  footnote?: string;
  disabled?: boolean;
  align?: 'start' | 'end';
}) {
  return <DropdownMenu.Root open={open} onOpenChange={onOpenChange}>
    <DropdownMenu.Trigger asChild disabled={disabled}><QuietButton aria-label={ariaLabel}>{trigger}</QuietButton></DropdownMenu.Trigger>
    <DropdownMenu.Portal>
      <DropdownMenu.Content className="sk-menu" align={align} sideOffset={4}>
        {caption && <DropdownMenu.Label className="sk-menu-caption">{caption}</DropdownMenu.Label>}
        {items.map(item => <DropdownMenu.Item key={item.id} className="sk-menu-item" disabled={item.disabled} onSelect={() => onSelect(item.id)}>{item.label}</DropdownMenu.Item>)}
        {footnote && <><DropdownMenu.Separator className="sk-menu-separator" /><p className="sk-menu-footnote">{footnote}</p></>}
      </DropdownMenu.Content>
    </DropdownMenu.Portal>
  </DropdownMenu.Root>;
}
