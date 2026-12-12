import { Fragment, type ReactNode } from 'react';
import { DropdownMenu } from 'radix-ui';
import { QuietButton } from './buttons';

export type MenuItem = {
  id: string;
  label: string;
  disabled?: boolean;
  /** Given (true or false), the item is a choice that is on or off: a checkbox item with its check (KT-A). */
  checked?: boolean;
  /** A quiet label right before the item: the name of the group it starts (after a separator, unless first). */
  heading?: string;
  /** A separator right before the item. */
  separatorBefore?: boolean;
};

/** The kit's popover menu (Radix DropdownMenu): add menus and pickers. What could be added lives here, not in the
 *  list ("hide until intent"). Esc closes it (VA-D18). */
export function Menu({ trigger, items, onSelect, caption, footnote, header, bare, disabled, align = 'end', open, onOpenChange, 'aria-label': ariaLabel }: {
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
  /** A block above the items that is not an item (a state in words): the arrow keys never stop on it (KT-A). */
  header?: ReactNode;
  /** The trigger shows only its content, without the quiet button's frame (a trigger that is a mark of its own);
   *  it carries no words, so its name is its tooltip too. */
  bare?: boolean;
  disabled?: boolean;
  align?: 'start' | 'end';
}) {
  return <DropdownMenu.Root open={open} onOpenChange={onOpenChange}>
    <DropdownMenu.Trigger asChild disabled={disabled}><QuietButton aria-label={ariaLabel} className={bare ? 'sk-menu-bare' : undefined} title={bare ? ariaLabel : undefined}>{trigger}</QuietButton></DropdownMenu.Trigger>
    <DropdownMenu.Portal>
      <DropdownMenu.Content className="sk-menu" align={align} sideOffset={4}>
        {header && <div className="sk-menu-header">{header}</div>}
        {caption && <DropdownMenu.Label className="sk-menu-caption">{caption}</DropdownMenu.Label>}
        {items.map((item, index) => <Fragment key={item.id}>
          {(item.separatorBefore || (item.heading !== undefined && index > 0)) && <DropdownMenu.Separator className="sk-menu-separator" />}
          {item.heading !== undefined && <DropdownMenu.Label className="sk-menu-caption">{item.heading}</DropdownMenu.Label>}
          {item.checked === undefined
            ? <DropdownMenu.Item className="sk-menu-item" disabled={item.disabled} onSelect={() => onSelect(item.id)}>{item.label}</DropdownMenu.Item>
            : <DropdownMenu.CheckboxItem className="sk-menu-item sk-menu-check-item" checked={item.checked} disabled={item.disabled} onSelect={() => onSelect(item.id)}>
              <span className="sk-menu-check" aria-hidden="true"><DropdownMenu.ItemIndicator className="sk-menu-check-mark" /></span>
              {item.label}
            </DropdownMenu.CheckboxItem>}
        </Fragment>)}
        {footnote && <><DropdownMenu.Separator className="sk-menu-separator" /><p className="sk-menu-footnote">{footnote}</p></>}
      </DropdownMenu.Content>
    </DropdownMenu.Portal>
  </DropdownMenu.Root>;
}
