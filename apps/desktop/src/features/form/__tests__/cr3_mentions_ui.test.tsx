// CR3·U4 rows CR3·C12–C13 (corrections master plan §5 PM5; changelog A35 (5)): photo mentions shown as chips with the
// photo's current form number and a hover preview with the shared zoom, in every place the AI's texts appear.
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { ResearchStatus, ResearchStep } from '@/services/research';
import type { NoteObservation, ProductNote as Note, WriterStatus } from '@/services/writer';

vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/writer', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/writer')>()), writerNote: vi.fn(), writerLookAgain: vi.fn() }));
vi.mock('@/services/search', () => ({ openSearchWindowOnUrl: vi.fn(async () => undefined) }));
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn(async () => undefined) }));

import { MentionText, PhotoChip } from '@/components/photo/PhotoMention';
import { ResearchPanel } from '@/features/form/ResearchPanel';
import { WriterPanel } from '@/features/form/WriterPanel';
import { writerNote } from '@/services/writer';
import { FIXTURE_F, photo } from './cr3_fixture';
import { inForm, popover, reviewTab, suggestion } from './cr3_ui_fixtures';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

afterEach(() => { cleanup(); vi.useRealTimers(); vi.clearAllMocks(); });

const chips = (root: ParentNode = document) => [...root.querySelectorAll('[data-photo-chip]')].map(chip => chip.textContent);

it('cr3_c12a_a_mention_reads_as_a_chip_with_the_form_number', () => {
  const { container } = render(inForm(<p data-testid="text"><MentionText text="[[photo:10]] shows two leaves" /></p>));
  const text = screen.getByTestId('text');
  expect(chips(container)).toEqual(['2']);
  expect(text.firstElementChild).toHaveAttribute('data-photo-chip', '2');
  expect(text.textContent).toBe('2 shows two leaves');
  expect(text.textContent).not.toContain('10');
  expect(text.textContent).not.toContain('[[');
});

it('cr3_c12b_a_photo_not_in_the_form_reads_a_removed_photo', () => {
  const { container } = render(inForm(<p data-testid="text"><MentionText text="[[photo:99]] is gone" /></p>));
  expect(screen.getByTestId('text').textContent).toBe('a removed photo is gone');
  expect(chips(container)).toEqual([]);
});

it('cr3_c12c_the_chip_follows_the_current_number', () => {
  const { container, rerender } = render(inForm(<MentionText text="[[photo:10]] shows two leaves" />));
  expect(chips(container)).toEqual(['2']);
  const moved = FIXTURE_F.map(p => (p.id === 10 ? photo(10, 'main', 1) : p.id === 11 ? photo(11, 'main', 2) : p));
  rerender(inForm(<MentionText text="[[photo:10]] shows two leaves" />, moved));
  expect(chips(container)).toEqual(['1']);
});

it('cr3_c12d_hovering_a_chip_shows_the_photo_with_the_shared_zoom', async () => {
  vi.useFakeTimers();
  render(inForm(<PhotoChip photoId={10} />));
  const chip = screen.getByRole('button', { name: 'Photo 2' });
  fireEvent.pointerEnter(chip);
  await act(async () => { await vi.advanceTimersByTimeAsync(400); });
  const zoomable = document.querySelector('[data-photo-peek] [data-testid="zoomable-photo"]') as HTMLElement;
  expect(zoomable).not.toBeNull();
  expect(zoomable.querySelector('img')).toHaveAttribute('src', 'asset:///previews/10.jpg');
  expect(chip).toBeInTheDocument();
  fireEvent.wheel(zoomable, { ctrlKey: true, deltaY: -100 });
  expect(Number(zoomable.getAttribute('data-zoom'))).toBeGreaterThan(1);
});

it('cr3_c13a_the_ai_popover_reason_shows_the_chip', async () => {
  render(popover(suggestion({ ai_reason: '[[photo:10]] shows two leaves' })));
  fireEvent.click(screen.getByRole('button'));
  const content = await screen.findByLabelText('AI suggestion for Extension quantity');
  expect(chips(content)).toEqual(['2']);
  expect(content.textContent).not.toContain('[[photo:');
});

it('cr3_c13b_the_ai_review_tab_reason_shows_the_chip', () => {
  render(reviewTab(suggestion({ ai_reason: '[[photo:10]] shows two leaves' })));
  const row = screen.getByRole('listitem', { name: 'Extension quantity' });
  expect(chips(row)).toEqual(['2']);
  expect(row.textContent).not.toContain('[[photo:');
});

function step(extra: Partial<ResearchStep>): ResearchStep {
  return { seq: 1, stage: 'labels', kind: 'looked', summary: '', detail: '', source_url: null, source_title: null, photo_ids: [], field_keys: [], unread: false, ...extra };
}

it('cr3_c13c_research_steps_show_chips', () => {
  const status: ResearchStatus = {
    reason: null, steps: [step({ summary: 'Read the marking on [[photo:21]]', detail: 'Scratch seen in [[photo:31]]', photo_ids: [21] })],
    run: { id: 1, cost_micro_usd: 0, state: 'finished', trigger: 'manual', stage_reached: 'decide', error: null },
    fields_filled: 0, to_review: 0, can_run: true, wait_ends_at: null, queue: null,
  };
  const { container } = render(inForm(<ResearchPanel status={status} fields={[]} focusKey={null} onFocus={() => undefined} onRun={async () => undefined} onAcceptAll={async () => undefined} onClose={() => undefined} />));
  const shown = container.querySelector('[data-step="1"]') as HTMLElement;
  expect(chips(shown)).toEqual(['3', 'C1']);
  expect(shown.textContent).not.toContain('[[photo:');
});

function observation(extra: Partial<NoteObservation>): NoteObservation {
  return { ref: 'c1.1', original: 'Scratch on the top', text: 'Scratch on the top', keys: [], photo: '[photo C1]', photo_id: 31, owner: false, decisions: [], in_writer_input: true, ...extra };
}

it('cr3_c13d_what_research_saw_shows_the_condition_photo_as_a_chip', async () => {
  const note: Note = { observations: [observation({})], research_saw: [], stale_main: false, stale_condition: false, missing_main: false };
  vi.mocked(writerNote).mockResolvedValue(note);
  const { ProductNote } = await import('@/features/form/ProductNote');
  render(inForm(<ProductNote sessionId={3} />));
  const block = await screen.findByRole('region', { name: 'What research saw' });
  const item = within(block).getByRole('listitem');
  await waitFor(() => expect(chips(item)).toEqual(['C1']));
  expect(item).toHaveTextContent('Scratch on the top');
  expect(item.textContent).not.toContain('condition photo');
  expect(item.textContent).not.toContain('[photo');
});

it('cr3_c13e_writer_findings_and_questions_show_chips', () => {
  const status: WriterStatus = {
    reason: null, run: { id: 9, cost_micro_usd: 0, state: 'finished', trigger: 'write', stage_reached: 'write', error: null },
    texts: [], attempts: [], regenerated: [], steps: [], cost_micro_usd: 0,
    findings: [
      { id: 1, kind: 'finding', type: 'field_vs_photos', keys: [], text_field: '', text: '[[photo:30]] shows a scratch', mode: 'note' },
      { id: 2, kind: 'question', type: 'question', keys: [], text_field: '', text: 'Is [[photo:11]] the front?', mode: 'ask' },
    ],
    inputs: { fields: 0, note: 0, listings: [] }, stale_main: false, stale_condition: false, can_write: true, finished_at: null, not_offered: [], note_changed: false, new_facts: false,
  };
  const { container } = render(inForm(<WriterPanel status={status} />));
  const list = screen.getByRole('list', { name: 'Findings and questions' });
  expect(chips(list)).toEqual(['C2', '1']);
  expect(container.textContent).not.toContain('[[photo:');
});
