// NE9·C3, NE9·C4 (`plans/NE9_look_section.md`; book `10K` §What the photographer gets 2, §Design 2, MC-ND15 §2,
// MC-ND8 §3, `05A` MC-30): the "Adjust this photo…" panel and its sliders; and the plan's core mechanisms
// (`gestureId`, `throttleLatest`).
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { DevelopControl, DevelopView } from '@/services/develop';

vi.mock('@/services/develop', () => ({
  developAdjust: vi.fn(async () => ({})),
  developInteractive: vi.fn(async () => ({ url: 'psm-img://photo/1/000000000000', render12: '000000000000' })),
}));

import { developAdjust, developInteractive } from '@/services/develop';
import { AdjustPanel } from '../AdjustPanel';
import { AdjustSlider } from '../AdjustSlider';
import { gestureId, throttleLatest } from '../useDevelop';

const CONTROLS: DevelopControl[] = [
  { id: 'exposure', unit: '1/100 EV', min: -500, max: 500, default: 0 },
  { id: 'temperature', unit: 'K', min: 2000, max: 15000, default: null },
  { id: 'tint', unit: '1/10', min: -1500, max: 1500, default: null },
  { id: 'contrast', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'brightness', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'highlights', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'shadows', unit: 'step', min: -100, max: 100, default: 0 },
  { id: 'saturation', unit: 'step', min: -100, max: 100, default: 0 },
];
const CONTRAST = CONTROLS[3];

function developView(over: Partial<DevelopView> = {}): DevelopView {
  return {
    photo_id: 1, source: 'native', native_preview: '/previews/1/native-a-b.jpg', capture_one_preview: null, render12: 'b', stale: false,
    look: { id: 3, name: 'Main shot', origin: 'template_shot', shot_name: 'Front' }, by_hand: false, pin_state: 'following',
    controls: { global: {}, subject: {}, background: {} },
    ...over,
  };
}

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.clearAllMocks();
});

const slider = (label: string) => screen.getByLabelText(label, { selector: 'input[type="range"]' });

describe('NE9·C3 the Adjust panel', () => {
  it('ne9_c3a_tabs_and_groups_in_the_design_order', () => {
    render(<AdjustPanel view={developView()} controls={CONTROLS} copyCount={0} onBackToLook={() => undefined} onCopy={() => undefined} onSaveAsLook={() => undefined} />);
    const tabs = within(screen.getByRole('group', { name: 'Apply to' })).getAllByRole('button');
    expect(tabs.map(tab => tab.textContent)).toEqual(['Global', 'Subject', 'Background']);
    expect(tabs.map(tab => tab.getAttribute('aria-pressed'))).toEqual(['true', 'false', 'false']);
    const labels = (group: string) => [...within(screen.getByRole('group', { name: group })).getAllByRole('slider')].map(input => (input as HTMLInputElement).labels?.[0]?.textContent);
    expect(labels('Light')).toEqual(['Exposure', 'Contrast', 'Highlights', 'Shadows']);
    expect(labels('Colour')).toEqual(['Temperature', 'Tint', 'Saturation']);
    const groups = [...document.querySelectorAll('.adjust-group-title')].map(title => title.textContent);
    expect(groups).toEqual(['Light', 'Colour']);
  });

  it('ne9_c3b_subject_contrast_typed_15_and_enter_is_one_adjust_on_subject', () => {
    render(<AdjustPanel view={developView()} controls={CONTROLS} copyCount={0} onBackToLook={() => undefined} onCopy={() => undefined} onSaveAsLook={() => undefined} />);
    fireEvent.click(screen.getByRole('button', { name: 'Subject' }));
    const field = screen.getByLabelText('Contrast value');
    act(() => field.focus());
    fireEvent.change(field, { target: { value: '15' } });
    fireEvent.keyDown(field, { key: 'Enter' });
    expect(developAdjust).toHaveBeenCalledTimes(1);
    expect(developAdjust).toHaveBeenCalledWith(1, 'subject', { contrast: 15 }, expect.stringMatching(/.+/));
    expect(developInteractive).not.toHaveBeenCalled();
  });
});

describe('NE9·C4 a slider drag', () => {
  /** `developInteractive` answers 40 ms after each call; counts the calls in flight. */
  function slowInteractive() {
    const flight = { now: 0, most: 0 };
    vi.mocked(developInteractive).mockImplementation(() => {
      flight.now += 1;
      flight.most = Math.max(flight.most, flight.now);
      return new Promise(resolve => setTimeout(() => { flight.now -= 1; resolve({ url: 'psm-img://photo/1/x', render12: 'x' }); }, 40));
    });
    return flight;
  }

  function drag(input: HTMLElement, values: number[]) {
    fireEvent.pointerDown(input);
    for (const value of values) {
      fireEvent.change(input, { target: { value: String(value) } });
      act(() => { vi.advanceTimersByTime(15); });
    }
    fireEvent.pointerUp(input);
  }

  it('ne9_c4a_drag_is_throttled_newest_wins_and_saves_once_with_one_gesture', async () => {
    vi.useFakeTimers();
    const flight = slowInteractive();
    render(<AdjustSlider photoId={1} layer="global" spec={CONTRAST} label="Contrast" value={0} held={false} />);
    const moves = [4, 9, 15, 22, 27, 31];
    drag(slider('Contrast'), moves);
    await act(async () => { await vi.advanceTimersByTimeAsync(500); });

    const calls = vi.mocked(developInteractive).mock.calls;
    expect(calls.length).toBeGreaterThan(0);
    expect(calls.length).toBeLessThanOrEqual(moves.length);
    expect(flight.most).toBe(1);
    expect(calls[calls.length - 1]).toEqual([1, 'global', { contrast: 31 }]);
    expect(developAdjust).toHaveBeenCalledTimes(1);
    expect(vi.mocked(developAdjust).mock.calls[0].slice(0, 3)).toEqual([1, 'global', { contrast: 31 }]);
    const gestures = new Set(vi.mocked(developAdjust).mock.calls.map(call => call[3]));
    expect(gestures.size).toBe(1);
    expect([...gestures][0]).toEqual(expect.stringMatching(/.+/));
  });

  it('ne9_c4b_two_separate_drags_have_two_gesture_ids', async () => {
    vi.useFakeTimers();
    slowInteractive();
    render(<AdjustSlider photoId={1} layer="global" spec={CONTRAST} label="Contrast" value={0} held={false} />);
    drag(slider('Contrast'), [5, 10]);
    await act(async () => { await vi.advanceTimersByTimeAsync(200); });
    drag(slider('Contrast'), [20, 25]);
    await act(async () => { await vi.advanceTimersByTimeAsync(200); });
    const calls = vi.mocked(developAdjust).mock.calls;
    expect(calls.map(call => call[2])).toEqual([{ contrast: 10 }, { contrast: 25 }]);
    expect(calls[0][3]).not.toBe(calls[1][3]);
  });

  it('ne9_c4c_double_click_on_a_held_control_stops_holding_it', () => {
    render(<AdjustSlider photoId={1} layer="background" spec={CONTRAST} label="Contrast" value={20} held />);
    fireEvent.doubleClick(slider('Contrast'));
    expect(developAdjust).toHaveBeenCalledTimes(1);
    expect(vi.mocked(developAdjust).mock.calls[0].slice(0, 3)).toEqual([1, 'background', { contrast: null }]);
  });
});

describe('NE9 core mechanisms (useDevelop.ts)', () => {
  it('gestureId never repeats', () => {
    const ids = Array.from({ length: 50 }, () => gestureId());
    expect(new Set(ids).size).toBe(50);
  });

  it('throttleLatest keeps one in flight and sends only the newest waiting value', async () => {
    const sent: number[] = [];
    const answers: (() => void)[] = [];
    const throttle = throttleLatest<number>(value => { sent.push(value); return new Promise<void>(resolve => answers.push(resolve)); });
    throttle.push(1);
    throttle.push(2);
    throttle.push(3);
    expect(sent).toEqual([1]);
    answers.shift()!();
    await Promise.resolve(); await Promise.resolve(); await Promise.resolve();
    expect(sent).toEqual([1, 3]);
    answers.shift()!();
    await Promise.resolve(); await Promise.resolve(); await Promise.resolve();
    expect(sent).toEqual([1, 3]);
  });

  it('throttleLatest goes on after a failed flight', async () => {
    const sent: number[] = [];
    let fail: (() => void) | null = null;
    const throttle = throttleLatest<number>(value => { sent.push(value); return value === 1 ? new Promise<void>((_, reject) => { fail = () => reject(new Error('x')); }) : Promise.resolve(); });
    throttle.push(1);
    throttle.push(2);
    fail!();
    await Promise.resolve(); await Promise.resolve(); await Promise.resolve(); await Promise.resolve();
    expect(sent).toEqual([1, 2]);
  });
});
