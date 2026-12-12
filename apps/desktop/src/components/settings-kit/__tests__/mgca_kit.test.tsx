import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { Avatar, Menu } from '@/components/settings-kit';

// MGCa·U1 (plan MGCa_header_avatar_and_cards; book 09D §6.4, E37; master_plan_manager.md §12 KT-A): the kit's avatar
// (with its optional dot) and the menu's optional additions. Rows MGCa·C1–C2, at the rendered parts.

afterEach(cleanup);

/** A click as the pointer makes it: Radix menus open on the press, not on the click (jsdom has no PointerEvent, so
 *  the press is a mouse event of that type, which carries the button). */
function press(element: HTMLElement) {
  fireEvent(element, new MouseEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 }));
  fireEvent.click(element);
}
async function opened(name: string) {
  press(screen.getByRole('button', { name }));
  return screen.findByRole('menu');
}
/** What the menu holds, top to bottom: each entry by its role (a label and the footnote by their kit class) and text. */
function entries(menu: HTMLElement): string[] {
  return [...menu.children].map(child => {
    const role = child.getAttribute('role');
    if (role === 'separator') return 'separator';
    if (role !== null) return `${role}:${child.textContent}`;
    return `${child.className}:${child.textContent}`;
  });
}
/** ArrowDown on the focused entry; answers the entry the focus lands on. */
async function arrowDown(from: HTMLElement): Promise<Element | null> {
  fireEvent.keyDown(from, { key: 'ArrowDown' });
  await waitFor(() => expect(document.activeElement).not.toBe(from));
  return document.activeElement;
}
const avatar = (container: HTMLElement) => container.querySelectorAll('.sk-avatar');

it('mgca_c1a_the_initial', () => {
  const shown = render(<Avatar name="photographer-a" />);
  expect(avatar(shown.container)).toHaveLength(1);
  expect(avatar(shown.container)[0].textContent).toBe('P');
  shown.rerender(<Avatar name=" åsa " />);
  expect(avatar(shown.container)).toHaveLength(1);
  expect(avatar(shown.container)[0].textContent).toBe('Å');
  shown.rerender(<Avatar name="Émile" />);
  expect(avatar(shown.container)).toHaveLength(1);
  expect(avatar(shown.container)[0].textContent).toBe('É');
});

it('mgca_c1b_the_person_mark_without_a_name', () => {
  for (const name of [null, '', '   ']) {
    const shown = render(<Avatar name={name} />);
    const mark = avatar(shown.container)[0];
    expect(mark.querySelectorAll('svg'), JSON.stringify(name)).toHaveLength(1);
    expect(mark.textContent, JSON.stringify(name)).toBe('');
    shown.unmount();
  }
});

it('mgca_c1c_kit_only', () => {
  for (const props of [{ name: 'photographer-a' }, { name: null }, { name: 'photographer-a', dot: true }, { name: null, dot: true }]) {
    const shown = render(<Avatar {...props} />);
    const mark = avatar(shown.container)[0];
    const all = [mark, ...mark.querySelectorAll('*')];
    expect(all.filter(element => element.hasAttribute('style'))).toEqual([]);
    expect(all.flatMap(element => [...element.classList]).filter(name => !name.startsWith('sk-'))).toEqual([]);
    expect(mark.classList.contains('sk-avatar')).toBe(true);
    expect(mark).toHaveAttribute('aria-hidden', 'true');
    shown.unmount();
  }
});

it('mgca_c1d_the_dot', () => {
  const shown = render(<Avatar name="photographer-a" dot />);
  const dots = () => avatar(shown.container)[0].querySelectorAll('.sk-avatar-dot');
  expect(dots()).toHaveLength(1);
  expect(avatar(shown.container)[0].textContent).toBe('P');
  shown.rerender(<Avatar name="photographer-a" dot={false} />);
  expect(dots()).toHaveLength(0);
  shown.rerender(<Avatar name="photographer-a" />);
  expect(dots()).toHaveLength(0);
  shown.rerender(<Avatar name={null} dot />);
  expect(dots()).toHaveLength(1);
  expect(avatar(shown.container)[0].querySelectorAll('svg')).toHaveLength(1);
  expect(shown.container.querySelectorAll('.sk-avatar-dot')).toHaveLength(1);
});

it('mgca_c2a_checked_items', async () => {
  const onSelect = vi.fn();
  render(<Menu trigger="Who" onSelect={onSelect} items={[{ id: 'a', label: 'A', checked: true }, { id: 'b', label: 'B', checked: false }, { id: 'c', label: 'C' }]} />);
  const menu = await opened('Who');
  const a = within(menu).getByRole('menuitemcheckbox', { name: 'A' });
  const b = within(menu).getByRole('menuitemcheckbox', { name: 'B' });
  expect(a).toHaveAttribute('aria-checked', 'true');
  expect(b).toHaveAttribute('aria-checked', 'false');
  expect(within(menu).getAllByRole('menuitemcheckbox')).toHaveLength(2);
  expect(within(menu).getAllByRole('menuitem').map(item => item.textContent)).toEqual(['C']);
  fireEvent.click(b);
  expect(onSelect.mock.calls).toEqual([['b']]);
});

it('mgca_c2b_headings_and_separators', async () => {
  render(<Menu trigger="Who" onSelect={vi.fn()} items={[
    { id: 'a', label: 'A', heading: 'People' }, { id: 'b', label: 'B' }, { id: 'c', label: 'C', separatorBefore: true }, { id: 'd', label: 'D', heading: 'More' },
  ]} />);
  const menu = await opened('Who');
  expect(entries(menu)).toEqual([
    'sk-menu-caption:People', 'menuitem:A', 'menuitem:B', 'separator', 'menuitem:C', 'separator', 'sk-menu-caption:More', 'menuitem:D',
  ]);
  const item = (name: string) => within(menu).getByRole('menuitem', { name });
  item('A').focus();
  expect(await arrowDown(item('A'))).toBe(item('B'));
  expect(await arrowDown(item('B'))).toBe(item('C'));
  expect(await arrowDown(item('C'))).toBe(item('D'));
});

it('mgca_c2c_a_header_block_is_not_an_item', async () => {
  render(<Menu trigger="Who" onSelect={vi.fn()} header={<span data-testid="h">State</span>} items={[{ id: 'a', label: 'A' }, { id: 'b', label: 'B' }]} />);
  const menu = await opened('Who');
  const block = within(menu).getByTestId('h');
  const [a, b] = within(menu).getAllByRole('menuitem');
  expect(block.compareDocumentPosition(a) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(block.closest('[role="menuitem"]')).toBeNull();
  a.focus();
  expect(await arrowDown(a)).toBe(b);
  // From the last item the focus stays on an item: the block is never a stop.
  fireEvent.keyDown(b, { key: 'ArrowDown' });
  fireEvent.keyDown(b, { key: 'ArrowUp' });
  await waitFor(() => expect(document.activeElement).toBe(a));
  fireEvent.keyDown(a, { key: 'ArrowUp' });
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(document.activeElement).toBe(a);
});

it('mgca_c2d_the_menu_as_before', async () => {
  render(<Menu trigger="Add" caption="Lines" footnote="Or just draw." onSelect={vi.fn()} items={[{ id: 'a', label: 'A' }, { id: 'b', label: 'B', disabled: true }]} />);
  const trigger = screen.getByRole('button', { name: 'Add' });
  expect([...trigger.classList]).toEqual(['sk-quiet-button']);
  const menu = await opened('Add');
  expect(entries(menu)).toEqual(['sk-menu-caption:Lines', 'menuitem:A', 'menuitem:B', 'separator', 'sk-menu-footnote:Or just draw.']);
  expect(within(menu).getAllByRole('menuitem').map(item => [...item.classList])).toEqual([['sk-menu-item'], ['sk-menu-item']]);
  expect(menu.querySelector('.sk-menu-header')).toBeNull();
});
