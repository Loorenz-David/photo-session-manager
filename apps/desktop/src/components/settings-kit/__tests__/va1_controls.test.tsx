import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, expect, it, vi } from 'vitest';
import * as kit from '@/components/settings-kit';
import { DangerTextButton, Dialog, Disclosure, FieldSelect, FormGrid, Menu, PrimaryButton, QuietButton, QuietSelect, Segmented, Switch } from '@/components/settings-kit';

afterEach(() => { cleanup(); });

/** A click as the pointer makes it: Radix menus open on the press, not on the click (jsdom has no PointerEvent, so
 *  the press is a mouse event of that type, which carries the button). */
function press(element: HTMLElement) {
  fireEvent(element, new MouseEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 }));
  fireEvent.click(element);
}

/** Whether the user can see this text. */
function shown(text: string): boolean {
  const element = screen.queryByText(text);
  if (!element) return false;
  for (let node: HTMLElement | null = element; node; node = node.parentElement) if (node.hidden) return false;
  return true;
}

const DRAWN = [{ value: 'across', label: 'Across' }, { value: 'outside', label: 'Outside' }];

it('va1_c1a_segmented_shows_its_value', () => {
  render(<Segmented aria-label="Drawn" value="outside" options={DRAWN} onChange={vi.fn()} />);
  const buttons = within(screen.getByRole('group', { name: 'Drawn' })).getAllByRole('button');
  expect(buttons.map(button => [button.textContent, button.getAttribute('aria-pressed')])).toEqual([['Across', 'false'], ['Outside', 'true']]);
});

it('va1_c1b_segmented_changes_once_and_not_for_its_own_value', () => {
  const onChange = vi.fn();
  function Harness() {
    const [value, setValue] = useState('outside');
    return <Segmented aria-label="Drawn" value={value} options={DRAWN} onChange={next => { onChange(next); setValue(next); }} />;
  }
  render(<Harness />);
  fireEvent.click(screen.getByRole('button', { name: 'Across' }));
  expect(onChange.mock.calls).toEqual([['across']]);
  expect(screen.getByRole('button', { name: 'Across' })).toHaveAttribute('aria-pressed', 'true');
  fireEvent.click(screen.getByRole('button', { name: 'Across' }));
  expect(onChange.mock.calls).toEqual([['across']]);
});

it('va1_c2a_switch_is_named_by_its_label_and_answers_the_new_state', () => {
  const onChange = vi.fn();
  render(<Switch label="Required" checked={false} onChange={onChange} />);
  const control = screen.getByRole('switch', { name: 'Required' });
  expect(control).toHaveAttribute('aria-checked', 'false');
  fireEvent.click(control);
  expect(onChange.mock.calls).toEqual([[true]]);
});

const LINES = [{ id: 'width', label: 'Width' }, { id: 'depth', label: 'Depth' }];
const FOOTNOTE = 'Or just draw on the example; the assistant works out what it measures.';

it('va1_c3a_menu_opens_and_picks', async () => {
  const onSelect = vi.fn();
  render(<Menu trigger="+ Add line" items={LINES} onSelect={onSelect} footnote={FOOTNOTE} />);
  expect(screen.queryByRole('menu')).toBeNull();
  press(screen.getByRole('button', { name: '+ Add line' }));
  const menu = await screen.findByRole('menu');
  expect(within(menu).getAllByRole('menuitem').map(item => item.textContent)).toEqual(['Width', 'Depth']);
  expect(within(menu).getByText(FOOTNOTE)).toBeInTheDocument();
  fireEvent.click(within(menu).getByRole('menuitem', { name: 'Depth' }));
  expect(onSelect.mock.calls).toEqual([['depth']]);
  await waitFor(() => expect(screen.queryByRole('menu')).toBeNull());
});

it('va1_c3b_menu_closes_on_escape', async () => {
  const onSelect = vi.fn();
  render(<Menu trigger="+ Add line" items={LINES} onSelect={onSelect} />);
  press(screen.getByRole('button', { name: '+ Add line' }));
  fireEvent.keyDown(await screen.findByRole('menu'), { key: 'Escape' });
  await waitFor(() => expect(screen.queryByRole('menu')).toBeNull());
  expect(onSelect).not.toHaveBeenCalled();
});

it('va1_c3c_a_disabled_item_answers_nothing', async () => {
  const onSelect = vi.fn();
  render(<Menu trigger="+ Add line" items={[{ id: 'width', label: 'Width', disabled: true }, LINES[1]]} onSelect={onSelect} />);
  press(screen.getByRole('button', { name: '+ Add line' }));
  const width = within(await screen.findByRole('menu')).getByRole('menuitem', { name: 'Width' });
  expect(width).toHaveAttribute('aria-disabled', 'true');
  expect(screen.getByRole('menuitem', { name: 'Depth' })).not.toHaveAttribute('aria-disabled', 'true');
  fireEvent.click(width);
  expect(onSelect).not.toHaveBeenCalled();
});

it('va1_c4a_disclosure_reveals_its_body', () => {
  render(<Disclosure label="Fine placement">body</Disclosure>);
  const button = screen.getByRole('button', { name: 'Fine placement' });
  expect(button).toHaveAttribute('aria-expanded', 'false');
  expect(shown('body')).toBe(false);
  fireEvent.click(button);
  expect(button).toHaveAttribute('aria-expanded', 'true');
  expect(shown('body')).toBe(true);
});

const SHOTS = [
  { value: '1', label: 'Shot 1 · Front', leading: <img alt="Shot 1" src="shot-1.jpg" /> },
  { value: '2', label: 'Shot 2 · Side', leading: <img alt="Shot 2" src="shot-2.jpg" /> },
];

it('va1_c5a_quiet_select_shows_each_options_image', async () => {
  render(<QuietSelect aria-label="Shot" value="1" options={SHOTS} onChange={vi.fn()} />);
  const trigger = screen.getByRole('combobox', { name: 'Shot' });
  expect(within(trigger).getByRole('img', { name: 'Shot 1' })).toBeInTheDocument();
  expect(within(trigger).queryByRole('img', { name: 'Shot 2' })).toBeNull();
  expect(trigger).toHaveTextContent('Shot 1 · Front');
  fireEvent.click(trigger);
  const options = await screen.findAllByRole('option');
  expect(options.map(option => option.textContent)).toEqual(['Shot 1 · Front', 'Shot 2 · Side']);
  expect(within(options[0]).getByRole('img', { name: 'Shot 1' })).toBeInTheDocument();
  expect(within(options[1]).getByRole('img', { name: 'Shot 2' })).toBeInTheDocument();
});

it('va1_c5b_quiet_and_field_selects_answer_the_chosen_value', async () => {
  const quiet = vi.fn();
  const field = vi.fn();
  const first = render(<QuietSelect aria-label="Shot" value="1" options={SHOTS} onChange={quiet} />);
  fireEvent.click(screen.getByRole('combobox', { name: 'Shot' }));
  fireEvent.click(await screen.findByRole('option', { name: /Shot 2 · Side/ }));
  expect(quiet.mock.calls).toEqual([['2']]);
  first.unmount();
  render(<FieldSelect aria-label="Measures" value="width" options={[{ value: 'width', label: 'Width' }, { value: 'depth', label: 'Depth' }]} onChange={field} />);
  expect(screen.getByRole('combobox', { name: 'Measures' })).toHaveTextContent('Width');
  fireEvent.click(screen.getByRole('combobox', { name: 'Measures' }));
  fireEvent.click(await screen.findByRole('option', { name: 'Depth' }));
  expect(field.mock.calls).toEqual([['depth']]);
});

it('va1_c6a_dialog_is_named_by_its_title_and_closes_on_escape', () => {
  const onOpenChange = vi.fn();
  render(<Dialog open onOpenChange={onOpenChange} title="New view" footer={<PrimaryButton>Create</PrimaryButton>}><p>Pick a shot</p></Dialog>);
  const dialog = screen.getByRole('dialog', { name: 'New view' });
  expect(within(dialog).getAllByRole('button').map(button => button.textContent)).toEqual(['Create']);
  expect(within(dialog).getByText('Pick a shot')).toBeInTheDocument();
  fireEvent.keyDown(dialog, { key: 'Escape' });
  expect(onOpenChange.mock.calls).toEqual([[false]]);
});

it('va1_c6b_the_three_buttons', () => {
  const quiet = vi.fn();
  const primary = vi.fn();
  const danger = vi.fn();
  render(<><QuietButton onClick={quiet}>Redraw example</QuietButton><PrimaryButton onClick={primary}>Accept</PrimaryButton><DangerTextButton disabled onClick={danger}>Delete line</DangerTextButton></>);
  const buttons = screen.getAllByRole('button');
  expect(buttons.map(button => button.textContent)).toEqual(['Redraw example', 'Accept', 'Delete line']);
  expect(screen.getByRole('button', { name: 'Redraw example' })).toBeEnabled();
  expect(screen.getByRole('button', { name: 'Accept' })).toBeEnabled();
  expect(screen.getByRole('button', { name: 'Delete line' })).toBeDisabled();
  for (const button of buttons) fireEvent.click(button);
  expect(quiet).toHaveBeenCalledTimes(1);
  expect(primary).toHaveBeenCalledTimes(1);
  expect(danger).not.toHaveBeenCalled();
});

it('va1_c7a_form_grid_labels_its_controls', () => {
  render(<FormGrid rows={[
    { label: 'Name', id: 'm-name', control: <input id="m-name" defaultValue="Width" /> },
    { label: 'Required', id: 'm-required', control: <Switch id="m-required" checked onChange={vi.fn()} /> },
  ]} />);
  const name = screen.getByLabelText('Name');
  expect(name.tagName).toBe('INPUT');
  expect(name).toHaveValue('Width');
  expect(screen.getByRole('switch', { name: 'Required' })).toHaveAttribute('aria-checked', 'true');
});

it('va1_c7b_the_kit_exports_every_control', () => {
  for (const name of ['QuietButton', 'PrimaryButton', 'DangerTextButton', 'QuietSelect', 'FieldSelect', 'Segmented', 'Switch', 'Menu', 'Disclosure', 'Dialog', 'FormGrid']) {
    expect(kit, name).toHaveProperty(name);
    expect(['function', 'object'], name).toContain(typeof (kit as Record<string, unknown>)[name]);
  }
});
