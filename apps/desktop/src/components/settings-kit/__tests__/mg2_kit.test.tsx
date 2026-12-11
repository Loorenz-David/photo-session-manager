import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { SecretField, StatusPill } from '@/components/settings-kit';

// MG2·U1 (plan MG2_settings_page; book 09D §4, card 7; MC-MG16): the kit's two generic parts, the status pill and the
// masked secret field. Rows MG2·C1–C2, at the rendered parts.

afterEach(cleanup);

it('mg2_c1a_the_pill_tones', () => {
  const shown = render(<StatusPill tone="ok">Connected</StatusPill>);
  const pill = screen.getByRole('status');
  expect(pill.textContent).toBe('Connected');
  expect(pill).toHaveAttribute('data-tone', 'ok');
  expect(pill.querySelector('.sk-spinner')).toBeNull();

  shown.rerender(<StatusPill tone="busy">Connected</StatusPill>);
  expect(screen.getByRole('status')).toHaveAttribute('data-tone', 'busy');
  expect(screen.getByRole('status').querySelector('.sk-spinner')).not.toBeNull();

  shown.rerender(<StatusPill tone="error">Connected</StatusPill>);
  expect(screen.getByRole('status')).toHaveAttribute('data-tone', 'error');
  expect(screen.getByRole('status').querySelector('.sk-spinner')).toBeNull();
});

it('mg2_c1b_the_pill_action_and_detail', () => {
  const onClick = vi.fn();
  const { container } = render(<StatusPill tone="error" action={{ label: 'Try again', onClick }} detail="Starting the database">Could not start</StatusPill>);
  fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(onClick).toHaveBeenCalledTimes(1);
  const pill = screen.getByRole('status');
  const detail = screen.getByText('Starting the database');
  // The detail is its own line after the pill's text, not part of it.
  expect(pill.textContent).toBe('Could not start');
  expect(pill.compareDocumentPosition(detail) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(container.querySelector('.sk-status')?.lastElementChild).toBe(detail);
});

it('mg2_c2a_a_stored_key_is_shown_masked', () => {
  const { container } = render(<SecretField stored label="API key" onSave={vi.fn()} onRemove={vi.fn()} />);
  expect(screen.getByText('••••••••')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Replace key' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Remove key' })).toBeInTheDocument();
  expect(container.querySelector('input')).toBeNull();
});

it('mg2_c2b_entering_a_key', () => {
  const onSave = vi.fn();
  render(<SecretField stored={false} label="API key" onSave={onSave} onRemove={vi.fn()} />);
  const input = screen.getByLabelText('API key') as HTMLInputElement;
  expect(input).toHaveAttribute('type', 'password');
  fireEvent.change(input, { target: { value: 'mk-1' } });
  fireEvent.keyDown(input, { key: 'Enter' });
  expect(onSave.mock.calls).toEqual([['mk-1']]);
  expect((screen.getByLabelText('API key') as HTMLInputElement).value).toBe('');
});

it('mg2_c2c_cancelling', () => {
  const onSave = vi.fn();
  const { container } = render(<SecretField stored label="API key" onSave={onSave} onRemove={vi.fn()} />);
  fireEvent.click(screen.getByRole('button', { name: 'Replace key' }));
  const input = screen.getByLabelText('API key');
  fireEvent.change(input, { target: { value: 'x' } });
  fireEvent.keyDown(input, { key: 'Escape' });
  expect(onSave).not.toHaveBeenCalled();
  expect(screen.getByText('••••••••')).toBeInTheDocument();
  expect(container.querySelector('input')).toBeNull();
});

it('mg2_c2d_removing', () => {
  const onRemove = vi.fn();
  render(<SecretField stored label="API key" onSave={vi.fn()} onRemove={onRemove} />);
  fireEvent.click(screen.getByRole('button', { name: 'Remove key' }));
  fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Cancel' }));
  expect(onRemove).not.toHaveBeenCalled();
  expect(screen.queryByRole('dialog')).toBeNull();

  fireEvent.click(screen.getByRole('button', { name: 'Remove key' }));
  fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Remove' }));
  expect(onRemove).toHaveBeenCalledTimes(1);
});
