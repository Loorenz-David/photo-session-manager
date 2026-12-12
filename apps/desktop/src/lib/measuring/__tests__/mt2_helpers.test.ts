/**
 * MT2 core mechanisms (`plans/MT2_mac_measuring.md` U1, U2 "Core mechanisms"): `words.ts` (`statusLine`, `doneNote`,
 * `noGuide`), `typing.ts` (`useTyping`), `zoom.ts` (`zoomTo`). Input → output on the real functions.
 */
import { act, renderHook } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { useTyping } from '../typing';
import { doneNote, noGuide, statusLine } from '../words';
import { zoomTo } from '../zoom';

afterEach(() => { vi.useRealTimers(); });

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

describe('useTyping', () => {
  it('types_one_more_character_every_60_ms_once_per_rev', () => {
    vi.useFakeTimers();
    const { result, rerender } = renderHook(({ write }) => useTyping(write), { initialProps: { write: null as { value: string; rev: number } | null } });
    expect(result.current).toBeNull();
    rerender({ write: { value: '45.5', rev: 7 } });
    expect(result.current).toEqual({ rev: 7, text: '', typing: true });
    act(() => { vi.advanceTimersByTime(59); });
    expect(result.current?.text).toBe('');
    act(() => { vi.advanceTimersByTime(1); });
    expect(result.current?.text).toBe('4');
    act(() => { vi.advanceTimersByTime(120); });
    expect(result.current?.text).toBe('45.');
    act(() => { vi.advanceTimersByTime(60); });
    expect(result.current).toEqual({ rev: 7, text: '45.5', typing: false });
    // The same rev again (a later snapshot) does not start over.
    rerender({ write: { value: '45.5', rev: 7 } });
    expect(result.current).toEqual({ rev: 7, text: '45.5', typing: false });
    // A new rev types its value from the start.
    rerender({ write: { value: '90', rev: 8 } });
    expect(result.current).toEqual({ rev: 8, text: '', typing: true });
    act(() => { vi.advanceTimersByTime(120); });
    expect(result.current).toEqual({ rev: 8, text: '90', typing: false });
  });
});

describe('zoomTo', () => {
  it('fits_the_lines_box_and_margin_centred_in_the_square', () => {
    // A 104 px line (0.4…0.6 of 520) at y 0.5: width 104 + 120 = 224 → 520 / 224; height 120 → 520 / 120; the smaller wins.
    const zoom = zoomTo({ a: { x: 0.4, y: 0.5 }, b: { x: 0.6, y: 0.5 } }, 520, 60);
    expect(zoom.scale).toBeCloseTo(520 / 224);
    expect(zoom.x).toBeCloseTo(260 - 260 * (520 / 224));
    expect(zoom.y).toBeCloseTo(260 - 260 * (520 / 224));
  });

  it('never_scales_below_1_and_keeps_the_square_covered', () => {
    expect(zoomTo({ a: { x: 0, y: 0.5 }, b: { x: 1, y: 0.5 } }, 520, 60)).toEqual({ scale: 1, x: 0, y: 0 });
    // A short line at the corner: the drawing's edge stays at the frame's edge.
    const corner = zoomTo({ a: { x: 0, y: 0 }, b: { x: 0.1, y: 0 } }, 520, 60);
    expect(corner.scale).toBeCloseTo(520 / 172);
    expect(corner.x).toBe(0);
    expect(corner.y).toBe(0);
    const far = zoomTo({ a: { x: 0.9, y: 1 }, b: { x: 1, y: 1 } }, 520, 60);
    expect(far.x).toBeCloseTo(520 - 520 * far.scale);
    expect(far.y).toBeCloseTo(520 - 520 * far.scale);
  });
});
