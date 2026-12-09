import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import * as kit from '@/components/settings-kit';
import { CanvasStage, ItemList, PageHeader, QuietButton, SaveStatus, UndoButton, useSaveStatus, useUndoStack, type SaveStatusHandle, type UndoEntry, type UndoStack } from '@/components/settings-kit';

afterEach(() => { cleanup(); vi.useRealTimers(); });

/** A promise settled from the test. */
function deferred<T = void>() {
  let resolve!: (value: T) => void;
  let reject!: (reason: unknown) => void;
  const promise = new Promise<T>((res, rej) => { resolve = res; reject = rej; });
  return { promise, resolve, reject };
}

/** Lets settled promises reach the screen. */
async function settle() { await act(async () => { await Promise.resolve(); await Promise.resolve(); }); }

// ── PageHeader's title (UD.6) ──────────────────────────────────────────────────────────────────────────

function title(name: string) { return screen.getByRole('button', { name }); }
function field() { return screen.getByRole('textbox', { name: 'Name' }); }

it('va1_c8a_the_title_renames_on_enter', () => {
  const onRename = vi.fn();
  render(<PageHeader title="Front" onRename={onRename} />);
  fireEvent.click(title('Front'));
  expect(field()).toHaveValue('Front');
  fireEvent.change(field(), { target: { value: 'Front view' } });
  fireEvent.keyDown(field(), { key: 'Enter' });
  expect(onRename.mock.calls).toEqual([['Front view']]);
  expect(title('Front view')).toBeInTheDocument();
  expect(screen.queryByRole('textbox')).toBeNull();
});

it('va1_c8b_escape_and_an_empty_name_put_the_saved_one_back', () => {
  const onRename = vi.fn();
  render(<PageHeader title="Front" onRename={onRename} />);
  fireEvent.click(title('Front'));
  fireEvent.change(field(), { target: { value: 'x' } });
  fireEvent.keyDown(field(), { key: 'Escape' });
  expect(title('Front')).toBeInTheDocument();
  expect(screen.queryByRole('textbox')).toBeNull();
  fireEvent.click(title('Front'));
  fireEvent.change(field(), { target: { value: '   ' } });
  fireEvent.keyDown(field(), { key: 'Enter' });
  expect(title('Front')).toBeInTheDocument();
  expect(screen.queryByRole('textbox')).toBeNull();
  expect(onRename).not.toHaveBeenCalled();
});

it('va1_c8c_a_pause_in_typing_saves_once', () => {
  vi.useFakeTimers();
  const onRename = vi.fn();
  render(<PageHeader title="Front" onRename={onRename} />);
  fireEvent.click(title('Front'));
  fireEvent.change(field(), { target: { value: 'Fronts' } });
  act(() => { vi.advanceTimersByTime(599); });
  expect(onRename).not.toHaveBeenCalled();
  act(() => { vi.advanceTimersByTime(1); });
  expect(onRename.mock.calls).toEqual([['Fronts']]);
  fireEvent.blur(field());
  expect(onRename.mock.calls).toEqual([['Fronts']]);
  expect(title('Fronts')).toBeInTheDocument();
});

// ── useSaveStatus + SaveStatus (UD.1), useUndoStack + UndoButton (UD.2) through a small page ────────────

let page: { save: SaveStatusHandle; undo: UndoStack };
function Page() {
  const save = useSaveStatus();
  const undo = useUndoStack(save);
  page = { save, undo };
  return <PageHeader title="Measurements"><UndoButton stack={undo} /><SaveStatus save={save} /><input aria-label="Hint" /></PageHeader>;
}
function status() { return screen.getByRole('status').textContent; }
function undoButton() { return screen.getByRole('button', { name: 'Undo' }); }
function entry(label: string, undo: () => Promise<void> = () => Promise.resolve()): UndoEntry & { undo: ReturnType<typeof vi.fn> } {
  return { label, undo: vi.fn(undo) };
}
const COMMAND_Z = { key: 'z', metaKey: true };

it('va1_c9a_saving_then_saved', async () => {
  render(<Page />);
  expect(status()).toBe('');
  const save = deferred();
  act(() => page.save.track(save.promise));
  expect(status()).toBe('Saving…');
  save.resolve();
  await settle();
  expect(status()).toBe('Saved');
});

it('va1_c9b_two_saves_that_overlap', async () => {
  render(<Page />);
  const first = deferred();
  const second = deferred();
  act(() => { page.save.track(first.promise); page.save.track(second.promise); });
  expect(status()).toBe('Saving…');
  first.resolve();
  await settle();
  expect(status()).toBe('Saving…');
  second.resolve();
  await settle();
  expect(status()).toBe('Saved');
});

it('va1_c9c_a_failed_save_and_its_retry', async () => {
  render(<Page />);
  const save = deferred();
  const again = deferred();
  const retry = vi.fn(() => again.promise);
  act(() => page.save.track(save.promise, retry));
  expect(screen.queryByRole('button', { name: 'Retry' })).toBeNull();
  save.reject('the shop is offline');
  await settle();
  expect(status()).toBe('Not saved');
  expect(retry).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
  expect(retry).toHaveBeenCalledTimes(1);
  expect(status()).toBe('Saving…');
  again.resolve();
  await settle();
  expect(status()).toBe('Saved');
  expect(screen.queryByRole('button', { name: 'Retry' })).toBeNull();
});

it('va1_c10a_undo_the_last_change', async () => {
  render(<Page />);
  expect(undoButton()).toBeDisabled();
  expect(undoButton()).toHaveAttribute('title', 'Undo the last change (⌘Z)');
  const e1 = entry('name');
  const e2 = entry('hint');
  act(() => { page.undo.push(e1); page.undo.push(e2); });
  fireEvent.click(undoButton());
  await settle();
  expect(e2.undo).toHaveBeenCalledTimes(1);
  expect(e1.undo).not.toHaveBeenCalled();
  expect(status()).toBe('Undone');
  expect(undoButton()).toBeEnabled();
});

it('va1_c10b_at_most_forty_changes', async () => {
  render(<Page />);
  const order: number[] = [];
  const entries = Array.from({ length: 41 }, (_, index) => entry(`change ${index + 1}`, async () => { order.push(index + 1); }));
  act(() => { for (const one of entries) page.undo.push(one); });
  for (let click = 1; click <= 41; click += 1) {
    if (click === 41) expect(undoButton()).toBeDisabled();
    fireEvent.click(undoButton());
    await settle();
  }
  expect(order).toEqual(Array.from({ length: 40 }, (_, index) => 41 - index));
  expect(entries[0].undo).not.toHaveBeenCalled();
  for (const one of entries.slice(1)) expect(one.undo).toHaveBeenCalledTimes(1);
  expect(undoButton()).toBeDisabled();
});

it('va1_c10c_command_z_outside_a_field', async () => {
  render(<Page />);
  const e1 = entry('name');
  const e2 = entry('hint');
  act(() => page.undo.push(e1));
  fireEvent.keyDown(document.body, COMMAND_Z);
  await settle();
  expect(e1.undo).toHaveBeenCalledTimes(1);
  act(() => page.undo.push(e2));
  fireEvent.keyDown(screen.getByRole('textbox', { name: 'Hint' }), COMMAND_Z);
  fireEvent.keyDown(document.body, { ...COMMAND_Z, shiftKey: true });
  await settle();
  expect(e2.undo).not.toHaveBeenCalled();
  expect(e1.undo).toHaveBeenCalledTimes(1);
  expect(undoButton()).toBeEnabled();
});

it('va1_c10d_a_failed_undo_is_not_put_back', async () => {
  render(<Page />);
  const e1 = entry('name', () => Promise.reject(new Error('the guide changed')));
  act(() => page.undo.push(e1));
  fireEvent.click(undoButton());
  await settle();
  expect(e1.undo).toHaveBeenCalledTimes(1);
  expect(status()).toBe('Not saved');
  expect(undoButton()).toBeDisabled();
});

it('va1_c10e_clear_empties_the_stack', async () => {
  render(<Page />);
  const e1 = entry('name');
  act(() => page.undo.push(e1));
  expect(undoButton()).toBeEnabled();
  act(() => page.undo.clear());
  expect(undoButton()).toBeDisabled();
  fireEvent.keyDown(document.body, COMMAND_Z);
  await settle();
  expect(e1.undo).not.toHaveBeenCalled();
});

// ── ItemList, CanvasStage ──────────────────────────────────────────────────────────────────────────────

it('va1_c11a_item_list', () => {
  const onSelect = vi.fn();
  const restore = vi.fn();
  render(<ItemList title="Lines" count={3} selected="B" onSelect={onSelect} rows={[
    { id: 'A', title: 'Width', dot: 'proposed' },
    { id: 'B', title: 'Height' },
    { id: 'C', title: 'Leg gap', ghost: true, action: { label: 'Restore', onClick: restore } },
  ]} />);
  expect(screen.getByText('Lines · 3')).toBeInTheDocument();
  const row = (name: string) => screen.getByRole('button', { name });
  expect(row('Height')).toHaveAttribute('aria-current', 'true');
  expect(row('Width')).not.toHaveAttribute('aria-current');
  expect(row('Leg gap')).toHaveAttribute('data-ghost', 'true');
  expect(row('Width')).not.toHaveAttribute('data-ghost');
  fireEvent.click(row('Width'));
  expect(onSelect.mock.calls).toEqual([['A']]);
  fireEvent.click(row('Restore'));
  expect(restore).toHaveBeenCalledTimes(1);
  expect(onSelect.mock.calls).toEqual([['A']]);
});

it('va1_c12a_canvas_stage_states', () => {
  const onRetry = vi.fn();
  const tools = <QuietButton>Redraw example</QuietButton>;
  const stage = render(<CanvasStage state="generating" title="Making the example drawing…" costLine="About 3¢" onRetry={onRetry} tools={tools}><img alt="Example drawing" /></CanvasStage>);
  expect(screen.getByText('Making the example drawing…')).toBeInTheDocument();
  expect(screen.getByText('About 3¢')).toBeInTheDocument();
  expect(screen.queryByRole('img', { name: 'Example drawing' })).toBeNull();
  expect(screen.queryByRole('button', { name: 'Try again' })).toBeNull();

  stage.rerender(<CanvasStage state="failed" reason="no image" onRetry={onRetry} tools={tools}><img alt="Example drawing" /></CanvasStage>);
  expect(screen.getByText('no image')).toBeInTheDocument();
  expect(screen.queryByText('Making the example drawing…')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(onRetry).toHaveBeenCalledTimes(1);

  stage.rerender(<CanvasStage state="empty" hint="Drag across the drawing where a measurement belongs. Rough is fine." onRetry={onRetry} />);
  expect(screen.getByText('Drag across the drawing where a measurement belongs. Rough is fine.')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Try again' })).toBeNull();

  stage.rerender(<CanvasStage state="ready" hint="Rough is fine." tools={tools}><img alt="Example drawing" /></CanvasStage>);
  expect(screen.getByRole('img', { name: 'Example drawing' })).toBeInTheDocument();
  expect(within(stage.container).getByRole('button', { name: 'Redraw example' })).toBeInTheDocument();
  expect(screen.getByText('Rough is fine.')).toBeInTheDocument();
});

it('va1_c12b_the_kit_exports_the_containers_and_hooks', () => {
  for (const name of ['PageHeader', 'UndoButton', 'SaveStatus', 'ItemList', 'CanvasStage']) expect(typeof (kit as Record<string, unknown>)[name], name).toBe('function');
  for (const name of ['useSaveStatus', 'useUndoStack']) expect(typeof (kit as Record<string, unknown>)[name], name).toBe('function');
  expect(typeof kit.PageHeader.Divider).toBe('function');
});
