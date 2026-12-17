import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { WriterInstruction as Instruction, WriterSettings } from '@/services/writer';

// UCp·C8(d–e) (book 08C §7B.3; WV.6; D25): an edited instruction stored before the new shipped one is offered it in
// Settings › Writer: "A new shipped instruction is available · Use it · Keep mine". Use it is Reset to default, Keep mine
// ends the offer; each saves at once and the section shows the answer. Boundary: the instruction part rendered with
// `services/writer` mocked (as `w4_writer_settings.test.tsx`); the outcome is what is shown and the calls made.

vi.mock('@/services/writer', () => ({
  writerInstructionReset: vi.fn(),
  writerInstructionKeep: vi.fn(),
  writerPreview: vi.fn(),
}));

import { WriterInstruction } from '@/features/settings/WriterInstruction';
import { writerInstructionKeep, writerInstructionReset } from '@/services/writer';

beforeEach(() => vi.clearAllMocks());
afterEach(() => cleanup());

function mine(newerShipped: boolean): Instruction {
  return { text: 'Mine', effective_instruction: 'Mine', is_default: false, versions: [], newer_shipped: newerShipped };
}

/** A saved answer the commands give (only its identity matters to the section). */
const USED = { language: 'English' } as unknown as WriterSettings;
const KEPT = { language: 'English', kept: true } as unknown as WriterSettings;

function offer(): HTMLElement {
  return document.querySelector('[data-instruction-offer]') as HTMLElement;
}

it('ucp_c8d_the_offer_shows_and_use_it_resets_to_the_shipped_instruction', async () => {
  vi.mocked(writerInstructionReset).mockResolvedValue(USED);
  const onReset = vi.fn();
  render(<WriterInstruction language="English" instruction={mine(true)} onChange={vi.fn()} onReset={onReset} />);
  expect(offer()).toHaveTextContent('A new shipped instruction is available');
  fireEvent.click(within(offer()).getByRole('button', { name: 'Use it' }));
  await waitFor(() => expect(onReset).toHaveBeenCalledTimes(1));
  expect(onReset).toHaveBeenCalledWith(USED);
  expect(writerInstructionReset).toHaveBeenCalledTimes(1);
  expect(writerInstructionReset).toHaveBeenCalledWith('English');
  expect(writerInstructionKeep).not.toHaveBeenCalled();
});

it('ucp_c8d_keep_mine_ends_the_offer', async () => {
  vi.mocked(writerInstructionKeep).mockResolvedValue(KEPT);
  const onReset = vi.fn();
  render(<WriterInstruction language="English" instruction={mine(true)} onChange={vi.fn()} onReset={onReset} />);
  fireEvent.click(within(offer()).getByRole('button', { name: 'Keep mine' }));
  await waitFor(() => expect(onReset).toHaveBeenCalledTimes(1));
  expect(onReset).toHaveBeenCalledWith(KEPT);
  expect(writerInstructionKeep).toHaveBeenCalledTimes(1);
  expect(writerInstructionKeep).toHaveBeenCalledWith('English');
  expect(writerInstructionReset).not.toHaveBeenCalled();
});

it('ucp_c8e_no_offer_without_a_newer_shipped_instruction', () => {
  render(<WriterInstruction language="English" instruction={mine(false)} onChange={vi.fn()} onReset={vi.fn()} />);
  expect(document.querySelector('[data-instruction-offer]')).toBeNull();
});
