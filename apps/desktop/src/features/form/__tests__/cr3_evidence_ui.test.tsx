// CR3·U4 rows CR3·C14 (corrections master plan §5 EK4; changelog A35 (6)): the AI popover and the AI review tab lead
// with where a value came from; listings that agree with a photo value are secondary.
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { AttributeValue } from '@/services/attributes';

vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/search', () => ({ openSearchWindowOnUrl: vi.fn(async () => undefined) }));
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn(async () => undefined) }));

import { popover, reviewTab, suggestion } from './cr3_ui_fixtures';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

afterEach(() => { cleanup(); vi.clearAllMocks(); });

const SOURCES = ['https://e1.example/a', 'https://e2.example/b', 'https://e3.example/c'];

async function open(value: AttributeValue) {
  render(popover(value));
  fireEvent.click(screen.getByRole('button'));
  return screen.findByLabelText('AI suggestion for Extension quantity');
}

const evidenceOf = (root: HTMLElement) => root.querySelector('[data-evidence]') as HTMLElement | null;
const chips = (root: HTMLElement) => [...root.querySelectorAll('[data-photo-chip]')].map(chip => chip.textContent);
/** The lead's words without its chips and button. */
const lead = (line: HTMLElement) => (line.querySelector('p > span') as HTMLElement).childNodes[0].textContent?.trim();

it('cr3_c14a_photos_lead_and_listings_are_also_on', async () => {
  const content = await open(suggestion({ ai_evidence: { kind: 'photos', photo_ids: [31, 10] }, ai_sources: SOURCES }));
  const line = evidenceOf(content)!;
  expect(content.firstElementChild).toBe(line);
  expect(lead(line)).toBe('From photos');
  expect(chips(line)).toEqual(['2', 'C1']);
  expect(within(content).queryAllByRole('link')).toHaveLength(0);
  fireEvent.click(within(line).getByRole('button', { name: 'also on 3 listings' }));
  expect(within(line).getAllByRole('link').map(link => link.getAttribute('href'))).toEqual(SOURCES);
});

it('cr3_c14b_one_photo_without_listings', async () => {
  const content = await open(suggestion({ ai_evidence: { kind: 'photos', photo_ids: [10] }, ai_sources: [] }));
  const line = evidenceOf(content)!;
  expect(lead(line)).toBe('From photo');
  expect(chips(line)).toEqual(['2']);
  expect(within(content).queryByRole('button', { name: /also on/ })).toBeNull();
});

it('cr3_c14c_a_label_in_a_photo', async () => {
  const content = await open(suggestion({ ai_evidence: { kind: 'label_photo', photo_ids: [31] } }));
  const line = evidenceOf(content)!;
  expect(lead(line)).toBe('From the label in photo');
  expect(chips(line)).toEqual(['C1']);
});

it('cr3_c14d_listings_count', async () => {
  let content = await open(suggestion({ ai_evidence: { kind: 'listings', photo_ids: [] }, ai_sources: SOURCES.slice(0, 2) }));
  expect(evidenceOf(content)).toHaveTextContent(/^From 2 listings$/);
  cleanup();
  content = await open(suggestion({ ai_evidence: { kind: 'listings', photo_ids: [] }, ai_sources: SOURCES.slice(0, 1) }));
  expect(evidenceOf(content)).toHaveTextContent(/^From 1 listing$/);
});

it('cr3_c14e_the_page_you_selected', async () => {
  const content = await open(suggestion({ ai_evidence: { kind: 'selected_page', photo_ids: [] }, ai_sources: [SOURCES[0]] }));
  expect(evidenceOf(content)).toHaveTextContent(/^From the page you selected$/);
});

it('cr3_c14f_photos_without_ids_and_no_evidence', async () => {
  let content = await open(suggestion({ ai_evidence: { kind: 'photos', photo_ids: [] } }));
  expect(evidenceOf(content)).toHaveTextContent(/^From the photos$/);
  cleanup();
  content = await open(suggestion({ ai_evidence: undefined }));
  expect(evidenceOf(content)).toBeNull();
});

it('cr3_c14g_the_review_tab_leads_with_the_same_line', () => {
  render(reviewTab(suggestion({ ai_evidence: { kind: 'photos', photo_ids: [31, 10] }, ai_sources: SOURCES })));
  const row = screen.getByRole('listitem', { name: 'Extension quantity' });
  const line = evidenceOf(row)!;
  expect(row.firstElementChild).toBe(line);
  expect(lead(line)).toBe('From photos');
  expect(chips(line)).toEqual(['2', 'C1']);
  expect(within(row).queryAllByRole('link')).toHaveLength(0);
  fireEvent.click(within(line).getByRole('button', { name: 'also on 3 listings' }));
  expect(within(line).getAllByRole('link')).toHaveLength(3);
});
