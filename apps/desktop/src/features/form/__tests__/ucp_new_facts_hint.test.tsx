import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { WriterStatus } from '@/services/writer';

// UCp·C4 (book 08C §7B.1; WV.3): a value the texts left out became a fact → the writer block says "New facts since the
// texts were written · Write texts" (nothing rewrites by itself, no hint while writing; beside "Notes changed", D24);
// a trust switch marks the kept writer statuses changed. Boundary: the Mac writer block rendered with
// `services/writer` mocked (as `uch_note_hint.test.tsx`), and the window's own query client.

vi.mock('@/services/writer', () => ({ writerRequest: vi.fn(), writerStatus: vi.fn(), writerFindingAnswer: vi.fn(), writerFindingDismiss: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { WriterBlock } from '@/features/form/WriterBlock';
import { qk, trustChanged, windowClient } from '@/lib/query';
import { writerRequest } from '@/services/writer';

beforeEach(() => vi.clearAllMocks());
afterEach(() => cleanup());

const NEW_FACTS = 'New facts since the texts were written';

function status({ newFacts, noteChanged = false, state = 'finished' }: { newFacts: boolean; noteChanged?: boolean; state?: string }): WriterStatus {
  return {
    reason: null,
    run: { id: 3, cost_micro_usd: 0, state, trigger: 'write', stage_reached: 'write', error: null },
    texts: [], attempts: [], regenerated: [], findings: [], steps: [], cost_micro_usd: 0,
    inputs: { fields: 0, note: 0, listings: [] }, stale_main: false, stale_condition: false, can_write: true,
    finished_at: state === 'finished' ? 1_000 : null, not_offered: [], note_changed: noteChanged, new_facts: newFacts,
  };
}

it('ucp_c4a_the_new_facts_hint_shows_and_write_texts_runs_the_writer_once', async () => {
  vi.mocked(writerRequest).mockResolvedValue({ queued: true, reason: null });
  const reload = vi.fn(async () => undefined);
  render(<WriterBlock status={status({ newFacts: true })} onChanged={reload} sessionId={7} />);
  const hint = document.querySelector('[data-writer-new-facts]') as HTMLElement;
  expect(hint).toBeInTheDocument();
  expect(hint).toHaveTextContent(NEW_FACTS);
  fireEvent.click(within(hint).getByRole('button', { name: 'Write texts' }));
  await waitFor(() => expect(reload).toHaveBeenCalledTimes(1));
  expect(writerRequest).toHaveBeenCalledTimes(1);
  expect(writerRequest).toHaveBeenCalledWith(7, 'write_texts');
});

it('ucp_c4b_no_hint_while_writing_or_without_new_facts', () => {
  for (const state of ['queued', 'running']) {
    const view = render(<WriterBlock status={status({ newFacts: true, state })} onChanged={vi.fn(async () => undefined)} sessionId={7} />);
    expect(document.querySelector('[data-writer-new-facts]')).toBeNull();
    view.unmount();
  }
  render(<WriterBlock status={status({ newFacts: false })} onChanged={vi.fn(async () => undefined)} sessionId={7} />);
  expect(document.querySelector('[data-writer-new-facts]')).toBeNull();
});

it('ucp_c4c_notes_changed_and_new_facts_show_both_lines', () => {
  render(<WriterBlock status={status({ newFacts: true, noteChanged: true })} onChanged={vi.fn(async () => undefined)} sessionId={7} />);
  const notes = document.querySelector('[data-writer-note-changed]') as HTMLElement;
  const facts = document.querySelector('[data-writer-new-facts]') as HTMLElement;
  expect(notes).toHaveTextContent('Notes changed since the texts were written');
  expect(facts).toHaveTextContent(NEW_FACTS);
  expect(within(notes).getByRole('button', { name: 'Write texts' })).toBeInTheDocument();
  expect(within(facts).getByRole('button', { name: 'Write texts' })).toBeInTheDocument();
});

it('ucp_c4d_a_trust_switch_marks_the_kept_writer_status_changed', async () => {
  const client = windowClient();
  client.setQueryData(qk.writerStatus(7), status({ newFacts: false }));
  expect(client.getQueryState(qk.writerStatus(7))?.isInvalidated).toBe(false);
  await trustChanged();
  expect(client.getQueryState(qk.writerStatus(7))?.isInvalidated).toBe(true);
});
