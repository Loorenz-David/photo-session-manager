/**
 * MT2 core mechanisms (`plans/MT2_mac_measuring.md` U1, U2 "Core mechanisms"): `words.ts` (`statusLine`, `doneNote`,
 * `noGuide`), `typing.ts` (`useTyping`), `zoom.ts` (`zoomTo`). Input → output on the real functions.
 */
import { describe, expect, it } from 'vitest';
import { doneNote, noGuide, statusLine } from '../words';

describe('words', () => {
  it('statusLine_adds_the_phone_only_when_connected_and_a_phone_views', () => {
    expect(statusLine({ status: 'connected', text: 'Connected' }, { phones: [3] })).toBe('Connected · also open on the phone');
    expect(statusLine({ status: 'connected', text: 'Connected' }, { phones: [] })).toBe('Connected');
    expect(statusLine({ status: 'reconnecting', text: 'Reconnecting…' }, { phones: [3] })).toBe('Reconnecting…');
    expect(statusLine({ status: 'disconnected', text: 'No tape chosen — pick one in Settings › Tape' }, null)).toBe('No tape chosen — pick one in Settings › Tape');
    expect(statusLine(undefined, { phones: [3] })).toBe('');
  });

  it('doneNote_counts_the_empty_steps', () => {
    expect(doneNote(2)).toBe('2 not measured');
    expect(doneNote(1)).toBe('1 not measured');
    expect(doneNote(0)).toBe('');
  });

  it('noGuide_names_the_item_type', () => {
    expect(noGuide('table')).toBe('No dimensions set for table');
    expect(noGuide('  ')).toBe('No dimensions set for this item');
    expect(noGuide('')).toBe('No dimensions set for this item');
  });
});
