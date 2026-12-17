import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { WriterStatus } from '@/services/writer';

// UCh·C11(c) (book 08C §7A.4): "Notes for the publisher" changed after the texts were written → the writer block says
// "Notes changed since the texts were written · Write texts"; Write texts runs the writer's write action once.
// Boundary: the Mac writer block rendered with `services/writer` mocked; the outcome is what is shown and the call made.

vi.mock('@/services/writer', () => ({ writerRequest: vi.fn(), writerStatus: vi.fn(), writerFindingAnswer: vi.fn(), writerFindingDismiss: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { WriterBlock } from '@/features/form/WriterBlock';
import { writerRequest } from '@/services/writer';

beforeEach(() => vi.clearAllMocks());
afterEach(() => cleanup());

function status(noteChanged: boolean): WriterStatus {
  return {
    reason: null,
    run: { id: 3, cost_micro_usd: 0, state: 'finished', trigger: 'write', stage_reached: 'write', error: null },
    texts: [], attempts: [], regenerated: [], findings: [], steps: [], cost_micro_usd: 0,
    inputs: { fields: 0, note: 0, listings: [] }, stale_main: false, stale_condition: false, can_write: true,
    finished_at: 1_000, not_offered: [], note_changed: noteChanged, new_facts: false,
  };
}

it('uch_c11c_the_hint_shows_when_the_note_changed_and_write_texts_runs_the_writer_once', async () => {
  vi.mocked(writerRequest).mockResolvedValue({ queued: true, reason: null });
  const reload = vi.fn(async () => undefined);
  render(<WriterBlock status={status(true)} onChanged={reload} sessionId={7} />);
  const hint = screen.getByText('Notes changed since the texts were written').closest('[data-writer-note-changed]') as HTMLElement;
  expect(hint).toBeInTheDocument();
  fireEvent.click(within(hint).getByRole('button', { name: 'Write texts' }));
  await waitFor(() => expect(reload).toHaveBeenCalledTimes(1));
  expect(writerRequest).toHaveBeenCalledTimes(1);
  expect(writerRequest).toHaveBeenCalledWith(7, 'write_texts');
});

it('uch_c11c_no_hint_when_the_note_is_unchanged', () => {
  render(<WriterBlock status={status(false)} onChanged={vi.fn(async () => undefined)} sessionId={7} />);
  expect(screen.queryByText('Notes changed since the texts were written')).not.toBeInTheDocument();
});
